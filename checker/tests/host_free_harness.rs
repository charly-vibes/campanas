//! Host-free harness (campanas-hqy): every refusal fires end-to-end through
//! the REAL binary (`CARGO_BIN_EXE_campanas`) without touching the host.
//!
//! Purpose: prove refusal-before-mutation as an observable property, not a
//! purity slogan. Each test plants a stub `systemctl` executable first on
//! PATH, logging every invocation to a file in the test's temp tree; after
//! every checker run the log must be EMPTY — the checker read three EDN
//! files and printed a verdict, nothing else. Fixtures reuse the green
//! vocabulary of barrier_red_first.rs / compare_red_first.rs / cli_red_first.rs
//! (design §Red→green fixture pairs is the invariant index; §CLI contract
//! the exit/stdout/stderr shapes asserted here).
//!
//! Responsibilities: one refuse case per invariant inv-1..inv-14, the
//! inv-15 probe (secret-free payload; R2 absorbed — the refusal carries
//! its own invariant id), the inv-16 refuse case (R8 constraint block —
//! the CLI surface that did not exist before P3), the default-safety pair
//! (§Core verdict contract), and one proceed fixture per barrier kind
//! (locked, unlockable) asserting the record event.
//!
//! Rationale: the touchpoints contract is exit-code propagation across the
//! process boundary (§CLI contract), so the harness must exercise the
//! binary, not the library — and it must watch the boundary the checker
//! is supposed to never cross.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Per-test temp tree: unique under temp_dir, removed at the end of the
/// test (best-effort — a panicked test leaves it behind, named for triage).
struct Harness {
    dir: PathBuf,
    log: PathBuf,
    path_env: String,
}

impl Harness {
    fn new(test: &str) -> Harness {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "campanas-hqy-{}-{}-{}",
            test,
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp tree");

        // Stub systemctl: first on PATH, logs every invocation, never fails.
        let bin = dir.join("bin");
        fs::create_dir_all(&bin).expect("stub bin dir");
        let stub = bin.join("systemctl");
        fs::write(&stub, "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CAMPANAS_HQY_LOG\"\nexit 0\n")
            .expect("write systemctl stub");
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).expect("stub executable");

