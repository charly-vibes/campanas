---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-remainder-expand-fixture-corpus-toward-16-invariant-table, pipeline-step:fix-review]
---

RO5U-FIXES: High finding (misplaced :approved silently ignored on non-authorization preconditions) — FIXED in checker/src/schema.rs validate_evidence_params; red test misplaced_approved_on_non_authorization_refused confirmed failing before fix. Medium finding (misplaced :principal/:session-kind silently ignored) — FIXED in the same guard loop (class != Authorization → any of [approved, principal, session-kind] present refuses); red test misplaced_principal_on_non_authorization_refused red→green confirmed. Behavior-impacting fixes each carry a test. Tests after fixes: cargo test --workspace 39/39 green, cargo clippy --workspace zero warnings. Low finding (corpus index comment drift) explicitly deferred: comment-level documentation, same tradeoff as the design doc's §Red→green table; tracked here rather than fixed.
