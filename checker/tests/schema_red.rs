//! P0 red→green: schema-level validation of the machine table and the first
//! declaration fixtures. Fixtures are EDN-as-data built through the Value
//! model (the type the external reader will produce from fixture text once
//! campanas-823 lands; P1 swaps these constructors for parsed text and adds
//! a round-trip test).
//!
//! The normative declaration shape lives in
//! docs/design/machine-table-barrier-dsl.md (§Normative data shape).

use campanas_checker::schema::{validate_declaration, validate_table, PredicateClass};
use campanas_checker::value::{k, map, set, vec, Value};

/// Minimal machine table: the FLIP participants from design v0.1.
fn base_table() -> Value {
    map(vec![
        (
            k("machines"),
            map(vec![
                (
                    k("M-gate"),
                    map(vec![
                        (k("kind"), k("admission")),
                        (
                            k("outcomes"),
                            set(vec![k("refused"), k("green"), k("red")]),
                        ),
                    ]),
                ),
                (
                    k("M-config"),
                    map(vec![
                        (k("kind"), k("admission")),
                        (
                            k("outcomes"),
                            set(vec![k("refused"), k("matched"), k("mismatched")]),
                        ),
                    ]),
                ),
                (
                    k("M-flip"),
                    map(vec![
                        (k("kind"), k("admission")),
                        (
                            k("outcomes"),
                            set(vec![k("refused"), k("applied"), k("noop")]),
                        ),
                    ]),
                ),
            ]),
        ),
    ])
}

/// Minimal well-formed declaration: FLIP barrier, two preconditions.
fn base_declaration() -> Value {
    map(vec![
        (
            k("operation"),
            map(vec![(k("kind"), k("deploy")), (k("risk-class"), k("high"))]),
        ),
        (
            k("fields"),
            map(vec![
                (
                    k("gate-set"),
                    map(vec![
                        (k("epistemic-class"), k("declarable")),
                        (k("evidence-state"), k("declared")),
                        (k("value"), vec(vec![k("compile"), k("sign")])),
                    ]),
                ),
                (
                    k("install-digest"),
                    map(vec![
                        (k("epistemic-class"), k("declarable")),
                        (k("evidence-state"), k("declared")),
                        (k("value"), Value::Str("sha256:abc".into())),
                    ]),
                ),
            ]),
        ),
        (
            k("barriers"),
            map(vec![(
                k("flip"),
                map(vec![
                    (k("kind"), k("locked")),
                    (
                        k("preconditions"),
                        vec(vec![
                            map(vec![
                                (k("machine"), k("M-gate")),
                                (k("state"), k("green")),
                                (k("predicate"), k("non-empty-set")),
                                (k("field"), k("gate-set")),
                            ]),
                            map(vec![
                                (k("machine"), k("M-config")),
                                (k("predicate"), k("consistency")),
                                (k("declared"), k("install-digest")),
                                (k("extracted"), k("live-install-table")),
                            ]),
                        ]),
                    ),
                ]),
            )]),
        ),
    ])
}

/// Fail-closed machine tables: a non-symbol entry in an outcome set is a
/// malformed table, not something to silently drop (RO5U-001).
#[test]
fn machine_outcome_non_symbol_refused() {
    let mut table = base_table();
    let gate_def = map(vec![
        (k("kind"), k("admission")),
        (
            k("outcomes"),
            set(vec![k("refused"), Value::Str("bogus".into())]),
        ),
    ]);
    // rewrite M-gate *inside* :machines, not at the top level
    table = match table {
        Value::Map(mut m) => {
            let machines = m.get_mut(&k("machines")).expect("machines key");
            if let Value::Map(mm) = machines {
                mm.insert(k("M-gate"), gate_def);
            }
            Value::Map(m)
        }
        other => other,
    };
    let err = validate_table(&table).expect_err("non-symbol outcome must refuse");
    assert!(err.detail.contains("bogus"), "refusal names the entry: {}", err.detail);
}

/// Fail-closed table shape: `:machines` that is not a map refuses.
#[test]
fn machine_table_non_map_refused() {
    let table = map(vec![(k("machines"), vec(vec![k("M-gate")]))]);
    let err = validate_table(&table).expect_err("non-map :machines must refuse");
    assert!(err.detail.contains("machines"), "{}", err.detail);
}

/// Fail-closed table shape: a machine def that is not a map refuses.
#[test]
fn machine_def_non_map_refused() {
    let table = map(vec![(
        k("machines"),
        map(vec![(k("M-gate"), Value::Str("nope".into()))]),
    )]);
    let err = validate_table(&table).expect_err("non-map machine def must refuse");
    assert!(err.detail.contains("M-gate"), "{}", err.detail);
}

