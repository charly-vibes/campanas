# Project status brief

## Purpose / current state

campanas models ecosystem deployments as parallel state machines with declared
barriers, so every state failure is refused before mutating. Position (per
industry census 2026-12): admission-safety layer, complementary to exposure
control — S-pre classes refused; exposure failures bounded via declared seam
machines. Local census (41 witnesses) + industry synthesis (8 trusted
providers, ~214 case-classifications, case-duplicated) done; model v0.1;
next = checker + harness.

## Focus

1. Formalize the machine/barrier schema (declaration format + checker) with
   the liveness meta-property.
2. Falsify the S-pre taxonomy: code 50 public post-mortems (synthesis open
   question 1).
3. Validate the checker against bogart's pipeline (should pass) and vandelay's
   (should find D1/E1/E3 — the model proving it catches real gaps).

## In flight

- census: pinky deployment-failure-census dossier registered 2026-11-30 (collected).
- census: done — local (41 witnesses) + industry synthesis 2026-12-01
  (8 trusted providers, ~214 case-classifications, case-duplicated);
  design v0.1 absorbs verdicts (14 invariants,
  17 machines, exposure seam declared).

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
