---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-remainder-expand-fixture-corpus-toward-16-invariant-table, pipeline-step:ro5u-review]
---

RO5U FIXES APPLIED: (High) misplaced :approved and (Medium) misplaced :principal/:session-kind now refuse on non-authorization preconditions — checks live in validate_evidence_params alongside the existing :relation/:propagation misplaced guards, one loop over [approved, principal, session-kind] guarded by class != Authorization. Red-first: misplaced_approved_on_non_authorization_refused + misplaced_principal_on_non_authorization_refused confirmed failing (37 passed/2 failed), then fixed. Full suite 39/39 green, clippy clean. Low finding (corpus index comment drift) accepted without fix.
