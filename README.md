# campanas

[![ci](https://github.com/charly-vibes/campanas/actions/workflows/ci.yml/badge.svg)](https://github.com/charly-vibes/campanas/actions/workflows/ci.yml) [![tracked with wai](https://img.shields.io/badge/tracked%20with-wai-blue)](https://github.com/charly-vibes/wai)

> *campanas* — bells: the thing that rings when a release goes out, and the
> thing you can hear from anywhere when it goes wrong.

Deployment management for the **charly-vibes / dulce-de-leche** ecosystem:
model deployment so that no failure is *unannounced* — every outcome is
refused before mutating, bounded in time, or recorded with a restore path.
(The earlier "failures are impossible" phrasing overstated the thesis; the
design's own definition is the honest one: the set of things that can happen
is known, and each is refused, bounded, or recorded.)

## The idea in one line

**Parallel state machines** — one per deployment concern (version, build,
gates, config, publish, install, flip, verify, record, restore, docs) —
synchronizing at declared barriers where every precondition is observable;
refusal before any mutation; one append-only record per attempt.

Status: **0.3.0** (see `CHANGELOG.md`). The semantics are pinned by the
verdict corpus — 57 refusal + 16 proceed cases; the measured baseline is
`{:false-proceeds 0 :should-refuse 59 :leaks 0 :false-refusals 0
:should-proceed 17 :pending 0}` (211 tests + 1, run by the gate).

## Quickstart: your first refusal in two minutes

Refusing before any mutation is the point — a refusal is a record, not an
error. The repo ships a synthetic table + declaration (every host, path and
digest made up), so you can produce one immediately:

```sh
just campanas-install          # release build → ~/.local/bin/campanas; prints campanas 0.3.0
campanas check \
  --table checker/tests/fixtures/adoption/bogart/table.edn \
  --declaration checker/tests/fixtures/adoption/bogart/declaration.edn
```

Exit code is `1`. stdout carries the verdict as EDN; stderr carries the
human-readable line:

```
(refuse {:first-unmet-machine :M-gate :invariant-id "inv-2" :predicate-class :presence ...})
inv-2 (machine M-gate): barrier flip precondition 0 — no observed state for
the machine in the bundle; the required state :green cannot be confirmed
(fail-closed)
```

No extraction bundle was passed, so every surface is unknown — and unknown
refuses fail-closed. Pass a bundle with `--extraction` to satisfy the
barriers, or `--reference-time <RFC3339>` when the table declares a
`:max-bundle-age` (the checker never reads a clock; the caller's declared
"now" is the only time source).

Exit codes: `0` proceed, `1` refuse, `2` usage error.

<!-- synopsis:stamp begin -->
```sh
$ campanas --help
campanas — admission-safety checker for deployment declarations

usage:
  campanas check [--table <path>] --declaration <path> [--extraction <path>]
                 [--reference-time <RFC3339>]
  campanas --help | --version

inputs:
  --table            machine table (default: the embedded canonical table,
                     checker/table.edn at build time)
  --declaration      the operation, its risk class and its barriers (required)
  --extraction       evidence bundle observed on the host (optional: absent
                     means every surface is unknown, which refuses fail-closed)
  --reference-time   the caller's declared "now" (RFC3339); the only time
                     input — the checker never reads a clock. Required where
                     the table declares :max-bundle-age or a freshness
                     precondition runs.

exit codes: 0 proceed, 1 refuse (verdict on stdout as EDN, one human-readable
line on stderr), 2 usage error. Refusing before any mutation is the point.
```
<!-- synopsis:stamp end -->

## Layout

```
checker/                                       the checker crate (Rust)
  table.edn                                    canonical machine table (embedded default)
  tests/fixtures/adoption/                     synthetic adopter mirrors (quickstart inputs)
docs/design/parallel-deployment-machines.md    the model draft (invariants + barriers)
docs/design/machine-table-barrier-dsl.md       the machine-table + declaration DSL spec (v0.2)
docs/investigation/2026-11-deployment-failure-census.org   41 failure witnesses (derived: just census-check)
openspec/specs/                                the current, checked-in specs
CHANGELOG.md                                   what shipped, per version
.agents/notes/                                 working notes (.org)
```

## Evidence sources

- pi + omp session corpus, 2026-11 (2 785 sessions, via `terapia`)
- bogart `openspec/changes/add-release-pipeline` (the mature refusal machine)
- vandelay `scripts/release_flip.sh` (the young system failing where bogart hardened)
- pinky investigation: `deployment-failure-census` (industry survey, in flight)
- precedent: wild `docs/integration-failures.md` (112 cases, S/P/N verdicts)

## Ecosystem glossary

| Name | What it is |
|---|---|
| **charly-vibes** | the umbrella for this tool ecosystem (GitHub topic) |
| **dulce-de-leche** (`ddl`) | orchestrator that installs and pins the shared toolset (`ddl status`) |
| **beads** (`bd`) | the issue tracker; `.beads/issues.jsonl` is the committed export, git is the sync |
| **wai** | tracks the *why* — research, reasoning and design decisions (`.wai/`) |
| **bogart** | a deployer in the ecosystem; the mature refusal machine campanas models itself on |
| **vandelay** | a deployer in the ecosystem; the young flip script campanas is wired into |
| **terapia** | session-corpus extractor over pi/omp logs (used for the failure census) |
| **pinky** | the repo holding the industry deployment-failure survey |

## Building from source

`cargo build --release -p campanas-checker` puts the binary at
`target/release/campanas`. For running checks, prefer the pinned install
(`just campanas-install`): `target/debug` is mutated by any cargo run, and
the adopters pin the installed, version-checkable path.

The README's CLI synopsis above is stamped from the binary
(`just readme-synopsis`), never hand-maintained.

## Ecosystem

GitHub topics: `charly-vibes` + `dulce-de-leche`. Tracked with wai, beads
(`bd`), org notes, and a kaya research record (`.kaya/ledger.jsonl`,
rebuilt from git + wai artifacts by the kaya adapters).
