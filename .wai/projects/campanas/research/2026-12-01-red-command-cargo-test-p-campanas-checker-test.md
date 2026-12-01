---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-remainder-expand-fixture-corpus-toward-16-invariant-table, pipeline-step:red]
---

RED: command=cargo test -p campanas-checker --test schema_red. Expected failures confirmed for the 4 schema-changing units: authorization_missing_principal_refused, authorization_missing_session_kind_refused, authorization_boolean_approved_refused, precondition_state_non_symbol_refused — each panics at expect_err because the P0 schema accepts the declaration today (Ok(())), i.e. missing-behavior red, not setup breakage. The 7 corpus fixtures (inv-7 verification pair, inv-13 normative+EDGE-001 pair, inv-5 default-relation, inv-15 mutually-exclusive, inv-10 principal pass) + all 26 existing tests pass: 33 passed / 4 failed.
