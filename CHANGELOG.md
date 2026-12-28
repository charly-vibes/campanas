# Changelog

All notable changes to campanas.

## [Unreleased]

## [0.3.0] - 2026-12-28

- 2026-12-28: checker CLI + corpus endgame (campanas-cr3; changes checker-cli-and-repo-hygiene, harden-checker-time-and-secrets, harden-checker-acceptance-rules, import-verdict-case-corpus, all applied + archived). `campanas check --table/--declaration/--extraction [--reference-time]` with embedded canonical table default, `--help/--version`; EDN reader depth bound 100; verdict corpus imported — baseline `{:false-proceeds 0 :should-refuse 59 :leaks 0 :false-refusals 0 :should-proceed 17 :pending 0}`, 211 tests green. **Breaking (acceptance rules):** every machine now REQUIRES a `:passing` outcome subset (campanas-4y0); canonical derivation flags (`:requires-constraints`, `:requires-operator`) ride along on M-install/M-record and cannot be dropped by adopters (dl0.22). Time: freshness derives from the caller's `:reference-time` only — the checker never reads a clock; refusal details redact secret-shaped material and the scan covers operation values, records and extracted sources. Adoption: vandelay + bogart migrated to the HEAD contract (gate probe, `:expect` on feasibility reads, operator identity, pinned `~/.local/bin/campanas` install); adoption digests re-pinned (dl0.26/27/2/30).

## [0.2.0] - 2026-12-01

- 2026-12-01: checker P0 fixture corpus expansion (campanas-51x) — corpus now indexes all 16 invariants (design §Red→green): inv-7 verification, inv-13 non-empty-set, inv-5 default-:equal, inv-15 :mutually-exclusive pairs landed; new schema rules — :authorization requires :principal + :session-kind and refuses boolean-style :approved (inv-10/R6), precondition :state must be a symbol (shape-only). RO5U: 2 findings fixed red→green (misplaced :approved/:principal/:session-kind on non-authorization refuse — failure-open direction closed). 39/39 green, zero warnings.

## [0.1.0] - 2026-12-01

- 2026-12-01: checker crate P0 (campanas-51x) — EDN Value model (reader-output contract) + fail-closed schema validation (machine table, declarations, barriers); 8/8 fixtures green; rule-of-5 ×2 applied. P1 core gated on campanas-823 (external EDN reader).
- 2026-11-30: repo init — design draft (parallel deployment machines), local failure census from pi+omp 2026-11, pinky investigation registered, beads ticket chain. (campanas-4oq)
