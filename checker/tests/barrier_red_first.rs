//! P2 barrier-evaluation red-first (campanas-51x): machine-state evaluation,
//! first-unmet-machine naming, verdict shapes + record events, the remaining
//! predicate classes, relation qualifiers, derived freshness, and the schema
//! rules P2 closes (RO5U-002 state membership, join/kind barrier shapes).
//!
//! Shapes per docs/design/machine-table-barrier-dsl.md §Barrier evaluation,
//! §Core verdict contract, §v0.2 constructs; bundle grows the P1 pin with
//! `:machines` state observations and `:reference-time` (time-as-data: the
//! checker never reads a clock, so staleness is derived from timestamps in
//! the bundle).
//!
//! Schema-level reds (state membership, join/kind shapes) run against the
//! existing `validate_declaration` API and fail by assertion today.
//! Evaluation reds (`compare::evaluate`, `verdict::Verdict`) fail at
//! compile until the green step lands the API — that compile failure is
//! this file's red for the bundle-dependent half.

use campanas_checker::compare::evaluate;
use campanas_checker::read::read;
use campanas_checker::schema::{validate_declaration, validate_table, MachineTable, PredicateClass};
use campanas_checker::value::{k, Value, ValueKind};
use campanas_checker::verdict::{EvidenceState, Verdict};

// --- fixtures -----------------------------------------------------------------

/// The P2 test table: the machines the declarations below gate through.
/// M-flip carries the C1 bootstrap vocabulary (:never-live → :staged-first).
fn table_text() -> String {
    "{:machines {
        :M-gate     {:kind :admission :outcomes #{:refused :green :red} :passing [:green]}
        :M-config   {:kind :admission :outcomes #{:refused :matched :mismatched} :passing [:matched]}
        :M-flip     {:kind :admission :outcomes #{:never-live :staged-first :base-verified :flipped :noop} :passing [:never-live :staged-first :base-verified]}
        :M-install  {:kind :admission :outcomes #{:staged :installed :activated} :requires-constraints true :passing [:staged :installed :activated]}
        :M-record   {:kind :admission :outcomes #{:refused :slot-open :appended} :requires-operator true :passing [:slot-open]}
        :M-restore  {:kind :admission :outcomes #{:previous-release-known :restored :verified} :passing [:previous-release-known :restored :verified]}
        :M-docs     {:kind :admission :outcomes #{:generated-from-probe :stale-detected} :passing [:generated-from-probe]}}}"
    .into()
}

fn table() -> MachineTable {
    validate_table(&read(&table_text()).expect("table parses")).expect("table validates")
}

/// Shared field block: every field the barrier tests reference. Values are
/// deliberately distinct so consistency mismatches are visible per test.
const FIELDS: &str = r#"
    :gate-set          {:epistemic-class :declarable  :evidence-state :declared  :value #{:test-suite}}
    :install-digest    {:epistemic-class :declarable  :evidence-state :declared  :value "sha256:decl"}
    :attempt-id        {:epistemic-class :declarable  :evidence-state :declared  :value "attempt-2026-12-03-a"}
    :principal         {:epistemic-class :decided     :evidence-state :declared  :value "op-sasha"}
    :session-kind      {:epistemic-class :decided     :evidence-state :declared  :value :interactive}
    :drill-evidence    {:epistemic-class :extractable :evidence-state :verified  :value "drill-2026-12-01"}
    :post-join-digest  {:epistemic-class :extractable :evidence-state :verified  :value "sha256:joined"}
    :flip-mechanism    {:epistemic-class :declarable  :evidence-state :declared  :value "exec-hook"}
    :rollback-path     {:epistemic-class :declarable  :evidence-state :declared  :value "release_flip --rollback"}"#;

/// A declaration with the shared fields and the caller's barriers.
///
/// :risk-class :low is deliberate (DISPOSITION.md): this suite tests
/// per-precondition semantics in isolation — the operation's required-check
/// set (dl0.9) would crowd every refusal under test with a required-check
/// refusal naming a machine the minimal fixture never gates. The required
/// set itself is pinned by the verdict corpus (required/*), the liveness
/// mirrors and the CLI suite.
fn decl(kind: &str, barriers: &str) -> String {
    format!(
        "{{:operation {{:kind :{kind} :risk-class :low}}
          :fields {{{FIELDS}}}
          :barriers {{{barriers}}}}}"
    )
}

/// Locked :flip barrier over one precondition vector.
fn locked(pre: &str) -> String {
    format!(":flip {{:kind :locked :preconditions [{pre}]}}")
}

/// Machine-state observation bundle entries (P1 bundle pin + :machines).
fn machine_entry(state: &str, evidence: &str) -> String {
    format!("{{:state {state} :evidence-state {evidence} :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}")
}

/// Bundle scaffold: extracted surfaces + machine states + reference time.
fn bundle(extracted: &str, machines: &str) -> String {
    format!(
        "{{:extracted {{{extracted}}}
          :machines {{{machines}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}"
    )
}

/// The everything-agrees baseline bundle: gate green, surfaces matching the
/// shared fields, empty record registry.
fn good_bundle() -> String {
    // dl0.8: verification compares the bundle's drill evidence, so the
    // baseline bundle carries the two verified surfaces the shared fields
    // declare (:drill-evidence "drill-2026-12-01", :post-join-digest
    // "sha256:joined").
    bundle(
        r#":live-install-table {:evidence-state :known :value "sha256:decl" :source "p" :observed-at "2026-12-03T11:00:00Z"}
          :live-gate-table     {:evidence-state :known :value #{:test-suite} :source "p" :observed-at "2026-12-03T11:00:00Z"}
          :record-registry     {:evidence-state :known :value #{}
                                :source "attempts.edn" :observed-at "2026-12-03T11:00:00Z"}
          :enforcement-chain   {:evidence-state :known :value "exec-hook" :source "hooks" :observed-at "2026-12-03T11:00:00Z"}
          :credential-liveness {:evidence-state :known :value "live" :source "vault" :observed-at "2026-12-03T11:30:00Z"}
          :drill-evidence      {:evidence-state :known :value "drill-2026-12-01" :source "restore drill log" :observed-at "2026-12-03T11:00:00Z"}
          :post-join-digest    {:evidence-state :known :value "sha256:joined" :source "post-join hash" :observed-at "2026-12-03T11:00:00Z"}"#,
        &format!(
            ":M-gate {} :M-config {} :M-flip {} :M-record {} :M-restore {}",
            machine_entry(":green", ":known"),
            machine_entry(":matched", ":known"),
            machine_entry(":base-verified", ":known"),
            machine_entry(":slot-open", ":known"),
            machine_entry(":previous-release-known", ":known"),
        ),
    )
}

fn parse_decl(text: &str) -> Value {
    read(text).expect("declaration parses")
}

/// Run the P2 evaluator end to end on text fixtures.
fn check(decl_text: &str, bundle_text: &str) -> Verdict {
    // Suite caller time = the fixture bundle's declared reference moment
    // (dl0.1 migration: production passes --reference-time).
    let t = table();
    let d = parse_decl(decl_text);
    validate_declaration(&d, &t).expect("declaration validates (schema reds are separate)");
    let b = read(bundle_text).expect("bundle parses");
    let caller = read(&bundle_text).ok().and_then(|b| b.get("reference-time").and_then(|v| v.as_str()).map(|s| s.to_string()));
    evaluate(&d, &t, &b, caller.as_deref())
}

fn expect_refuse(v: Verdict, what: &str) -> campanas_checker::verdict::RefusalVerdict {
    match v {
        Verdict::Refuse(r) => r,
        Verdict::Proceed { .. } => panic!("expected refuse: {what}"),
    }
}

fn expect_proceed(v: Verdict, what: &str) -> Value {
    match v {
        Verdict::Proceed { record_event } => record_event,
        Verdict::Refuse(r) => panic!("expected proceed ({what}), refused: {}", r.detail),
    }
}

// --- schema reds: RO5U-002 state membership -----------------------------------

#[test]
fn state_outside_machine_outcomes_refuses() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-gate :state :blue :predicate :non-empty-set :field :gate-set}"),
    ));
    let r = validate_declaration(&d, &table())
        .expect_err(":state outside the machine's outcome vocabulary must refuse (RO5U-002)");
    assert!(
        r.detail.contains(":blue") && r.detail.contains("M-gate"),
        "{}",
        r.detail
    );
}

#[test]
fn state_inside_machine_outcomes_validates() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"),
    ));
    validate_declaration(&d, &table()).expect(":state within outcomes validates");
}

#[test]
fn state_membership_is_namespace_blind_like_the_evaluator() {
    // Review fix: membership compares by name, exactly what compare.rs's
    // sym_name comparisons do — a namespaced assertion of a legal state
    // must not false-refuse (and cannot collide across namespaces, since
    // evaluation is name-blind too).
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-gate :state :x/green :predicate :non-empty-set :field :gate-set}"),
    ));
    validate_declaration(&d, &table()).expect("namespaced legal state validates");
}

