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
