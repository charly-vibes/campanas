---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-remainder-expand-fixture-corpus-toward-16-invariant-table, pipeline-step:plan]
---

campanas-51x P0 fixture corpus expansion (design §Red→green, 16-invariant table).

DESIRED BEHAVIOR (schema-level, fail-closed):
1. inv-10 Authorization: an :authorization precondition is a shape the checker can reason about ONLY with principal identity — :principal and :session-kind keyword refs present; a boolean-style :approved key refuses (R6 pin: identity as identifier, not a boolean).
2. inv-13 shape hygiene: precondition :state, when present, must be a symbol/keyword (normative shape {:machine :M-gate :state :green :predicate :non-empty-set}); non-symbol refuses (same failure-open direction as misplaced :relation/:propagation — silently ignoring a meaningful key). Membership vs machine states stays RO5U-002 P1 defer.
3. Corpus completion (green-on-arrival, no schema change): named fixture pairs for inv-7 verification (:field + :not :stale; refuse non-keyword :not), inv-13 non-empty-set (pass normative shape; refuse EDGE-001 variant), inv-5 consistency default-relation pass (absent :relation = :equal), inv-15 secret-free :mutually-exclusive instance. Corpus index comment maps tests → invariant ids → phase (schema-green vs comparison-time P1/P2/P3).

OUT OF SCOPE: R6/R7/R8 probe absorption (P3 per phase table); reference-key existence in :fields (RO5U defer, P1); states membership (RO5U-002 P1); required-barrier derivation (RO5U-003 P1); extraction-bundle schema; reader (campanas-823).

TEST CASES (checker/tests/schema_red.rs — RED first for schema-changing units):
- authorization_missing_principal_refused (RED: new rule) 
- authorization_missing_session_kind_refused (RED)
- authorization_boolean_approved_refused (RED)
- authorization_principal_identity_passes (green rider)
- precondition_state_non_symbol_refused (RED)
- verification_field_not_stale_passes (inv-7 pass; green-on-arrival)
- verification_non_keyword_not_refused (inv-7 refuse; green-on-arrival)
- non_empty_set_normative_shape_passes (inv-13 pass; green-on-arrival)
- non_empty_set_unknown_machine_refused (inv-13 refuse via EDGE-001; green-on-arrival)
- consistency_default_relation_passes (inv-5; green-on-arrival — documents default :equal)
- secret_free_mutually_exclusive_passes (inv-15; green-on-arrival)

SCHEMA CHANGES (checker/src/schema.rs): validate_precondition gains authorization-identity check + :state shape check; refusal details name invariant ids (inv-10).

NARROW TEST CMD: cargo test -p campanas-checker --test schema_red
FULL VERIFY: cargo test --workspace && cargo clippy --workspace (zero warnings bar)

FILES: checker/tests/schema_red.rs, checker/src/schema.rs. Commits reference campanas-51x. Conservative git: no push.
