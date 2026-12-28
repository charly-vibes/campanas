//! P0 red→green: schema-level validation of the machine table and the first
//! declaration fixtures. Fixtures are EDN-as-data built through the Value
//! model (the type the external reader will produce from fixture text once
//! campanas-823 lands; P1 swaps these constructors for parsed text and adds
//! a round-trip test).
//!
//! The normative declaration shape lives in
//! docs/design/machine-table-barrier-dsl.md (§Normative data shape).

use campanas_checker::schema::{validate_declaration, validate_table, PredicateClass};
use campanas_checker::value::{k, map, set, vec, Value, ValueKind};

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
                        (k("passing"), vec(vec![k("green")])),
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
                        (k("passing"), vec(vec![k("matched")])),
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
                        (k("passing"), vec(vec![k("applied")])),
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
    table = match table.kind {
        ValueKind::Map(mut m) => {
            let machines = m.get_mut(&k("machines")).expect("machines key");
            if let ValueKind::Map(mm) = &mut machines.kind {
                mm.insert(k("M-gate"), gate_def);
            }
            Value::bare(ValueKind::Map(m))
        }
        other => Value::bare(other),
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
    // Fixture-built values carry no reader span: the origin degrades to
    // None and the CLI prints no file:line (graceful degradation, no bogus
    // spans).
    assert!(refusal.origin.is_none(), "fixture refusal has no origin: {:?}", refusal.origin);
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
        // dl0.12: feasibility carries its declared expectation.
        (k("expect"), Value::Str("healthz 200".into())),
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
        (k("extracted"), k("enforcement-chain")),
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
        (k("extracted"), k("enforcement-chain")),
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
    // C6 shape: a declared-empty machine carries an EMPTY outcome set —
    // :refused alongside :declared-empty was never the honest fixture.
    let trust_def = map(vec![
        (k("kind"), k("admission")),
        (k("outcomes"), set(vec![])),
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
        (k("extracted"), k("install-digest")),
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

// ---- P0 fixture corpus: 16-invariant index (design §Red→green) ----
//
// Fixture index ↔ tests ↔ status. "schema-green" = refuse/pass decided by
// the P0 schema today; "comparison P1/P2/P3" = the invariant's refuse
// fixture needs extraction-bundle comparison and lands with the phase
// that owns it. Every invariant below has at least one named refuse+pass
// pair or an explicit deferral note (no silent gaps).
//
// | inv  | class                | tests                                                   | status |
// |------|----------------------|---------------------------------------------------------|--------|
// | 1    | Enforcement          | enforcement_{without_propagation,with_propagation}      | schema-green |
// | 2    | Consistency          | consistency_relation_{unknown_refused,mutually_exclusive_passes} | schema-green; comparison P1 |
// | 3    | Presence             | machine_outcome_non_symbol_refused, undeclared_empty_machine_requires_outcomes | schema-green |
// | 4    | Freshness            | wait_without_bounds_refused, bounds_{missing,unknown}_on_expiry_refused | schema-green |
// | 5    | Consistency          | consistency_default_relation_passes (below)             | schema-green; comparison P1 |
// | 6    | Consistency          | (rides the :declared/:extracted refkey shape below)     | comparison P1 |
// | 7    | Verification         | verification_field_not_stale_passes, verification_non_keyword_not_refused (below) | schema-green; comparison P1 |
// | 8    | Presence             | (record registry is a verdict payload + host duty)      | deferred: no declaration surface yet |
// | 9    | Presence             | operation_kind_bootstrap_accepted, declared_empty_machine_reference_refused | schema-green |
// | 10   | Authorization        | authorization_{missing_principal,missing_session_kind,boolean_approved}_refused, authorization_principal_identity_passes (below) | schema-green |
// | 11   | Enforcement+Verify   | enforcement propagation pair                            | schema-green; diff P2 |
// | 12   | Verification         | (unlockable-join re-verify is comparison)               | comparison P2; R7 pin P3 |
// | 13   | Non-emptiness        | non_empty_set_{normative_shape_passes,unknown_machine_refused}, precondition_state_non_symbol_refused (below) | schema-green; comparison P1 |
// | 14   | Freshness            | stale_after_{on_non_freshness_refused,on_freshness_passes} | schema-green; creds-at-use P2 |
// | 15   | Consistency          | secret_free_mutually_exclusive_passes (below); inv-15 scan + mutual-exclusivity attribution at compare (compare_red_first.rs) + end-to-end (host_free_harness.rs) | absorbed P3 (2026-12-03, R2) |
// | 16   | Presence+Enforcement | r7/r8 pairs below (schema flag + R7 pin); inv-16 constraint block at dispatch (barrier_red_first.rs) + end-to-end (host_free_harness.rs) | absorbed P3 (2026-12-03, R8) |

/// inv-10 (R6 pin): authorization is an identifier — a precondition naming
/// :principal and :session-kind is a shape the checker can reason about.
#[test]
fn authorization_principal_identity_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("authorization")),
        (k("principal"), k("operator-id")),
        (k("session-kind"), k("human")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("authorization with principal identity validates");
}

/// inv-10 refuse fixture: approval WITHOUT principal identity — an
/// authorization nobody can attribute is not a shape the checker can
/// reason about (fail-closed, Presence).
#[test]
fn authorization_missing_principal_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("authorization")),
        (k("session-kind"), k("human")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("authorization without :principal must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("principal"), "{}", refusal.detail);
}

/// inv-10: identity is principal + session kind — a principal without a
/// session kind is half an identifier.
#[test]
fn authorization_missing_session_kind_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("authorization")),
        (k("principal"), k("operator-id")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("authorization without :session-kind must refuse");
    assert!(refusal.detail.contains("session-kind"), "{}", refusal.detail);
}

/// inv-10 (R6): a boolean-style :approved key is exactly the anti-pattern
/// the probe pins — approval is an identifier, never a checked flag.
#[test]
fn authorization_boolean_approved_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("authorization")),
        (k("approved"), Value::Bool(true)),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("boolean :approved must refuse");
    assert!(refusal.detail.contains("approved"), "{}", refusal.detail);
}

