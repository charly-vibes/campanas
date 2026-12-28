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
use crate::value::{map, Span, Value, Sym};

// --- inv-15 secret-shape vocabulary (dl0.17/dl0.18/dl0.19) --------------

/// Secret-shape patterns over string payloads: credential assignments,
/// embedded token prefixes, PEM blocks. Deliberately shallow — a shape
/// check, not a scanner product. False positives are cheap (a refusal is a
/// record; nothing mutated); false negatives are permanent (inv-5/inv-8:
/// the artifact carries what it was built against and M-record is
/// append-only). Matched case-insensitively EXCEPT the AWS key id shape,
/// which has its own structural check (dl0.19: "akia" inside a word is not
/// a key — "slovakia-region" proceeds, AKIAIOSFODNN7EXAMPLE refuses).
pub const SECRET_PAYLOAD_PATTERNS: &[&str] = &[
    "password=", "passwd=", "pwd=", "secret=", "secret_key", "secretkey",
    "api_key", "api-key", "apikey", "access_key", "access-key", "auth_token",
    "bearer ", "-----begin", "ghp_", "github_pat_",
    "xoxb-", "xoxp-", "xoxa-", "sk_live_", "sk-ant-", "sk-proj-",
];

/// Secret-shape patterns over keyword/symbol NAMES (and string map keys —
/// a key naming a secret is a secret, dl0.18) naming secret material.
/// The credential MACHINE vocabulary (:M-credential, :credential-liveness)
/// is deliberately absent — the machine table owns it; the scan targets
/// payload-shape names only.
pub const SECRET_NAME_PATTERNS: &[&str] = &[
    "secret", "password", "passwd", "api_key", "api-key", "apikey",
    "private_key", "private-key", "access_key", "access-key", "auth_token",
];

/// dl0.19: an AWS access key id is structural, not a substring —
/// case-sensitive `AKIA` + exactly 16 uppercase alphanumerics, so
/// "slovakia-region" (lowercase, inside a word) never matches while
/// AKIAIOSFODNN7EXAMPLE does.
pub fn aws_key_id_span(s: &str) -> Option<(usize, usize)> {
    let bytes = s.as_bytes();
    let mut start = 0;
    while let Some(idx) = s[start..].find("AKIA") {
        let at = start + idx;
        let end = at + 20; // AKIA + 16 chars = 20
        if end <= bytes.len()
            && bytes[at + 4..end]
                .iter()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Some((at, end));
        }
        start = at + 1;
    }
    None
}

/// The first secret-shape hit in a STRING payload: a payload pattern (or
/// the AWS key id shape). Returns the pattern for the refusal's message —
/// the matched pattern, never the payload.
pub fn payload_shaped(s: &str) -> Option<String> {
    let lower = s.to_lowercase();
    if let Some(p) = SECRET_PAYLOAD_PATTERNS.iter().find(|p| lower.contains(**p)) {
        return Some((*p).to_string());
    }
    aws_key_id_span(s).map(|_| "AKIA + 16 key characters (AWS key id shape)".to_string())
}

/// The first secret-shape hit in a NAME (keyword, symbol, string map key).
pub fn name_shaped(s: &str) -> Option<String> {
    let lower = s.to_lowercase();
    SECRET_NAME_PATTERNS.iter().find(|p| lower.contains(**p)).map(|p| (*p).to_string())
}

/// Emission redaction (dl0.17): every refusal detail and rendered verdict
/// passes through here, so secret-shaped material never reaches stdout,
/// stderr or the record store. Token-level: the secret-shaped span and the
/// rest of its token are replaced with a marker — diagnostics stay mostly
/// readable while the payload disappears.
pub fn redact(text: &str) -> String {
    let mut out = text.to_string();
    // Replace from each payload/keyword hit to the next token delimiter.
    let is_delim = |b: u8| {
        b.is_ascii_whitespace() || matches!(b, b'"' | b')' | b'(' | b',' | b'{' | b'}' | b'[' | b']')
    };
    loop {
        let mut hit: Option<(usize, usize)> = None;
        let lower = out.to_lowercase();
        for p in SECRET_PAYLOAD_PATTERNS {
            if let Some(at) = lower.find(p) {
                let end = out[at..]
                    .bytes()
                    .enumerate()
                    .find(|(i, b)| *i > 0 && is_delim(*b))
                    .map(|(i, _)| at + i)
                    .unwrap_or(out.len());
                // The refusal message names the matched PATTERN — a bare
                // occurrence of the pattern text (nothing after it in the
                // token) is that name, not a payload; leave it readable.
                if end - at == p.len() {
                    continue;
                }
                hit = Some((at, end));
                break;
            }
        }
        if hit.is_none() {
            if let Some((at, end)) = aws_key_id_span(&out) {
                hit = Some((at, end));
            }
        }
        let Some((at, end)) = hit else { break };
        out.replace_range(at..end, "[REDACTED]");
    }
    out
}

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

