//! 53f red-first (campanas-snz): encode two real pipelines as declarations
//! against the current P0 checker.
//!
//! - *bogart* (~/para/areas/dev/gh/at/bogart, openspec/changes/
//!   add-release-pipeline): the mature refusal machine — git-archive
//!   artifact, test-suite gate, config install, serving-projection flip,
//!   healthz/auth-challenge verification, append-only attempt record.
//!   Expected: schema-green. This is the go case: if the v0.2 vocabulary
//!   cannot hold a real pipeline without distortion, the model fails its
//!   own falsification gate.
//!
//! - *vandelay* (~/para/areas/dev/gh/at/vandelay, scripts/release_flip.sh
//!   at HEAD — evolved since the 2026-11 census: the config-digest preflight
//!   is now present): expected-base pin vs live symlink target, manifest
//!   digests vs installed configs, bounded pinned read.
//!   Expected: schema-green, with the three census gaps (D1/E1/E3) recorded
//!   as deferred reds — they are semantic (comparison/extraction) refusals,
//!   not schema-shape refusals, and each carries its owner phase inline.
//!
//! Fixtures are Value-constructor trees (the campanas-823 reader swaps these
//! for parsed EDN text at P1; contract = design §EDN reader).
//!
//! Drift guard (campanas-8cf): `just adopt-drift-check` refuses when a
//! pinned source (vandelay scripts/release_flip.sh, bogart
//! openspec/changes/add-release-pipeline) drifts from the digest declared
//! in the justfile. On refusal: re-read the source, update the fixtures
//! AND the declared digest — never silently.

use campanas_checker::schema::{validate_declaration, validate_table};
use campanas_checker::value::{k, map, set, vec, Value};

/// One admission machine with a closed outcome set and its passing subset
/// (state family: only passing states satisfy a :state clause).
fn admission(outcomes: &[&str], passing: &[&str]) -> Value {
    map(vec![
        (k("kind"), k("admission")),
        (k("outcomes"), set(outcomes.iter().map(|s| k(s)).collect())),
        (k("passing"), vec(passing.iter().map(|s| k(s)).collect())),
    ])
}

/// C6 declared-empty machine: empty outcome set + the exact-true flag.
fn declared_empty() -> Value {
    map(vec![
        (k("kind"), k("admission")),
        (k("outcomes"), set(vec![])),
        (k("declared-empty"), Value::Bool(true)),
    ])
}

/// bogart's machine table, per openspec/changes/add-release-pipeline/design.md.
/// M-docs is declared-empty: doc state must be derived from a probe (E3's
/// class), not declared — the empty machine makes the missing probe visible.
fn bogart_table() -> Value {
    map(vec![(
        k("machines"),
        map(vec![
            (k("M-build"), admission(&["refused", "built"], &["built"])),
            (k("M-gate"), admission(&["refused", "green", "red"], &["green"])),
            (k("M-config"), admission(&["refused", "matched", "mismatched"], &["matched"])),
            // dl0.22: adopters inherit the canonical derivation flags —
            // M-install :requires-constraints, M-record :requires-operator.
            (
                k("M-install"),
                map(vec![
                    (k("kind"), k("admission")),
                    (k("outcomes"), set(vec![k("refused"), k("installed"), k("activated")])),
                    (k("passing"), vec(vec![k("installed"), k("activated")])),
                    (k("requires-constraints"), Value::Bool(true)),
                ]),
            ),
            (k("M-flip"), admission(&["refused", "applied", "noop"], &["applied"])),
            (k("M-verify"), admission(&["refused", "passed", "failed"], &["passed"])),
            (
                k("M-record"),
                map(vec![
                    (k("kind"), k("admission")),
                    (k("outcomes"), set(vec![k("refused"), k("appended")])),
                    (k("passing"), vec(vec![k("appended")])),
                    (k("requires-operator"), Value::Bool(true)),
                ]),
            ),
            (k("M-docs"), declared_empty()),
        ]),
    )])
}

