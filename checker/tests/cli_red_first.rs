//! P2 CLI contract red-first (design §CLI contract): `campanas check
//! [--table <path>] --declaration <path> [--extraction <path>]`.
//!
//! - Exit 0 = proceed, 1 = refuse (parse errors included — a parse error is
//!   a refusal verdict, never a panic), 2 = usage error (bad flags, missing
//!   file — not a verdict).
//! - stdout: the verdict as EDN data, exactly the §Core verdict shapes.
//! - stderr: one human-readable line on refusal; nothing on proceed.
//!
//! These tests spawn the real binary (CARGO_BIN_EXE_campanas) — the
//! touchpoints (justfile, lefthook, hqy harness) contract is exit-code
//! propagation, so the process boundary is the tested surface.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmpdir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "campanas-cli-{}-{}",
        name,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("tmpdir");
    dir
}

fn write(dir: &Path, name: &str, content: &str) -> PathBuf {
    let p = dir.join(name);
    fs::write(&p, content).expect("write fixture");
    p
}

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_campanas"))
        .args(args)
        .output()
        .expect("binary runs");
    (
        out.status.code().expect("exit code"),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const TABLE: &str = "{:machines {
  :M-gate   {:kind :admission :outcomes #{:refused :green :red} :passing [:green]}
  :M-config {:kind :admission :outcomes #{:refused :matched :mismatched} :passing [:matched]}}}";
/// :risk-class :low (DISPOSITION.md): the CLI suite pins the §CLI contract —
/// exit codes, verdict shapes, file:line origins — not the required-check
/// set, which verdict_cases + the liveness mirrors pin.

/// Minimal deploy: gate green + non-empty gate set. No bundle needed.
const DECL_PROCEED: &str = "{:operation {:kind :deploy :risk-class :low}
  :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}}
  :barriers {:flip {:kind :locked :preconditions [
    {:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}}}";

/// Same shape as the proceed declaration, but the bundle observes the gate
/// :red while the barrier requires :green — a refusal verdict.
const DECL_REFUSE: &str = "{:operation {:kind :deploy :risk-class :low}
  :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}}
  :barriers {:flip {:kind :locked :preconditions [
    {:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}}}";

const BUNDLE_RED_GATE: &str = "{:extracted {}
  :machines {:M-gate {:state :red :evidence-state :known :source \"probe\" :observed-at \"2026-12-03T11:00:00Z\"}}
  :reference-time \"2026-12-03T12:00:00Z\"}";

#[test]
fn proceed_exits_0_with_verdict_on_stdout() {
    let dir = tmpdir("proceed");
    let table = write(&dir, "table.edn", TABLE);
    let decl = write(&dir, "decl.edn", DECL_PROCEED);
    // The barrier asserts the lock-held :state, so the bundle must observe it.
    let bundle = write(
        &dir,
        "bundle.edn",
        "{:machines {:M-gate {:state :green :evidence-state :known :source \"probe\" :observed-at \"2026-12-03T11:00:00Z\"}}
          :reference-time \"2026-12-03T12:00:00Z\"}",
    );
    let (code, stdout, stderr) = run(&[
        "check",
        "--table", table.to_str().unwrap(),
        "--declaration", decl.to_str().unwrap(),
        "--extraction", bundle.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "proceed exits 0 (stderr: {stderr})");
    assert_eq!(
        stdout.trim_end(),
        "(proceed {:record-event {:attempt nil :operation {:kind :deploy :risk-class :low}}})",
        "stdout carries exactly the §Core proceed verdict"
    );
    assert!(stderr.is_empty(), "proceed writes nothing to stderr: {stderr}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn refuse_exits_1_with_verdict_and_one_stderr_line() {
    let dir = tmpdir("refuse");
    let table = write(&dir, "table.edn", TABLE);
    let decl = write(&dir, "decl.edn", DECL_REFUSE);
    let bundle = write(&dir, "bundle.edn", BUNDLE_RED_GATE);
    let (code, stdout, stderr) = run(&[
        "check",
        "--table", table.to_str().unwrap(),
        "--declaration", decl.to_str().unwrap(),
        "--extraction", bundle.to_str().unwrap(),
    ]);
    assert_eq!(code, 1, "refuse exits 1");
    assert!(
        stdout.trim_end().starts_with("(refuse {:first-unmet-machine :M-gate"),
        "stdout carries the §Core refuse verdict: {stdout}"
    );
    assert_eq!(stderr.lines().count(), 1, "exactly one stderr line: {stderr:?}");
    assert!(stderr.contains("M-gate"), "stderr names the machine: {stderr}");
    // Reader span (CLI contract): the offending value is the declaration's
    // lock-held precondition map — line 4 of the declaration file.
    assert!(
        stderr.trim_end().ends_with(&format!("{}:4", decl.to_str().unwrap())),
        "stderr names the declaration file:line: {stderr:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// A schema-violating precondition in a declaration FILE: stderr names the
/// machine, the invariant, what was compared, and the declaration file:line
/// (reader span of the offending precondition).
#[test]
fn schema_refusal_names_declaration_file_line() {
    let dir = tmpdir("schema-origin");
    let table = write(&dir, "table.edn", TABLE);
    // Line 4 holds the precondition whose :machine is not in the table.
    let decl = write(&dir, "decl.edn", "{:operation {:kind :deploy :risk-class :low}
  :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:test-suite}}}
  :barriers {:flip {:kind :locked :preconditions [
    {:machine :M-nowhere :state :green :predicate :non-empty-set :field :gate-set}]}}}");
    let (code, stdout, stderr) = run(&["check", "--table", table.to_str().unwrap(), "--declaration", decl.to_str().unwrap()]);
    assert_eq!(code, 1, "schema refusal exits 1 (stderr: {stderr:?})");
    assert!(stdout.trim_end().starts_with("(refuse {"), "stdout: {stdout}");
    assert_eq!(stderr.lines().count(), 1, "exactly one stderr line: {stderr:?}");
    assert!(stderr.contains("M-nowhere"), "stderr names the machine: {stderr:?}");
    assert!(stderr.contains("EDGE-001"), "stderr names the invariant: {stderr:?}");
    assert!(
        stderr.trim_end().ends_with(&format!("{}:4", decl.to_str().unwrap())),
        "stderr names the offending declaration file:line: {stderr:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// An inv-6 comparison refusal on parsed inputs: stderr carries the
/// DECLARED side's file:line (the declared value the world must match).
#[test]
fn inv6_refusal_names_declared_side_file_line() {
    let dir = tmpdir("inv6-origin");
    let table = write(&dir, "table.edn", TABLE);
    // Line 2 holds the declared value the comparison is anchored on.
    let decl = write(&dir, "decl.edn", "{:operation {:kind :deploy :risk-class :low}
  :fields {:config {:epistemic-class :declarable :evidence-state :declared :value #{:a :b :c}}}
  :barriers {:flip {:kind :locked :preconditions [
    {:machine :M-config :state :matched :predicate :consistency :declared :config :extracted :config}]}}}");
    let bundle = write(&dir, "bundle.edn", "{:extracted {:config {:evidence-state :known :value #{:a :b} :source \"probe\" :observed-at \"2026-12-03T11:00:00Z\"}}
  :machines {:M-config {:state :matched :evidence-state :known :source \"probe\" :observed-at \"2026-12-03T11:00:00Z\"}}
  :reference-time \"2026-12-03T12:00:00Z\"}");
    let (code, stdout, stderr) = run(&[
        "check",
        "--table", table.to_str().unwrap(),
        "--declaration", decl.to_str().unwrap(),
        "--extraction", bundle.to_str().unwrap(),
    ]);
    assert_eq!(code, 1, "inv-6 refusal exits 1 (stderr: {stderr:?})");
    assert!(
        stdout.trim_end().starts_with("(refuse {:first-unmet-machine :M-config"),
        "stdout carries the refuse verdict: {stdout}"
    );
    assert_eq!(stderr.lines().count(), 1, "exactly one stderr line: {stderr:?}");
    assert!(stderr.contains("inv-6"), "stderr names the invariant: {stderr:?}");
    assert!(
        stderr.trim_end().ends_with(&format!("{}:2", decl.to_str().unwrap())),
        "stderr names the declared side's file:line: {stderr:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn parse_error_is_a_refusal_verdict_not_a_panic() {
    let dir = tmpdir("parse");
    let table = write(&dir, "table.edn", TABLE);
    // 1/2 is a ratio — outside the pinned reader subset, refused located.
    let decl = write(&dir, "decl.edn", "{:operation {:kind :deploy :risk-class :high} :fields {:gate-set {:value 1/2}}}");
    let (code, stdout, stderr) = run(&["check", "--table", table.to_str().unwrap(), "--declaration", decl.to_str().unwrap()]);
    assert_eq!(code, 1, "parse error exits 1 (a refusal verdict)");
    assert!(stdout.trim_end().starts_with("(refuse {"), "stdout: {stdout}");
    assert_eq!(stderr.lines().count(), 1, "one stderr line: {stderr:?}");
    assert!(stderr.contains("read refused at"), "stderr carries the reader span: {stderr}");
    assert!(stderr.contains("decl.edn"), "stderr names the file that failed to read: {stderr}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn absent_extraction_bundle_refuses_fail_closed() {
    // No --extraction: every extracted surface is unknown — default-safety
    // refusal (exit 1, a verdict), never a crash. The synthetic bundle has
    // no file, so stderr must NOT grow a bogus file:line origin.
    let dir = tmpdir("nobundle");
    let table = write(&dir, "table.edn", TABLE);
    let decl = write(&dir, "decl.edn", DECL_REFUSE);
    let (code, stdout, stderr) = run(&["check", "--table", table.to_str().unwrap(), "--declaration", decl.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(stdout.trim_end().starts_with("(refuse {"), "stdout: {stdout}");
    assert_eq!(stderr.lines().count(), 1, "exactly one stderr line: {stderr:?}");
    assert!(
        !stderr.contains(&decl.to_str().unwrap().to_string()),
        "no file:line suffix when the offending side has no file: {stderr:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_declaration_flag_is_usage_error_exit_2() {
    let dir = tmpdir("usage1");
    let table = write(&dir, "table.edn", TABLE);
    let (code, stdout, stderr) = run(&["check", "--table", table.to_str().unwrap()]);
    assert_eq!(code, 2, "missing --declaration is a usage error");
    assert!(stdout.is_empty(), "usage errors write no verdict: {stdout}");
    assert!(!stderr.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_file_is_usage_error_exit_2() {
    let dir = tmpdir("usage2");
    let nowhere = dir.join("absent.edn");
    let (code, stdout, _stderr) = run(&["check", "--table", nowhere.to_str().unwrap(), "--declaration", nowhere.to_str().unwrap()]);
    assert_eq!(code, 2, "missing file is a usage error, not a verdict");
    assert!(stdout.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn unknown_flag_is_usage_error_exit_2() {
    let (code, stdout, _stderr) = run(&["check", "--frobnicate"]);
    assert_eq!(code, 2);
    assert!(stdout.is_empty());
}

#[test]
fn bare_invocation_is_usage_error_exit_2() {
    let (code, stdout, _stderr) = run(&[]);
    assert_eq!(code, 2, "no subcommand is a usage error");
    assert!(stdout.is_empty());
}

/// dl0.23: --help and --version print the contract and exit 0 — usage
/// errors stay exit 2, so these two flags are their own contract path.
#[test]
fn help_and_version_exit_0() {
    let (code, stdout, stderr) = run(&["--help"]);
    assert_eq!(code, 0, "--help exits 0");
    assert!(stdout.contains("usage:"), "help carries the usage line: {stdout}");
    assert!(stdout.contains("--reference-time"), "help names the time input: {stdout}");
    assert!(stderr.is_empty());
    let (code, stdout, _stderr) = run(&["--version"]);
    assert_eq!(code, 0, "--version exits 0");
    assert!(stdout.starts_with("campanas "), "version line: {stdout}");
}

/// dl0.24: with no --table, the embedded canonical table is used — the
/// check runs from any working directory, not only the repo root.
#[test]
fn default_table_resolves_from_any_directory() {
    let dir = tmpdir("default-table-cwd");
    // A minimal declaration that validates against the canonical table:
    // a low-risk rehearsal naming nothing, refusing on empty evidence.
    let decl = write(&dir, "d.edn", "{:operation {:kind :deploy :risk-class :low}
  :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:t}}}
  :barriers {:flip {:kind :locked
    :preconditions [{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}]}}}");
    let previous = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&dir).expect("chdir to temp");
    let out = Command::new(env!("CARGO_BIN_EXE_campanas"))
        .args(["check", "--declaration", decl.to_str().unwrap()])
        .output()
        .expect("binary runs");
    std::env::set_current_dir(previous).expect("restore cwd");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(1), "empty bundle refuses fail-closed (inv-8 record registry), stderr: {stderr}");
    assert!(stdout.contains("(refuse {"), "a verdict, not a usage error: {stdout}");
    let _ = fs::remove_dir_all(&dir);
}

/// dl0.20: a deeply nested input produces a refusal verdict (exit 1), not a
/// stack-overflow abort — the parser's nesting depth is bounded and the
/// overflow becomes a parse refusal.
#[test]
fn deeply_nested_input_is_a_refusal_not_an_abort() {
    let dir = tmpdir("deep-nesting");
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    let decl = write(&dir, "d.edn", &deep);
    let (code, stdout, _stderr) = run(&["check", "--declaration", decl.to_str().unwrap()]);
    assert_eq!(code, 1, "a parse error is a refusal verdict, exit 1");
    assert!(stdout.contains("(refuse {"), "verdict shape: {stdout}");
    assert!(stdout.contains(":invariant-id \"read\""), "read refusal: {stdout}");
    let _ = fs::remove_dir_all(&dir);
}

/// A cyclic barrier-order in the declaration refuses with the "liveness"
/// invariant and the cycle path named — before any evidence is touched
/// (campanas-l3s; the cycle check wired into bin/campanas.rs).
#[test]
fn cyclic_barrier_order_refuses_with_named_cycle() {
    let dir = tmpdir("cyclic-barrier-order");
    let table = write(
        &dir,
        "t.edn",
        "{:machines {
  :M-a {:kind :admission :outcomes #{:ok :bad} :passing [:ok]}
  :M-b {:kind :admission :outcomes #{:ok :bad} :passing [:ok]}}}",
    );
    let decl = write(
        &dir,
        "d.edn",
        "{:operation {:kind :deploy :risk-class :low}
  :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared :value #{:t}}
           :attempt-id {:epistemic-class :decided :evidence-state :declared :value \"a-1\"}}
  :barriers {:flip {:kind :locked
                    :preconditions [{:machine :M-a :state :ok :predicate :non-empty-set :field :gate-set}
                                    {:machine :M-b :state :ok :predicate :presence :field :attempt-id}]}
             :restore {:kind :locked
                       :preconditions [{:machine :M-b :state :ok :predicate :presence :field :attempt-id}
                                       {:machine :M-a :state :ok :predicate :non-empty-set :field :gate-set}]}}}",
    );
    let (code, stdout, stderr) = run(&[
        "check",
        "--table",
        table.to_str().unwrap(),
        "--declaration",
        decl.to_str().unwrap(),
    ]);
    assert_eq!(code, 1, "a cyclic barrier-order is a refusal, exit 1");
    assert!(stdout.contains(":invariant-id \"liveness\""), "stdout: {stdout}");
    assert!(stderr.contains(":M-a -> :M-b -> :M-a"), "cycle path named: {stderr}");
    let _ = fs::remove_dir_all(&dir);
}
