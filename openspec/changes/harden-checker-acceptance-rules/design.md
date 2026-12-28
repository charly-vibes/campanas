# Design

## Context

Root cause (verified): the checker enumerates bad states and admits everything
else — four sites (`compare.rs` state eval, `compare.rs:1540+`/`1626+` evidence
evals, `compare.rs:556-600` non-empty-set, `schema.rs:770` flip-pin early
return). 43 of 54 wrong corpus verdicts sit in the six families this change
fixes. The 2026-12-27 evaluation leaves five contested semantics as open
questions with stated assumptions; this design adopts those assumptions as
proposed defaults and marks where a decision flips tasks.

## Goals / Non-Goals

**Goals:**
- Replace allowlist-invert with define-what-is-acceptable at all four sites:
  per-machine passing-state sets, per-predicate evidence allowlists, key
  closure at every map level, operation-keyed required sets, value-content
  evaluation, safe-side defaults.
- Retire 43 gap marks with per-family red→green cycles.
- Carry a committed disposition for every conflicting existing test.

**Non-Goals:**
- Time and secrets (separate change), CLI wiring, release wiring
  (dl0.28/dl0.29 stay adopter-side), schema/grammar redesign (campanas-51x
  v0.2 diff is a different track).

## Decisions

- **Rehearsal carve-out (Open Question 1, resolved during apply)**: the
  rehearsal base has NO required-check entries (`:rehearsal []`), and the
  default-safety drill default stays legal on `:low`-risk work only —
  c5's rehearsal shape keeps it, a high-risk deploy's verification may
  not stand on a default (dl0.7 wins the dl0.7/dl0.8 disagreement).
- **Passing states are table-declared, not inferred**: each machine's table
  entry gains an explicit `:passing` outcome subset. Inference from machine
  kind was rejected — `:expired-refused` shows the same outcome keyword can be
  a passing terminal for one machine and a failure for another; declaring it
  keeps adoption tables honest. Canonical table updated first; adopter tables
  inherit the canonical default and may extend, never shrink (dl0.22
  direction).
  **Amended during apply (see DISPOSITION.md)**: inheritance is EXPLICIT per
  adopter — by-name defaulting (an adopter `:passed` matching canonical
  `:pass`) would silently adopt a mismatched vocabulary, so every non-
  declared-empty machine in every mirror declares its own `:passing`; the
  schema requires it. `:declared-empty` machines stay exempt.
- **Evidence allowlists are per-predicate constants** in the checker, mirroring
  the corpus's evidence family: `:verification` keeps its broader contract;
  `:authorization`/`:presence`/`:non-empty-set` accept `:known`-shaped
  consistent evidence only — `:contradicted` refuses at the predicate that
  checks the field. Rationale: dl0.6's per-predicate pattern generalizes; a
  global "contradiction refuses everywhere" pre-pass was considered and
  rejected because some predicates (e.g. record-registry presence) legitimately
  evaluate evidence *about* contradictions.
- **Key closure via one shared validator**, applied at every map level the
  reader touches (operation, barrier, precondition, field spec, bundle surface,
  table entry) rather than per-site allowlists — one refusal shape
  (`unknown key <k> at <path>`), one test family.
- **Required sets keyed on operation kind** (design v0.1's kind-keyed required
  fields, the RO5U-003 follow-up): deploy ⇒ gate + config + verify + record;
  bootstrap/rollback/rehearsal get their own sets from the canonical table.
  The evaluation's assumption (bogart's set) is the seed.
- **Low-risk exemption stays declarable** (vandelay's runbook check depends on
  it) with the exemption visible in diagnostics when a required check is
  absent; the separate `:check` operation that would close the `:low` bypass
  is **deferred** — record as follow-up, not in this change.
- **Health expectation via a `:expect` key** on the precondition (evaluation's
  assumption; the `:consistency`-pairing alternative needs no new key but is
  easier to forget) — `value/health-no-expectation` becomes expressible.
- **Default-vs-drill**: a default-safety record never proves a restore drill on
  a high-risk deploy (dl0.7 wins over dl0.8's lenient reading). Both dl0.8
  corpus cases (`evidence/drill-self-claimed`,
  `evidence/unlockable-without-bundle`) are evidence-family marks retired by
  task 4 — dl0.8 closes there, not in the time-and-secrets change.
- **Test disposition committed per family**: each fix batch carries a table —
  for each of the 11 `liveness_red_first.rs` should-proceed cases and the
  adoption fixtures: update-expected / gap-mark / delete, decided before the
  fix lands (prevents regression-by-re-greening).

## Risks / Trade-offs

- **8/11 liveness cases flip**: the suite goes red during the work; the
  disposition table is what keeps this deliberate instead of exploratory.
- **Stricter closure may refuse real adopter declarations**: the corpus's
  must-proceed twins plus the adoption tables are the guard — any new false
  refusal surfaces as a twin failure, not silently.
- **`:passing` migration touches the canonical table and both mirrors**:
  ship the table change and checker rule in the same commit (a rule without
  the table data refuses everything).

## Open Questions

- Does any legitimate declaration gate on a failing state (rehearsal of a
  refusal path)? Assumed no; if yes, `:passing` needs a rehearsal carve-out.
- Is the required-set for `bootstrap` gate-free by design? Assumed yes (first
  deploy has no prior gate); confirm against the bogart bootstrap fixture
  during apply.