/// bogart's repeatable code deploy: gates green on its own test suite, the
/// shipped tree digest matches the installed config, verification is the
/// bounded healthz/auth-challenge read. (The one-time 2026-11-05 bootstrap
/// is the :bootstrap operation kind — see first_deploy test below.)
fn bogart_declaration(kind: Value) -> Value {
    map(vec![
        (
            k("operation"),
            map(vec![(k("kind"), kind), (k("risk-class"), k("high"))]),
        ),
        (
            k("fields"),
            map(vec![
                (
                    k("gate-set"),
                    map(vec![
                        (k("epistemic-class"), k("declarable")),
                        (k("evidence-state"), k("declared")),
                        (k("value"), vec(vec![k("test-suite")])),
                    ]),
                ),
                (
                    k("install-digest"),
                    map(vec![
                        (k("epistemic-class"), k("declarable")),
                        (k("evidence-state"), k("declared")),
                        (k("value"), Value::Str("sha256:a9dc303".into())),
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
                            map(vec![
                                (k("machine"), k("M-verify")),
                                (k("predicate"), k("feasibility")),
                                (k("wait"), k("pinned-healthz-read")),
                                // dl0.12: a known read alone does not assert
                                // feasibility — the declared expectation does.
                                (k("expect"), Value::Str("healthz 200".into())),
                                (
                                    k("bounds"),
                                    map(vec![
                                        (k("max-wait"), Value::Str("PT2M".into())),
                                        (k("on-expiry"), k("refuse")),
                                    ]),
                                ),
                            ]),
                        ]),
                    ),
                ]),
            )]),
        ),
    ])
}

/// vandelay's machine table per scripts/release_flip.sh at HEAD. M-docs is
/// declared-empty: the runbook's doc-state is not probed (E3).
fn vandelay_table() -> Value {
    map(vec![(
        k("machines"),
        map(vec![
            // dl0.22: canonical derivation flags inherited, never dropped.
            // The mirror also gains M-gate: the required-check rules (dl0.9)
            // demand a gate check on a high-risk deploy, so the honest
            // adopter adds the gate machine + check rather than skipping the
            // canonical set (the adoption path dl0.26/dl0.27 wire for real).
            (k("M-gate"), admission(&["refused", "green", "red"], &["green"])),
            (
                k("M-install"),
                map(vec![
                    (k("kind"), k("admission")),
                    (k("outcomes"), set(vec![k("refused"), k("installed"), k("activated")])),
                    (k("passing"), vec(vec![k("installed"), k("activated")])),
                    (k("requires-constraints"), Value::Bool(true)),
                ]),
            ),
            (k("M-config"), admission(&["refused", "matched", "mismatched"], &["matched"])),
            (k("M-flip"), admission(&["refused", "base-verified", "applied", "noop"], &["base-verified", "applied"])),
            (k("M-verify"), admission(&["refused", "passed", "failed"], &["passed"])),
            (
                k("M-record"),
                map(vec![
                    (k("kind"), k("admission")),
                    (k("outcomes"), set(vec![k("refused"), k("appended")])),
                    (k("passing"), vec(vec![k("appended")])),
                    (k("requires-operator"), Value::Bool(true)),
                ]),
            ),
            (k("M-docs"), declared_empty()),
        ]),
    )])
}

