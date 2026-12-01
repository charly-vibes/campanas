# RO5U pass — campanas-51x P0 fixture corpus increment (schema.rs + schema_red.rs)

## [HIGH] misplaced :approved silently ignored on non-authorization preconditions
- file/location: checker/src/schema.rs — validate_evidence_params (misplaced-qualifier home) / validate_authorization
- evidence: :approved is refused only when the precondition class is :authorization; a declaration like {:predicate :consistency :approved true} passes schema today — a meaningful key silently ignored. This is the exact failure-open direction the prior RO5U pass closed for :relation/:propagation/:stale-after ("silently ignoring a meaningful key is the failure-open direction", schema.rs validate_evidence_params comment).
- concrete fix: misplaced-qualifier refusal — :approved on a non-authorization precondition refuses; red test misplaced_approved_on_non_authorization_refused first, then validator change.

## [MEDIUM] misplaced :principal/:session-kind silently ignored on non-authorization preconditions
- file/location: checker/src/schema.rs — validate_authorization / validate_evidence_params
- evidence: :principal and :session-kind are enforced only within the :authorization class; {:predicate :verification :principal :x} silently ignores them. The eight-class fixture index scopes principal identity to authorization only (inv-10).
- concrete fix: misplaced refusal for :principal/:session-kind on non-authorization preconditions; red test misplaced_principal_on_non_authorization_refused first. False-refusal note (B6): a future invariant legitimately needing :principal elsewhere is caught loudly and becomes an explicit design decision, not silent mishandling — same tradeoff already accepted for :relation/:propagation.

## [LOW — accepted, no fix] corpus index table drift
- file/location: checker/tests/schema_red.rs — 16-invariant index comment
- evidence: test-name references in a comment can drift on rename.
- concrete fix: none (comment-level documentation; same tradeoff as the design doc's §Red→green table).

## Audited, no finding
- ordering: :approved check precedes principal checks — deterministic first-found refusal detail.
- :session-kind values deliberately unpinned at schema (field references; values live in extraction bundle at comparison time — correct altitude).
- B6 false-refusal audit: both new refusals carry pass-fixture riders (authorization_principal_identity_passes, non_empty_set_normative_shape_passes).