#[test]
fn well_formed_table_and_declaration_validate() {
    let table = validate_table(&base_table()).expect("table validates");
    validate_declaration(&base_declaration(), &table)
        .expect("well-formed declaration validates clean");
}

/// EDGE-001: a declaration referencing a machine absent from the table is
/// itself a refusal (Presence, fail-closed) — never a silently ignored ref.
#[test]
fn unknown_machine_reference_refused() {
    let table = validate_table(&base_table()).expect("table validates");

    let mut d = base_declaration();
    // rewrite the first precondition's machine to an unknown kind
    let flip = d
        .get("barriers")
        .and_then(|b| b.get("flip"))
        .cloned()
        .expect("flip barrier present");
    let mut pre = flip
        .get("preconditions")
        .and_then(|p| p.as_vector())
        .map(|p| p.to_vec())
        .expect("preconditions present");
    pre[0] = map(vec![
        (k("machine"), k("M-nonexistent")),
        (k("predicate"), k("non-empty-set")),
        (k("field"), k("gate-set")),
    ]);
    d = rewrite_preconditions(d, pre);

    let refusal = validate_declaration(&d, &table).expect_err("unknown machine must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("M-nonexistent"), "refusal names the machine: {}", refusal.detail);
}

/// Fail-closed barriers: an empty precondition list is a malformed barrier,
/// not a barrier that trivially fires.
#[test]
fn empty_barrier_preconditions_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let d = rewrite_preconditions(base_declaration(), Vec::new());
    let refusal = validate_declaration(&d, &table).expect_err("empty barrier must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
}

/// Every declared field carries a closed evidence state; a field without one
/// is not a shape the checker can reason about (default-safety: unknown
/// evidence refuses).
#[test]
fn field_missing_evidence_state_refused() {
    let table = validate_table(&base_table()).expect("table validates");

    let mut d = base_declaration();
    let gate_set = map(vec![
        (k("epistemic-class"), k("declarable")),
        (k("value"), vec(vec![k("compile")])),
        // no :evidence-state
    ]);
    d = rewrite_field(d, "gate-set", gate_set);
    let refusal = validate_declaration(&d, &table).expect_err("field must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("gate-set"), "refusal names the field: {}", refusal.detail);
}

/// The predicate vocabulary is closed: an unknown predicate enum refuses.
#[test]
fn unknown_predicate_refused() {
    let table = validate_table(&base_table()).expect("table validates");

    let mut d = base_declaration();
    let mut pre = d
        .get("barriers").and_then(|b| b.get("flip")).and_then(|f| f.get("preconditions"))
        .and_then(|p| p.as_vector()).map(|p| p.to_vec()).expect("preconditions");
    let mut first = pre[0].clone();
    first = replace_in_map(first, k("predicate"), k("telepathy"));
    pre[0] = first;
    d = rewrite_preconditions(d, pre);

    let refusal = validate_declaration(&d, &table).expect_err("unknown predicate must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("telepathy"), "refusal names the predicate: {}", refusal.detail);
}

// ---- v0.2 constructs (expressibility census, campanas-ebq) ----

/// C1: the operation kind vocabulary is closed (deploy | bootstrap |
/// rollback | rehearsal); an unknown kind is not a shape the checker can
/// derive required fields for.
#[test]
fn operation_kind_closed_vocabulary_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let d = rewrite_operation(base_declaration(), k("kind"), k("soul-transplant"));
    let refusal = validate_declaration(&d, &table).expect_err("unknown op kind must refuse");
    assert!(refusal.detail.contains("soul-transplant"), "{}", refusal.detail);
}

#[test]
fn operation_kind_bootstrap_accepted() {
    let table = validate_table(&base_table()).expect("table validates");
    let d = rewrite_operation(base_declaration(), k("kind"), k("bootstrap"));
    validate_declaration(&d, &table).expect("bootstrap is a declared kind");
}

/// C2: a wait without declared bounds is a schema-level Presence refusal —
/// inv-4 (bounds on every wait) becomes mechanical, no value comparison.
#[test]
fn wait_without_bounds_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-flip")),
        (k("predicate"), k("feasibility")),
        (k("wait"), k("lock-held")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("unbounded wait must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("bounds"), "{}", refusal.detail);
}

#[test]
fn wait_with_valid_bounds_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-flip")),
        (k("predicate"), k("feasibility")),
        (k("wait"), k("lock-held")),
        (
            k("bounds"),
            map(vec![(k("max-wait"), Value::Str("PT5M".into())), (k("on-expiry"), k("refuse"))]),
        ),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("bounded wait validates");
}

/// C2 fail-closed: a bounds record missing :on-expiry refuses — a bound
/// whose expiry policy is undeclared is not a bound.
#[test]
fn bounds_missing_on_expiry_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-flip")),
        (k("predicate"), k("feasibility")),
        (k("wait"), k("lock-held")),
        (k("bounds"), map(vec![(k("max-wait"), Value::Str("PT5M".into()))])),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("bounds without expiry policy must refuse");
    assert!(refusal.detail.contains("on-expiry"), "{}", refusal.detail);
}

#[test]
fn bounds_unknown_on_expiry_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-flip")),
        (k("predicate"), k("feasibility")),
        (k("wait"), k("lock-held")),
        (
            k("bounds"),
            map(vec![(k("max-wait"), Value::Str("PT5M".into())), (k("on-expiry"), k("hope"))]),
        ),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("unknown on-expiry must refuse");
    assert!(refusal.detail.contains("hope"), "{}", refusal.detail);
}