/// Which input a refusal's origin came from. The CLI owns the filenames
/// (`read` sees text only), so a verdict names the input and the binary
/// maps it to the file it opened — the span alone cannot say which file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Table,
    Declaration,
    Extraction,
}

/// file:line origin of a refusal (campanas-7se): the offending value's
/// reader span plus the input it was read from. `None` origin = the value
/// was fixture-built (no span) — the stderr line degrades gracefully and
/// names no file:line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Origin {
    pub input: Input,
    pub span: Span,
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
    /// Reader origin of the offending value, when it came from a parsed
    /// input — the CLI renders it as `<file>:<line>` after the detail.
    pub origin: Option<Origin>,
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
        // dl0.17: the record event carries declaration values (the attempt
        // id, the operation) — the rendered verdict is redacted by the same
        // pattern set detection uses, so nothing secret-shaped survives
        // into stdout or the record store.
        match self {
            Verdict::Proceed { record_event } => {
                redact(&format!("(proceed {{:record-event {}}})", record_event.to_edn()))
            }
            Verdict::Refuse(r) => {
                let machine = match &r.first_unmet_machine {
                    Some(s) => Value::Keyword(s.clone()).to_edn(),
                    None => "nil".to_string(),
                };
                redact(&format!(
                    "(refuse {{:first-unmet-machine {} :invariant-id {:?} :predicate-class {} :evidence-state {} :record-event {}}})",
                    machine,
                    r.invariant_id,
                    predicate_class_keyword(r.predicate_class).to_edn(),
                    r.evidence_state.keyword().to_edn(),
                    r.record_event.to_edn(),
                ))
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
        .unwrap_or_else(Value::Nil);
    let operation = declaration.get("operation").cloned().unwrap_or_else(Value::Nil);
    map(vec![(Value::k("attempt"), attempt), (Value::k("operation"), operation)])
}

/// The refusal verdict for content that never became a checkable
/// declaration (read error): invariant `"read"`, no machine, Presence —
/// a refusal verdict, not a panic (reader contract). The CLI attaches the
/// origin (which input + the error position); `None` = fixture text.
pub fn read_refusal(detail: String, origin: Option<Origin>) -> RefusalVerdict {
    RefusalVerdict {
        first_unmet_machine: None,
        invariant_id: "read".into(),
        predicate_class: PredicateClass::Presence,
        evidence_state: EvidenceState::Unknown,
        // dl0.17: a reader error may echo the offending input line — redact
        // at construction so no emission site can leak.
        detail: redact(&detail),
        origin,
        record_event: map(vec![
            (Value::k("attempt"), Value::Nil()),
            (Value::k("operation"), Value::Nil()),
        ]),
    }
}

/// The refusal verdict for a declaration the schema refuses: invariant
/// `"schema"`, no machine (the detail names the barrier/field), the
/// refusal's own predicate class. The CLI attaches the origin — the input
/// it validated plus the offending value's span; `None` = fixture-built.
pub fn schema_refusal(detail: String, predicate_class: PredicateClass, origin: Option<Origin>) -> RefusalVerdict {
    RefusalVerdict {
        first_unmet_machine: None,
        invariant_id: "schema".into(),
        predicate_class,
        evidence_state: EvidenceState::Unknown,
        // dl0.17: schema details embed declaration values (e.g. a
        // mis-typed :expect) — redact at construction.
        detail: redact(&detail),
        origin,
        record_event: map(vec![
            (Value::k("attempt"), Value::Nil()),
            (Value::k("operation"), Value::Nil()),
        ]),
    }
}
