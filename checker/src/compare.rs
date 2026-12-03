//! P2 barrier evaluation (campanas-51x): evaluate a validated declaration's
//! ordered barrier preconditions against a validated machine table and an
//! extraction bundle. PURE — no host access, no clock, no environment;
//! everything it needs is in its arguments. Comparison runs only after
//! `schema::validate_table` + `schema::validate_declaration` pass, so
//! precondition shapes are already schema-checked (including RO5U-002
//! state membership against the machine's outcome vocabulary).
//!
//! # Extraction bundle shape (PIN — tested by `tests/compare_red_first.rs`
//! and `tests/barrier_red_first.rs`)
//!
//! ```edn
//! {:extracted      {<surface-keyword> {:evidence-state :known|:unknown|:stale
//!                                       :value <any Value>
//!                                       :source "…"
//!                                       :observed-at "…"}}
//!  :machines       {<machine-keyword> {:state <state-keyword>
//!                                      :evidence-state :known|:unknown|:stale
//!                                      :source "…" :observed-at "…"}}
//!  :reference-time "RFC3339"}             ;; the attempt's reference moment —
//!                                         ;; time-as-data: the checker never
//!                                         ;; reads a clock; staleness is
//!                                         ;; derived (inv-14)
//! ```
//!
//! # Invariant dispatch (the eight predicate classes)
//!
//! - `:predicate :non-empty-set` with `:field` → inv-13 (NonEmptiness):
//!   the named declaration field must resolve to a non-empty collection.
//! - `:predicate :consistency` with `:declared` + `:extracted` → inv-5
//!   (digest/config, str-valued comparisons) and inv-6 (declaration ==
//!   extraction, set-valued comparisons): exact `Value` equality between
//!   the declared field's `:value` and the bundle surface's extracted
//!   `:value`. The declaration itself cannot distinguish inv-5 from inv-6,
//!   so the invariant label is picked from the declared value's shape:
//!   Str-valued comparisons report inv-5, collection-valued (Set/Vector)
//!   report inv-6, everything else defaults to inv-5. When P2 adds richer
//!   precondition context this pin moves onto the declaration explicitly.
//!
//! # Barrier evaluation (§Barrier evaluation)
//!
//! Preconditions are evaluated in their declared order — the order is
//! load-bearing because it decides which machine a refusal names. The
//! first unmet precondition names its machine; within one precondition the
//! `:state` clause is evaluated before the predicate. Barriers are visited
//! in key order (EDN maps are unordered; key order is the deterministic
//! choice and the fixture corpus gates one transition per declaration).
//! Machine-state attribution: a lock-held state miss under a `:locked`
//! barrier is inv-2; a co-participant state miss under an `:unlockable`
//! barrier is inv-1.
//!
//! # Kind-keyed barrier derivation (C1, provisional mapping)
//!
//! `:deploy`/`:bootstrap` require a `:flip` barrier; `:rollback` requires
//! `:restore` + `:verify`, and the restore barrier must carry a
//! `:verification` precondition (inv-7 drill evidence); `:rehearsal`
//! requires a `:rehearsal` barrier and must not carry `:flip`. A
//! `:bootstrap` must not gate `:M-flip` on a post-live state — inv-9
//! (first deploy first-class). The mapping is the design's provisional
//! kind→barrier table; machine-home `:requires` absorption stays with the
//! design-v0.3 fold (campanas-lpl).
//!
//! # Fail-closed defaults
//!
//! Missing bundle surface, `:unknown` and `:stale` evidence all refuse —
//! a comparison the checker cannot evaluate is a refusal, never a pass.
//! A structurally malformed bundle entry (missing `:evidence-state` or
//! `:value`) refuses with predicate Presence: that is a bundle-shape
//! problem, not a comparison verdict. Companion-key absence on a
//! precondition refuses Presence at this dispatch point (schema-level
//! presence rules are campanas-jla's separate landing).
//!
//! Refusal details are one human-readable line naming machine, invariant,
//! and what was compared; verdict shapes, record events, and the CLI live
//! in `verdict.rs` + `bin/campanas.rs`.

use crate::schema::{MachineTable, PredicateClass, Refusal};
use crate::time::{parse_duration, parse_timestamp};
use crate::value::{Sym, Value};
use crate::verdict::{record_event, EvidenceState, RefusalVerdict, Verdict};