// --- schema reds: join shapes (§Barrier evaluation) ----------------------------

#[test]
fn locked_barrier_without_lock_state_assertion_refuses() {
    // Schema passes the shape; the join rule lands at the P2 dispatch point
    // (compare.rs module doc) — evaluation refuses.
    let text = decl(
        "deploy",
        ":flip {:kind :locked :preconditions [{:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}]}",
    );
    let r = expect_refuse(check(&text, &good_bundle()), "locked join without lock state");
    assert!(r.invariant_id == "inv-2" && r.detail.contains("locked"), "{}", r.detail);
}

#[test]
fn unlockable_barrier_without_reverification_refuses() {
    let text = decl(
        "deploy",
        ":flip {:kind :unlockable :preconditions [{:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}]}",
    );
    let r = expect_refuse(check(&text, &good_bundle()), "unlockable without re-verification");
    assert!(r.invariant_id == "inv-12", "{}", r.detail);
}

#[test]
fn unlockable_barrier_with_rollback_path_validates() {
    let d = parse_decl(&decl(
        "deploy",
        ":flip {:kind :unlockable :preconditions [{:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}{:machine :M-config :predicate :presence :field :rollback-path}]}",
    ));
    validate_declaration(&d, &table())
        .expect("unlockable join with re-verification + rollback path validates");
}

#[test]
fn unlockable_barrier_without_rollback_path_refuses() {
    // verification present, but no :presence rollback-path assertion → refuse
    let text = decl(
        "deploy",
        ":flip {:kind :unlockable :preconditions [{:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}]}",
    );
    let r = expect_refuse(check(&text, &good_bundle()), "unlockable without rollback path");
    assert!(r.invariant_id == "inv-12", "{}", r.detail);
}

// --- schema reds: kind-keyed barrier derivation (C1, RO5U-003) ------------------

