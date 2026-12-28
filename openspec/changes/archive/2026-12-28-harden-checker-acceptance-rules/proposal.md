# Proposal

## Why

The checker "lists what is bad and lets the rest through" (root cause, verified
at four code sites): a `:M-gate :state :red` precondition proceeds when the gate
is red (`campanas-4y0`), `:authorization`/`:presence`/`:non-empty-set` accept
`:contradicted` evidence outside `:verification` (`campanas-8ri`; dl0.6 covers
only that predicate), unknown keys skip checks outside preconditions — a
`:flip-tol` typo silently bypasses the tool-pin (`campanas-cse`; dl0.14 closes
precondition keys only), defaults with every flag false still proceed (dl0.7),
and seeing a check fail counts as passing it (dl0.12/dl0.13). Fixing the 28
open dl0.x sub-tickets one predicate at a time leaves gaps; the fix is to define
what is acceptable, not to enumerate what is bad. 43 of the corpus's 54 wrong
verdicts sit in these six families (state 4, evidence 14, default 2, value 6,
shape 9, required 8).

## What Changes

- **Passing-state semantics**: a `:state` precondition is satisfied only by a
  state in the machine's declared *passing* set (`:red`, `:fail`,
  `:expired-refused` refuse). **BREAKING** for declarations that intentionally
  gate on a failing state (none exist in adoption tables).
- **Evidence-state allowlists per predicate**: each predicate class declares
  which evidence states it accepts; `:declared`/`:contradicted` pass only where
  the predicate's contract says so, never as universal admits.
- **Key closure at every level**: unknown keys in operation, barrier, field,
  bundle-surface, and table maps refuse (`:flip-tol` is a refusal, not a skip).
- **Required-set per operation**: the operation kind decides which machines must
  be checked (`required/deploy-no-gate`, `required/deploy-no-config`, … refuse);
  adopter tables may add rules, never drop canonical ones (dl0.22).
- **Value semantics**: a precondition observing a failed value is not satisfied
  by the observation (`value/health-no-expectation`, dl0.12; exclusivity,
  dl0.13).
- **Default safety**: a default-safety record with every flag false never
  proves a restore drill (dl0.7); defaults are safe-side only.
- Test disposition plan for the conflicting suites: per-case update-vs-gap-mark
  decision committed with each fix batch (8/11 `liveness_red_first.rs`
  should-proceed cases are expected to refuse under the new rules; the bogart
  mirror among them).

## Capabilities

### Modified Capabilities

- `checker`: adds the acceptance-rule requirements (passing states, evidence
  allowlists, key closure, required sets, value semantics, default safety) to
  the existing purity/verdict contract; no existing requirement is weakened.

## Impact

- `checker/src/schema.rs` (state + key closure), `checker/src/compare.rs`
  (evidence allowlists, required-set derivation, value semantics),
  `checker/tests/liveness_red_first.rs` + adoption fixtures (dispositions).
- Measured by `verdict-corpus`: retires 43 gap marks. Baseline
  (49/57 false proceeds, 2/57 leaks, 3/16 false refusals) is the before.
- Five semantic decisions inherited from the 2026-12-27 evaluation's open
  questions (required-check set, low-risk exemption, default vs restore drill,
  health-expectation key, adopter-table extensibility) land as design decisions
  with the evaluation's stated assumptions as proposed defaults — recorded in
  design.md, revisitable before apply.
- **Ticket-closure matrix** (corpus case tickets → closing change): this change
  closes dl0.6/7/8/9/11/12/13/14/21/22 plus the state-family tickets filed by
  the corpus import; `harden-checker-time-and-secrets` closes
  dl0.1/10/15/17/18/19.
- **Apply order**: `import-verdict-case-corpus` first (both hardening changes
  retire its gap marks and quote its runner output); then this change and
  `harden-checker-time-and-secrets` in either order; `checker-cli-and-repo-hygiene`
  CI widening after the corpus import.
