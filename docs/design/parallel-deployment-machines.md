# Parallel deployment machines — design draft v0

Status: draft, pre-implementation. Feeding evidence:
`docs/investigation/2026-11-deployment-failure-census.org` (41 failure
witnesses; count derived by `just census-check`, never hand-maintained) and
the pinky investigation `deployment-failure-census` (industry survey, in
flight — primary evidence; the local census is a single-operator hypothesis
generator).

## Definitions

- **Machine** — one concern owning its states, transitions and guards.
- **Join** — a point where two machines' facts must agree (artifact vs live
  base, config vs install, docs vs box).
- **Barrier** — a declared set of join preconditions; fires when all are
  observable, refuses (naming the first unmet machine) otherwise.
- **Refusal** — a bounded, recorded non-transition: the deploy attempt ends
  before mutating, with the reason in M-record.
- **Kills X** — "after this invariant, census incident X is unrepresentable:
  the transition that produced it refuses." Coverage claim below is
  auditable: every one of the 41 census ids is tagged to exactly the
  invariant(s) that refuse it.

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

A single sequential pipeline hides the joins. A countable minority of the
census failures live at joins — 14 of 41 witnesses (B6, C1–C4, D1, E1–E3,
F2, F4, F6, G7, H1) involve two or more machines — but most witnesses are
single-machine failures (stale tree A1, exec bit A4, empty gate set B1,
always-green meter B2, 403 header F1, URL encoding G2, disk reserve G4).
Modeling each concern as its own machine makes the joins explicit
synchronization points with declared preconditions, instead of implicit
"happens to run before" — and gives single-machine failures a named owner.

One machine per concern, all executable in parallel where independent:

| Machine | Owns | Key states |
|---|---|---|
| M-version | what ships, semantically | declared → derived → frozen |
| M-build | artifact construction | clean-tree → built → digest-stamped |
| M-gate | proof obligations | declared (non-empty) → report → required → green/red |
| M-config | deploy configuration | carried-digest / remotely-managed → matches-install-table |
| M-credential | deploy credentials | declared → fresh-at-start → fresh-at-publish / expired-refused |
| M-publish | registries (crates.io, npm, homebrew) | order-resolved → dry-run → published → post-verified → mirrored |
| M-install | artifact on host | staged → installed → activated |
| M-flip | the live pointer | base-verified → flipped → (noop if already live) |
| M-verify | post-conditions | liveness ∧ pinned-read → pass/fail |
| M-record | attempt history | append per attempt (refusals kept forever) |
| M-restore | undo path | previous-release-known → restored → verified |
| M-target | deploy targets (fleet) | declared-empty in v0: single-host only |
| M-docs | docs == probed reality | generated-from-probe → stale-detected |

M-credential and M-target are declared but **empty by design in v0**: their
states exist so a declaration that needs them is checkable, while their
transitions stay out of scope until the industry census verdicts arrive.

## Invariants (the refusal vocabulary)

Every incident class in the census reduces to one of these invariants. Each is
stated as a machine-checkable precondition:

1. **Refusal before mutation.** No machine mutates the world until every guard
   of every machine that shares the join has passed read-only. (kills E1, E2,
   D1, F3, F4, G4)
2. **Check under lock.** A precondition observed before acquiring exclusive
   access is re-verified after. Where a lock exists (release path, git ref
   compare-and-swap) it is held across the check–install window. (kills C1,
   C2, C3, C4)
3. **Closed outcome taxonomy.** An attempt ends in exactly one of
   `refused | failed | restored | noop | applied`. Partial states are not
   outcomes and never feed ordering or restore decisions. (kills C5, G5, H2)
4. **Bounds on every wait.** Any wait for an external event carries an
   attempt × interval bound; exhaustion is a failed check, never a hang.
   (kills G3)
5. **Identity travels with the artifact.** Commit, digest, config digests,
   gate report (with its *scope*), pinned read, and version stamps: the
   artifact carries what it was built against, and the apply refuses a
   mismatch. (kills A1, A2, A3, A4, E4, F7, F8, G2)
6. **Declaration == extraction.** Gate sets (non-empty), publish lists, unit
   env, gate placement (ci vs post-apply), and doc claims are extracted from
   config/probe, never from prose; a diff between declared and extracted is a
   finding — including cross-source consistency (gateway config vs surface
   registry). (kills B1, B2, B3, B4, B5, E3, G6, G7, H5)
7. **Restore is pre-declared.** A machine may only enter a mutating state if
   the undo path is already known and reachable. (kills D2, G1)
8. **One record per attempt, append-only, dedupe-checked.** Refusals are the
   most valuable records; they are never pruned. (kills H2, H4)