/// inv-7 pass fixture (normative shape): restore verification names the
/// evidence field and what staleness would mean — :field + :not :stale.
#[test]
fn verification_field_not_stale_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("verification")),
        (k("field"), k("drill-evidence")),
        (k("not"), k("stale")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("verification with evidence field validates");
}

/// inv-7 refuse variant: a non-keyword :not silently changes the meaning
/// of the verification — fail-closed, never ignored.
#[test]
fn verification_non_keyword_not_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("verification")),
        (k("field"), k("drill-evidence")),
        (k("not"), Value::Str("stale".into())),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("string :not must refuse");
    assert!(refusal.detail.contains("not"), "{}", refusal.detail);
}

/// inv-13 refuse variant (companion presence): a :non-empty-set checks a
/// set — without :field there is nothing it can be non-empty over, and no
/// comparison the checker can run later.
#[test]
fn non_empty_set_missing_field_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("state"), k("green")),
        (k("predicate"), k("non-empty-set")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("fieldless non-empty-set must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("non-empty-set"), "{}", refusal.detail);
    assert!(refusal.detail.contains("field"), "{}", refusal.detail);
}

/// inv-7 refuse variant (companion presence): a verification without :field
/// names no evidence to judge — fail-closed at the schema.
#[test]
fn verification_missing_field_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("verification")),
        (k("not"), k("stale")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("fieldless verification must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("verification"), "{}", refusal.detail);
    assert!(refusal.detail.contains("field"), "{}", refusal.detail);
}

/// inv-7 refuse variant (companion presence): a verification without :not
/// has no failure condition — it can never refuse, which is failure-open.
#[test]
fn verification_missing_not_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("verification")),
        (k("field"), k("drill-evidence")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err(":not-less verification must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("verification"), "{}", refusal.detail);
    assert!(refusal.detail.contains("not"), "{}", refusal.detail);
}

/// Required-companion triple, third rule: a :consistency compares a
/// declared record against an extracted one — without :declared there is
/// nothing on the declaration side to compare.
#[test]
fn consistency_missing_declared_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-config")),
        (k("predicate"), k("consistency")),
        (k("extracted"), k("live-install-table")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("declared-less consistency must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("consistency"), "{}", refusal.detail);
    assert!(refusal.detail.contains("declared"), "{}", refusal.detail);
}

/// inv-… refuse variant (companion presence): a :consistency without
/// :extracted names no live side to compare against — silently absent, it
/// could never refuse at comparison time.
#[test]
fn consistency_missing_extracted_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-config")),
        (k("predicate"), k("consistency")),
        (k("declared"), k("install-digest")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("extracted-less consistency must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("consistency"), "{}", refusal.detail);
    assert!(refusal.detail.contains("extracted"), "{}", refusal.detail);
}

/// inv-13 pass fixture: the normative M-gate precondition — non-empty-set
/// over a named field with the machine's declared state.
#[test]
fn non_empty_set_normative_shape_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("state"), k("green")),
        (k("predicate"), k("non-empty-set")),
        (k("field"), k("gate-set")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("normative non-empty-set precondition validates");
}

/// inv-13 refuse variant: the selector's machine must exist — an empty or
/// unresolvable scope refuses at the schema (EDGE-001 rides every class).
#[test]
fn non_empty_set_unknown_machine_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-nonexistent")),
        (k("predicate"), k("non-empty-set")),
        (k("field"), k("gate-set")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("non-empty-set on unknown machine must refuse");
    assert!(refusal.detail.contains("M-nonexistent"), "{}", refusal.detail);
}

/// inv-13 shape hygiene: :state in the normative shape is a symbol; a
/// non-symbol :state silently changes what membership would be checked
/// against (same failure-open direction as misplaced :relation/:propagation).
/// Membership vs machine states stays the RO5U-002 P1 defer — this is the
/// shape check only.
#[test]
fn precondition_state_non_symbol_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("state"), Value::Str("green".into())),
        (k("predicate"), k("non-empty-set")),
        (k("field"), k("gate-set")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("string :state must refuse");
    assert!(refusal.detail.contains("state"), "{}", refusal.detail);
}

/// inv-5 fixture: digest consistency with NO :relation key — the default
/// relation is :equal (documented, deterministic); the declared/extracted
/// shape must validate without spelling the default out.
#[test]
fn consistency_default_relation_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-config")),
        (k("predicate"), k("consistency")),
        (k("declared"), k("install-digest")),
        (k("extracted"), k("live-install-table")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("consistency with default :equal relation validates");
}

/// inv-15 fixture (declared-witnessless, R2): secret-free payload as a
/// :mutually-exclusive relation — secret material and the published
/// artifact never co-occur.
#[test]
fn secret_free_mutually_exclusive_passes() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-config")),
        (k("predicate"), k("consistency")),
        (k("relation"), k("mutually-exclusive")),
        (k("declared"), k("secret-material")),
        (k("extracted"), k("published-artifact")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    validate_declaration(&d, &table).expect("mutually-exclusive consistency validates");
}

/// inv-10 fail-closed completeness (RO5U fix): :approved is the anti-pattern
/// key — on a NON-authorization precondition it must refuse too, not be
/// silently ignored (same failure-open direction as misplaced :relation).
#[test]
fn misplaced_approved_on_non_authorization_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("non-empty-set")),
        (k("field"), k("gate-set")),
        (k("approved"), Value::Bool(true)),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("misplaced :approved must refuse");
    assert!(refusal.detail.contains("approved"), "{}", refusal.detail);
}

