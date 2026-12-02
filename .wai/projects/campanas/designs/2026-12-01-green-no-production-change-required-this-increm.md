---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-snz-53f-red-first-bogart-vandelay-adoption-fixtures-against-current-p0-checker-schema-visible-gap-map-semantic-refusals-deferred-with-owner-phases, pipeline-step:green]
---

GREEN: no production change required — this increment is adoption fixtures only (checker/tests/adopt_red_first.rs, new file, zero src/ edits). The red was fixture-authoring (compile iteration) + historical census reds (v0.1 could not express bootstrap/bounded-wait constructs; F1/F2 landed in v0.2). Narrow: cargo test -p campanas-checker --test adopt_red_first → 3/3 (bogart flip, bogart first-deploy :bootstrap kind, vandelay flip). Package suite: 39/39 pre-existing schema tests still green; workspace 42/42; clippy clean. The three 53f seeded gaps (D1/E1/E3) are recorded as deferred reds with owner phases (P1 comparison / P2 extraction) inside the test file — semantic refusals the P0 checker cannot see by design.
