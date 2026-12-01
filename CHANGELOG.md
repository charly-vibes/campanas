# Changelog

All notable changes to campanas.

## [Unreleased]

## [0.2.0] - 2026-12-01

- 2026-12-01: checker P0 fixture corpus expansion (campanas-51x) — corpus now indexes all 16 invariants (design §Red→green): inv-7 verification, inv-13 non-empty-set, inv-5 default-:equal, inv-15 :mutually-exclusive pairs landed; new schema rules — :authorization requires :principal + :session-kind and refuses boolean-style :approved (inv-10/R6), precondition :state must be a symbol (shape-only). RO5U: 2 findings fixed red→green (misplaced :approved/:principal/:session-kind on non-authorization refuse — failure-open direction closed). 39/39 green, zero warnings.

## [0.1.0] - 2026-12-01

- 2026-12-01: checker crate P0 (campanas-51x) — EDN Value model (reader-output contract) + fail-closed schema validation (machine table, declarations, barriers); 8/8 fixtures green; rule-of-5 ×2 applied. P1 core gated on campanas-823 (external EDN reader).
- 2026-11-30: repo init — design draft (parallel deployment machines), local failure census from pi+omp 2026-11, pinky investigation registered, beads ticket chain. (campanas-4oq)