/// RO5U fix: principal identity is authorization-scoped (inv-10, eight-class
/// index) — riding another class silently changes what the identifier is
/// for; refuse loudly instead.
#[test]
fn misplaced_principal_on_non_authorization_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let pre = vec![map(vec![
        (k("machine"), k("M-gate")),
        (k("predicate"), k("verification")),
        (k("field"), k("drill-evidence")),
        (k("principal"), k("operator-id")),
    ])];
    let d = rewrite_preconditions(base_declaration(), pre);
    let refusal = validate_declaration(&d, &table).expect_err("misplaced :principal must refuse");
    assert!(refusal.detail.contains("principal"), "{}", refusal.detail);
}

// ---- P3 (campanas-lpl): survey survivors as required fields -----------------
//
// Binary bar: absorbed = required field(s) added with no new machine kind.
// R6 and R7 land as schema-level required-field rules; R8's constraint
// block is required at compare dispatch (its invariant identity lives
// there) — see barrier_red_first.rs. The derivation is owned by the
// machine table: :requires-operator / :requires-constraints flags, exact
// true when present (the C6 discipline).

/// R6 derivation flag parsing: exact true or refuse (C6 discipline).
#[test]
fn r6_requires_operator_flag_must_be_exactly_true() {
    let bad = rewrite_machine(
        base_table(),
        "M-record",
        map(vec![
            (k("kind"), k("admission")),
            (k("outcomes"), set(vec![k("slot-open")])),
            (k("requires-operator"), Value::Str("yes".into())),
        ]),
    );
    let err = validate_table(&bad).expect_err("non-boolean :requires-operator must refuse");
    assert!(err.detail.contains("requires-operator"), "{}", err.detail);

    let bad8 = rewrite_machine(
        base_table(),
        "M-install",
        map(vec![
            (k("kind"), k("admission")),
            (k("outcomes"), set(vec![k("installed")])),
            (k("requires-constraints"), Value::Bool(false)),
        ]),
    );
    let err = validate_table(&bad8).expect_err("non-true :requires-constraints must refuse");
    assert!(err.detail.contains("requires-constraints"), "{}", err.detail);
}