/// Walk every barrier precondition of a validated declaration and evaluate
/// the P1 comparison classes. `Ok(())` means every evaluated precondition
/// held (and every skipped one is explicitly out of P1 scope).
pub fn check_comparisons(
    declaration: &Value,
    table: &MachineTable,
    bundle: &Value,
) -> Result<(), Refusal> {
    let barriers = declaration
        .get("barriers")
        .and_then(|b| b.as_map())
        .ok_or_else(|| refuse_none(PredicateClass::Presence, "compare: declaration missing or non-map :barriers", record))?;
    let kind = declaration
        .get("operation")
        .and_then(|o| o.get("kind"))
        .map(sym_name)
        .unwrap_or_else(|| "?".into());

    // C1: kind-keyed required/forbidden barriers (structural, before any
    // precondition evaluation).
    check_kind_barriers(kind.as_str(), barriers, record)?;

    for (barrier_name, barrier) in barriers {
        let barrier_name = sym_name(barrier_name);
        let barrier_kind = barrier.get("kind").map(sym_name).unwrap_or_else(|| "?".into());
        let pre = barrier
            .get("preconditions")
            .and_then(|p| p.as_vector())
            .ok_or_else(|| refuse_none(PredicateClass::Presence, format!("barrier {}: missing or non-vector :preconditions", barrier_name).as_str(), record))?;

        // Join shapes (§Barrier evaluation): locked joins assert the
        // lock-held state; unlockable joins carry post-join re-verification
        // AND a pre-declared rollback path.
        check_join_shapes(barrier_kind.as_str(), &barrier_name, pre, record)?;

        for (i, p) in pre.iter().enumerate() {
            let machine = p.get("machine").map(sym_name).unwrap_or_else(|| "?".into());
            let predicate = p.get("predicate").map(sym_name).unwrap_or_else(|| "?".into());
            match predicate.as_str() {
                "non-empty-set" => check_non_empty_set(declaration, &barrier_name, i, &machine, p)?,
                "consistency" => {
                    check_consistency(declaration, extracted, &barrier_name, i, &machine, p)?
                }
            }
        }
        "rehearsal" => {
            if !has("rehearsal") {
                return Err(refuse(
                    Some(m_flip),
                    "inv-1",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    ":rehearsal requires a :rehearsal barrier against a non-live target (record event required, no flip)".into(),
                    record,
                ));
            }
            if has("flip") {
                return Err(refuse(
                    Some(m_flip),
                    "inv-1",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    "rehearsal must not carry a :flip barrier — a rehearsal is no-flip (D2)".into(),
                    record,
                ));
            }
        }
        _ => {} // schema closed-vocabulary check already refused unknown kinds
    }
    Ok(())
}

/// inv-13 (NonEmptiness): `:field` must resolve to a non-empty collection.
fn check_non_empty_set(
    declaration: &Value,
    bundle: &Value,
    barrier_kind: &str,
    op_kind: &str,
    barrier: &str,
    i: usize,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
) -> Result<(), Refusal> {
    let field = p
        .get("field")
        .map(sym_name)
        .ok_or_else(|| presence(format!("barrier {} precondition {}: :non-empty-set missing :field", barrier, i)))?;
    let value = resolve_declared(declaration, &field).ok_or_else(|| {
        presence(format!(
            "barrier {} precondition {}: :field {:?} does not resolve to a declared field",
            barrier, i, field
        ))
    })?;
    let empty = match value {
        Value::Set(s) => s.is_empty(),
        Value::Vector(v) => v.is_empty(),
        // Fail-closed: a non-collection cannot witness non-emptiness.
        _ => true,
    };
    if empty {
        Err(Refusal {
            predicate: PredicateClass::NonEmptiness,
            detail: format!(
                "inv-13 (machine {}): barrier {} precondition {} field {:?} is empty ({}) — non-empty-set violated",
                machine, barrier, i, field, short(value)
            ),
            record,
        ))
    } else {
        Ok(())
    }
}

