---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-remainder-expand-fixture-corpus-toward-16-invariant-table, pipeline-step:refactor]
---

REFACTOR: extracted inline :state shape check into validate_state_shape (behavior-neutral) for symmetry with the other named precondition validators (bounds/relation/propagation/authorization/evidence_params). Tests after refactor: cargo test --workspace all green, clippy clean.