#[test]
fn rollback_requires_restore_and_verify_barriers() {
    let text = decl("rollback", &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"));
    let r = expect_refuse(check(&text, &good_bundle()), "rollback without restore/verify");
    assert!(r.detail.contains(":restore"), "{}", r.detail);
}

#[test]
fn rollback_restore_barrier_requires_drill_verification() {
    let barriers = ":restore {:kind :locked :preconditions [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}
                    :verify  {:kind :locked :preconditions [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}";
    let text = decl("rollback", barriers);
    let r = expect_refuse(
        check(&text, &good_bundle()),
        "rollback :restore barrier without a :verification precondition",
    );
    assert!(r.invariant_id == "inv-7", "{}", r.detail);
}

#[test]
fn rehearsal_requires_rehearsal_barrier() {
    let text = decl("rehearsal", &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"));
    let r = expect_refuse(check(&text, &good_bundle()), "rehearsal without rehearsal barrier");
    assert!(r.detail.contains(":rehearsal"), "{}", r.detail);
}

#[test]
fn rehearsal_forbids_flip_barrier() {
    let barriers = ":rehearsal {:kind :locked :preconditions [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}
                    :flip      {:kind :locked :preconditions [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}";
    let text = decl("rehearsal", barriers);
    let r = expect_refuse(check(&text, &good_bundle()), "rehearsal with flip barrier");
    assert!(r.detail.contains("rehearsal"), "{}", r.detail);
}

#[test]
fn bootstrap_gating_on_post_live_state_refuses() {
    // State family (campanas-4y0): :flipped is not a passing state of M-flip,
    // so the schema refuses before inv-9's compare-time check could fire —
    // the passing-set rule subsumes the bootstrap post-live gate. The
    // refusal happens; the layer moved (DISPOSITION.md, barrier suite).
    let d = parse_decl(&decl(
        "bootstrap",
        &locked("{:machine :M-flip :state :flipped :predicate :non-empty-set :field :gate-set}"),
    ));
    let r = validate_declaration(&d, &table())
        .expect_err("bootstrap gating a post-live state refuses at schema");
    assert!(r.detail.contains("not a passing state of M-flip"), "{}", r.detail);
}

#[test]
fn bootstrap_gating_on_pre_live_state_validates() {
    let d = parse_decl(&decl(
        "bootstrap",
        &locked("{:machine :M-flip :state :never-live :predicate :non-empty-set :field :gate-set}"),
    ));
    validate_declaration(&d, &table()).expect("bootstrap over the never-live path validates");
}

// --- evaluation: machine states + first-unmet naming ---------------------------

#[test]
fn state_mismatch_refuses_naming_that_machine() {
    // Unlockable join: the unmet co-participant machine is inv-1. Barrier
    // carries the join companions so the schema lets it through; evaluation
    // hits the state precondition FIRST (declared order) and refuses there.
    let text = decl(
        "deploy",
        ":flip {:kind :unlockable :preconditions [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}{:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}{:machine :M-config :predicate :presence :field :rollback-path}]}",
    );
    let mut b = read(&good_bundle()).expect("bundle parses");
    // M-gate observed :red instead of the required :green
    if let ValueKind::Map(m) = &mut b.kind {
        let machines = m.get_mut(&k("machines")).expect("machines");
        if let ValueKind::Map(mm) = &mut machines.kind {
            mm.insert(
                k("M-gate"),
                read(&machine_entry(":red", ":known")).expect("entry parses"),
            );
        }
    }
    let r = expect_refuse(evaluate(&parse_decl(&text), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())), "state mismatch");
    assert_eq!(r.first_unmet_machine.as_ref().map(|s| s.name.as_str()), Some("M-gate"));
    assert_eq!(r.invariant_id, "inv-1");
}

#[test]
fn first_unmet_machine_is_order_stable() {
    // TWO unmet preconditions: M-config state wrong (declared first),
    // M-gate state wrong (second). The named machine must be the first
    // in the declared order, not the first in any other order.
    let text = decl(
        "deploy",
        &locked(
            "{:machine :M-config :state :matched :predicate :non-empty-set :field :gate-set}{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}",
        ),
    );
    let b = bundle(
        "",
        &format!(
            ":M-gate {} :M-config {}",
            machine_entry(":red", ":known"),
            machine_entry(":mismatched", ":known"),
        ),
    );
    let r = expect_refuse(check(&text, &b), "order stability");
    assert_eq!(
        r.first_unmet_machine.as_ref().map(|s| s.name.as_str()),
        Some("M-config"),
        "refusal must name the first unmet machine in declared order"
    );
}

#[test]
fn state_mismatch_under_locked_barrier_names_inv2() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"),
    ));
    let b = bundle("", &format!(":M-gate {}", machine_entry(":red", ":known")));
    let r = expect_refuse(
        evaluate(&d, &table(), &read(&b).unwrap(), read(&b).ok().as_ref().and_then(|v| v.get("reference-time")).and_then(|t| t.as_str())),
        "locked barrier state gate",
    );
    assert_eq!(r.invariant_id, "inv-2", "the lock-held assertion is inv-2");
}

#[test]
fn machine_state_unknown_evidence_refuses() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"),
    ));
    let b = bundle("", &format!(":M-gate {}", machine_entry(":green", ":unknown")));
    let r = expect_refuse(evaluate(&d, &table(), &read(&b).unwrap(), read(&b).ok().as_ref().and_then(|v| v.get("reference-time")).and_then(|t| t.as_str())), "unknown machine state");
    assert_eq!(r.predicate_class, PredicateClass::Presence);
    assert_eq!(r.evidence_state, EvidenceState::Unknown);
}

// --- evaluation: inv-8 record events ---------------------------------------------

