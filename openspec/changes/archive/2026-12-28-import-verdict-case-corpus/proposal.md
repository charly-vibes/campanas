# Proposal

## Why

The checker proceeds on 49/57 must-refuse inputs and leaks a token on 2 more
(verified baseline, 2026-12-28 run of the verdict-case runner). The 2026-12-22
gate-readiness evaluation plus the 2026-12-27 independent evaluation
(campanas-dl0.16, catitas `c8abdbe2`) both conclude the same thing: there is no
pinned should-refuse corpus, so every rule fix is blind and every regression is
silent. dl0.16 ("measure the false-proceed rate over a SHOULD-REFUSE corpus")
calls for exactly this.

## What Changes

- Import the 76-case verdict corpus (`verdict_cases.edn`, 406 lines) and its
  runner test (`verdict_cases.rs`) into `checker/tests/` — the patch produced by
  the 2026-12-27 evaluation, verified to apply cleanly to `a35df25`.
- Every case is a base that proceeds plus the smallest change that should decide
  the verdict; each must-refuse case has a near-identical must-proceed twin so a
  fix cannot pass by refusing everything.
- Known-wrong verdicts carry `:gap true` (54 today: 49 false proceeds, 2 token
  leaks, 3 false refusals; 3 cases pending `:needs`). The runner fails if a gap
  starts passing or a fixed gap keeps its mark — the suite stays green while
  measuring.
- 26 wrong verdicts carry `:ticket nil`; filing them is part of this change so
  the corpus is the tracker's index, not chat prose.

## Capabilities

### New Capabilities

- `verdict-corpus`: the pinned should-refuse/must-proceed corpus and its
  match-or-mark contract — what the runner requires of the checker, how gaps are
  marked and retired, and what CI sees.

## Impact

- `checker/tests/fixtures/verdict_cases.edn`, `checker/tests/verdict_cases.rs` —
  added; no checker behavior change (the checker itself is untouched).
- Baseline numbers pinned in the corpus header must match the runner output;
  `cargo test` stays green.
- Downstream: `harden-checker-acceptance-rules` and
  `harden-checker-time-and-secrets` measure their fixes by retiring gaps in this
  corpus; `checker-cli-and-repo-hygiene` widens CI to run it for the whole
  workspace.