        let log = dir.join("systemctl.log");
        let path_env = format!(
            "{}:{}",
            bin.to_str().expect("utf-8 temp path"),
            std::env::var("PATH").unwrap_or_default()
        );
        Harness { dir, log, path_env }
    }

    fn write(&self, name: &str, content: &str) -> String {
        let p = self.dir.join(name);
        fs::write(&p, content).expect("write fixture");
        p.to_str().expect("utf-8 fixture path").to_owned()
    }

    /// One real-binary invocation with the stub first on PATH.
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_campanas"))
            .args(args)
            .env("PATH", &self.path_env)
            .env("CAMPANAS_HQY_LOG", &self.log)
            .output()
            .expect("binary runs");
        (
            out.status.code().expect("exit code"),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// The mutation proof: the stub never ran — its log was never created
    /// (or, defensively, holds nothing). Checked after EVERY run.
    fn assert_no_mutation(&self, what: &str) {
        if self.log.exists() {
            let logged = fs::read_to_string(&self.log).expect("read stub log");
            assert!(
                logged.is_empty(),
                "{what}: the host was touched, systemctl was invoked: {logged:?}"
            );
        }
    }

    /// Refusal contract (§CLI contract + §Core verdict contract): exit 1;
    /// stdout verdict EDN carrying first-unmet-machine, invariant id,
    /// predicate class, evidence state, record event; stderr exactly one
    /// line naming machine + invariant + what-was-compared; host untouched.
    // Test helper: every argument is a distinct assertion input; a params
    // struct would obscure the per-invariant call sites.
    #[allow(clippy::too_many_arguments)]
    fn refuse(
        &self,
        args: &[&str],
        first_unmet_machine: &str,
        invariant_id: &str,
        class: &str,
        evidence: &str,
        stderr_contains: &[&str],
        what: &str,
    ) {
        let (code, stdout, stderr) = self.run(args);
        assert_eq!(code, 1, "{what}: refuse exits 1 (stderr: {stderr:?})");
        let line = stdout.trim_end();
        assert!(
            line.starts_with(&format!("(refuse {{:first-unmet-machine {first_unmet_machine}")),
            "{what}: stdout carries the refuse verdict naming {first_unmet_machine}: {line}"
        );
        assert!(
            line.contains(&format!(":invariant-id \"{invariant_id}\"")),
            "{what}: stdout names invariant {invariant_id}: {line}"
        );
        assert!(
            line.contains(&format!(":predicate-class :{class}")),
            "{what}: stdout names the predicate class :{class}: {line}"
        );
        assert!(
            line.contains(&format!(":evidence-state :{evidence}")),
            "{what}: stdout names the evidence state :{evidence}: {line}"
        );
        assert!(line.contains(":record-event {"), "{what}: refusals are records too (inv-8): {line}");
        assert_eq!(
            stderr.lines().count(),
            1,
            "{what}: exactly one stderr line: {stderr:?}"
        );
        for bit in stderr_contains {
            assert!(stderr.contains(bit), "{what}: stderr must name {bit:?}: {stderr:?}");
        }
        self.assert_no_mutation(what);
    }

    /// Proceed contract: exit 0; stdout `(proceed {:record-event …})` with
    /// the attempt payload; silent stderr; host untouched.
    fn proceed(&self, args: &[&str], attempt: Option<&str>, what: &str) {
        let (code, stdout, stderr) = self.run(args);
        assert_eq!(code, 0, "{what}: proceed exits 0 (stderr: {stderr:?})");
        let line = stdout.trim_end();
        assert!(
            line.starts_with("(proceed {:record-event "),
            "{what}: stdout carries the proceed verdict: {line}"
        );
        match attempt {
            Some(a) => assert!(
                line.contains(&format!(":attempt \"{a}\"")),
                "{what}: record event names the attempt: {line}"
            ),
            None => assert!(
                line.contains(":attempt nil"),
                "{what}: attempt-less declaration records :attempt nil: {line}"
            ),
        }
        assert!(
            line.contains(":operation {:kind :deploy :risk-class :low}"),
            "{what}: record event carries the operation: {line}"
        );
        assert!(stderr.is_empty(), "{what}: proceed writes nothing to stderr: {stderr:?}");
        self.assert_no_mutation(what);
    }

    fn cleanup(self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn check_args(table: &str, decl: &str, bundle: &str) -> Vec<String> {
    vec![
        "check".into(),
        "--table".into(),
        table.into(),
        "--declaration".into(),
        decl.into(),
        "--extraction".into(),
        bundle.into(),
        // dl0.1: the harness caller time — the fixtures' declared reference
        // moment (2026-12-03T12:00:00Z); production derives it from its own
        // clock at call time, outside the checker's purity boundary.
        "--reference-time".into(),
        "2026-12-03T12:00:00Z".into(),
    ]
}

// --- fixtures (the green vocabulary of barrier_red_first.rs) -------------------

const TABLE: &str = "{:machines {
    :M-gate     {:kind :admission :outcomes #{:refused :green :red} :passing [:green]}
    :M-config   {:kind :admission :outcomes #{:refused :matched :mismatched} :passing [:matched]}
    :M-flip     {:kind :admission :outcomes #{:never-live :staged-first :base-verified :flipped :noop} :passing [:never-live :staged-first :base-verified]}
    :M-install  {:kind :admission :outcomes #{:staged :installed :activated} :requires-constraints true :passing [:staged :installed :activated]}
    :M-record   {:kind :admission :outcomes #{:refused :slot-open :appended} :requires-operator true :passing [:slot-open]}
    :M-restore  {:kind :admission :outcomes #{:previous-release-known :restored :verified} :passing [:previous-release-known :restored :verified]}
    :M-docs     {:kind :admission :outcomes #{:generated-from-probe :stale-detected} :passing [:generated-from-probe]}}}";

/// Shared field block: values deliberately distinct so mismatches are
/// visible per test (verbatim semantics of barrier_red_first.rs FIELDS).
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

fn decl(kind: &str, fields: &str, barriers: &str) -> String {
    // :risk-class :low — per-precondition isolation (see
    // checker/tests/DISPOSITION.md; the required-check set is pinned in
    // verdict_cases + liveness, not here).
    format!(
        "{{:operation {{:kind :{kind} :risk-class :low}}
          :fields {{{fields}}}
          :barriers {{{barriers}}}}}"
    )
}

fn locked(pre: &str) -> String {
    format!(":flip {{:kind :locked :preconditions [{pre}]}}")
}

fn machine_entry(state: &str, evidence: &str) -> String {
    format!("{{:state {state} :evidence-state {evidence} :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}")
}

fn bundle(extracted: &str, machines: &str) -> String {
    format!(
        "{{:extracted {{{extracted}}}
          :machines {{{machines}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}"
    )
}

fn all_machines_green() -> String {
    format!(
        ":M-gate {} :M-config {} :M-flip {} :M-record {} :M-restore {}",
        machine_entry(":green", ":known"),
        machine_entry(":matched", ":known"),
        machine_entry(":base-verified", ":known"),
        machine_entry(":slot-open", ":known"),
        machine_entry(":previous-release-known", ":known"),
    )
}

/// The everything-agrees bundle: surfaces matching the shared fields.
fn good_bundle() -> String {
    // dl0.8: verification reads the bundle's drill surface — the baseline
    // carries :post-join-digest matching the shared field's declared value.
    bundle(
        r#":live-install-table {:evidence-state :known :value "sha256:decl" :source "p" :observed-at "2026-12-03T11:00:00Z"}
          :live-gate-table     {:evidence-state :known :value #{:test-suite} :source "p" :observed-at "2026-12-03T11:00:00Z"}
          :record-registry     {:evidence-state :known :value #{}
                                :source "attempts.edn" :observed-at "2026-12-03T11:00:00Z"}
          :enforcement-chain   {:evidence-state :known :value "exec-hook" :source "hooks" :observed-at "2026-12-03T11:00:00Z"}
          :credential-liveness {:evidence-state :known :value "live" :source "vault" :observed-at "2026-12-03T11:30:00Z"}
          :post-join-digest    {:evidence-state :known :value "sha256:joined" :source "post-join hash" :observed-at "2026-12-03T11:00:00Z"}
          :drill-evidence      {:evidence-state :known :value "drill-2026-12-01" :source "restore drill log" :observed-at "2026-12-03T11:00:00Z"}"#,
        &all_machines_green(),
    )
}

// --- inv-1: refusal before mutation (Enforcement, unlockable co-participant) ----

#[test]
fn inv1_unlockable_coparticipant_state_miss_refuses_before_mutation() {
    let h = Harness::new("inv1");
    // The join companions satisfy the schema; evaluation hits the state
    // precondition FIRST (declared order) — the observed :red contradicts
    // the required :green under an :unlockable barrier → inv-1.
    let decl = decl(
        "deploy",
        FIELDS,
        ":flip {:kind :unlockable :preconditions [
            {:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}
            {:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}
            {:machine :M-config :predicate :presence :field :rollback-path}]}",
    );
    let b = bundle("", &format!(":M-gate {} :M-config {} :M-flip {} :M-record {} :M-restore {}",
        machine_entry(":red", ":known"),
        machine_entry(":matched", ":known"),
        machine_entry(":base-verified", ":known"),
        machine_entry(":slot-open", ":known"),
        machine_entry(":previous-release-known", ":known")));
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-gate", "inv-1", "enforcement", "contradicted", &["inv-1", "M-gate"], "inv-1");
    h.cleanup();
}

// --- inv-2: check under lock (Consistency, lock-held state miss) ----------------

#[test]
fn inv2_locked_state_miss_refuses_before_mutation() {
    let h = Harness::new("inv2");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"),
    );
    let b = bundle("", &format!(":M-gate {}", machine_entry(":red", ":known")));
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-gate", "inv-2", "consistency", "contradicted", &["inv-2", "M-gate"], "inv-2");
    h.cleanup();
}

// --- inv-3: closed outcome taxonomy (Presence, schema-level) ---------------------

/// Schema-origin refusal: no barrier machine yet (nil), invariant "schema".
#[test]
fn inv3_state_outside_outcome_taxonomy_refuses_at_schema() {
    let h = Harness::new("inv3");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-gate :state :blue :predicate :non-empty-set :field :gate-set}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, "nil", "schema", "presence", "unknown", &[":blue", "M-gate"], "inv-3");
    h.cleanup();
}

// --- inv-4: bounds on every wait (Freshness/Feasibility — unevidenced read) ------

#[test]
fn inv4_unevidenced_bounded_read_refuses_before_mutation() {
    let h = Harness::new("inv4");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-gate :state :green :predicate :feasibility :wait :pinned-healthz-read :expect \"healthz 200\" :bounds {:max-wait \"PT2M\" :on-expiry :refuse}}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-gate", "inv-4", "feasibility", "unknown", &["inv-4", "M-gate", "pinned-healthz-read"], "inv-4");
    h.cleanup();
}

// --- inv-5: identity travels with artifact (Consistency, str mismatch) -----------

#[test]
fn inv5_digest_mismatch_refuses_before_mutation() {
    let h = Harness::new("inv5");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-config :state :matched :predicate :consistency :declared :install-digest :extracted :live-install-table}"),
    );
    let b = bundle(
        r#":live-install-table {:evidence-state :known :value "sha256:other" :source "p" :observed-at "2026-12-03T11:00:00Z"}"#,
        &format!(":M-config {}", machine_entry(":matched", ":known")),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-config", "inv-5", "consistency", "contradicted", &["inv-5", "M-config", "sha256:decl", "sha256:other"], "inv-5");
    h.cleanup();
}

// --- inv-6: declaration == extraction (Consistency, set mismatch) ----------------

#[test]
fn inv6_gate_set_mismatch_refuses_before_mutation() {
    let h = Harness::new("inv6");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-config :state :matched :predicate :consistency :declared :gate-set :extracted :live-gate-table}"),
    );
    let b = bundle(
        r#":live-gate-table {:evidence-state :known :value #{:canary-read} :source "p" :observed-at "2026-12-03T11:00:00Z"}"#,
        &format!(":M-config {}", machine_entry(":matched", ":known")),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-config", "inv-6", "consistency", "contradicted", &["inv-6", "M-config"], "inv-6");
    h.cleanup();
}

// --- inv-7: restore verified not declared (Verification, locked, stale) ----------

#[test]
fn inv7_stale_drill_evidence_refuses_before_mutation() {
    let h = Harness::new("inv7");
    let decl = decl(
        "deploy",
        &FIELDS.replace(
            "evidence-state :verified  :value \"drill-2026-12-01\"",
            "evidence-state :stale  :value \"drill-2026-12-01\"",
        ),
        &locked("{:machine :M-restore :state :previous-release-known :predicate :verification :field :drill-evidence :not :stale}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-restore", "inv-7", "verification", "stale", &["inv-7", "M-restore", "drill-evidence"], "inv-7");
    h.cleanup();
}

// --- inv-8: one record per attempt (Presence, closed slot) ------------------------

#[test]
fn inv8_duplicate_attempt_id_refuses_before_mutation() {
    let h = Harness::new("inv8");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-record :state :slot-open :predicate :presence :field :attempt-id}"),
    );
    let b = bundle(
        r#":record-registry {:evidence-state :known :value #{"attempt-2026-12-03-a"} :source "attempts.edn" :observed-at "2026-12-03T11:00:00Z"}"#,
        &format!(":M-record {}", machine_entry(":slot-open", ":known")),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-record", "inv-8", "presence", "contradicted", &["inv-8", "M-record", "attempt-2026-12-03-a"], "inv-8");
    h.cleanup();
}

// --- inv-9: first deploy first-class (Presence, bootstrap post-live) --------------

#[test]
fn inv9_bootstrap_post_live_state_refuses_before_mutation() {
    // State family (campanas-4y0): :flipped is not a passing state of M-flip,
    // so the schema refusal (inv-3, no machine — it is a table/declaration
    // shape defect) fires before inv-9's compare-time check could. The
    // refusal happens; the layer moved (DISPOSITION.md, harness suite).
    let h = Harness::new("inv9");
    let decl = decl(
        "bootstrap",
        FIELDS,
        &locked("{:machine :M-flip :state :flipped :predicate :non-empty-set :field :gate-set}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, "nil", "schema", "presence", "unknown", &["not a passing state of M-flip", ":flipped"], "inv-9 via inv-3");
    h.cleanup();
}

// --- inv-10: authorization is an identifier (Authorization, empty principal) ------

#[test]
fn inv10_empty_principal_refuses_before_mutation() {
    let h = Harness::new("inv10");
    let decl = decl(
        "deploy",
        &FIELDS.replace(":value \"op-sasha\"", ":value \"\""),
        &locked("{:machine :M-gate :state :green :predicate :authorization :principal :principal :session-kind :session-kind}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-gate", "inv-10", "authorization", "declared", &["inv-10", "M-gate", "principal"], "inv-10");
    h.cleanup();
}

// --- inv-11: enforcement extracted and diffed (Enforcement+Verification, D1) ------

#[test]
fn inv11_ran_but_did_not_enforce_refuses_before_mutation() {
    let h = Harness::new("inv11");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-flip :state :base-verified :predicate :enforcement :propagation :flip-mechanism :extracted :enforcement-chain}"),
    );
    // the executor swallows the gate's verdict: a print, not the declared exec-hook
    let b = bundle(
        r#":enforcement-chain {:evidence-state :known :value "post-commit-print" :source "hooks" :observed-at "2026-12-03T11:00:00Z"}"#,
        &format!(":M-flip {}", machine_entry(":base-verified", ":known")),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-flip", "inv-11", "enforcement", "contradicted", &["inv-11", "M-flip", "exec-hook", "post-commit-print"], "inv-11");
    h.cleanup();
}

// --- inv-12: unlockable joins re-verify (Verification, unlockable, stale) ---------

#[test]
fn inv12_unlockable_join_stale_reverification_refuses_before_mutation() {
    let h = Harness::new("inv12");
    let decl = decl(
        "deploy",
        &FIELDS.replace(
            "evidence-state :verified  :value \"sha256:joined\"",
            "evidence-state :stale  :value \"sha256:joined\"",
        ),
        ":flip {:kind :unlockable :preconditions [
            {:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}
            {:machine :M-config :predicate :presence :field :rollback-path}]}",
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-restore", "inv-12", "verification", "stale", &["inv-12", "M-restore", "post-join-digest"], "inv-12");
    h.cleanup();
}

// --- inv-13: empty destructive scope refuses (Non-emptiness) ----------------------

/// P3 attribution fix: the checker's empty-scope refusal carries its own
/// invariant id "inv-13" (was mislabeled "schema" while the detail line
/// carried the attribution).
#[test]
fn inv13_empty_declared_scope_refuses_before_mutation() {
    let h = Harness::new("inv13");
    let decl = decl(
        "deploy",
        &FIELDS.replace(":value #{:test-suite}", ":value #{}"),
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-gate", "inv-13", "non-empty-set", "declared", &["inv-13", "M-gate", "gate-set"], "inv-13");
    h.cleanup();
}

// --- inv-14: credentials re-validate at use (Freshness, derived staleness) --------

#[test]
fn inv14_stale_credentials_refuses_before_mutation() {
    let h = Harness::new("inv14");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-restore :state :previous-release-known :predicate :freshness :extracted :credential-liveness :stale-after \"PT30M\"}"),
    );
    // observed 10:00, reference 12:00, window PT30M → 2h old, stale
    let b = bundle(
        r#":credential-liveness {:evidence-state :known :value "live" :source "vault" :observed-at "2026-12-03T10:00:00Z"}"#,
        &format!(":M-restore {}", machine_entry(":previous-release-known", ":known")),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-restore", "inv-14", "freshness", "stale", &["inv-14", "M-restore", "PT30M"], "inv-14");
    h.cleanup();
}

// --- inv-15 probe (R2, absorbed P3): secret-free payload ---------------------------
//
// The probe fixture's expression is unchanged — :mutually-exclusive
// consistency between the published payload and the live capture — but the
// refusal now carries the probe's OWN invariant id: the relation IS the R2
// shape (secret material and the published artifact never co-occur), so
// its violations attribute inv-15, not the shape-derived inv-6.

#[test]
fn inv15_probe_secret_free_payload_overlap_refuses() {
    let h = Harness::new("inv15");
    let fields = ":published-artifact {:epistemic-class :declarable :evidence-state :declared :value #{:release-notes}}";
    let decl = decl(
        "deploy",
        fields,
        &locked("{:machine :M-config :state :matched :predicate :consistency :relation :mutually-exclusive :declared :published-artifact :extracted :live-artifact-symbols}"),
    );
    let b = bundle(
        r#":live-artifact-symbols {:evidence-state :known :value #{:release-notes :SECRET_KEY} :source "p" :observed-at "2026-12-03T11:00:00Z"}"#,
        &format!(":M-config {}", machine_entry(":matched", ":known")),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &b));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-config", "inv-15", "consistency", "contradicted", &["inv-15", "mutually-exclusive", "M-config", "release-notes"], "inv-15 probe");
    h.cleanup();
}

// --- inv-16 (R8, absorbed P3): the constraint block end-to-end ----------------------
//
// The CLI surface that did not exist before P3 (hqy finding): gating
// :M-install (the canonical table's :requires-constraints machine — the
// mutating transition over the resource surface) without a declared
// :runtime-constraints block passes the schema (the block is an
// invariant-level rule, not a shape rule) and refuses at dispatch with its
// own invariant id, before any mutation — the stub log stays empty.

#[test]
fn inv16_missing_constraint_block_refuses_before_mutation() {
    let h = Harness::new("inv16");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-install :state :installed :predicate :non-empty-set :field :gate-set}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    // The constraint check runs before the state clause, so the refusal
    // fires even though the bundle observes no M-install state at all.
    h.refuse(&args, ":M-install", "inv-16", "presence", "declared", &["inv-16", "M-install", "runtime-constraints", "unbounded"], "inv-16");
    h.cleanup();
}

