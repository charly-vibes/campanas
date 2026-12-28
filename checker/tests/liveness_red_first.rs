//! P4 liveness red-first (campanas-51x, design §Implementation phases P4
//! row): barrier-order acyclicity + a MEASURED false-refusal rate over an
//! independent corpus. The author-labeled fixture corpus alone is circular,
//! so the rate runs over (a) synthetic mirrors of the two 53f adoption
//! trees (tests/fixtures/adoption: the adopter repos are private, so
//! structure and verdicts are mirrored and no real value is copied) and
//! (b) separately authored adversarial SHOULD-PROCEED
//! declarations in the C1–C6 vocabulary — each with its own inline table +
//! bundle. The rate is REPORTED as data (printed here, carried in the
//! returned struct), asserted only as a [0,1] bound; the design row says
//! "reported, not asserted".
//!
//! Acyclicity graph: nodes = machines; edges = declared barrier order (edge
//! A→B when a barrier orders B's state precondition after A's); a cycle is
//! a barrier ordering that gates on its own machine-state downstream. The
//! canonical `checker/table.edn` and both adoption tables must yield none;
//! an authored cyclic table must yield exactly the authored cycle.

use campanas_checker::compare::check_comparisons;
use campanas_checker::liveness::{
    barrier_order_cycles, run_case, self_extraction_diff, CaseOrigin, Expectation,
    FalseRefusalReport,
};
use campanas_checker::read::read;
use campanas_checker::schema::validate_table;
use campanas_checker::value::Value;

const BOGART: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/adoption/bogart");
const VANDALEY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/adoption/vandelay");

/// Read an EDN fixture from disk.
fn disk(path: &str) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    read(&text).unwrap_or_else(|e| panic!("parse {path}: {e}"))
}

/// The authored cyclic table: barrier :flip orders M-gate before M-flip,
/// barrier :restore orders M-flip before M-gate — neither barrier can ever
/// see both of its machine-state preconditions satisfied in the order it
/// demands (a declared circular wait), independent of any evidence.
fn cyclic_table() -> &'static str {
    r#"{:machines
 {:M-gate {:kind :admission :outcomes #{:green :red}}
  :M-flip {:kind :admission :outcomes #{:staged :flipped}}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
          {:machine :M-flip :state :staged :predicate :presence :field :attempt-id}]}
  :restore {:kind :locked
            :preconditions
            [{:machine :M-flip :state :staged :predicate :presence :field :attempt-id}
             {:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}}}"#
}

/// A single barrier that names the same machine's state twice: the later
/// precondition gates on a machine already ordered upstream — the barrier
/// gates on its own machine-state downstream (self-loop A→A).
fn self_gate_table() -> &'static str {
    r#"{:machines
 {:M-a {:kind :admission :outcomes #{:s1 :s2}}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-a :state :s1 :predicate :presence :field :attempt-id}
          {:machine :M-a :state :s2 :predicate :non-empty-set :field :gate-set}]}}}"#
}

#[test]
fn canonical_and_adoption_tables_are_acyclic() {
    for (name, path) in [
        ("canonical", concat!(env!("CARGO_MANIFEST_DIR"), "/table.edn")),
        ("bogart", &format!("{BOGART}/table.edn")),
        ("vandelay", &format!("{VANDALEY}/table.edn")),
    ] {
        let cycles = barrier_order_cycles(&disk(path));
        assert!(cycles.is_empty(), "table {name} declares barrier-order cycles: {cycles:?}");
    }
}

#[test]
fn adoption_declarations_are_acyclic() {
    for (name, path) in [
        ("bogart/live-release", &format!("{BOGART}/declaration.edn")),
        ("vandelay/runbook", &format!("{VANDALEY}/runbook.edn")),
        ("vandelay/deploy", &format!("{VANDALEY}/deploy.edn")),
        ("vandelay/first-deploy", &format!("{VANDALEY}/first-deploy.edn")),
    ] {
        let cycles = barrier_order_cycles(&disk(path));
        assert!(cycles.is_empty(), "declaration {name} declares barrier-order cycles: {cycles:?}");
    }
}

