//! P1 comparison spine (campanas-823): evaluate a validated declaration's
//! barrier preconditions against a validated machine table and an extraction
//! bundle. PURE — no host access, no clock, no environment; everything it
//! needs is in its arguments. Comparison runs only after
//! `schema::validate_table` + `schema::validate_declaration` pass, so
//! precondition shapes are already schema-checked.
//!
//! # Extraction bundle shape (PIN — tested by `tests/compare_red_first.rs`)
//!
//! ```edn
//! {:extracted {<surface-keyword> {:evidence-state :known|:unknown|:stale
//!                                 :value <any Value>
//!                                 :source "…"
//!                                 :observed-at "…"}}}
//! ```
//!
//! # Invariant coverage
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
//! # Fail-closed defaults
//!
//! Missing bundle surface, `:unknown` and `:stale` evidence all refuse —
//! a comparison the checker cannot evaluate is a refusal, never a pass.
//! A structurally malformed bundle entry (missing `:evidence-state` or
//! `:value`) refuses with predicate Presence: that is a bundle-shape
//! problem, not a comparison verdict.
//!
//! # P2 seam
//!
//! Preconditions with predicate classes other than `:non-empty-set` and
//! `:consistency` (feasibility, freshness, enforcement, …) are SKIPPED in
//! P1 — they need barrier/machine machinery that does not exist yet.
//! Presence/companion-field rules (campanas-jla) are likewise not here.
//! P2 lands them at exactly this dispatch point.
//!
//! Refusal details are one human-readable line naming machine, invariant,
//! and what was compared; spans/file:line, the verdict enum, and record
//! events arrive at the CLI layer (P2).

use crate::schema::{MachineTable, PredicateClass, Refusal};
use crate::value::Value;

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
        .ok_or_else(|| Refusal {
            predicate: PredicateClass::Presence,
            detail: "compare: declaration missing or non-map :barriers".into(),
        })?;
    let extracted = bundle.get("extracted").unwrap_or(&Value::Nil);
    let _ = table; // validated shape; machine membership already schema-checked

    for (barrier_name, barrier) in barriers {
        let barrier_name = sym_name(barrier_name);
        let pre = barrier
            .get("preconditions")
            .and_then(|p| p.as_vector())
            .ok_or_else(|| Refusal {
                predicate: PredicateClass::Presence,
                detail: format!("barrier {}: missing or non-vector :preconditions", barrier_name),
            })?;
        for (i, p) in pre.iter().enumerate() {
            let machine = p.get("machine").map(sym_name).unwrap_or_else(|| "?".into());
            let predicate = p.get("predicate").map(sym_name).unwrap_or_else(|| "?".into());
            match predicate.as_str() {
                "non-empty-set" => check_non_empty_set(declaration, &barrier_name, i, &machine, p)?,
                "consistency" => {
                    check_consistency(declaration, extracted, &barrier_name, i, &machine, p)?
                }
                // P2 seam: every other predicate class is skipped in P1.
                _ => {}
            }
        }
    }
    Ok(())
}

/// inv-13 (NonEmptiness): `:field` must resolve to a non-empty collection.
fn check_non_empty_set(
    declaration: &Value,
    barrier: &str,
    i: usize,
    machine: &str,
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
        })
    } else {
        Ok(())
    }
}

/// inv-5/inv-6 (Consistency): the declared field's value must equal the
/// extracted bundle surface's `:value`, with the surface's evidence `:known`.
fn check_consistency(
    declaration: &Value,
    extracted: &Value,
    barrier: &str,
    i: usize,
    machine: &str,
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
            barrier,
            i,
            &format!(
                "extraction surface {:?} absent from bundle — evidence unknown (fail-closed)",
                surface
            ),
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
                barrier,
                i,
                &format!(
                    "extraction surface {:?} evidence-state :{} — cannot compare non-known evidence (fail-closed)",
                    surface, other
                ),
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
        ))
    }
}

// --- lookup helpers ----------------------------------------------------------

/// Namespace-blind Sym-keyed map lookup (value.rs `Value::get` conventions,
/// generalized to arbitrary key values, not just unnamespaced keywords).
fn lookup<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    v.as_map()?.iter().find(|(k, _)| sym_name(k) == name).map(|(_, v)| v)
}

/// Resolve a field name against a declaration: `:fields` map entry's
/// `:value` (fields live at declaration top level per schema.rs shape).
fn resolve_declared<'a>(declaration: &'a Value, field: &str) -> Option<&'a Value> {
    lookup(declaration.get("fields")?, field)?.get("value")
}

/// Reference-name rendering: the Sym's name, namespace-blind.
fn sym_name(v: &Value) -> String {
    v.as_sym().map(|s| s.name.clone()).unwrap_or_else(|| format!("{:?}", v))
}

/// inv-5 for str/digest-valued comparisons, inv-6 for collection-valued
/// (see module doc); anything else defaults to inv-5.
fn invariant(declared: &Value) -> &'static str {
    match declared {
        Value::Set(_) | Value::Vector(_) => "inv-6",
        _ => "inv-5",
    }
}

fn presence(detail: String) -> Refusal {
    Refusal { predicate: PredicateClass::Presence, detail }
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
