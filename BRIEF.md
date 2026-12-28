# Project status brief

## Purpose / current state

campanas is an admission-safety checker for the charly-vibes deployment
ecosystem: pure validation of declarations against the machine table, refusal
before any mutation. The verdict corpus (57 refusal + 16 proceed cases) pins
the checker's semantics; the acceptance-rule families (shape, state, required,
evidence, value) retired 49→8 false proceeds. What remains before the checker
can gate real releases: the time + secret families, adoption wiring, and the
CLI/repo hygiene items below.

## Focus

`checker-cli-and-repo-hygiene` — cycle check wired into the CLI, CI covering
the whole workspace, license unified, docs honest.

## In flight

- campanas-l3s — checker CLI: barrier-order cycle check never runs; wiring
  `barrier_order_cycles` into `bin/campanas.rs` (declaration-level; tables are
  closed-shape since the acceptance-rules apply)
- campanas-dl0.4 — ci: `just test` now runs the whole workspace; the 23
  edn-vibes conformance tests join the gate
- campanas-64z — license unified to Apache-2.0 (checker manifest, edn-vibes
  manifest, LICENSE)

## Blocked / waiting

- campanas-dl0.2 — vandelay E3 blocked behind D1's expected refusal; waits on
  campanas-dl0.26/dl0.27 (adoption wiring: re-extract before checking)
- campanas-w13 / campanas-t6q — time-family corpus cases, blocked by
  campanas-dl0.1 (bundle-age rules)
- campanas-lbm — secret-family corpus case, blocked by campanas-dl0.18

## Next / ready

- campanas-dl0.1 — refuse extraction bundles older than a declared limit
  (unblocks the time family: 4 false proceeds + 3 pending cases)
- campanas-dl0.17 / campanas-dl0.18 — secrets printed in record events and
  stderr; secret scan misses :operation/:default/string keys
- campanas-dl0.26 / campanas-dl0.27 — adoption wiring: re-extract before
  checking (vandelay E3, bogart fresh evidence)
- campanas-dl0.10 / campanas-dl0.15 — time rules: future evidence counts
  fresh; trailing text after offsets
- campanas-dl0.20 — reader: deeply nested EDN overflows the stack instead of
  refusing
- campanas-dl0.30 — adopters run a pinned build, not target/debug
- campanas-dl0.23 / campanas-dl0.24 — CLI --help/--version; default-table
  resolution only works from the repo root

## Parked

none