#[test]
fn authored_cross_barrier_cycle_is_found() {
    let cycles = barrier_order_cycles(&read(cyclic_table()).expect("cyclic table parses"));
    assert_eq!(
        cycles.len(),
        1,
        "the authored cross-barrier cycle must be found exactly once, got {cycles:?}"
    );
    let c = &cycles[0];
    assert_eq!(c.machines.first(), c.machines.last(), "cycle is closed");
    assert_eq!(c.machines.len(), 3, "two machines + the closing repeat: {c:?}");
    assert!(
        c.machines.contains(&campanas_checker::value::Sym::parse("M-gate"))
            && c.machines.contains(&campanas_checker::value::Sym::parse("M-flip")),
        "cycle names both machines: {c:?}"
    );
    let barriers: Vec<&str> = c.edges.iter().map(|e| e.barrier.name.as_str()).collect();
    assert!(
        barriers.contains(&"flip") && barriers.contains(&"restore"),
        "the cycle's edges name the two declaring barriers: {c:?}"
    );
}

#[test]
fn authored_self_gate_cycle_is_found() {
    let cycles = barrier_order_cycles(&read(self_gate_table()).expect("self-gate table parses"));
    assert_eq!(
        cycles.len(),
        1,
        "a barrier gating on its own machine downstream is a self-loop cycle, got {cycles:?}"
    );
    let c = &cycles[0];
    assert_eq!(c.machines, vec![campanas_checker::value::Sym::parse("M-a"), campanas_checker::value::Sym::parse("M-a")]);
    assert_eq!(c.edges.len(), 1);
    assert_eq!(c.edges[0].barrier.name, "flip");
    assert_eq!((c.edges[0].after, c.edges[0].gates), (0, 1));
}

/// The mirrored adoption corpus cases. bogart's live-release and
/// vandelay's runbook pair honestly proceed (SHOULD-PROCEED candidates);
/// vandelay's first-deploy (D1) and deploy (E1) pairs expect REFUSE and are
/// excluded from the false-refusal denominator.
fn adoption_cases() -> Vec<(String, CaseOrigin, Expectation, Value, Value, Value)> {
    vec![
        (
            "bogart/live-release".into(),
            CaseOrigin::Adoption("bogart"),
            Expectation::Proceed,
            disk(&format!("{BOGART}/table.edn")),
            disk(&format!("{BOGART}/declaration.edn")),
            disk(&format!("{BOGART}/bundle.edn")),
        ),
        (
            "vandelay/runbook".into(),
            CaseOrigin::Adoption("vandelay"),
            Expectation::Proceed,
            disk(&format!("{VANDALEY}/table.edn")),
            disk(&format!("{VANDALEY}/runbook.edn")),
            disk(&format!("{VANDALEY}/bundle-e3.edn")),
        ),
        (
            "vandelay/first-deploy".into(),
            CaseOrigin::Adoption("vandelay"),
            Expectation::Refuse,
            disk(&format!("{VANDALEY}/table.edn")),
            disk(&format!("{VANDALEY}/first-deploy.edn")),
            disk(&format!("{VANDALEY}/bundle-d1.edn")),
        ),
        (
            "vandelay/deploy".into(),
            CaseOrigin::Adoption("vandelay"),
            Expectation::Refuse,
            disk(&format!("{VANDALEY}/table.edn")),
            disk(&format!("{VANDALEY}/deploy.edn")),
            disk(&format!("{VANDALEY}/bundle-e1.edn")),
        ),
    ]
}

#[test]
fn adoption_cases_verdict_as_expected() {
    for (name, origin, expectation, table, decl, bundle) in adoption_cases() {
        let result = run_case(&name, origin, expectation, &table, &decl, &bundle);
        match (expectation, &result.outcome) {
            (Expectation::Proceed, campanas_checker::liveness::Outcome::Proceed) => {}
            (Expectation::Refuse, campanas_checker::liveness::Outcome::Refused { stage, detail }) => {
                println!("{name}: refused as expected at {stage}: {detail}")
            }
            (Expectation::Proceed, campanas_checker::liveness::Outcome::Refused { stage, detail }) => {
                panic!("{name}: FALSE REFUSAL at {stage}: {detail}")
            }
            (Expectation::Refuse, campanas_checker::liveness::Outcome::Proceed) => {
                panic!("{name}: should refuse but proceeded (the B6-symmetric defect)")
            }
        }
    }
}