/// Duplicate attempt id: the registry already holds the id the declaration
/// carries — the slot is closed, Presence refusal (inv-8).
#[test]
fn duplicate_attempt_id_refuses() {
    let registry = r#":record-registry {:evidence-state :known :value #{"attempt-2026-12-03-a"} :source "attempts.edn" :observed-at "2026-12-03T11:00:00Z"}"#;
    let b = bundle(
        registry,
        &format!(":M-record {}", machine_entry(":slot-open", ":known")),
    );
    let text = decl(
        "deploy",
        &locked("{:machine :M-record :state :slot-open :predicate :presence :field :attempt-id}"),
    );
    let r = expect_refuse(check(&text, &b), "duplicate attempt");
    assert_eq!(r.invariant_id, "inv-8");
    assert_eq!(r.predicate_class, PredicateClass::Presence);
}

#[test]
fn proceed_carries_record_event_with_attempt() {
    let text = decl(
        "deploy",
        &locked("{:machine :M-record :state :slot-open :predicate :presence :field :attempt-id}"),
    );
    let v = check(&text, &good_bundle());
    let record = expect_proceed(v, "green path");
    let attempt = record.get("attempt").expect("record event names the attempt");
    assert_eq!(attempt, &Value::Str("attempt-2026-12-03-a".into()));
    let op = record.get("operation").expect("record event carries the operation");
    assert_eq!(op.get("kind"), Some(&k("deploy")));
}

#[test]
fn proceed_without_attempt_id_still_records() {
    let d_text = "{:operation {:kind :deploy :risk-class :low}
      :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}}
      :barriers {:flip {:kind :locked :preconditions [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}}}";
    let v = check(d_text, &good_bundle());
    let record = expect_proceed(v, "green path without attempt id");
    assert_eq!(record.get("attempt"), Some(&Value::Nil()));
}

// --- evaluation: inv-10 authorization ---------------------------------------------

#[test]
fn authorization_with_identifiers_proceeds() {
    let text = decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :authorization :principal :principal :session-kind :session-kind}"),
    );
    expect_proceed(check(&text, &good_bundle()), "authorized deploy");
}

/// Same declaration modulo one value: the principal identifier emptied.
#[test]
fn authorization_with_empty_principal_refuses() {
    let text = decl("deploy", &locked("{:machine :M-gate :state :green :predicate :authorization :principal :principal :session-kind :session-kind}"))
        .replace("op-sasha", "");
    let r = expect_refuse(check(&text, &good_bundle()), "empty principal");
    assert_eq!(r.invariant_id, "inv-10");
    assert_eq!(r.predicate_class, PredicateClass::Authorization);
}

// --- evaluation: inv-11 enforcement diff (D1) --------------------------------------

#[test]
fn enforcement_diff_refuses_ran_but_did_not_enforce() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-flip :state :base-verified :predicate :enforcement :propagation :flip-mechanism :extracted :enforcement-chain}"),
    ));
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        let ex = m.get_mut(&k("extracted")).unwrap();
        if let ValueKind::Map(em) = &mut ex.kind {
            // the executor swallows the gate's verdict (census B6): a print,
            // not the declared exec-hook propagation
            em.insert(
                k("enforcement-chain"),
                read("{:evidence-state :known :value \"post-commit-print\" :source \"hooks\" :observed-at \"2026-12-03T11:00:00Z\"}").unwrap(),
            );
        }
    }
    let r = expect_refuse(evaluate(&d, &table(), &b, b.get("reference-time").and_then(|v| v.as_str())), "enforcement diff");
    assert_eq!(r.invariant_id, "inv-11");
    assert_eq!(r.predicate_class, PredicateClass::Enforcement);
    assert_eq!(r.evidence_state, EvidenceState::Contradicted);
}

#[test]
fn enforcement_matching_extraction_proceeds() {
    let text = decl(
        "deploy",
        &locked("{:machine :M-flip :state :base-verified :predicate :enforcement :propagation :flip-mechanism :extracted :enforcement-chain}"),
    );
    expect_proceed(check(&text, &good_bundle()), "enforcement honored");
}

// --- evaluation: inv-14 derived freshness (time-as-data) ----------------------------

fn freshness_decl() -> String {
    decl(
        "deploy",
        &locked("{:machine :M-restore :state :previous-release-known :predicate :freshness :extracted :credential-liveness :stale-after \"PT30M\"}"),
    )
}

#[test]
fn freshness_within_window_proceeds() {
    // observed 11:30, reference 12:00, window PT30M → exactly at the edge is
    // fresh (delta == window is not stale; only delta > window refuses)
    expect_proceed(check(&freshness_decl(), &good_bundle()), "fresh credentials");
}

#[test]
fn freshness_past_window_refuses_stale() {
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        let ex = m.get_mut(&k("extracted")).unwrap();
        if let ValueKind::Map(em) = &mut ex.kind {
            em.insert(
                k("credential-liveness"),
                read("{:evidence-state :known :value \"live\" :source \"vault\" :observed-at \"2026-12-03T10:00:00Z\"}").unwrap(),
            );
        }
    }
    let r = expect_refuse(evaluate(&parse_decl(&freshness_decl()), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())), "stale credentials");
    assert_eq!(r.invariant_id, "inv-14");
    assert_eq!(r.predicate_class, PredicateClass::Freshness);
    assert_eq!(r.evidence_state, EvidenceState::Stale);
}

