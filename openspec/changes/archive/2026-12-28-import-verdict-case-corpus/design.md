# Design

## Context

The corpus exists as a reviewed, execution-verified patch (76 cases, runner,
566 lines) produced by the 2026-12-27 evaluation and re-verified 2026-12-28 in
a scratch worktree: applies cleanly to `a35df25`, runner reports
`false proceeds 49/57, leaks 2/57, false refusals 3/16, pending 3`, 206 tests
green. The task is faithful import, not re-authoring.

## Goals / Non-Goals

**Goals:**
- Land the corpus + runner unchanged as the pinned measurement baseline
  (campanas-dl0.16).
- Make the 26 `:ticket nil` cases traceable: file them as bd issues during
  apply, with the case id in each issue body.
- Keep `cargo test` green at the import commit (gap marks do the measuring).

**Non-Goals:**
- Any checker behavior change (belongs to the hardening changes).
- Deciding the five contested semantics — the corpus only measures them.
- Editing case expectations or rule statements during import.

## Decisions

- **Import verbatim** (fidelity over polish): the artifact underpinning the
  corpus was rule-of-5 reviewed and every quantitative claim replicated; editing
  cases on the way in would break the review chain. `:gap true` stays on the
  same 54 cases.
- **Baseline pinned in the corpus header**, not in a separate doc: the header is
  what the runner output must reproduce, so drift is a test failure.
- **Unfiled tickets during apply, not before**: each `:ticket nil` case gets a
  bd issue referencing `rule/<case>`, and the EDN's `:ticket` field is filled in
  the same commit — keeping the corpus the index.
- **Runner stays assertion-only**: no new CLI, no JSON reports — the value is
  the green suite + divergence failure, and `verdict-corpus` spec holds the
  contract.

## Risks / Trade-offs

- **Rebase order matters**: any dl0.x fix landing before import may flip gap
  marks and make the patch's context lines not apply — mitigate: import first
  (this change precedes the hardening changes), re-verify with
  `git apply --check` before apply.
- **Green-by-marking can hide scale**: 54 marked failures keep CI green; that
  is by design (measure, don't block), but the baseline in the header must be
  quoted whenever the checker is discussed, or the false proceeds get forgotten.
- **3 dormant cases** stay `:needs` here; they wake in
  `harden-checker-time-and-secrets` when `:reference-time` plumbing exists.