/// The separately authored adversarial corpus: nine SHOULD-PROCEED
/// declarations, one per C1–C6 construct family plus the default-safety
/// safe-default case and the locked/unlockable proceed shapes. Each case is
/// the declaration an honest operator would write; a refusal here is a
/// false refusal (the B6-symmetric defect), measured — not asserted.
fn authored_cases() -> Vec<(String, CaseOrigin, Expectation, Value, Value, Value)> {
    let mut cases: Vec<(String, CaseOrigin, Expectation, Value, Value, Value)> = Vec::new();
    let mut push = |name: &str, construct: &'static str, table: &str, decl: &str, bundle: &str| {
        cases.push((
            name.to_string(),
            CaseOrigin::Authored(construct),
            Expectation::Proceed,
            read(table).unwrap_or_else(|e| panic!("{name} table parses: {e}")),
            read(decl).unwrap_or_else(|e| panic!("{name} declaration parses: {e}")),
            read(bundle).unwrap_or_else(|e| panic!("{name} bundle parses: {e}")),
        ));
    };

    // C1 (census F1 false-refusal probe): a :rollback — the kind the census
    // added precisely because v0.1 grammar could not hold undo paths — must
    // proceed when its drill evidence is verified and its re-check is
    // evidenced.
    push(
        "c1-rollback-proceeds",
        "C1 operation kinds",
        r#"{:machines
 {:M-restore {:kind :admission :outcomes #{:previous-release-known :restored :verified} :passing [:previous-release-known :restored :verified]}
  :M-verify {:kind :admission :outcomes #{:pass :fail} :passing [:pass]}}}"#,
        r#"{:operation {:kind :rollback :risk-class :high}
 :fields
 {:drill-evidence {:epistemic-class :declarable :evidence-state :verified
                   :value "restore-drill-2026-11-28: previous release restored and health-checked"}}
 :barriers
 {:restore {:kind :locked
            :preconditions
            [{:machine :M-restore :state :verified :predicate :verification
              :field :drill-evidence :not :stale}]}
  :verify {:kind :locked
           :preconditions
           [{:machine :M-verify :state :pass :predicate :feasibility
             :wait :post-restore-read :bounds {:max-wait "PT5M" :on-expiry :refuse}}]}}}"#,
        r#"{:extracted
 {:post-restore-read {:evidence-state :known :value "healthz 200 on the restored release"
                      :source "curl the restored release health endpoint"
                      :observed-at "2026-12-03T20:55:00Z"}}
 :machines
 {:M-restore {:state :verified :evidence-state :known
              :source "restore drill record" :observed-at "2026-12-03T20:50:00Z"}
  :M-verify {:state :pass :evidence-state :known
             :source "post-restore verify run" :observed-at "2026-12-03T20:55:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // C2 (census F2): typed bounds + derived freshness — a bounded
    // staleness window the evidence satisfies must proceed. Completed to a
    // full deploy (DISPOSITION.md row 4): the required-check set demands
    // gate/config/verify/record on a high-risk deploy.
    push(
        "c2-freshness-window-proceeds",
        "C2 typed bounds",
        r#"{:machines
 {:M-gate      {:kind :admission :outcomes #{:declared :report :required :green :red} :passing [:green]}
  :M-config    {:kind :admission :outcomes #{:carried-digest :remotely-managed :matches-install-table} :passing [:carried-digest :remotely-managed :matches-install-table]}
  :M-credential {:kind :admission :outcomes #{:declared :fresh-at-start :fresh-at-publish :expired-refused} :passing [:fresh-at-start :fresh-at-publish]}
  :M-verify    {:kind :admission :outcomes #{:pass :fail} :passing [:pass]}
  :M-record    {:kind :admission :outcomes #{:slot-open :appended} :requires-operator true :passing [:slot-open]}}}"#,
        r#"{:operation {:kind :deploy :risk-class :high}
 :fields
 {:credential-freshness {:epistemic-class :extractable :evidence-state :extracted
                         :value "rotate-check ok: token valid until 2026-12-04"}
  :gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}
  :install-digest {:epistemic-class :declarable :evidence-state :declared :value {"app.service" "sha256:c2"}}
  :attempt-id {:epistemic-class :decided :evidence-state :declared :value "c2-attempt-1"}
  :principal {:epistemic-class :observable :evidence-state :observed :value "operator-1"}
  :session-kind {:epistemic-class :observable :evidence-state :observed :value "ssh"}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
          {:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}
          {:machine :M-credential :state :fresh-at-publish :predicate :freshness
           :extracted :credential-liveness :stale-after "PT2H"}
          {:machine :M-verify :predicate :feasibility :wait :pinned-read :expect "healthz 200"
           :bounds {:max-wait "PT2M" :on-expiry :refuse}}
          {:machine :M-record :predicate :presence :field :attempt-id}]}}}"#,
        r#"{:extracted
 {:credential-liveness {:evidence-state :known :value "rotate-check ok"
                        :source "vault token lookup"
                        :observed-at "2026-12-03T20:30:00Z"}
  :live-install-table {:evidence-state :known :value {"app.service" "sha256:c2"}
                       :source "sha256sum" :observed-at "2026-12-03T20:40:00Z"}
  :pinned-read {:evidence-state :known :value "healthz 200"
                :source "curl localhost:8080/healthz" :observed-at "2026-12-03T20:41:00Z"}
  :record-registry {:evidence-state :known :value ["c2-attempt-0"]
                    :source "cat attempts.jsonl" :observed-at "2026-12-03T20:41:00Z"}}
 :machines
 {:M-gate {:state :green :evidence-state :known
           :source "gate report" :observed-at "2026-12-03T20:40:00Z"}
  :M-credential {:state :fresh-at-publish :evidence-state :known
                 :source "credential probe" :observed-at "2026-12-03T20:30:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // C3 (census F4): the set-relation qualifier — :superset-of holds when
    // the extracted install covers the declared requirement.
    push(
        "c3-relation-superset-proceeds",
        "C3 set-relation qualifier",
        // Completed to a full deploy (DISPOSITION.md row 5): the
        // required-check set demands gate/config/verify/record at :high.
        r#"{:machines
 {:M-gate   {:kind :admission :outcomes #{:declared :report :required :green :red} :passing [:green]}
  :M-config {:kind :admission :outcomes #{:carried-digest :remotely-managed :matches-install-table} :passing [:carried-digest :remotely-managed :matches-install-table]}
  :M-verify {:kind :admission :outcomes #{:pass :fail} :passing [:pass]}
  :M-record {:kind :admission :outcomes #{:slot-open :appended} :requires-operator true :passing [:slot-open]}}}"#,
        r#"{:operation {:kind :deploy :risk-class :high}
 :fields
 {:required-configs {:epistemic-class :declarable :evidence-state :declared
                     :value ["deploy/app/env.edn" "deploy/app/service.unit"]}
  :gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}
  :install-digest {:epistemic-class :declarable :evidence-state :declared :value {"app.service" "sha256:c3"}}
  :attempt-id {:epistemic-class :decided :evidence-state :declared :value "c3-attempt-1"}
  :principal {:epistemic-class :observable :evidence-state :observed :value "operator-1"}
  :session-kind {:epistemic-class :observable :evidence-state :observed :value "ssh"}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
          {:machine :M-config :state :matches-install-table :predicate :consistency
           :declared :required-configs :extracted :installed-configs
           :relation :superset-of}
          {:machine :M-verify :predicate :feasibility :wait :pinned-read :expect "healthz 200"
           :bounds {:max-wait "PT2M" :on-expiry :refuse}}
          {:machine :M-record :predicate :presence :field :attempt-id}]}}}"#,
        r#"{:extracted
 {:installed-configs {:evidence-state :known
                      :value ["deploy/app/env.edn" "deploy/app/service.unit" "deploy/app/metrics.edn"]
                      :source "sha256sum over the installed config set"
                      :observed-at "2026-12-03T20:45:00Z"}
  :live-install-table {:evidence-state :known :value {"app.service" "sha256:c3"}
                       :source "sha256sum" :observed-at "2026-12-03T20:45:00Z"}
  :pinned-read {:evidence-state :known :value "healthz 200"
                :source "curl localhost:8080/healthz" :observed-at "2026-12-03T20:46:00Z"}
  :record-registry {:evidence-state :known :value ["c3-attempt-0"]
                    :source "cat attempts.jsonl" :observed-at "2026-12-03T20:46:00Z"}}
 :machines
 {:M-gate {:state :green :evidence-state :known
           :source "gate report" :observed-at "2026-12-03T20:45:00Z"}
  :M-config {:state :matches-install-table :evidence-state :known
             :source "install-table check" :observed-at "2026-12-03T20:45:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // C4 (census F3): enforcement propagation — the declared chain is
    // exactly what the extraction shows enforcing ("a print is not a gate"
    // satisfied, so the gate proceeds). Completed to a full deploy
    // (DISPOSITION.md row 6).
    push(
        "c4-enforcement-propagation-proceeds",
        "C4 enforcement propagation",
        r#"{:machines
 {:M-gate   {:kind :admission :outcomes #{:declared :report :required :green :red} :passing [:green]}
  :M-config {:kind :admission :outcomes #{:carried-digest :remotely-managed :matches-install-table} :passing [:carried-digest :remotely-managed :matches-install-table]}
  :M-verify {:kind :admission :outcomes #{:pass :fail} :passing [:pass]}
  :M-record {:kind :admission :outcomes #{:slot-open :appended} :requires-operator true :passing [:slot-open]}}}"#,
        r#"{:operation {:kind :deploy :risk-class :high}
 :fields
 {:gate-propagation {:epistemic-class :declarable :evidence-state :declared
                     :value "lefthook pre-push runs campanas check; nonzero exit blocks the push"}
  :gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}
  :install-digest {:epistemic-class :declarable :evidence-state :declared :value {"app.service" "sha256:c4"}}
  :attempt-id {:epistemic-class :decided :evidence-state :declared :value "c4-attempt-1"}
  :principal {:epistemic-class :observable :evidence-state :observed :value "operator-1"}
  :session-kind {:epistemic-class :observable :evidence-state :observed :value "ssh"}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
          {:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}
          {:machine :M-verify :predicate :feasibility :wait :pinned-read :expect "healthz 200"
           :bounds {:max-wait "PT2M" :on-expiry :refuse}}
          {:machine :M-record :predicate :presence :field :attempt-id}
          {:machine :M-gate :state :green :predicate :enforcement
           :propagation :gate-propagation :extracted :enforcement-chain}]}}}"#,
        r#"{:extracted
 {:enforcement-chain {:evidence-state :known
                      :value "lefthook pre-push runs campanas check; nonzero exit blocks the push"
                      :source "lefthook.yml + hook log census"
                      :observed-at "2026-12-03T20:50:00Z"}
  :live-install-table {:evidence-state :known :value {"app.service" "sha256:c4"}
                       :source "sha256sum" :observed-at "2026-12-03T20:49:00Z"}
  :pinned-read {:evidence-state :known :value "healthz 200"
                :source "curl localhost:8080/healthz" :observed-at "2026-12-03T20:50:00Z"}
  :record-registry {:evidence-state :known :value ["c4-attempt-0"]
                    :source "cat attempts.jsonl" :observed-at "2026-12-03T20:50:00Z"}}
 :machines
 {:M-gate {:state :green :evidence-state :known
           :source "gate report" :observed-at "2026-12-03T20:50:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // C5 (census F6): the default-safety record — unknown evidence on a
    // required field proceeds on a complete, justified deterministic
    // default (completeness validated, truth never assumed).
    push(
        "c5-default-safety-record-proceeds",
        "C5 default-safety record",
        r#"{:machines
 {:M-restore {:kind :admission :outcomes #{:previous-release-known :restored :verified} :passing [:previous-release-known :restored :verified]}}}"#,
        r#"{:operation {:kind :rehearsal :risk-class :low}
 :fields
 {:drill-evidence {:epistemic-class :extractable :evidence-state :unknown
                   :value "none recorded"
                   :default {:value "last-known-good-release"
                             :justification {:deterministic true :documented true
                                             :reproducible true :non-destructive true
                                             :environment-independent true :risk-safe true}}}
  :attempt-id {:epistemic-class :decided :evidence-state :declared
               :value "rehearsal-2026-12-03-t5"}}
 :barriers
 {:rehearsal {:kind :locked
              :preconditions
              [{:machine :M-restore :state :verified :predicate :verification
                :field :drill-evidence :not :stale}]}}}"#,
        r#"{:extracted {}
 :machines
 {:M-restore {:state :verified :evidence-state :known
              :source "rehearsal target probe" :observed-at "2026-12-03T20:58:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // C6: declared-empty machines refuse loudly when REFERENCED — the
    // honest complement is a declaration that touches none of them and
    // must proceed.
    push(
        "c6-declared-empty-untouched-proceeds",
        "C6 declared-empty machines",
        r#"{:machines
 {:M-gate {:kind :admission :outcomes #{:declared :report :required :green :red} :passing [:green]}
  :M-trust {:kind :admission :outcomes #{} :declared-empty true}
  :M-target {:kind :admission :outcomes #{} :declared-empty true}}}"#,
        r#"{:operation {:kind :deploy :risk-class :low}
 :fields
 {:gate-set {:epistemic-class :declarable :evidence-state :declared
             :value [:test-suite :lint-suite]}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}}}"#,
        r#"{:extracted {}
 :machines
 {:M-gate {:state :green :evidence-state :known
           :source "gate report" :observed-at "2026-12-03T20:52:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // Default-safety safe-default case, authorization shape: unknown
    // principal identity proceeding on a complete default record (inv-10
    // still gets an identifier, never a flag).
    // Completed to a full deploy (DISPOSITION.md row 9) — the construct
    // under test (unknown identifiers proceeding on justified defaults)
    // is unchanged.
    push(
        "default-safety-authz-identifiers-proceeds",
        "default-safety safe-default",
        r#"{:machines
 {:M-gate   {:kind :admission :outcomes #{:declared :report :required :green :red} :passing [:green]}
  :M-config {:kind :admission :outcomes #{:carried-digest :remotely-managed :matches-install-table} :passing [:carried-digest :remotely-managed :matches-install-table]}
  :M-verify {:kind :admission :outcomes #{:pass :fail} :passing [:pass]}
  :M-record {:kind :admission :outcomes #{:slot-open :appended} :requires-operator true :passing [:slot-open]}}}"#,
        r#"{:operation {:kind :deploy :risk-class :high}
 :fields
 {:principal {:epistemic-class :observable :evidence-state :unknown
              :default {:value "sasha"
                        :justification {:deterministic true :documented true
                                        :reproducible true :non-destructive true
                                        :environment-independent true :risk-safe true}}}
  :session-kind {:epistemic-class :observable :evidence-state :unknown
                 :default {:value "operator-ssh-session"
                           :justification {:deterministic true :documented true
                                           :reproducible true :non-destructive true
                                           :environment-independent true :risk-safe true}}}
  :gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}
  :install-digest {:epistemic-class :declarable :evidence-state :declared :value {"app.service" "sha256:ds"}}
  :attempt-id {:epistemic-class :decided :evidence-state :declared :value "ds-attempt-1"}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-gate :state :green :predicate :authorization
           :principal :principal :session-kind :session-kind}
          {:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
          {:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}
          {:machine :M-verify :predicate :feasibility :wait :pinned-read :expect "healthz 200"
           :bounds {:max-wait "PT2M" :on-expiry :refuse}}
          {:machine :M-record :predicate :presence :field :attempt-id}]}}}"#,
        r#"{:extracted
 {:live-install-table {:evidence-state :known :value {"app.service" "sha256:ds"}
                       :source "sha256sum" :observed-at "2026-12-03T20:52:00Z"}
  :pinned-read {:evidence-state :known :value "healthz 200"
                :source "curl localhost:8080/healthz" :observed-at "2026-12-03T20:52:00Z"}
  :record-registry {:evidence-state :known :value ["ds-attempt-0"]
                    :source "cat attempts.jsonl" :observed-at "2026-12-03T20:52:00Z"}}
 :machines
 {:M-gate {:state :green :evidence-state :known
           :source "gate report" :observed-at "2026-12-03T20:52:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // The locked proceed shape: the normative four-precondition flip (gate,
    // digest consistency, bounded read, record slot) all satisfied.
    push(
        "locked-flip-proceeds",
        "locked proceed shape",
        // DISPOSITION.md row 10: M-record inherits the canonical
        // :requires-operator flag — the declaration gains the operator
        // identity fields (R6) and the feasibility read gains :expect.
        r#"{:machines
 {:M-gate {:kind :admission :outcomes #{:declared :report :required :green :red} :passing [:green]}
  :M-config {:kind :admission :outcomes #{:carried-digest :remotely-managed :matches-install-table} :passing [:carried-digest :remotely-managed :matches-install-table]}
  :M-verify {:kind :admission :outcomes #{:pass :fail} :passing [:pass]}
  :M-record {:kind :admission :outcomes #{:slot-open :appended} :requires-operator true :passing [:slot-open]}}}"#,
        r#"{:operation {:kind :deploy :risk-class :high}
 :fields
 {:gate-set {:epistemic-class :declarable :evidence-state :declared
             :value [:test-suite]}
  :install-digest {:epistemic-class :declarable :evidence-state :declared
                   :value {"deploy/systemd/app.service" "sha256:abc"}}
  :attempt-id {:epistemic-class :decided :evidence-state :declared
               :value "deploy-2026-12-03-t7"}
  :principal {:epistemic-class :observable :evidence-state :observed :value "operator-1"}
  :session-kind {:epistemic-class :observable :evidence-state :observed :value "ssh"}}
 :barriers
 {:flip {:kind :locked
         :preconditions
         [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
          {:machine :M-config :predicate :consistency
           :declared :install-digest :extracted :live-install-table}
          {:machine :M-verify :predicate :feasibility
           :wait :pinned-healthz-read :expect "healthz 200"
           :bounds {:max-wait "PT2M" :on-expiry :refuse}}
          {:machine :M-record :predicate :presence :field :attempt-id}]}}}"#,
        r#"{:extracted
 {:live-install-table {:evidence-state :known
                       :value {"deploy/systemd/app.service" "sha256:abc"}
                       :source "sudo sha256sum /etc/systemd/system/app.service on the live host"
                       :observed-at "2026-12-03T20:40:00Z"}
  :pinned-healthz-read {:evidence-state :known :value "healthz 200"
                        :source "curl localhost:8080/healthz"
                        :observed-at "2026-12-03T20:41:00Z"}
  :record-registry {:evidence-state :known :value ["deploy-2026-12-02-t3"]
                    :source "cat /var/lib/app/attempts.jsonl"
                    :observed-at "2026-12-03T20:41:00Z"}}
 :machines
 {:M-gate {:state :green :evidence-state :known
           :source "gate report" :observed-at "2026-12-03T20:40:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    // The unlockable proceed shape: post-join re-verification + the
    // pre-declared rollback path (inv-12's requirements satisfied), the
    // co-participant state observed (inv-1's unlocked clause).
    // DISPOSITION.md row 11: the unlockable construct is unchanged; the
    // declaration gains a :preflight locked barrier carrying the required
    // checks and the digest's bundle surface (verification compares the
    // bundle's drill evidence).
    push(
        "unlockable-join-proceeds",
        "unlockable proceed shape",
        r#"{:machines
 {:M-gate {:kind :admission :outcomes #{:declared :report :required :green :red} :passing [:green]}
  :M-config {:kind :admission :outcomes #{:carried-digest :remotely-managed :matches-install-table} :passing [:carried-digest :remotely-managed :matches-install-table]}
  :M-flip {:kind :admission :outcomes #{:never-live :staged-first :base-verified :flipped :noop} :passing [:never-live :staged-first :base-verified]}
  :M-verify {:kind :admission :outcomes #{:pass :fail} :passing [:pass]}
  :M-record {:kind :admission :outcomes #{:slot-open :appended} :requires-operator true :passing [:slot-open]}
  :M-restore {:kind :admission :outcomes #{:previous-release-known :restored :verified} :passing [:previous-release-known :restored :verified]}}}"#,
        r#"{:operation {:kind :deploy :risk-class :high}
 :fields
 {:post-join-digest {:epistemic-class :extractable :evidence-state :verified
                     :value "sha256:def matches the flipped artifact"}
  :rollback-plan {:epistemic-class :declarable :evidence-state :declared
                  :value "repoint symlink to previous release and restart"}
  :gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}
  :install-digest {:epistemic-class :declarable :evidence-state :declared :value {"app.service" "sha256:uj"}}
  :attempt-id {:epistemic-class :decided :evidence-state :declared :value "uj-attempt-1"}
  :principal {:epistemic-class :observable :evidence-state :observed :value "operator-1"}
  :session-kind {:epistemic-class :observable :evidence-state :observed :value "ssh"}}
 :barriers
 {:preflight {:kind :locked
              :preconditions
              [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
               {:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}
               {:machine :M-record :predicate :presence :field :attempt-id}]}
  :flip {:kind :unlockable
         :preconditions
         [{:machine :M-flip :state :base-verified :predicate :presence :field :rollback-plan}
          {:machine :M-verify :predicate :verification
           :field :post-join-digest :not :stale}]}}}"#,
        r#"{:extracted
 {:live-install-table {:evidence-state :known :value {"app.service" "sha256:uj"}
                       :source "sha256sum" :observed-at "2026-12-03T20:46:00Z"}
  :record-registry {:evidence-state :known :value ["uj-attempt-0"]
                    :source "cat attempts.jsonl" :observed-at "2026-12-03T20:46:00Z"}
  :post-join-digest {:evidence-state :known :value "sha256:def matches the flipped artifact"
                     :source "sha256sum on the flipped artifact" :observed-at "2026-12-03T20:47:00Z"}}
 :machines
 {:M-gate {:state :green :evidence-state :known
           :source "gate report" :observed-at "2026-12-03T20:46:00Z"}
  :M-flip {:state :base-verified :evidence-state :known
           :source "readlink on the live symlink" :observed-at "2026-12-03T20:47:00Z"}}
 :reference-time "2026-12-03T21:00:00Z"}"#,
    );

    cases
}

/// The full independent corpus as a report struct: 2 adoption + 9 authored
/// SHOULD-PROCEED cases, 2 adoption SHOULD-REFUSE pairs (honest refusals,
/// excluded from the denominator), and the self-extraction diff over the
/// two adoption trees.
fn full_report() -> FalseRefusalReport {
    let mut cases = Vec::new();
    for (name, origin, expectation, table, decl, bundle) in
        adoption_cases().into_iter().chain(authored_cases())
    {
        cases.push(run_case(&name, origin, expectation, &table, &decl, &bundle));
    }
    let bogart = disk(&format!("{BOGART}/declaration.edn"));
    let bogart_bundle = disk(&format!("{BOGART}/bundle.edn"));
    let runbook = disk(&format!("{VANDALEY}/runbook.edn"));
    let e3_bundle = disk(&format!("{VANDALEY}/bundle-e3.edn"));
    let mut self_extraction = self_extraction_diff("bogart/live-release", &bogart, &bogart_bundle);
    self_extraction.extend(self_extraction_diff("vandelay/runbook", &runbook, &e3_bundle));
    FalseRefusalReport { cases, self_extraction }
}

#[test]
/// Corpus composition is asserted (the measurement must actually cover the
/// declared corpus); outcomes on SHOULD-PROCEED cases are NOT — the rate is
/// data, printed below and carried in the struct.
fn false_refusal_rate_is_reported_not_asserted() {
    let report = full_report();

    assert_eq!(report.should_proceed_total(), 11, "2 adoption + 9 authored should-proceed cases");
    assert_eq!(report.should_refuse_total(), 2, "the D1 and E1 pairs expect refuse");
    assert_eq!(report.cases.len(), 13);
    let rate = report.false_refusal_rate();
    assert!((0.0..=1.0).contains(&rate), "rate is a rate: {rate}");

    println!("{}", report.summary());
    for case in &report.cases {
        println!("  case {:?} origin={:?} expect={:?} outcome={:?}", case.name, case.origin, case.expectation, case.outcome);
    }
    for finding in &report.self_extraction {
        println!("  self-extraction {:?}: self_extractable={} — {}", finding.case, finding.self_extractable, finding.note);
    }

    // The honest refusals (D1/E1) are asserted: a should-refuse that
    // proceeds is the B6-symmetric defect, equally worth knowing.
    for case in &report.cases {
        if case.expectation == Expectation::Refuse {
            assert!(
                matches!(case.outcome, campanas_checker::liveness::Outcome::Refused { .. }),
                "adoption pair {:?} should refuse, got {:?}",
                case.name,
                case.outcome
            );
        }
    }
}

#[test]
fn self_extraction_diff_classifies_adoption_surfaces() {
    let report = full_report();
    let bogart_findings: Vec<_> = report.self_extraction.iter().filter(|f| f.case == "bogart/live-release").collect();
    let runbook_findings: Vec<_> = report.self_extraction.iter().filter(|f| f.case == "vandelay/runbook").collect();

    assert!(
        !bogart_findings.is_empty(),
        "bogart's declaration consumes bundle surfaces; the diff must name them"
    );
    assert!(
        bogart_findings.iter().all(|f| !f.self_extractable),
        "every bogart surface reads the live host (ssh/sudo/cat sources): {bogart_findings:?}"
    );
    assert!(
        runbook_findings.iter().any(|f| f.self_extractable),
        "vandelay's doc-probe is repo-local: both sides of its consistency check re-derive offline: {runbook_findings:?}"
    );
    for f in &report.self_extraction {
        println!("self-extraction {:?}: surface={:?} self_extractable={} — {}", f.case, f.surface, f.self_extractable, f.note);
    }
}

#[test]
fn compare_spine_still_agrees_with_liveness_runner() {
    // Cross-check one authored case directly through the P1-compatible
    // view: the liveness runner must not diverge from the checker core.
    let (_, _, _, table, decl, bundle) = authored_cases().remove(7); // locked-flip-proceeds
    let t = validate_table(&table).expect("table validates");
    check_comparisons(&decl, &t, &bundle, bundle.get("reference-time").and_then(|v| v.as_str())).expect("locked flip proceeds through the core view");
}