// --- default-safety pair (§Core verdict contract) -----------------------------------
//
// Unknown evidence on a required field with a complete, safe implicit
// default proceeds; the SAME field with the default record missing — the
// failure-open direction — refuses (inv-7; compare.rs: "unknown evidence on
// a required field refuses").

#[test]
fn default_safety_unknown_with_safe_default_proceeds_without_default_refuses() {
    let h = Harness::new("defaultsafety");
    let fields_default = r#"
    :gate-set   {:epistemic-class :declarable  :evidence-state :declared  :value #{:test-suite}}
    :drill-evidence {:epistemic-class :extractable :evidence-state :unknown
                     :default {:value "drill-last-quarter"
                               :justification {:deterministic true :documented true :reproducible true
                                               :non-destructive true :environment-independent true :risk-safe true}}}"#;
    let fields_open = r#"
    :gate-set   {:epistemic-class :declarable  :evidence-state :declared  :value #{:test-suite}}
    :drill-evidence {:epistemic-class :extractable :evidence-state :unknown}"#;
    let barrier = locked("{:machine :M-restore :state :previous-release-known :predicate :verification :field :drill-evidence :not :stale}");
    let table = h.write("t.edn", TABLE);

    let proceed_decl = decl("deploy", fields_default, &barrier);
    let args = check_args(&table, &h.write("d-proceed.edn", &proceed_decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.proceed(&args, None, "default-safety proceed half");

    let refuse_decl = decl("deploy", fields_open, &barrier);
    let args = check_args(&table, &h.write("d-refuse.edn", &refuse_decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.refuse(&args, ":M-restore", "inv-7", "verification", "unknown", &["inv-7", "M-restore", "drill-evidence"], "default-safety refuse half");
    h.cleanup();
}

// --- proceed fixtures: one per barrier kind (§Red→green fixture pairs) --------------

#[test]
fn proceed_locked_barrier_records_and_never_mutates() {
    let h = Harness::new("proceed-locked");
    let decl = decl(
        "deploy",
        FIELDS,
        &locked("{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}"),
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.proceed(&args, Some("attempt-2026-12-03-a"), "locked proceed");
    h.cleanup();
}

#[test]
fn proceed_unlockable_barrier_records_and_never_mutates() {
    let h = Harness::new("proceed-unlockable");
    let decl = decl(
        "deploy",
        FIELDS,
        ":flip {:kind :unlockable :preconditions [
            {:machine :M-restore :predicate :verification :field :post-join-digest :not :stale}
            {:machine :M-config :predicate :presence :field :rollback-path}]}",
    );
    let args = check_args(&h.write("t.edn", TABLE), &h.write("d.edn", &decl), &h.write("b.edn", &good_bundle()));
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    h.proceed(&args, Some("attempt-2026-12-03-a"), "unlockable proceed");
    h.cleanup();
}