/// C3: :relation on a consistency predicate is a closed qualifier.
#[test]
fn consistency_relation_unknown_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let mut pre = base_declaration().get("barriers").and_then(|b| b.get("flip")).and_then(|f| f.get("preconditions")).and_then(|p| p.as_vector()).map(|p| p.to_vec()).expect("preconditions");
    let mut second = pre[1].clone();
    second = replace_in_map(second, k("relation"), k("disjoint"));
    pre[1] = second;
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("unknown relation must refuse");
    assert!(refusal.detail.contains("disjoint"), "{}", refusal.detail);
}

#[test]
fn consistency_relation_mutually_exclusive_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let mut pre = base_declaration().get("barriers").and_then(|b| b.get("flip")).and_then(|f| f.get("preconditions")).and_then(|p| p.as_vector()).map(|p| p.to_vec()).expect("preconditions");
    let mut second = pre[1].clone();
    second = replace_in_map(second, k("relation"), k("mutually-exclusive"));
    pre[1] = second;
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("closed relation validates");
}

/// C4: an enforcement precondition without a :propagation reference is a
/// Feasibility refusal at schema level (census B6: "a print is not a gate").
#[test]
fn enforcement_without_propagation_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("enforcement")),
        (k("field"), k("gate-set")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("enforcement without propagation must refuse");
    assert!(refusal.detail.contains("propagation"), "{}", refusal.detail);
}

#[test]
fn enforcement_with_propagation_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("enforcement")),
        (k("field"), k("gate-set")),
        (k("propagation"), k("hook-chain")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("declared propagation validates");
}

/// C5: a default record's justification must carry all six flags as
/// booleans (Presence: completeness, not truth).
fn default_record(flags: Vec<(&str, Value)>) -> Value {
    map(vec![
        (k("value"), Value::Str("sha256:abc".into())),
        (k("justification"), map(flags.into_iter().map(|(n, v)| (k(n), v)).collect())),
    ])
}

#[test]
fn default_record_missing_flags_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let gate_set = map(vec![
        (k("epistemic-class"), k("declarable")),
        (k("evidence-state"), k("declared")),
        (k("default"), default_record(vec![("deterministic", Value::Bool(true))])),
    ]);
    let d = rewrite_field(base_declaration(), "gate-set", gate_set);
    let refusal = validate_declaration(&d, &table).expect_err("incomplete default justification must refuse");
    assert!(refusal.detail.contains("documented"), "refusal names a missing flag: {}", refusal.detail);
}

#[test]
fn default_record_complete_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let flags = vec![
        ("deterministic", Value::Bool(true)),
        ("documented", Value::Bool(true)),
        ("reproducible", Value::Bool(true)),
        ("non-destructive", Value::Bool(true)),
        ("environment-independent", Value::Bool(true)),
        ("risk-safe", Value::Bool(true)),
    ];
    let gate_set = map(vec![
        (k("epistemic-class"), k("declarable")),
        (k("evidence-state"), k("declared")),
        (k("default"), default_record(flags)),
    ]);
    let d = rewrite_field(base_declaration(), "gate-set", gate_set);
    validate_declaration(&d, &table).expect("complete default record validates");
}

