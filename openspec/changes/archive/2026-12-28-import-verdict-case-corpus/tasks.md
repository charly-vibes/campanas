# Tasks

## 1. Import the corpus verbatim (campanas-dl0.16)

- [x] 1.1 Re-verified at f636d49 (2026-12-28): `git apply --check` clean in a scratch worktree
- [x] 1.2 Applied (commits `56e0b5d66c`); committed with catitas provenance + scoped gitleaks allowlist for the fixture's synthetic tokens
- [x] 1.3 Runner reproduces the baseline exactly (`49/57, 2/57, 3/16, pending 3`), suite green

## 2. Pin the baseline in the corpus header

- [x] 2.1 `:baseline` key in the EDN (date + commit + the six counts), header documents the update-only-when-re-measuring rule (commit `430ba86b39`)
- [x] 2.2 Runner asserts the report equals `:baseline` (six counts) and every `:needs` case carries a `:ticket`; verified red on a flipped expectation (gap contract + baseline drift both trip), reverted

## 3. File the unindexed verdicts (26 `:ticket nil` cases)

- [x] 3.1 Corpus case tickets filed at planning time (2026-12-28): 26 issues, one per `:ticket nil` **gap** case, metadata key `corpus_case` = case id, each `blocked-by` its family fix ticket (state→4y0, evidence→8ri, default→dl0.7, shape→cse, time→dl0.1, required→dl0.9, secret→dl0.18). At apply, verify coverage: every `:gap true` case with `:ticket nil` maps to exactly one issue (`evidence/attempt-id-no-value` stays ticket-less — it passes today and documents correct behavior)
- [x] 3.2 All 26 `:ticket nil` gap cases backfilled with `campanas-<id>`; `evidence/attempt-id-no-value` stays nil (passes today); runner re-run: same report, marks unchanged
- [x] 3.3 `campanas-dl0.16` carries the realization note and is closed with evidence; the 26 case tickets stay open (blocked-by their family fixes) until families retire

## 4. Verification

- [x] 4.1 Workspace green: 206 passed, 0 failed
- [x] 4.2 Divergence guard reproduced: `evidence/drill-stale` expectation flipped → runner failed on the gap contract AND the baseline assertion; reverted
