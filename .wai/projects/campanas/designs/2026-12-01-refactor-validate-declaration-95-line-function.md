---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-declaration-schema-module-first-red-green-fixtures-edn-as-data-rust-layout-default-checker, pipeline-step:refactor]
---

REFACTOR: validate_declaration (95-line function) split into validate_operation / validate_fields / validate_barriers / validate_barrier_kind / barrier_preconditions / validate_precondition — same refusal behavior and detail strings, tests green unchanged (5/5). One compile fix during split: explicit lifetime on barrier_preconditions (two & inputs).