#[test]
fn freshness_without_observed_at_refuses_presence() {
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        let ex = m.get_mut(&k("extracted")).unwrap();
        if let ValueKind::Map(em) = &mut ex.kind {
            em.insert(
                k("credential-liveness"),
                read("{:evidence-state :known :value \"live\" :source \"vault\"}").unwrap(),
            );
        }
    }
    let r = expect_refuse(evaluate(&parse_decl(&freshness_decl()), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())), "missing observed-at");
    assert_eq!(r.predicate_class, PredicateClass::Presence);
}

#[test]
fn freshness_without_reference_time_refuses_presence() {
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        m.remove(&k("reference-time"));
    }
    let r = expect_refuse(
        evaluate(&parse_decl(&freshness_decl()), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())),
        "missing reference time",
    );
    assert_eq!(r.predicate_class, PredicateClass::Presence);
}

// --- evaluation: inv-7 / inv-12 verification -----------------------------------------

#[test]
fn verification_stale_evidence_refuses() {
    let mut d_text = decl(
        "deploy",
        &locked("{:machine :M-restore :state :previous-release-known :predicate :verification :field :drill-evidence :not :stale}"),
    );
    d_text = d_text.replace("evidence-state :verified  :value \"drill-2026-12-01\"", "evidence-state :stale  :value \"drill-2026-12-01\"");
    let r = expect_refuse(check(&d_text, &good_bundle()), "stale drill evidence");
    assert_eq!(r.invariant_id, "inv-7");
    assert_eq!(r.predicate_class, PredicateClass::Verification);
}

#[test]
fn verification_verified_evidence_proceeds() {
    let d = decl(
        "deploy",
        &locked("{:machine :M-restore :state :previous-release-known :predicate :verification :field :drill-evidence :not :stale}"),
    );
    expect_proceed(check(&d, &good_bundle()), "drill evidence verified");
}

#[test]
fn unlockable_join_reverification_refuses_on_mismatch() {
    // inv-12: the post-join re-verification must hold — evidence stale refuses
    let text = decl(
        "deploy",
        ":flip {:kind :unlockable :preconditions [{:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}{:machine :M-config :predicate :presence :field :rollback-path}]}",
    )
    .replace("evidence-state :verified  :value \"sha256:joined\"", "evidence-state :stale  :value \"sha256:joined\"");
    let r = expect_refuse(check(&text, &good_bundle()), "unlockable re-verify");
    assert_eq!(r.invariant_id, "inv-12");
}

#[test]
fn unlockable_join_fully_verified_proceeds() {
    let d = decl(
        "deploy",
        ":flip {:kind :unlockable :preconditions [{:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}{:machine :M-config :predicate :presence :field :rollback-path}]}",
    );
    expect_proceed(check(&d, &good_bundle()), "unlockable join with re-verification + rollback path");
}

// --- evaluation: default-safety pair -------------------------------------------------

#[test]
fn unknown_evidence_with_safe_default_proceeds() {
    // C5: a complete default-safety record turns unknown evidence into the
    // default value — the same field WITHOUT the record refuses (next test).
    let text = decl(
        "deploy",
        &locked("{:machine :M-restore :state :previous-release-known :predicate :verification :field :drill-evidence :not :stale}"),
    )
    .replace(
        ":drill-evidence    {:epistemic-class :extractable :evidence-state :verified  :value \"drill-2026-12-01\"}",
        r#":drill-evidence    {:epistemic-class :extractable :evidence-state :unknown
                            :default {:value "drill-last-quarter"
                                      :justification {:deterministic true :documented true :reproducible true
                                                      :non-destructive true :environment-independent true :risk-safe true}}}"#,
    );
    expect_proceed(check(&text, &good_bundle()), "unknown + complete default record");
}

#[test]
fn unknown_evidence_without_default_refuses() {
    let text = decl(
        "deploy",
        &locked("{:machine :M-restore :state :previous-release-known :predicate :verification :field :drill-evidence :not :stale}"),
    )
    .replace(
        ":drill-evidence    {:epistemic-class :extractable :evidence-state :verified  :value \"drill-2026-12-01\"}",
        ":drill-evidence    {:epistemic-class :extractable :evidence-state :unknown}",
    );
    let r = expect_refuse(check(&text, &good_bundle()), "unknown without default");
    assert_eq!(r.evidence_state, EvidenceState::Unknown);
}

// --- evaluation: C3 relation qualifiers ------------------------------------------------

fn relation_decl(relation: Option<&str>) -> String {
    let rel = relation.map(|r| format!(":relation {r} ")).unwrap_or_default();
    decl(
        "deploy",
        &locked(&format!(
            "{{:machine :M-config :state :matched :predicate :consistency {rel}:declared :gate-set :extracted :live-gate-table}}"
        )),
    )
}

#[test]
fn relation_mutually_exclusive_disjoint_proceeds() {
    // declared gate-set #{:test-suite} vs extracted #{:canary-read}: disjoint
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        let ex = m.get_mut(&k("extracted")).unwrap();
        if let ValueKind::Map(em) = &mut ex.kind {
            em.insert(
                k("live-gate-table"),
                read("{:evidence-state :known :value #{:canary-read} :source \"p\" :observed-at \"2026-12-03T11:00:00Z\"}").unwrap(),
            );
        }
    }
    expect_proceed(
        evaluate(&parse_decl(&relation_decl(Some("mutually-exclusive"))), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())),
        "disjoint sets",
    );
}

#[test]
fn relation_mutually_exclusive_overlap_refuses() {
    // extracted contains :test-suite, which the declaration also carries
    let r = expect_refuse(
        check(&relation_decl(Some("mutually-exclusive")), &good_bundle()),
        "overlapping sets",
    );
    assert_eq!(r.predicate_class, PredicateClass::Consistency);
}

