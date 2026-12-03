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

/// One admission machine with a closed outcome set.
fn admission(outcomes: &[&str]) -> Value {
    map(vec![
        (k("kind"), k("admission")),
        (k("outcomes"), set(outcomes.iter().map(|s| k(s)).collect())),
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
            (k("M-build"), admission(&["refused", "built"])),
            (k("M-gate"), admission(&["refused", "green", "red"])),
            (k("M-config"), admission(&["refused", "matched", "mismatched"])),
            (k("M-install"), admission(&["refused", "installed", "activated"])),
            (k("M-flip"), admission(&["refused", "applied", "noop"])),
            (k("M-verify"), admission(&["refused", "passed", "failed"])),
            (k("M-record"), admission(&["refused", "appended"])),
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
            (k("M-install"), admission(&["refused", "installed", "activated"])),
            (k("M-config"), admission(&["refused", "matched", "mismatched"])),
            (k("M-flip"), admission(&["refused", "applied", "noop"])),
            (k("M-verify"), admission(&["refused", "passed", "failed"])),
            (k("M-record"), admission(&["refused", "appended"])),
            (k("M-docs"), declared_empty()),
        ]),
    )])
}

/// vandelay release_flip.sh at HEAD: --expected-base pin vs the live symlink
/// target, the manifest's config_digests vs the installed configs (a listed
/// name absent on the host is a refusal, never a skip), bounded pinned read
/// after the atomic flip.
fn vandelay_declaration() -> Value {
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
                                (k("machine"), k("M-flip")),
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
                                (
                                    k("bounds"),
                                    map(vec![
                                        (k("max-wait"), Value::Str("PT1M".into())),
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
// Deferred reds — the 53f seeded gaps. Each is semantic, not schema-shape:
// the P0 checker cannot see them, and the owner phase flips each into a
// refusal test. Recorded here so the reds are explicit, never silent.
//
// - D1 (census D1 / vandelay EDGE-001): flip refuses on first deploy —
//   "no live symlink"; no bootstrap path implemented. The declaration
//   vocabulary now *expresses* the bootstrap path (:bootstrap kind, proven
//   above), but nothing checks that the executor honors it. Refusal requires
//   inv-11 enforcement extraction (declared vs actually-enforced).
//   Owner: P2.
//
// - E1 (census E1 / vandelay CORR-001): the digest preflight requires files
//   at a path the documented install flow never creates; the operative unit
//   is never digest-checked. Consistency *evaluation* is P1 comparison
//   semantics; path existence on the host is P2 extraction.
//   Owner: P1 (+P2 extraction).
//
// - E3 (census E3 / vandelay DOC-001): runbook stale vs live box. M-docs is
//   declared-empty in the table above — the missing doc-probe is visible as
//   an empty machine, but deriving doc-state from a probe is P2 extraction.
//   Owner: P2.
// ---------------------------------------------------------------------------