/// inv-5/inv-6 (Consistency): the declared field's value must relate to the
/// extracted bundle surface's `:value` per the declared relation (default
/// `:equal`), with the surface's evidence `:known`.
fn eval_consistency(
    declaration: &Value,
    bundle: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
) -> Result<(), Refusal> {
    let declared_key = p
        .get("declared")
        .map(sym_name)
        .ok_or_else(|| presence(format!("barrier {} precondition {}: :consistency missing :declared", barrier, i)))?;
    let surface = p
        .get("extracted")
        .map(sym_name)
        .ok_or_else(|| presence(format!("barrier {} precondition {}: :consistency missing :extracted", barrier, i)))?;
    let declared = resolve_declared(declaration, &declared_key).ok_or_else(|| {
        presence(format!(
            "barrier {} precondition {}: :declared {:?} does not resolve to a declared field",
            barrier, i, declared_key
        ))
    })?;

    let entry = lookup(extracted, &surface).ok_or_else(|| {
        // Fail-closed: a missing surface is unknown evidence, not a pass.
        consistency(
            machine,
            invariant(declared),
            PredicateClass::Consistency,
            EvidenceState::Unknown,
            format!(
                "{} (machine {}): barrier {} precondition {} — extraction surface {:?} absent from bundle — evidence unknown (fail-closed)",
                invariant(declared), machine, barrier, i, surface
            ),
            record,
        )
    })?;
    let state = entry.get("evidence-state").ok_or_else(|| {
        presence(format!(
            "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
            barrier, i, surface
        ))
    });
    let state = sym_name(state?);
    match state.as_str() {
        "known" => {}
        other => {
            return Err(consistency(
                machine,
                invariant(declared),
                PredicateClass::Consistency,
                EvidenceState::Stale,
                format!(
                    "{} (machine {}): barrier {} precondition {} — extraction surface {:?} evidence-state :{} — cannot compare non-known evidence (fail-closed)",
                    invariant(declared), machine, barrier, i, surface, other
                ),
                record,
            ))
        }
    }
    let extracted_value = entry.get("value").ok_or_else(|| {
        presence(format!(
            "barrier {} precondition {}: bundle surface {:?} malformed — missing :value (bundle shape)",
            barrier, i, surface
        ))
    })?;
    if declared == extracted_value {
        Ok(())
    } else {
        Err(consistency(
            machine,
            invariant(declared),
            barrier,
            i,
            &format!(
                "declared {} != extracted {}",
                short(declared),
                short(extracted_value)
            ),
            record,
        ))
    }
}

// --- lookup helpers ----------------------------------------------------------

/// Namespace-blind Sym-keyed map lookup (value.rs `Value::get` conventions,
/// generalized to arbitrary key values, not just unnamespaced keywords).
fn lookup<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    v.as_map()?.iter().find(|(k, _)| sym_name(k) == name).map(|(_, v)| v)
}

/// Resolve a field name against a declaration: the full `:fields` map entry
/// (fields live at declaration top level per schema.rs shape).
fn field_spec<'a>(declaration: &'a Value, field: &str) -> Option<&'a Value> {
    lookup(declaration.get("fields")?, field)
}

/// Resolve a field name to its declared `:value`.
fn resolve_declared<'a>(declaration: &'a Value, field: &str) -> Option<&'a Value> {
    field_spec(declaration, field)?.get("value")
}

/// Collection items for set-relation checks (C3): vectors and sets.
fn collection_items(v: &Value) -> Option<Vec<&Value>> {
    match v {
        Value::Vector(items) => Some(items.iter().collect()),
        Value::Set(items) => Some(items.iter().collect()),
        _ => None,
    }
}

/// Reference-name rendering: the Sym's name, namespace-blind.
fn sym_name(v: &Value) -> String {
    v.as_sym().map(|s| s.name.clone()).unwrap_or_else(|| format!("{:?}", v))
}

/// inv-5 for str/digest-valued comparisons, inv-6 for collection-valued
/// (Set/Vector, and Map — a config-digests map vs the installed set is
/// declaration==extraction coverage, P2/E1) — see module doc.
fn invariant(declared: &Value) -> &'static str {
    match declared {
        Value::Set(_) | Value::Vector(_) | Value::Map(_) => "inv-6",
        _ => "inv-5",
    }
}

/// Short, 2am-readable rendering of a non-symbol value for refusal details
/// (mirrors schema.rs's private renderer; kept local so the refusal text
/// contract of this module stays self-contained).
fn short(v: &Value) -> String {
    match v {
        Value::Str(s) => format!("string {:?}", s),
        Value::Keyword(s) | Value::Symbol(s) => format!("sym {:?}", s.name),
        Value::Bool(b) => format!("bool {:?}", b),
        Value::Int(i) => format!("int {:?}", i),
        Value::FloatBits(_) => "float".into(),
        Value::Map(_) => "map".into(),
        Value::Set(s) => format!("set of {}", s.len()),
        Value::Vector(v) => format!("vector of {}", v.len()),
        Value::Nil => "nil".into(),
        Value::Tagged { .. } => "tagged".into(),
    }
}

fn consistency(machine: &str, inv: &str, barrier: &str, i: usize, what: &str) -> Refusal {
    Refusal {
        predicate: PredicateClass::Consistency,
        detail: format!(
            "{} (machine {}): barrier {} precondition {} — {}",
            inv, machine, barrier, i, what
        ),
    }
}