#[test]
fn relation_superset_of_complete_proceeds() {
    // extracted ⊇ declared: live gate table carries everything declared
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        let ex = m.get_mut(&k("extracted")).unwrap();
        if let ValueKind::Map(em) = &mut ex.kind {
            em.insert(
                k("live-gate-table"),
                read("{:evidence-state :known :value #{:test-suite :canary-read} :source \"p\" :observed-at \"2026-12-03T11:00:00Z\"}").unwrap(),
            );
        }
    }
    expect_proceed(
        evaluate(&parse_decl(&relation_decl(Some("superset-of"))), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())),
        "extracted covers declared",
    );
}

#[test]
fn relation_superset_of_missing_element_refuses() {
    // live gate table lost :test-suite — incomplete extraction refuses
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        let ex = m.get_mut(&k("extracted")).unwrap();
        if let ValueKind::Map(em) = &mut ex.kind {
            em.insert(
                k("live-gate-table"),
                read("{:evidence-state :known :value #{:canary-read} :source \"p\" :observed-at \"2026-12-03T11:00:00Z\"}").unwrap(),
            );
        }
    }
    let r = expect_refuse(
        evaluate(&parse_decl(&relation_decl(Some("superset-of"))), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())),
        "incomplete extraction",
    );
    assert_eq!(r.invariant_id, "inv-6");
}

#[test]
fn relation_unique_duplicates_refuse() {
    let mut b = read(&good_bundle()).unwrap();
    if let ValueKind::Map(m) = &mut b.kind {
        let ex = m.get_mut(&k("extracted")).unwrap();
        if let ValueKind::Map(em) = &mut ex.kind {
            // vectors keep duplicates; sets cannot — a duplicate-bearing
            // extracted vector violates :unique
            em.insert(
                k("live-gate-table"),
                read("{:evidence-state :known :value [:test-suite :test-suite] :source \"p\" :observed-at \"2026-12-03T11:00:00Z\"}").unwrap(),
            );
        }
    }
    let r = expect_refuse(
        evaluate(&parse_decl(&relation_decl(Some("unique"))), &table(), &b, b.get("reference-time").and_then(|v| v.as_str())),
        "duplicate extracted entries",
    );
    assert_eq!(r.predicate_class, PredicateClass::Consistency);
}

/// v0.2 C3: absent `:relation` is `:equal` — the P1 exact-equality
/// semantics, deterministic and documented by proceeding here.
#[test]
fn relation_absent_defaults_to_equal() {
    expect_proceed(check(&relation_decl(None), &good_bundle()), "default equal relation");
}

// --- evaluation: feasibility + companion-key presence at dispatch ---------------------

#[test]
fn feasibility_known_wait_surface_proceeds() {
    // dl0.12: the known read must also satisfy the declared :expect — the
    // bundle's "live" contains it, so the check proceeds.
    let d = decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :feasibility :wait :credential-liveness :expect \"live\" :bounds {:max-wait \"PT2M\" :on-expiry :refuse}}"),
    );
    expect_proceed(check(&d, &good_bundle()), "bounded read evidenced");
}

#[test]
fn feasibility_missing_wait_surface_refuses() {
    let d = decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :feasibility :wait :pinned-healthz-read :expect \"healthz 200\" :bounds {:max-wait \"PT2M\" :on-expiry :refuse}}"),
    );
    let r = expect_refuse(check(&d, &good_bundle()), "unevidenced bounded read");
    assert_eq!(r.predicate_class, PredicateClass::Feasibility);
}

#[test]
fn non_empty_set_without_field_refuses_at_dispatch() {
    // companion presence rule lands at the dispatch point (schema-level
    // alignment is campanas-jla): a :non-empty-set with nothing to check
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set}"),
    ));
    let r = expect_refuse(
        evaluate(&d, &table(), &read(&good_bundle()).unwrap(), read(&good_bundle()).ok().as_ref().and_then(|v| v.get("reference-time")).and_then(|t| t.as_str())),
        "missing :field",
    );
    assert_eq!(r.predicate_class, PredicateClass::Presence);
}

#[test]
fn verification_without_not_refuses_at_dispatch() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-restore :state :previous-release-known :predicate :verification :field :drill-evidence}"),
    ));
    let r = expect_refuse(
        evaluate(&d, &table(), &read(&good_bundle()).unwrap(), read(&good_bundle()).ok().as_ref().and_then(|v| v.get("reference-time")).and_then(|t| t.as_str())),
        "missing :not",
    );
    assert_eq!(r.predicate_class, PredicateClass::Presence);
}

#[test]
fn freshness_without_stale_after_refuses_at_dispatch() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-restore :state :previous-release-known :predicate :freshness :extracted :credential-liveness}"),
    ));
    let r = expect_refuse(
        evaluate(&d, &table(), &read(&good_bundle()).unwrap(), read(&good_bundle()).ok().as_ref().and_then(|v| v.get("reference-time")).and_then(|t| t.as_str())),
        "missing :stale-after",
    );
    assert_eq!(r.predicate_class, PredicateClass::Presence);
}

#[test]
fn enforcement_without_extracted_target_refuses_at_dispatch() {
    let d = parse_decl(&decl(
        "deploy",
        &locked("{:machine :M-flip :state :base-verified :predicate :enforcement :propagation :flip-mechanism}"),
    ));
    let r = expect_refuse(
        evaluate(&d, &table(), &read(&good_bundle()).unwrap(), read(&good_bundle()).ok().as_ref().and_then(|v| v.get("reference-time")).and_then(|t| t.as_str())),
        "missing :extracted",
    );
    assert_eq!(r.predicate_class, PredicateClass::Presence);
}