9. **First deploy is a first-class state.** Absence of previous state is a
   modeled state (bootstrap), not an error path discovered at runtime.
   (kills D1)
10. **Authorization is an identifier.** Every mutating join records *who*
    approved it, not *that* it was approved. (kills H3)
11. **Enforcement is extracted and diffed; bypass is a recorded state.** The
    gates that *actually ran* — and the ones that were skipped — are
    extracted from the enforcement chain and diffed against the declaration;
    a gate that ran-but-didn't-enforce or a bypassed gate is a finding, and
    a bypass is only ever a recorded state (authorization identifier +
    reason), never an undocumented one. (kills B6, H1)
12. **Unlockable joins re-verify after the join.** Third-party joins
    (registries, mirrors, gateways) hold no lock anyone controls: the
    preflight contract is declared (request shape, credentials, order), the
    post-join state is re-verified (published digest == artifact digest),
    and the conflict rule + rollback path are declared *before* the join.
    (kills F1, F2, F5, F6)

Coverage: the twelve invariants tag all 41 census ids. The audit trail is
mechanical: every id above appears in the census tables, and
`just census-check` refuses when tables and prose drift.

## Join semantics

Machines synchronize at barriers. A barrier is a set of preconditions, one
per participating machine:

```
FLIP barrier := M-install.staged ∧ M-flip.base-verified(under lock)
            ∧ M-gate.green(non-empty set) ∧ M-config.matches-install-table
            ∧ M-credential.fresh-at-publish ∧ M-record.slot-open
            ∧ M-restore.previous-known
```

A barrier either fires (all preconditions observable) or refuses, naming the
first unmet machine. The refusal is itself a record in M-record. Barriers
come in two declared kinds:

- **Locked joins** (host release path, git ref compare-and-swap) — exclusive
  access exists; invariant 2's check-under-lock applies. The FLIP barrier
  above is one.
- **Unlockable joins** (registries, mirrors, gateways) — nobody controls the
  other side; invariant 12 applies instead: declare the contract, re-verify
  after the join, pre-declare conflict rule and rollback:

```
PUBLISH barrier := M-version.frozen ∧ M-build.digest-stamped
                ∧ M-gate.green(non-empty set) ∧ M-credential.fresh-at-start
                ∧ M-publish.order-resolved ∧ M-record.slot-open
PUBLISH post-join := M-publish.post-verified(published digest == artifact digest)
                  ∧ M-publish.rollback-path(yank/revert) declared
```

## What is deliberately out of scope (until the census says otherwise)

- Content of the gates (what to test) — that is each repo's business; campanas
  owns the *shape* (declaration, exit-status carrier, scope, digest).
- Business-level go/no-go — the authorization identifier exists so a human or
  an agent can be the approver; the identity, not the judgment, is modeled.
- Hardware and network substrate failures — *partial* coverage by design:
  hangs are bounded (invariant 4), failed/corrupt transfers are refused and
  recorded (invariants 1, 3, 8), but silent substrate corruption mid-deploy
  is an open question for the industry census, not a solved class.
- Data/schema migrations and downstream consumers (caches, old clients) —
  absent from the local corpus only because bogart is database-less; named
  here so the silence is declared, not accidental. The census decides
  out-of-scope vs missing-machine.
- Fleet/multi-target rollout (canary percentages, regional skew) — M-target
  is declared-empty in v0; this model is single-host + registries until the
  survey verdicts say otherwise.
- Liveness meta-property (deadlock-freedom proofs between barriers, measured
  false-refusal rate) — required before the checker (roadmap 2) ships;
  invariant 11 applies to campanas' own checker too: it extracts what
  actually enforced and diffs it against what was declared.

## Roadmap (tickets in beads)

1. `census` — run the industry survey through catitas; merge into this doc
   with S/P/N verdicts per failure class (the wild shape), **constrained to
   the v0 topology (single host + registries)**, and including a
   negative-control pass (error-free deployment sessions; guards that fired
   correctly) so the merged census carries base rates, not just presence.
   The local census is the hypothesis list; the survey is the evidence.
2. `model` — formalize the machine table + barrier DSL (schema first, then a
   checker that validates a deployment declaration against the machines),
   including the liveness meta-property (deadlock-freedom ordering, measured
   false-refusal rate) and invariant-11 self-extraction of its own
   enforcement.
3. `harness` — host-free test harness (temp tree, stub systemctl) proving each
   refusal fires before any mutation; red→green per invariant. Covers false
   refusals too: a barrier that refuses without cause is a defect symmetric
   to B6.
4. `adopt` — extract bogart's pipeline as the first real deployment
   declaration and run the checker against it; then vandelay (which should
   surface D1, E1, E3 as checker findings, proving the model catches them).
