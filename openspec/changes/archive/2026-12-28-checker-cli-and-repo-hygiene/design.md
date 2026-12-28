# Design

## Context

`barrier_order_cycles` (`liveness.rs:52`) implements barrier-order acyclicity
with cycle-path diagnostics and is exercised only by `liveness_red_first.rs`;
`bin/campanas.rs` (180 lines) validates schema then runs comparisons without
touching it. `just test` runs `cargo test --manifest-path checker/Cargo.toml` —
the 23 edn-vibes tests never run in CI (dl0.4). Licenses contradict: LICENSE
Apache-2.0, checker MIT, edn-vibes none.

## Goals / Non-Goals

**Goals:**
- CLI refuses cyclic tables before barrier evaluation, reusing the existing
  diagnostic (no new cycle machinery).
- CI covers the whole workspace.
- One license declaration, stated once and consistent everywhere.
- README usable by an adopter; BRIEF.md truthful about progress.

**Non-Goals:**
- Liveness's second duty (false-refusal measurement reporting) stays
  test-side — the CLI surface does not grow a report mode here.
- Publishing/packaging decisions beyond the license key itself.

## Decisions

- **Wire the cycle check into `bin/campanas.rs` between table validation and
  barrier evaluation**: a cycle is a table-shape refusal (invariant `"liveness"`,
  no machine), rendered through the existing refusal path — the diagnostic
  lists the cycle path, reusing `BarrierCycle`'s rendering. Order matters: a
  cyclic table's barrier evaluation is undefined, so this precedes compare.
- **`just test` becomes workspace-wide** (`cargo test` at the workspace root,
  checker + edn-vibes); the recipe keeps its name so CI and the commit-msg hook
  (`just gate`, dl0.5) pick it up without workflow changes.
- **Unify on Apache-2.0**: LICENSE is the repo-level statement adopters read;
  `checker/Cargo.toml` moves MIT → Apache-2.0 and `edn-vibes/Cargo.toml` gains
  `license = "Apache-2.0"`. Alternative (dual-declare MIT|Apache) rejected
  until there is a downstream that needs MIT.
- **README/BRIEF hygiene is tasks, not spec**: no behavior contract applies;
  the README gains a run-it section (inputs, verdicts, exit codes mirroring the
  design doc §CLI contract) and BRIEF.md's finished-work list is reconciled
  against the bd board.

## Risks / Trade-offs

- **CLI refusals grow by one class**: adopter tables with cycles start refusing
  — that is the point; the pinned adoption tables are acyclic (verified by the
  existing tests), so no adopter regression is expected.
- **CI widening may surface latent edn-vibes failures**: they run green today
  (verified: 23 passed in the workspace run); if any fails on other branches,
  the gate red is truthful, not noise.
- **License change is repo-visible**: one commit, all three files, so no
  intermediate contradictory state ships.
