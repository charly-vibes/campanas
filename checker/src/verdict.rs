//! The verdict contract (design §Core verdict contract): what the checker
//! returns for a full check — proceed with a record event, or a refusal that
//! names the first unmet machine, the invariant, the predicate class, the
//! evidence state involved, and carries its own record event (inv-8: one
//! record per ATTEMPT — green attempts record too).
//!
//! Rendering is EDN data, exactly the contract shapes:
//! `(proceed {:record-event {…}})` /
//! `(refuse {:first-unmet-machine … :invariant-id … :predicate-class …
//!           :evidence-state … :record-event {…}})`.
//!
//! Origin attribution: barrier-level refusals carry the first unmet
//! machine; declaration-shape refusals (schema) carry `nil` machine and
//! invariant id `"schema"`; read refusals carry invariant id `"read"` —
//! explicit absence, never a guessed machine.

use crate::schema::PredicateClass;
use crate::value::{map, Value, Sym};

/// The eight evidence states (declaration taxonomy, finding 2) — the
/// verdict's evidence_state uses this taxonomy, derived from the bundle
/// surface's observation evidence plus the comparison outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceState {
    Declared,
    Extracted,
    Executed,
    Observed,
    Verified,
    Stale,
    Unknown,
    Contradicted,
}

impl EvidenceState {
    /// Parse from the closed vocabulary (unnamespaced keywords).
    pub fn from_sym(s: &Sym) -> Option<EvidenceState> {
        match s.name.as_str() {
            "declared" => Some(EvidenceState::Declared),
            "extracted" => Some(EvidenceState::Extracted),
            "executed" => Some(EvidenceState::Executed),
            "observed" => Some(EvidenceState::Observed),
            "verified" => Some(EvidenceState::Verified),
            "stale" => Some(EvidenceState::Stale),
            "unknown" => Some(EvidenceState::Unknown),
            "contradicted" => Some(EvidenceState::Contradicted),
            _ => None,
        }
    }

    fn keyword(&self) -> Value {
        let name = match self {
            EvidenceState::Declared => "declared",
            EvidenceState::Extracted => "extracted",
            EvidenceState::Executed => "executed",
            EvidenceState::Observed => "observed",
            EvidenceState::Verified => "verified",
            EvidenceState::Stale => "stale",
            EvidenceState::Unknown => "unknown",
            EvidenceState::Contradicted => "contradicted",
        };
        Value::k(name)
    }
}

/// The predicate-class half of a refusal verdict, in the input vocabulary
/// (`:non-empty-set`, not `NonEmptiness`) — machine-readable, symmetric
/// with the declaration preconditions it refuses.
pub fn predicate_class_keyword(pc: PredicateClass) -> Value {
    let name = match pc {
        PredicateClass::Presence => "presence",
        PredicateClass::NonEmptiness => "non-empty-set",
        PredicateClass::Consistency => "consistency",
        PredicateClass::Feasibility => "feasibility",
        PredicateClass::Authorization => "authorization",
        PredicateClass::Freshness => "freshness",
        PredicateClass::Enforcement => "enforcement",
        PredicateClass::Verification => "verification",
    };
    Value::k(name)
}

/// A refusal verdict: who refused, why, and the attempt record (inv-8 —
/// refusals are records too; refusals are kept forever, M-record).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalVerdict {
    /// The machine whose unmet precondition refused. `None` = the refusal
    /// originates outside any barrier (schema shape, read error).
    pub first_unmet_machine: Option<Sym>,
    /// `"inv-N"` per the fixture table, or `"schema"` / `"read"`.
    pub invariant_id: String,
    pub predicate_class: PredicateClass,
    pub evidence_state: EvidenceState,
    /// One human-readable line naming machine, invariant, and what was
    /// compared (the stderr contract).
    pub detail: String,
    pub record_event: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Proceed { record_event: Value },
    Refuse(RefusalVerdict),
}

impl Verdict {
    /// Render exactly the §Core verdict contract shape as EDN text.
    pub fn to_edn(&self) -> String {
        match self {
            Verdict::Proceed { record_event } => {
                format!("(proceed {{:record-event {}}})", record_event.to_edn())
            }
            Verdict::Refuse(r) => {
                let machine = match &r.first_unmet_machine {
                    Some(s) => Value::Keyword(s.clone()).to_edn(),
                    None => "nil".to_string(),
                };
                format!(
                    "(refuse {{:first-unmet-machine {} :invariant-id {:?} :predicate-class {} :evidence-state {} :record-event {}}})",
                    machine,
                    r.invariant_id,
                    predicate_class_keyword(r.predicate_class).to_edn(),
                    r.evidence_state.keyword().to_edn(),
                    r.record_event.to_edn(),
                )
            }
        }
    }
}

/// inv-8's record event, derived from the declaration: the attempt id (the
/// declaration's `:attempt-id` field value, nil when it declares none) and
/// the operation. Pure data — the host attaches timestamps and persists.
///
/// P2 tolerance (review-documented): a declaration with no `:attempt-id`
/// records `{:attempt nil …}` rather than refusing. Enforcing a required
/// attempt id is required-set derivation (kind-keyed required fields,
/// RO5U-003 follow-up); until it lands, one-record-per-ATTEMPT attribution
/// for attempt-less declarations is the host record store's duty — the
/// checker's inv-8 duty (duplicate ids refuse) runs whenever the
/// declaration gates on `:M-record`.
pub fn record_event(declaration: &Value) -> Value {
    let attempt = declaration
        .get("fields")
        .and_then(|f| f.get("attempt-id"))
        .and_then(|spec| spec.get("value"))
        .cloned()
        .unwrap_or(Value::Nil);
    let operation = declaration.get("operation").cloned().unwrap_or(Value::Nil);
    map(vec![(Value::k("attempt"), attempt), (Value::k("operation"), operation)])
}

/// The refusal verdict for content that never became a checkable
/// declaration (read error): invariant `"read"`, no machine, Presence —
/// a refusal verdict, not a panic (reader contract).
pub fn read_refusal(detail: String) -> RefusalVerdict {
    RefusalVerdict {
        first_unmet_machine: None,
        invariant_id: "read".into(),
        predicate_class: PredicateClass::Presence,
        evidence_state: EvidenceState::Unknown,
        detail,
        record_event: map(vec![
            (Value::k("attempt"), Value::Nil),
            (Value::k("operation"), Value::Nil),
        ]),
    }
}

/// The refusal verdict for a declaration the schema refuses: invariant
/// `"schema"`, no machine (the detail names the barrier/field), the
/// refusal's own predicate class.
pub fn schema_refusal(detail: String, predicate_class: PredicateClass) -> RefusalVerdict {
    RefusalVerdict {
        first_unmet_machine: None,
        invariant_id: "schema".into(),
        predicate_class,
        evidence_state: EvidenceState::Unknown,
        detail,
        record_event: map(vec![
            (Value::k("attempt"), Value::Nil),
            (Value::k("operation"), Value::Nil),
        ]),
    }
}