// --- evaluation: inv-16 constraint block (R8, P3) -----------------------------------
//
// A machine the table marks :requires-constraints gates a mutating
// transition over a resource surface. The block's Presence half runs
// BEFORE the state clause (without declared bounds the transition is not
// admissible for evaluation at all — the bundle below observes no
// M-install state and the refusals still fire); the Enforcement half
// diffs each entry's declared mechanism against the bundle surface named
// by :extraction-source (inv-11 semantics).

/// An inv-16 declaration: gates M-install, with the caller's constraint
/// field (absent when `constraints` is empty).
fn constraints_decl(constraints: &str) -> String {
    let field_block = if constraints.is_empty() {
        ":gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}".to_string()
    } else {
        format!(
            ":gate-set {{:epistemic-class :declarable :evidence-state :declared :value #{{:test-suite}}}}\n     :runtime-constraints {{:epistemic-class :declarable :evidence-state :declared :value {constraints}}}",
            constraints = constraints,
        )
    };
    format!(
        "{{:operation {{:kind :deploy :risk-class :low}}
          :fields {{{field_block}}}
          :barriers {{:flip {{:kind :locked
            :preconditions [{{:machine :M-install :state :installed :predicate :non-empty-set :field :gate-set}}]}}}}}}",
        field_block = field_block,
    )
}

/// Well-formed single-entry constraint block (declaring :pre-flip-hook) +
/// the bundle: `enforced` makes the extraction surface show the declared
/// mechanism actually enforcing; otherwise it shows a swallowed verdict.
fn enforced_entry(enforced: bool) -> (String, String) {
    let observed = if enforced { ":pre-flip-hook" } else { ":post-commit-print" };
    let constraints = "[{:surface :disk
           :declared-bound \"reserve-bytes=512MiB\"
           :extraction-source :constraint-enforcement
           :enforcement-mechanism :pre-flip-hook
           :feasibility-check :pinned-healthz-read}]".to_string();
    let b = bundle(
        &format!(
            ":constraint-enforcement {{:evidence-state :known :value {observed} :source \"hooks\" :observed-at \"2026-12-03T11:00:00Z\"}}",
            observed = observed,
        ),
        &format!(":M-install {}", machine_entry(":installed", ":known")),
    );
    (constraints, b)
}

#[test]
fn inv16_missing_constraint_block_refuses() {
    // The block is an invariant-level rule, not a shape rule: schema
    // passes, the dispatch refuses with inv-16's own identity.
    let d = parse_decl(&constraints_decl(""));
    validate_declaration(&d, &table()).expect("schema passes — the block is checked at dispatch");
    let r = expect_refuse(check(&constraints_decl(""), &good_bundle()), "constraint block absent");
    assert_eq!(r.invariant_id, "inv-16");
    assert_eq!(r.predicate_class, PredicateClass::Presence);
    assert_eq!(r.first_unmet_machine.as_ref().map(|s| s.name.as_str()), Some("M-install"));
    assert!(r.detail.contains("runtime-constraints"), "{}", r.detail);
    assert!(r.detail.contains("unbounded"), "{}", r.detail);
}

#[test]
fn inv16_empty_constraint_set_refuses_unbounded() {
    // empty set ≠ unbounded: a declared-but-empty constraint set is the
    // unbounded claim and refuses fail-closed.
    let r = expect_refuse(check(&constraints_decl("[]"), &good_bundle()), "empty constraint set");
    assert_eq!(r.invariant_id, "inv-16");
    assert_eq!(r.predicate_class, PredicateClass::Presence);
    assert!(r.detail.contains("EMPTY"), "{}", r.detail);
}

#[test]
fn inv16_entry_missing_enforcement_mechanism_refuses() {
    // enforcement mandatory: a bound without a mechanism is a promise.
    let constraints = "[{:surface :disk :declared-bound \"reserve-bytes=512MiB\" :extraction-source :constraint-enforcement :feasibility-check :pinned-healthz-read}]";
    let r = expect_refuse(check(&constraints_decl(constraints), &good_bundle()), "mechanism-less bound");
    assert_eq!(r.invariant_id, "inv-16");
    assert_eq!(r.predicate_class, PredicateClass::Presence);
    assert!(r.detail.contains("enforcement-mechanism"), "{}", r.detail);
}

#[test]
fn inv16_declared_but_unenforced_constraint_refuses() {
    // inv-11 semantics: the bound's declared mechanism must be what the
    // bundle shows actually enforcing — a print is not a gate.
    let (constraints, b) = enforced_entry(false);
    let r = expect_refuse(check(&constraints_decl(&constraints), &b), "unenforced constraint");
    assert_eq!(r.invariant_id, "inv-16");
    assert_eq!(r.predicate_class, PredicateClass::Enforcement);
    assert_eq!(r.evidence_state, EvidenceState::Contradicted);
    assert!(r.detail.contains("unenforced"), "{}", r.detail);
}

#[test]
fn inv16_enforced_constraint_proceeds() {
    let (constraints, b) = enforced_entry(true);
    expect_proceed(check(&constraints_decl(&constraints), &b), "declared constraint actually enforcing");
}