#[test]
fn default_record_non_bool_flag_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let flags = vec![
        ("deterministic", Value::Bool(true)),
        ("documented", Value::Str("kind of".into())),
        ("reproducible", Value::Bool(true)),
        ("non-destructive", Value::Bool(true)),
        ("environment-independent", Value::Bool(true)),
        ("risk-safe", Value::Bool(true)),
    ];
    let gate_set = map(vec![
        (k("epistemic-class"), k("declarable")),
        (k("evidence-state"), k("declared")),
        (k("default"), default_record(flags)),
    ]);
    let d = rewrite_field(base_declaration(), "gate-set", gate_set);
    let refusal = validate_declaration(&d, &table).expect_err("non-bool justification flag must refuse");
    assert!(refusal.detail.contains("documented"), "{}", refusal.detail);
}

/// C6: referencing a declared-empty machine is a loud, attributable
/// Presence refusal — never a silent pass, never a bootstrap trap.
#[test]
fn declared_empty_machine_reference_refused() {
    let trust_def = map(vec![
        (k("kind"), k("admission")),
        (k("outcomes"), set(vec![k("refused")])),
        (k("declared-empty"), Value::Bool(true)),
    ]);
    let table = validate_table(&rewrite_machine(base_table(), "M-trust", trust_def)).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-trust")),
        (k("predicate"), k("verification")),
        (k("field"), k("gate-set")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("declared-empty machine reference must refuse");
    assert!(refusal.detail.contains("declared-empty"), "{}", refusal.detail);
}

#[test]
fn undeclared_empty_machine_requires_outcomes() {
    // a machine def without outcomes (and not declared-empty) still refuses
    // per the v0.1 closed-outcome rule — declared-empty is additive, not a
    // loophole.
    let trust_def = map(vec![(k("kind"), k("admission"))]);
    let table = rewrite_machine(base_table(), "M-trust", trust_def);
    let err = validate_table(&table).expect_err("machine without outcomes must still refuse");
    assert!(err.detail.contains("M-trust"), "{}", err.detail);
}

/// RO5U fix: misplaced qualifiers refuse — :stale-after on a non-freshness
/// predicate is the failure-open direction (silently ignored key).
#[test]
fn stale_after_on_non_freshness_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-flip")),
        (k("predicate"), k("feasibility")),
        (k("stale-after"), Value::Str("PT30M".into())),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("misplaced :stale-after must refuse");
    assert!(refusal.detail.contains("stale-after"), "{}", refusal.detail);
}

#[test]
fn stale_after_on_freshness_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-config")),
        (k("predicate"), k("freshness")),
        (k("field"), k("install-digest")),
        (k("stale-after"), Value::Str("PT30M".into())),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("freshness with stale-after validates");
}

#[test]
fn relation_on_non_consistency_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("non-empty-set")),
        (k("field"), k("gate-set")),
        (k("relation"), k("unique")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("misplaced :relation must refuse");
    assert!(refusal.detail.contains("relation"), "{}", refusal.detail);
}

// ---- v0.2 helpers ----

fn rewrite_operation(d: Value, key: Value, new: Value) -> Value {
    match d {
        Value::Map(mut m) => {
            let op = m.get_mut(&k("operation")).expect("operation key");
            if let Value::Map(om) = op {
                om.insert(key, new);
            }
            Value::Map(m)
        }
        other => other,
    }
}

fn rewrite_machine(t: Value, name: &str, def: Value) -> Value {
    match t {
        Value::Map(mut m) => {
            let machines = m.get_mut(&k("machines")).expect("machines key");
            if let Value::Map(mm) = machines {
                mm.insert(k(name), def);
            }
            Value::Map(m)
        }
        other => other,
    }
}

// ---- helpers: immutable-ish rewriting of nested Values ----

fn replace_in_map(v: Value, key: Value, new: Value) -> Value {
    match v {
        Value::Map(mut m) => {
            m.insert(key, new);
            Value::Map(m)
        }
        other => other,
    }
}

fn rewrite_preconditions(d: Value, pre: Vec<Value>) -> Value {
    match d {
        Value::Map(mut m) => {
            let barriers = m.get_mut(&k("barriers")).expect("barriers key");
            if let Value::Map(bm) = barriers {
                let flip = bm.get_mut(&k("flip")).expect("flip barrier");
                if let Value::Map(fm) = flip {
                    fm.insert(k("preconditions"), Value::Vector(pre));
                }
            }
            Value::Map(m)
        }
        other => other,
    }
}

fn rewrite_field(d: Value, name: &str, new: Value) -> Value {
    match d {
        Value::Map(mut m) => {
            let fields = m.get_mut(&k("fields")).expect("fields key");
            if let Value::Map(fm) = fields {
                fm.insert(k(name), new);
            }
            Value::Map(m)
        }
        other => other,
    }
}
