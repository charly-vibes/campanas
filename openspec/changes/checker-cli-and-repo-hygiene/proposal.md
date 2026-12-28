# Proposal

## Why

Three defects sit outside the checker's semantics but gate its trustworthiness.
The barrier-order cycle check (`barrier_order_cycles`, `campanas-l3s`) is
test-only — `bin/campanas.rs` never wires it, so a cyclic adopter table passes
the CLI. `just test` runs only the checker manifest, skipping the 23 edn-vibes
conformance tests in CI (dl0.4). And the licensing contradicts itself: LICENSE
is Apache-2.0, `checker/Cargo.toml:6` declares MIT, `edn-vibes/Cargo.toml`
declares none (`campanas-64z`). The 2026-12-27 evaluation's verdict — well-built
prototype, not safe as a release gate — names all three as preconditions for
wiring campanas into real releases (dl0.28/dl0.29).

## What Changes

- **CLI runs the cycle check**: `campanas check` evaluates
  `barrier_order_cycles` on the table before barrier evaluation; a cyclic table
  refuses with a named cycle (diagnostic lists the cycle path), not a pass.
- **CI covers the workspace** (dl0.4): `just test` runs the whole workspace —
  the 23 edn-vibes conformance tests join the gate; CI red on any crate.
- **License unified** (campanas-64z): one license declaration everywhere —
  resolve to Apache-2.0 (matches LICENSE) or dual-declare; `edn-vibes` gets an
  explicit `license` key.
- **Docs honesty**: README gains a usage section (how to run the checker, what
  the verdicts mean); `BRIEF.md` stops listing finished work as in progress.

## Capabilities

### Modified Capabilities

- `checker`: the CLI contract gains the table-cycle refusal requirement — a
  cyclic table is a refusal with a named cycle, never a proceed.

## Impact

- `checker/src/bin/campanas.rs`, `checker/src/liveness.rs` (diagnostic
  rendering), `justfile`, `.github` CI config, `LICENSE`,
  `checker/Cargo.toml`, `edn-vibes/Cargo.toml`, `README.md`, `BRIEF.md`.
- The cycle wiring is independent of the corpus/hardening changes; the CI
  widening should follow the `import-verdict-case-corpus` merge so the suite is
  in place when CI first runs it.