#[test]
fn inv16_enforcement_evidence_unknown_refuses() {
    // Fail-closed: a constraint whose enforcement evidence is unknown
    // cannot confirm the bound is real.
    let (constraints, _) = enforced_entry(true);
    let b = bundle(
        ":constraint-enforcement {:evidence-state :unknown :source \"hooks\" :observed-at \"2026-12-03T11:00:00Z\"}",
        &format!(":M-install {}", machine_entry(":installed", ":known")),
    );
    let r = expect_refuse(check(&constraints_decl(&constraints), &b), "unknown enforcement evidence");
    assert_eq!(r.invariant_id, "inv-16");
    assert_eq!(r.predicate_class, PredicateClass::Enforcement);
    assert_eq!(r.evidence_state, EvidenceState::Unknown);
}

// --- canonical table artifact (P3 derivation keys) -----------------------------------

/// R6 against the canonical table: M-record is :requires-operator — a
/// declaration gating the record write without operator identity refuses
/// at the schema (Presence, fail-closed).
#[test]
fn canonical_table_record_gate_requires_operator_identity() {
    let t = validate_table(&read(include_str!("../table.edn")).expect("table.edn parses"))
        .expect("canonical table validates");
    let d = parse_decl(
        "{:operation {:kind :deploy :risk-class :low}
          :fields {:attempt-id {:epistemic-class :declarable :evidence-state :declared :value \"attempt-x\"}}
          :barriers {:flip {:kind :locked
            :preconditions [{:machine :M-record :state :slot-open :predicate :presence :field :attempt-id}]}}}",
    );
    let r = validate_declaration(&d, &t)
        .expect_err("M-record gate without operator identity must refuse (R6)");
    assert_eq!(r.predicate, PredicateClass::Presence);
    assert!(r.detail.contains("principal"), "{}", r.detail);
    assert!(r.detail.contains("R6"), "{}", r.detail);
}

/// R8 against the canonical table: M-install is :requires-constraints;
/// the block is deliberately absent — the schema passes (shape is
/// reasonable), the dispatch refuses with inv-16's own identity.
#[test]
fn canonical_table_install_gate_refuses_inv16_at_dispatch() {
    let t = validate_table(&read(include_str!("../table.edn")).expect("table.edn parses"))
        .expect("canonical table validates");
    let d = parse_decl(
        "{:operation {:kind :deploy :risk-class :low}
          :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}}
          :barriers {:flip {:kind :locked
            :preconditions [{:machine :M-install :state :installed :predicate :non-empty-set :field :gate-set}]}}}",
    );
    validate_declaration(&d, &t)
        .expect("the constraint block is an invariant-level rule — schema passes");
    let r = expect_refuse(evaluate(&d, &t, &read(&good_bundle()).unwrap(), read(&good_bundle()).ok().as_ref().and_then(|v| v.get("reference-time")).and_then(|t| t.as_str())), "canonical M-install gate");
    assert_eq!(r.invariant_id, "inv-16");
}

// --- verdict shapes (§Core verdict contract, exact EDN) -------------------------------

#[test]
fn proceed_verdict_renders_exact_edn() {
    let d = decl(
        "deploy",
        &locked("{:machine :M-record :state :slot-open :predicate :presence :field :attempt-id}"),
    );
    let v = check(&d, &good_bundle());
    let rendered = v.to_edn();
    assert_eq!(
        rendered,
        "(proceed {:record-event {:attempt \"attempt-2026-12-03-a\" :operation {:kind :deploy :risk-class :low}}})",
        "stdout contract: exactly the §Core verdict shape"
    );
}

#[test]
fn refuse_verdict_renders_exact_edn() {
    let d = decl(
        "deploy",
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}{:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}"),
    );
    let empty = bundle(
        ":live-install-table {:evidence-state :known :value \"sha256:other\" :source \"p\" :observed-at \"2026-12-03T11:00:00Z\"}",
        &format!(":M-gate {} :M-config {}", machine_entry(":red", ":known"), machine_entry(":matched", ":known")),
    );
    let v = check(&d, &empty);
    let rendered = v.to_edn();
    // locked barrier + unmet lock-held state → inv-2 (Consistency is inv-2's
    // class per the fixture table); observed :red vs required :green is a
    // contradicted observation; the shared fields carry the attempt id.
    assert!(rendered.starts_with("(refuse {:first-unmet-machine :M-gate"), "{rendered}");
    assert!(rendered.contains(":invariant-id \"inv-2\""), "{rendered}");
    assert!(rendered.contains(":predicate-class :consistency"), "{rendered}");
    assert!(rendered.contains(":evidence-state :contradicted"), "{rendered}");
    assert!(
        rendered.contains(":record-event {:attempt \"attempt-2026-12-03-a\""),
        "{rendered}"
    );
}

// --- canonical table artifact ----------------------------------------------------------

#[test]
fn canonical_table_edn_validates_with_all_17_machines() {
    let text = include_str!("../table.edn");
    let t = validate_table(&read(text).expect("table.edn parses")).expect("canonical table validates");
    let expected = [
        "M-version", "M-build", "M-gate", "M-config", "M-credential", "M-publish",
        "M-install", "M-flip", "M-verify", "M-record", "M-restore", "M-migration",
        "M-exposure", "M-consumer", "M-trust", "M-target", "M-docs",
    ];
    assert_eq!(t.machines.len(), 17, "the model's 17 machines, no more");
    for name in expected {
        assert!(t.machines.iter().any(|(sym, _)| sym.name == name), "missing {name}");
    }
    for empty in ["M-trust", "M-target"] {
        let def = t.machines.iter().find(|(sym, _)| sym.name == empty).expect(empty);
        assert!(def.1.declared_empty, "{empty} is declared-empty in v0");
    }
    let exposure = t.machines.iter().find(|(sym, _)| sym.name == "M-exposure").expect("M-exposure");
    assert_eq!(format!("{:?}", exposure.1.kind), "Exposure");
}
