# Parallel deployment machines — design draft v0

Status: draft, pre-implementation. Feeding evidence:
`docs/investigation/2026-11-deployment-failure-census.org` (43 local failure
witnesses) and the pinky investigation `deployment-failure-census` (industry
survey, in flight).

## Thesis

A deployment fails for one of two reasons:

1. a *reachable state nobody declared* — the system entered a configuration
   that no machine has a transition for, so behavior is undefined; or
2. an *undeclared invariant* — a fact that was assumed (docs match box,
   gate covers the change, artifact is the commit) but never checked.

Both are eliminated the same way: enumerate the states, attach every guard to
a declared precondition, and refuse any transition whose preconditions are not
observable. Determinism is not "nothing ever breaks" — it is "the set of
things that can happen is known, and each one is either refused, bounded, or
recorded with a restore path."

## Why parallel machines (not one pipeline)

A single sequential pipeline hides the joins. The census shows failures live
*at the joins*: artifact vs live base (C1, C2), config vs install (E1),
scope vs corpus (E2), version vs tag vs workflow (F6), gateway vs surface
(G7), docs vs box (E3). Modeling each concern as its own machine makes the
joins explicit synchronization points with declared preconditions, instead of
implicit "happens to run before."

One machine per concern, all executable in parallel where independent:

| Machine | Owns | Key states |
|---|---|---|
| M-version | what ships, semantically | declared → derived → frozen |
| M-build | artifact construction | clean-tree → built → digest-stamped |
| M-gate | proof obligations | declared (non-empty) → ran → green/red |
| M-config | deploy configuration | carried-digest / remotely-managed → matches-install-table |
| M-publish | registries (crates.io, npm, homebrew) | order-resolved → dry-run → published → mirrored |
| M-install | artifact on host | staged → installed → activated |
| M-flip | the live pointer | base-verified → flipped → (noop if already live) |
| M-verify | post-conditions | liveness ∧ pinned-read → pass/fail |
| M-record | attempt history | append per attempt (refusals kept forever) |
| M-restore | undo path | previous-release-known → restored |
| M-docs | docs == probed reality | generated-from-probe → stale-detected |

## Invariants (the refusal vocabulary)

Every incident class in the census reduces to one of these invariants. Each is
stated as a machine-checkable precondition:

1. **Refusal before mutation.** No machine mutates the world until every guard
   of every machine that shares the join has passed read-only. (kills E1, E2,
   D1, F3, F4, G4)
2. **Check under lock.** A precondition observed before acquiring exclusive
   access is re-verified after. (kills C1, C2)
3. **Closed outcome taxonomy.** An attempt ends in exactly one of
   `refused | failed | restored | noop | applied`. Partial states are not
   outcomes and never feed ordering or restore decisions. (kills C5, G5, H2)
4. **Bounds on every wait.** Any wait for an external event carries an
   attempt × interval bound; exhaustion is a failed check, never a hang.
   (kills G3)
5. **Identity travels with the artifact.** Commit, digest, config digests,
   gate report, pinned read: the artifact carries what it was built against,
   and the apply refuses a mismatch. (kills A1, A3, A4, E4)
6. **Declaration == extraction.** Gate sets, publish lists, unit env, and doc
   claims are extracted from config/probe, never from prose; a diff between
   declared and extracted is a finding. (kills B2, B4, F4, E3, H5)
7. **Restore is pre-declared.** A machine may only enter a mutating state if
   the undo path is already known and reachable. (kills D2, G1)
8. **One record per attempt, append-only.** Refusals are the most valuable
   records; they are never pruned. (kills H2)
9. **First deploy is a first-class state.** Absence of previous state is a
   modeled state (bootstrap), not an error path discovered at runtime.
   (kills D1)
10. **Authorization is an identifier.** Every mutating join records *who*
    approved it, not *that* it was approved. (kills H3)

## Join semantics

Machines synchronize at barriers. A barrier is a set of preconditions, one
per participating machine:

```
FLIP barrier := M-install.staged ∧ M-flip.base-verified(under lock)
            ∧ M-gate.green(non-empty set) ∧ M-config.matches-install-table
            ∧ M-record.slot-open ∧ M-restore.previous-known
```

A barrier either fires (all preconditions observable) or refuses, naming the
first unmet machine. The refusal is itself a record in M-record.

## What is deliberately out of scope (until the census says otherwise)

- Content of the gates (what to test) — that is each repo's business; campanas
  owns the *shape* (declaration, exit-status carrier, scope, digest).
- Business-level go/no-go — the authorization identifier exists so a human or
  an agent can be the approver; the identity, not the judgment, is modeled.
- Hardware and network substrate failures — bounded by invariant 4; deeper
  modeling waits for the industry census verdicts.

## Roadmap (tickets in beads)

1. `census` — run the industry survey through catitas; merge into this doc
   with S/P/N verdicts per failure class (the wild shape).
2. `model` — formalize the machine table + barrier DSL (schema first, then a
   checker that validates a deployment declaration against the machines).
3. `harness` — host-free test harness (temp tree, stub systemctl) proving each
   refusal fires before any mutation; red→green per invariant.
4. `adopt` — extract bogart's pipeline as the first real deployment
   declaration and run the checker against it; then vandelay (which should
   surface D1, E1, E3 as checker findings, proving the model catches them).
