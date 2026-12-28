# Project status brief

## Purpose / current state

campanas 0.3.0 is released (2026-12-28): an admission-safety checker for the
charly-vibes deployment ecosystem — pure validation of declarations against
the machine table, refusal before any mutation. The verdict corpus pins the
semantics (57 refusal + 16 proceed cases; measured baseline 0 false
proceeds, 0 leaks, 59 refusals, 17 should-proceed, 0 pending). Both adopters
(vandelay, bogart) run the HEAD contract with the pinned release install.
The README's CLI synopsis is stamped from the binary (`just
readme-synopsis`); a kaya research record (`.kaya/ledger.jsonl`) compiles
the repo's git + wai artifacts.

## Focus

campanas-dl0.28 / campanas-dl0.29 — release-path wiring: vandelay's flip and
bogart's apply stop when campanas refuses. These are the last open items
under the epic campanas-dl0 (Evaluation 2026-12-22: campanas is safe to use
as a release gate).

## In flight

none

## Blocked / waiting

none

## Next / ready

- campanas-dl0.28 — vandelay: release flip stops when campanas refuses
- campanas-dl0.29 — bogart: release apply stops when campanas refuses

## Parked

none
