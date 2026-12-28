# Tasks

## 1. Import the corpus verbatim (campanas-dl0.16)

- [ ] 1.1 Re-verify the patch applies to current main: `git apply --check` in a scratch worktree; if it drifted, regenerate from the catitas artifact and re-run the rule-of-5 grounding before proceeding
- [ ] 1.2 Apply `verdict-cases.patch` (adds `checker/tests/fixtures/verdict_cases.edn` + `checker/tests/verdict_cases.rs`); commit with the patch provenance (catitas `c8abdbe2`, verified 2026-12-28)
- [ ] 1.3 Run the runner: `cargo test --test verdict_cases -- --nocapture`; assert output matches the pinned baseline (`false proceeds 49/57, leaks 2/57, false refusals 3/16, pending 3`) and the suite is green

## 2. Pin the baseline in the corpus header

- [ ] 2.1 Add the baseline block (counts + commit + date + runner command) to the `verdict_cases.edn` header comment; the numbers must equal the runner output at this commit
- [ ] 2.2 Add a runner assertion that the counts match the header block (red if someone edits cases without re-measuring), and that every `:needs` case carries a `:ticket` — a dormant case without a named enabler fails the runner (makes the verdict-corpus spec's gap contract enforceable, not incidental)

## 3. File the unindexed verdicts (26 `:ticket nil` cases)

- [x] 3.1 Corpus case tickets filed at planning time (2026-12-28): 26 issues, one per `:ticket nil` **gap** case, metadata key `corpus_case` = case id, each `blocked-by` its family fix ticket (state→4y0, evidence→8ri, default→dl0.7, shape→cse, time→dl0.1, required→dl0.9, secret→dl0.18). At apply, verify coverage: every `:gap true` case with `:ticket nil` maps to exactly one issue (`evidence/attempt-id-no-value` stays ticket-less — it passes today and documents correct behavior)
- [ ] 3.2 Fill the `:ticket` fields in `verdict_cases.edn` with the filed ids in the same commit; re-run the runner (still green, marks unchanged)
- [ ] 3.3 Cross-link: `campanas-dl0.16` gains the corpus as its realization (blocked-by edges set at filing); remaining: the EDN linkage in 3.2 and closing the 26 tickets as their families retire

## 4. Verification

- [ ] 4.1 Full workspace green: `cargo test` (206 tests at import commit)
- [ ] 4.2 Reproduce the divergence-guard: flip one expectation in a scratch copy, confirm the runner fails, revert