/// vandelay release_flip.sh at HEAD: --expected-base pin vs the live symlink
/// target, the manifest's config_digests vs the installed configs (a listed
/// name absent on the host is a refusal, never a skip), bounded pinned read
/// after the atomic flip.
fn vandelay_declaration() -> Value {
    // The honest adopter declaration under the required-check rules
    // (dl0.9): gate + config + verify + record all checked — vandelay's
    // real release_flip.sh gains the gate and record checks when the
    // canonical rules wire (dl0.26/dl0.27 track that).
    map(vec![
        (
            k("operation"),
            map(vec![(k("kind"), k("deploy")), (k("risk-class"), k("high"))]),
        ),
        (
            k("fields"),
            map(vec![
                (
                    k("expected-base"),
                    map(vec![
                        (k("epistemic-class"), k("declarable")),
                        (k("evidence-state"), k("declared")),
                        (k("value"), Value::Str("sha256:base".into())),
                    ]),
                ),
                (
                    k("gate-set"),
                    map(vec![
                        (k("epistemic-class"), k("declarable")),
                        (k("evidence-state"), k("declared")),
                        (k("value"), vec(vec![k("test-suite")])),
                    ]),
                ),
                (
                    k("attempt-id"),
                    map(vec![
                        (k("epistemic-class"), k("decided")),
                        (k("evidence-state"), k("declared")),
                        (k("value"), Value::Str("vandelay-attempt-3".into())),
                    ]),
                ),
                (
                    k("principal"),
                    map(vec![
                        (k("epistemic-class"), k("observable")),
                        (k("evidence-state"), k("observed")),
                        (k("value"), Value::Str("operator-1".into())),
                    ]),
                ),
                (
                    k("session-kind"),
                    map(vec![
                        (k("epistemic-class"), k("observable")),
                        (k("evidence-state"), k("observed")),
                        (k("value"), Value::Str("ssh".into())),
                    ]),
                ),
                (
                    k("config-digests"),
                    map(vec![
                        (k("epistemic-class"), k("declarable")),
                        (k("evidence-state"), k("declared")),
                        (
                            k("value"),
                            map(vec![
                                (k("app.conf"), Value::Str("sha256:cfg".into())),
                                (k("vandelay.service"), Value::Str("sha256:unit".into())),
                            ]),
                        ),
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
                                (k("machine"), k("M-flip")),
                                // P2 (inv-2): the flip is locked, so the barrier
                                // asserts the lock-held state — release_flip.sh
                                // gates the swap on --expected-base verification.
                                (k("state"), k("base-verified")),
                                (k("predicate"), k("consistency")),
                                (k("declared"), k("expected-base")),
                                (k("extracted"), k("live-symlink-target")),
                            ]),
                            map(vec![
                                (k("machine"), k("M-config")),
                                (k("predicate"), k("consistency")),
                                (k("declared"), k("config-digests")),
                                (k("extracted"), k("installed-configs")),
                            ]),
                            map(vec![
                                (k("machine"), k("M-verify")),
                                (k("predicate"), k("feasibility")),
                                (k("wait"), k("pinned-read")),
                                (k("expect"), Value::Str("healthz 200".into())),
                                (
                                    k("bounds"),
                                    map(vec![
                                        (k("max-wait"), Value::Str("PT1M".into())),
                                        (k("on-expiry"), k("refuse")),
                                    ]),
                                ),
                            ]),
                            map(vec![
                                (k("machine"), k("M-record")),
                                (k("predicate"), k("presence")),
                                (k("field"), k("attempt-id")),
                            ]),
                        ]),
                    ),
                ]),
            )]),
        ),
    ])
}

#[test]
fn bogart_declaration_passes_schema() {
    let table = validate_table(&bogart_table()).expect("bogart machine table validates");
    validate_declaration(&bogart_declaration(k("deploy")), &table)
        .expect("bogart release pipeline validates (go case)");
}

/// F1 on a real pipeline: bogart's one-time bootstrap (2026-11-05) is
/// expressible as the :bootstrap operation kind — the first-deploy path the
/// v0.1 grammar could not name.
#[test]
fn bogart_first_deploy_bootstrap_kind_passes() {
    let table = validate_table(&bogart_table()).expect("bogart machine table validates");
    validate_declaration(&bogart_declaration(k("bootstrap")), &table)
        .expect("bootstrap op-kind declaration validates");
}

#[test]
fn vandelay_declaration_passes_schema() {
    let table = validate_table(&vandelay_table()).expect("vandelay machine table validates");
    validate_declaration(&vandelay_declaration(), &table)
        .expect("vandelay release_flip validates at schema level");
}

// ---------------------------------------------------------------------------
// P2 flips (campanas-51x) — the 53f deferred reds above are now refusal
// tests. Each was semantic, not schema-shape: the P0 checker could not see
// it, and the owner phase landed the machinery that does.
//
// - D1 flipped (census D1 / vandelay EDGE-001): the executor's bootstrap
//   path is enforcement-extracted — a :bootstrap declaration whose flip's
//   enforcement chain shows no bootstrap mechanism refuses (inv-11) instead
//   of passing. The declaration vocabulary proven above (:bootstrap kind)
//   now has teeth: the executor must actually honor the path.
//
// - E1 extraction half flipped (census E1 / vandelay CORR-001): a listed
//   config absent from the host's installed set is a refusal, never a skip
//   (inv-6 on partial coverage). Path existence on the host itself stays
//   the extractor's duty (campanas-53f); the checker refuses partial
//   coverage the moment the bundle shows it.
//
// - E3 flipped (census E3 / vandelay DOC-001): with a real doc-probe in the
//   table (M-docs no longer declared-empty), the stale runbook — declared
//   digest ≠ probed docs — refuses (inv-5). Doc state is now derived from
//   probe data, not declared.
// ---------------------------------------------------------------------------

