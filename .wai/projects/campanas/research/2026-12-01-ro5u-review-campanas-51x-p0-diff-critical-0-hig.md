---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-declaration-schema-module-first-red-green-fixtures-edn-as-data-rust-layout-default-checker, pipeline-step:ship-close]
---

RO5U REVIEW campanas-51x P0 diff — CRITICAL 0. HIGH [001]: validate_table outcomes filter_map silently dropped non-symbol entries (silent-ignore class) — FIXED red→green. MEDIUM [002]: MachineDef lacks states, precondition :state membership unvalidated — DEFERRED to P1 barrier-eval (comment). MEDIUM [003]: barrier-less declaration passes — by design at schema level; required-set derivation is P1 — DEFERRED (comment). LOW: keyword-vs-symbol both accepted for refs (documented); test helper overlap tracked. Verdict NEEDS_REVISION → bounded fixes applied, suite 6/6 green.
