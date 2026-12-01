# RO5U recheck — fixes for the P0 fixture corpus increment findings

Re-reviewed checker/src/schema.rs + schema_red.rs after applying both findings.

## [HIGH] misplaced :approved — FIXED
- evidence: validate_evidence_params now refuses :approved on any non-authorization precondition; red test misplaced_approved_on_non_authorization_refused confirmed failing before the fix, green after.

## [MEDIUM] misplaced :principal/:session-kind — FIXED
- evidence: same guard loop covers both keys; red test misplaced_principal_on_non_authorization_refused red→green confirmed.

## Regression sweep
- full suite 39/39 green (was 26 pre-increment); clippy zero warnings.
- B6 false-refusal sweep: the new guard fires only when the keys are present on non-authorization classes; the three authorization pass fixtures and all prior fixtures still validate clean.

## Residuals
- Low finding (corpus index comment drift) unchanged — accepted.
- P1 defers unchanged and documented (RO5U-002 states membership, refkey existence in :fields, RO5U-003 required-barrier derivation).

Verdict: both findings closed; no new findings.