fn record_machine() -> Value {
    map(vec![
        (k("kind"), k("admission")),
        (k("outcomes"), set(vec![k("slot-open"), k("appended")])),
        (k("requires-operator"), Value::Bool(true)),
        (k("passing"), vec(vec![k("slot-open")])),
    ])
}

fn record_gate_declaration() -> Value {
    rewrite_preconditions(
        base_declaration(),
        vec![map(vec![
            (k("machine"), k("M-record")),
            (k("state"), k("slot-open")),
            (k("predicate"), k("presence")),
            (k("field"), k("gate-set")),
        ])],
    )
}

/// R6 refuse fixture: gating a :requires-operator machine writes the
/// attempt's record — without operator identity the record carries nobody,
/// which is exactly the attribution gap R6 closes (fail-closed Presence).
#[test]
fn r6_record_gate_without_operator_identity_refused() {
    let table = validate_table(&rewrite_machine(base_table(), "M-record", record_machine()))
        .expect("table validates");
    let refusal = validate_declaration(&record_gate_declaration(), &table)
        .expect_err("record gate without :principal must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("principal"), "{}", refusal.detail);
    assert!(refusal.detail.contains("R6"), "{}", refusal.detail);
}

/// R6: identity is principal + session kind — half an identifier refuses.
#[test]
fn r6_record_gate_without_session_kind_refused() {
    let table = validate_table(&rewrite_machine(base_table(), "M-record", record_machine()))
        .expect("table validates");
    let d = rewrite_field(
        record_gate_declaration(),
        "principal",
        map(vec![
            (k("epistemic-class"), k("decided")),
            (k("evidence-state"), k("declared")),
            (k("value"), Value::Str("op-sasha".into())),
        ]),
    );
    let refusal = validate_declaration(&d, &table)
        .expect_err("record gate without :session-kind must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("session-kind"), "{}", refusal.detail);
}

/// R6 pass fixture: both identifier fields declared — the record carries
/// who ran it.
#[test]
fn r6_record_gate_with_operator_identity_validates() {
    let table = validate_table(&rewrite_machine(base_table(), "M-record", record_machine()))
        .expect("table validates");
    let d = rewrite_field(
        rewrite_field(
            record_gate_declaration(),
            "principal",
            map(vec![
                (k("epistemic-class"), k("decided")),
                (k("evidence-state"), k("declared")),
                (k("value"), Value::Str("op-sasha".into())),
            ]),
        ),
        "session-kind",
        map(vec![
            (k("epistemic-class"), k("decided")),
            (k("evidence-state"), k("declared")),
            (k("value"), k("interactive")),
        ]),
    );
    validate_declaration(&d, &table).expect("operator identity fields satisfy R6");
}

/// R7 refuse fixture: the operation names its flip tool but pins nothing —
/// a flip by a tool unbound to the artifact is the declared-vs-actual gap
/// R7 closes (fail-closed Presence).
#[test]
fn r7_flip_tool_without_pin_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let d = rewrite_operation(base_declaration(), k("flip-tool"), k("release-flip"));
    let refusal = validate_declaration(&d, &table).expect_err(":flip-tool without :flip-tool-pin must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("flip-tool-pin"), "{}", refusal.detail);
    assert!(refusal.detail.contains("R7"), "{}", refusal.detail);
}

fn flip_tool_declaration() -> Value {
    rewrite_operation(base_declaration(), k("flip-tool"), k("release-flip"))
}

fn flip_tool_pin_pin(keys: Vec<(&str, Value)>) -> Value {
    let mut entries = vec![
        (k("epistemic-class"), k("declarable")),
        (k("evidence-state"), k("declared")),
    ];
    entries.push((k("value"), map(keys.into_iter().map(|(n, v)| (k(n), v)).collect())));
    map(entries)
}

/// R7: a pin without the digest is a wish, not a pin — each of the three
/// pin fields is required.
#[test]
fn r7_pin_missing_digest_refused() {
    let table = validate_table(&base_table()).expect("table validates");
    let d = rewrite_field(
        flip_tool_declaration(),
        "flip-tool-pin",
        flip_tool_pin_pin(vec![
            ("tool", Value::Str("release_flip.sh".into())),
            ("version", Value::Str("3.1.4".into())),
        ]),
    );
    let refusal = validate_declaration(&d, &table).expect_err("pin without :digest must refuse");
    assert_eq!(refusal.predicate, PredicateClass::Presence);
    assert!(refusal.detail.contains("digest"), "{}", refusal.detail);
}

/// R7 pass fixture: tool + version + digest all pinned.
#[test]
fn r7_complete_pin_validates() {
    let table = validate_table(&base_table()).expect("table validates");
    let d = rewrite_field(
        flip_tool_declaration(),
        "flip-tool-pin",
        flip_tool_pin_pin(vec![
            ("tool", Value::Str("release_flip.sh".into())),
            ("version", Value::Str("3.1.4".into())),
            ("digest", Value::Str("sha256:flip".into())),
        ]),
    );
    validate_declaration(&d, &table).expect("a complete pin satisfies R7");
}

/// R7: an operation that names no flip tool needs no pin — the requirement
/// is derived from the declared need, never universal.
#[test]
fn r7_no_flip_tool_needs_no_pin() {
    let table = validate_table(&base_table()).expect("table validates");
    validate_declaration(&base_declaration(), &table).expect("unnamed tool requires no pin");
}

// ---- v0.2 helpers ----

fn rewrite_operation(d: Value, key: Value, new: Value) -> Value {
    match d.kind {
        ValueKind::Map(mut m) => {
            let op = m.get_mut(&k("operation")).expect("operation key");
            if let ValueKind::Map(om) = &mut op.kind {
                om.insert(key, new);
            }
            Value::bare(ValueKind::Map(m))
        }
        other => Value::bare(other),
    }
}

fn rewrite_machine(t: Value, name: &str, def: Value) -> Value {
    match t.kind {
        ValueKind::Map(mut m) => {
            let machines = m.get_mut(&k("machines")).expect("machines key");
            if let ValueKind::Map(mm) = &mut machines.kind {
                mm.insert(k(name), def);
            }
            Value::bare(ValueKind::Map(m))
        }
        other => Value::bare(other),
    }
}

// ---- helpers: immutable-ish rewriting of nested Values ----

fn replace_in_map(v: Value, key: Value, new: Value) -> Value {
    match v.kind {
        ValueKind::Map(mut m) => {
            m.insert(key, new);
            Value::bare(ValueKind::Map(m))
        }
        other => Value::bare(other),
    }
}

fn rewrite_preconditions(d: Value, pre: Vec<Value>) -> Value {
    match d.kind {
        ValueKind::Map(mut m) => {
            let barriers = m.get_mut(&k("barriers")).expect("barriers key");
            if let ValueKind::Map(bm) = &mut barriers.kind {
                let flip = bm.get_mut(&k("flip")).expect("flip barrier");
                if let ValueKind::Map(fm) = &mut flip.kind {
                    fm.insert(k("preconditions"), Value::Vector(pre));
                }
            }
            Value::bare(ValueKind::Map(m))
        }
        other => Value::bare(other),
    }
}

fn rewrite_field(d: Value, name: &str, new: Value) -> Value {
    match d.kind {
        ValueKind::Map(mut m) => {
            let fields = m.get_mut(&k("fields")).expect("fields key");
            if let ValueKind::Map(fm) = &mut fields.kind {
                fm.insert(k(name), new);
            }
            Value::bare(ValueKind::Map(m))
        }
        other => Value::bare(other),
    }
}
