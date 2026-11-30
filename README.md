# campanas

> *campanas* — bells: the thing that rings when a release goes out, and the
> thing you can hear from anywhere when it goes wrong.

Deployment management for the **charly-vibes / dulce-de-leche** ecosystem:
model deployment so that it is *deterministic* — failures are impossible not
because nothing breaks, but because the set of things that can happen is
known, and each is refused, bounded, or recorded with a restore path.

## The idea in one line

**Parallel state machines** — one per deployment concern (version, build,
gates, config, publish, install, flip, verify, record, restore, docs) —
synchronizing at declared barriers where every precondition is observable;
refusal before any mutation; one append-only record per attempt.

## Layout

```
docs/design/parallel-deployment-machines.md    the model draft (invariants + barriers)
docs/investigation/2026-11-deployment-failure-census.org   43 local failure witnesses
.agents/notes/                                 working notes (.org)
```

## Evidence sources

- pi + omp session corpus, 2026-11 (2 785 sessions, via `terapia`)
- bogart `openspec/changes/add-release-pipeline` (the mature refusal machine)
- vandelay `scripts/release_flip.sh` (the young system failing where bogart hardened)
- pinky investigation: `deployment-failure-census` (industry survey, in flight)
- precedent: wild `docs/integration-failures.md` (112 cases, S/P/N verdicts)

## Ecosystem

GitHub topics: `charly-vibes` + `dulce-de-leche`. Tracked with wai, beads
(`bd`), org notes.
