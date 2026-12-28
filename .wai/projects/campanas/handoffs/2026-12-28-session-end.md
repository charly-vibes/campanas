---
date: 2026-12-28
project: campanas
phase: implement
---

# Session Handoff

## What Was Done

<!-- Summary of completed work -->

## Key Decisions

<!-- Decisions made and rationale -->

## Gotchas & Surprises

<!-- What behaved unexpectedly? Non-obvious requirements? Hidden dependencies? -->

## What Took Longer Than Expected

<!-- Steps that needed multiple attempts. Commands that failed before the right one. -->

## Open Questions

<!-- Unresolved questions -->

## Next Steps

<!-- Prioritized list of what to do next -->

## Context

### git_status

```
 M .whisper/branches/main/notes.md
?? .whisper/branches/beads-semantics-block/
```

### open_issues

```
○ campanas-dl0 P1 [epic] Evaluation 2026-12-22: campanas is safe to use as a release gate
├── ○ campanas-dl0.1 P1 [bug] checker: refuse extraction bundles older than a declared limit
├── ○ campanas-dl0.17 P1 [bug] checker: secrets are printed in record events and stderr (inv-15)
├── ○ campanas-dl0.26 P1 [bug] vandelay: E3 check refuses when the runbook has drifted (re-extract before checking)
├── ○ campanas-dl0.27 P1 [bug] bogart: campanas-check evaluates freshly extracted evidence
├── ○ campanas-dl0.2 P2 [bug] vandelay: campanas-check never reaches E3 because D1 is expected to refuse
├── ○ campanas-dl0.4 P2 [bug] ci: just test skips the 23 edn-vibes conformance tests
├── ○ campanas-dl0.10 P2 [bug] checker: evidence observed in the future counts as fresh (inv-14)
├── ○ campanas-dl0.11 P2 [bug] schema: :max-wait accepts any string, e.g. "banana" (inv-4)
├── ○ campanas-dl0.14 P2 [bug] schema: refuse unknown keys on preconditions
├── ○ campanas-dl0.18 P2 [bug] checker: secret scan misses :operation, :default values and string map keys
├── ○ campanas-dl0.20 P2 [bug] reader: deeply nested EDN overflows the stack instead of refusing
├── ○ campanas-dl0.28 P2 vandelay: release flip stops when campanas refuses
├── ○ campanas-dl0.29 P2 bogart: release apply stops when campanas refuses
├── ○ campanas-dl0.30 P2 adopters: run a pinned campanas build, not target/debug
├── ○ campanas-dl0.15 P3 [bug] time: parse_timestamp accepts trailing text after a numeric offset
├── ○ campanas-dl0.19 P3 [bug] checker: "slovakia-region" is refused as a secret (akia substring)
├── ○ campanas-dl0.23 P3 cli: add --help and --version
├── ○ campanas-dl0.24 P3 [bug] cli: default table only resolves from the campanas repo root
└── ○ campanas-dl0.25 P3 docs: README does not say how to build or run campanas check
○ campanas-l3s P1 [bug] checker CLI: barrier-order cycle check never runs (barrier_order_cycles is test-only)
○ campanas-lbm P1 [bug] checker: secret/in-source proceeds wrongly (should refuse)
○ campanas-t6q P1 [bug] checker: time/state-undated proceeds wrongly (should refuse)
○ campanas-w13 P1 [bug] checker: time/state-in-future proceeds wrongly (should refuse)
○ campanas-64z P2 repo: license conflict — LICENSE Apache-2.0 vs checker Cargo.toml MIT vs edn-vibes none

--------------------------------------------------------------------------------
Total: 25 issues (25 open, 0 in progress)

Status: ○ open  ◐ in_progress  ● blocked  ✓ closed  ❄ deferred
Priority: P0–P4 (label only; not a status icon)
```

