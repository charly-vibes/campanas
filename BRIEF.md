# Project status brief

## Purpose / current state

campanas models ecosystem deployments as parallel state machines with declared
barriers, so every reachable state is known and every unmet precondition
refuses before mutating. Currently: design draft + local failure census done;
industry survey registered in pinky (`deployment-failure-census`), not yet run.

## Focus

1. Run the industry survey through catitas; merge with S/P/N verdicts.
2. Formalize the machine/barrier schema (declaration format + checker).
3. Validate the checker against bogart's pipeline (should pass) and vandelay's
   (should find D1/E1/E3 — the model proving it catches real gaps).

## In flight

- census: pinky deployment-failure-census dossier registered 2026-11-30 (collected).
- design: docs/design/parallel-deployment-machines.md v0 (10 invariants, 11 machines).

## Next / ready

See `bd ready`.

## Health + confidence

Green — new repo, docs only, no code debt. Confidence in the thesis: high for
host-side deployment (bogart evidence); medium for registry-side (F-class
failures are declaration-vs-reality and need the survey to confirm coverage).

### Kill criteria (falsifiability — review finding EDGE-008)

The determinism thesis is falsifiable by measurement on the adopt tickets
(campanas-53f):

1. **Coverage:** the checker must flag all known seeded gaps in the vandelay
   declaration (D1, E1, E3) and pass bogart's unchanged. If a seeded,
   human-confirmed gap passes the checker silently, the machine/invariant set
   is incomplete and the thesis fails *for that class*.
2. **False-refusal rate:** on bogart's real pipeline, < 1 refusal per 10
   applies may be caused by the checker itself (not the pipeline). Above that,
   the model is over-constraining — "deterministic" that blocks work is
   operationally failed and must be re-scoped.
3. **Enforcement honesty (invariant 11 self-check):** if the enforcement
   diff ever reports declared-but-not-enforced gates for the checker's own
   gates, the project's gate story fails its own test.

Kill action: re-scope to the subset of classes the invariants demonstrably
refuse (as ddl did), or archive.
