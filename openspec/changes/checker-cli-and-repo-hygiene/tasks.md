# Tasks

## 1. Cycle check in the CLI (campanas-l3s)

- [ ] 1.1 RED: an authored cyclic table passes `campanas check` today (CLI probe, exit 0) — capture as the failing case
- [ ] 1.2 Wire `barrier_order_cycles` into `bin/campanas.rs` after table validation, before barrier evaluation; refusal carries invariant `"liveness"`, no machine, cycle path in the diagnostic (existing `BarrierCycle` rendering)
- [ ] 1.3 GREEN: cyclic table refuses at the CLI with the named cycle; acyclic pinned adoption tables unaffected (`canonical_and_adoption_tables_are_acyclic` stays green)
- [ ] 1.4 campanas-l3s closes with the CLI probe evidence

## 2. CI covers the workspace (dl0.4) — after import-verdict-case-corpus merges

- [ ] 2.1 `justfile` test recipe → `cargo test` at workspace root; the 23 edn-vibes tests join the gate
- [ ] 2.2 Verify the commit-msg hook path (`just gate`, dl0.5) still passes on main with the widened recipe
- [ ] 2.3 dl0.4 closes; CI red means red on any crate

## 3. License unification (campanas-64z)

- [ ] 3.1 `checker/Cargo.toml` MIT → `Apache-2.0`; `edn-vibes/Cargo.toml` gains `license = "Apache-2.0"`; LICENSE stays the repo statement — one commit, all three files
- [ ] 3.2 campanas-64z closes; license consistency verified by reading the manifests — `checker/Cargo.toml` and `edn-vibes/Cargo.toml` `license` keys match LICENSE (no packaging step needed)

## 4. Docs honesty

- [ ] 4.1 README: run-it section — three inputs, verdict shapes, exit codes, one refusal example (mirrors design doc §CLI contract; no new prose design)
- [ ] 4.2 BRIEF.md: reconcile the in-progress list against the bd board; finished work (dl0.3, dl0.5) stops being listed as open
- [ ] 4.3 Adoption-surface spot check: `.espectacular/checker` and any adopter docs referencing the license or CLI inputs stay consistent

## 5. Verification

- [ ] 5.1 Full workspace green via the new `just test`
- [ ] 5.2 CLI contract parity: `checker-cli-and-repo-hygiene` spec scenario (cyclic refuse + acyclic pass) demonstrated by the §1 probe commands