use campanas_checker::compare::evaluate;
use campanas_checker::read::read;
use campanas_checker::verdict::Verdict;

/// D1 table: M-flip with the C1 bootstrap vocabulary.
fn d1_table_text() -> String {
    "{:machines {
        :M-flip   {:kind :admission :outcomes #{:never-live :staged-first :base-verified :flipped :noop} :passing [:never-live :staged-first :base-verified]}}}"
    .into()
}

/// D1 declaration: first deploy over the never-live path, whose flip's
/// enforcement must actually be the declared bootstrap mechanism.
fn d1_declaration_text() -> String {
    "{:operation {:kind :bootstrap :risk-class :high}
      :fields {
        :bootstrap-mechanism {:epistemic-class :declarable :evidence-state :declared :value \"symlink-swap\"}}
      :barriers {:flip {:kind :locked :preconditions [
        {:machine :M-flip :state :never-live :predicate :enforcement
         :propagation :bootstrap-mechanism :extracted :enforcement-chain}]}}}"
    .into()
}

/// D1 bundle: what the executor's flip script actually enforces.
fn d1_bundle(chain: &str) -> String {
    format!(
        "{{:extracted {{
            :enforcement-chain {{:evidence-state :known :value \"{chain}\"
                                 :source \"release_flip.sh\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :machines {{:M-flip {{:state :never-live :evidence-state :known
                                :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}"
    )
}

#[test]
fn d1_first_deploy_without_bootstrap_path_refuses() {
    let t = validate_table(&read(&d1_table_text()).expect("table parses")).expect("table validates");
    let d = read(&d1_declaration_text()).expect("declaration parses");
    validate_declaration(&d, &t).expect("declaration validates");
    // EDGE-001: release_flip.sh has no bootstrap path — the declared
    // symlink-swap mechanism is not what enforces the flip.
    let b = read(&d1_bundle("none")).expect("bundle parses");
    match evaluate(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str())) {
        Verdict::Refuse(r) => {
            assert_eq!(r.invariant_id, "inv-11", "{}", r.detail);
            assert_eq!(r.predicate_class, campanas_checker::schema::PredicateClass::Enforcement);
            assert_eq!(
                r.first_unmet_machine.as_ref().map(|s| s.name.as_str()),
                Some("M-flip")
            );
        }
        Verdict::Proceed { .. } => panic!("D1 must refuse: the executor cannot honor the bootstrap path"),
    }
}

#[test]
fn d1_bootstrap_path_declared_and_enforced_proceeds() {
    let t = validate_table(&read(&d1_table_text()).expect("table parses")).expect("table validates");
    let d = read(&d1_declaration_text()).expect("declaration parses");
    let b = read(&d1_bundle("symlink-swap")).expect("bundle parses");
    validate_declaration(&d, &t).expect("declaration validates");
    assert!(
        matches!(evaluate(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str())), Verdict::Proceed { .. }),
        "a bootstrap path the executor actually enforces proceeds"
    );
}

/// E3 table variant: M-docs carries a real probe (no longer declared-empty).
fn e3_table_text() -> String {
    "{:machines {
        :M-docs {:kind :admission :outcomes #{:generated-from-probe :stale-detected} :passing [:generated-from-probe]}}}"
    .into()
}

fn e3_declaration_text() -> String {
    "{:operation {:kind :deploy :risk-class :low}
      :fields {
        :runbook-digest {:epistemic-class :declarable :evidence-state :declared :value \"sha256:runbook-v2\"}}
      :barriers {:flip {:kind :locked :preconditions [
        {:machine :M-docs :state :generated-from-probe :predicate :consistency
         :declared :runbook-digest :extracted :doc-probe}]}}}"
    .into()
}

fn e3_bundle(probe: &str) -> String {
    format!(
        "{{:extracted {{
            :doc-probe {{:evidence-state :known :value \"{probe}\"
                         :source \"docs-probe\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :machines {{:M-docs {{:state :generated-from-probe :evidence-state :known
                                :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}"
    )
}

#[test]
fn e3_stale_runbook_refuses_against_doc_probe() {
    let t = validate_table(&read(&e3_table_text()).expect("table parses")).expect("table validates");
    let d = read(&e3_declaration_text()).expect("declaration parses");
    validate_declaration(&d, &t).expect("declaration validates");
    // DOC-001: the runbook claims v2; the live box's docs probe says v3.
    let b = read(&e3_bundle("sha256:probe-v3")).expect("bundle parses");
    match evaluate(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str())) {
        Verdict::Refuse(r) => {
            assert_eq!(r.invariant_id, "inv-5", "{}", r.detail);
            assert_eq!(r.predicate_class, campanas_checker::schema::PredicateClass::Consistency);
        }
        Verdict::Proceed { .. } => panic!("E3 must refuse: the runbook is stale against the probe"),
    }
}

#[test]
fn e3_probed_runbook_agrees_proceeds() {
    let t = validate_table(&read(&e3_table_text()).expect("table parses")).expect("table validates");
    let d = read(&e3_declaration_text()).expect("declaration parses");
    let b = read(&e3_bundle("sha256:runbook-v2")).expect("bundle parses");
    validate_declaration(&d, &t).expect("declaration validates");
    assert!(
        matches!(evaluate(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str())), Verdict::Proceed { .. }),
        "runbook matching the doc probe proceeds"
    );
}

/// E1 bundle: the live symlink agrees; installed configs parameterized.
/// `configs` is the surface's plain `:value` map — the declared
/// config-digests map must equal it exactly (P1 semantics).
fn e1_bundle(configs: &str) -> String {
    format!(
        "{{:extracted {{
            :live-symlink-target {{:evidence-state :known :value \"sha256:base\"
                                   :source \"readlink\" :observed-at \"2026-12-03T00:00:00Z\"}}
            :installed-configs {{:evidence-state :known :value {{{configs}}}
                                 :source \"hash\" :observed-at \"2026-12-03T00:00:00Z\"}}
            :pinned-read {{:evidence-state :known :value \"healthz 200\"
                           :source \"curl\" :observed-at \"2026-12-03T00:00:00Z\"}}
            :record-registry {{:evidence-state :known :value [\"vandelay-attempt-1\" \"vandelay-attempt-2\"]
                               :source \"cat attempts.jsonl\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :machines {{:M-gate {{:state :green :evidence-state :known
                                :source \"gate report\" :observed-at \"2026-12-03T00:00:00Z\"}}
                      :M-flip {{:state :base-verified :evidence-state :known
                                :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}"
    )
}

fn e1_full_configs() -> String {
    ":app.conf \"sha256:cfg\" :vandelay.service \"sha256:unit\"".into()
}

#[test]
fn e1_partial_installed_configs_refuse_never_skip() {
    let t = validate_table(&vandelay_table()).expect("table validates");
    let d = vandelay_declaration();
    validate_declaration(&d, &t).expect("declaration validates");
    // CORR-001: the operative unit (vandelay.service) is absent from the
    // host's installed set — partial coverage is a refusal, never a skip.
    let partial = ":app.conf \"sha256:cfg\"";
    let b = read(&e1_bundle(partial)).expect("bundle parses");
    match evaluate(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str())) {
        Verdict::Refuse(r) => {
            assert_eq!(r.invariant_id, "inv-6", "{}", r.detail);
            assert_eq!(r.predicate_class, campanas_checker::schema::PredicateClass::Consistency);
            assert_eq!(
                r.first_unmet_machine.as_ref().map(|s| s.name.as_str()),
                Some("M-config")
            );
        }
        Verdict::Proceed { .. } => panic!("E1 must refuse: the operative unit is never digest-checked"),
    }
}

#[test]
fn e1_full_installed_configs_proceed() {
    let t = validate_table(&vandelay_table()).expect("table validates");
    let d = vandelay_declaration();
    validate_declaration(&d, &t).expect("declaration validates");
    let b = read(&e1_bundle(&e1_full_configs())).expect("bundle parses");
    assert!(
        matches!(evaluate(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str())), Verdict::Proceed { .. }),
        "full config coverage with matching digests proceeds"
    );
}
