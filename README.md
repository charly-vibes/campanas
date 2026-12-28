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

## Running the checker

Build: `cargo build --release -p campanas-checker` (binary at
`target/release/campanas`).

```sh
campanas check --table <table.edn> --declaration <decl.edn> [--extraction <bundle.edn>]
```

Three inputs: the **machine table** (machines + required checks — the
canonical one ships as `checker/table.edn`), the **declaration** (the
operation, its risk class, and the barriers it promises), and the
**extraction bundle** (evidence observed on the host; absent = every
surface unknown, which refuses fail-closed).

Exit codes: `0` proceed, `1` refuse (the verdict is on stdout as EDN, one
human-readable line on stderr), `2` usage error. A refusal always names the
first unmet machine, the invariant, and the file:line of the offending
value when it has a span:

```
(refuse {:first-unmet-machine :M-gate :invariant-id "inv-6" ...})
machine M-gate: barrier flip precondition 0 — the gate ran but the declared
propagation is not what enforces: declared string "lefthook pre-push ..."
!= extracted string "exec-hook" (a print is not a gate) decl.edn:12
```

Refusing before any mutation is the point: a refusal is a record, not an
error.

## Layout

```
docs/design/parallel-deployment-machines.md    the model draft (invariants + barriers)
docs/investigation/2026-11-deployment-failure-census.org   41 failure witnesses (derived: just census-check)
.agents/notes/                                 working notes (.org)
```

## Evidence sources

- pi + omp session corpus, 2026-11 (2 785 sessions, via `terapia`)
- bogart `openspec/changes/add-release-pipeline` (the mature refusal machine)
- vandelay `scripts/release_flip.sh` (the young system failing where bogart hardened)
- pinky investigation: `deployment-failure-census` (industry survey, in flight)
- precedent: wild `docs/integration-failures.md` (112 cases, S/P/N verdicts)

## Ecosystem

GitHub topics: `charly-vibes` + `dulce-de-leche`. Tracked with wai, beads
(`bd`), org notes.
