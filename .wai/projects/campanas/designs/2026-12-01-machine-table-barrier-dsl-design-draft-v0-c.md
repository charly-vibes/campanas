# Machine table + barrier DSL — design draft v0 (campanas-51x)

Status: draft v0, 2026-12-01. Written with the design-practice method
(describe → diagnose → delimit → direction → design); phases 1–3 are
distillations of already-landed evidence, not new research. Phase 5 test
shapes are defined here so implementation starts red-first
(tdd-ro5). **Hammock gate: this draft sleeps until the next session
re-reads it before any code.**

Inputs this draft stands on:

- `docs/design/parallel-deployment-machines.md` (v0.1) — 17 machines,
  14 invariants, FLIP/PUBLISH barrier examples, join semantics.
- `docs/investigation/2026-12-declaration-taxonomy-synthesis.org` —
  what must be declared (fail-closed pre-mutation check), field-level
  epistemic classes, evidence dimension, 6 refusal-predicate classes +
  enforcement/verification.
- `docs/investigation/2026-12-devops-requirements-survey.org` — R2
  (inv 15, adopt confirmed), R6 (operator identity field, rides 51x
  schema), R7 (flip-tool pinning, rides schema + harness), R8
  (constraint declaration block, hypothesis the schema must absorb or
  refute).

## Problem statement

**Current behavior:** the deployment-safety model exists only as prose
and markdown tables. Nothing executable validates a deployment
declaration against the 17 machines and their invariants; the barrier
examples are illustrative snippets, not a grammar.

**Mechanism:** v0.1 proved the *vocabulary* (machines, invariants,
barriers) but not the *contract*. The census showed failures concentrate
at undeclared joins; the taxonomy synthesis fixed the declaration
criterion (declare exactly what has a fail-closed pre-mutation check,
classified per field, with a tracked evidence state). Neither can act on
a real pipeline until a checker accepts a declaration and refuses —
before any mutation — naming the first unmet machine.

**Consequence if not formalized:** campanas-53f (bogart/vandelay
adoption) has no oracle; campanas-hqy (harness) has nothing to assert;
the R2/R6/R7/R8 survey survivors cannot be folded into v0.2
(campanas-lpl is explicitly gated on the checker existing).

## Scope

### In scope (51x)

1. **Machine table as data** — each machine's states, legal
   transitions, and guards in a form a program can walk (v0.1 tables
   → schema), including the five declared-empty v0 machines.
2. **Barrier semantics** — locked vs unlockable joins as first-class
   kinds; all-preconditions-observable-or-refuse; first-unmet-machine
   naming; refusal is a record event.
3. **Declaration schema** — field-level, not block-level: epistemic
   class per field (declarable / extractable / observable / decided),
   evidence state per assertion (declared / extracted / executed /
   observed / verified / stale / unknown / contradicted).
4. **Checker core** — input: deployment declaration + extraction
   bundle (stubbed in tests); output: verdict (below). Pure, host-free.
5. **Schema absorption probes** — the falsifiable next step from the
   survey: does the schema absorb R2 (secret-free payload), R6
   (operator identity), R7 (flip-tool pinning), R8 (constraint block
   {surface, declared bound, extraction source, enforcement mechanism,
   feasibility check}) without new machine kinds? Absorb or refute,
   with the diff recorded.
6. **Liveness meta-property** — deadlock-freedom ordering over
   barriers + a measured false-refusal rate (v0.1 roadmap 2); a
   barrier that refuses without cause is a defect symmetric to B6.
7. **Invariant-11 self-extraction** — the checker extracts what it
   actually enforced and diffs it against what it declared.

### Out of scope (deferred, with owners)

- Folding R-survivors into design prose v0.2 — campanas-lpl, only
  after this checker exists.
- Adoption runs against bogart/vandelay — campanas-53f.
- The harness (temp tree, stub systemctl) — campanas-hqy; this draft
  defines its test shapes, not its implementation.
- Transitions for M-migration / M-exposure / M-consumer / M-trust /
  M-target (declared-empty in v0); content of gates; business go/no-go;
  fleet rollout.
- Persisting records (M-record storage backend) — checker emits
  record *events*; a store is adopt-phase work.

## Direction

| Criterion | Status quo (prose) | A: text DSL first | B: data-first schema + small predicate grammar |
|---|---|---|---|
| R2/R6/R7/R8 absorption | impossible (no contract) | DSL syntax may predates schema; probe blocked | probe is a schema diff, run in phase P3 |
| Operator/agent authorship of declarations | hand-checked prose | new syntax to learn; audit = parse | diffable data files; audit = schema validation |
| Host-free testability (hqy) | none | interpreter needs full parser before first test | fixtures are data; checker is pure |
| Evidence-state tracking (taxonomy fnd 2) | none | second DSL dimension compounds syntax | one enum field per assertion |
| Dogfood cost (justfile/lefthook wiring) | n/a | parser in every touchpoint | `checker` call on a TOML path |
| Refusal-record fidelity | n/a | fine once built | verdict struct carries machine/invariant/predicate/evidence from day one |

**Selected: B — data-first.** The taxonomy's central finding ("blocks
are vocabulary, not checklists; the unit is the field") is a schema
claim, and the survey's smallest falsifiable step is literally "does
the 51x declaration schema absorb R2/R6/R7 without new machine kinds".
A free-form DSL adds syntax before semantics are proven; the barrier
*expression* stays a small predicate grammar referencing machine states
and evidence states — a grammar over the schema, not a parallel format.

**Trade-offs accepted:** declarations are data files (less pretty than
a bespoke syntax); the predicate grammar is deliberately minimal in P1
and grows only when a probe cannot express a refusal predicate.

**Language (default pending operator confirmation):** Python — pytest
is already the configured framework in this repo (testaruda +
espectacular); checker stays a pure library so the harness and justfile
call it, not the reverse.

## Design (test shapes first)

### Core verdict contract

```
verdict ::= proceed
          | refuse {
              first_unmet_machine,   # e.g. "M-gate"
              invariant_id,          # e.g. "inv-6"
              predicate_class,       # Presence|Non-emptiness|Consistency|
                                     # Feasibility|Authorization|Freshness|
                                     # Enforcement|Verification
              evidence_state,        # declared|extracted|executed|observed|
                                     # verified|stale|unknown|contradicted
              record_event,          # append-only attempt record payload
            }
```

Refusal before mutation is structural: the checker is pure — it cannot
mutate, so "refusal before mutation" holds by construction and every
refusal ships its record event (inv 1, inv 8).

### Red→green fixture pairs

Every invariant gets at least one refuse-fixture and one pass-fixture
before its checker logic exists (hqy discipline, started here). The
predicate-class mapping is the fixture index:

| Invariant | Predicate class | Refuse fixture shape |
|---|---|---|
| inv-1 refusal before mutation | Enforcement | barrier reached with an unmet co-participant; expect refuse, no mutation |
| inv-2 check under lock | Consistency | precondition observed pre-lock, changed post-lock |
| inv-3 closed outcome taxonomy | Presence | attempt state outside its kind's outcome set |
| inv-4 bounds on every wait | Freshness | wait without attempt×interval bound |
| inv-5 identity travels with artifact | Consistency | digest/config mismatch declared vs extracted |
| inv-6 declaration == extraction | Consistency | gate set from prose, extraction differs |
| inv-7 restore verified not declared | Verification | undo path declared, drill evidence stale/absent |
| inv-8 one record per attempt | Presence | record slot closed / duplicate attempt id |
| inv-9 first deploy first-class | Presence | no previous state, bootstrap not modeled |
| inv-10 authorization is an identifier | Authorization | approval without principal identity |
| inv-11 enforcement extracted and diffed | Enforcement+Verification | gate ran-but-did-not-enforce; bypass undeclared |
| inv-12 unlockable joins re-verify | Verification | post-join digest ≠ artifact digest |
| inv-13 empty destructive scope refuses | Non-emptiness | empty selector to destructive op |
| inv-14 credentials re-validate at use | Freshness | creds fresh at preflight, expired at publish |
| inv-15 secret-free payload (R2, probe) | Consistency | secret-shaped material in artifact/record |
| inv-16 (survey renumber, probe) | — | per survey EDGE-001 formulation |

False-refusal cases ride each pass-fixture: a declaration that *should*
proceed and refuses is the same-weight defect (B6 symmetry), asserted
in the same test.

### Schema shape (field-level, per taxonomy)

- Declaration units are **fields**, not blocks: each field carries
  `epistemic_class` + `evidence_state` + source pointer.
- Required-set derivation: an operation's required fields derive from
  its kind + risk class (no universal mandatory schema — taxonomy
  answer paragraph); the machine table owns the derivation.
- R8 probe field group: `{surface, declared_bound, extraction_source,
  enforcement_mechanism, feasibility_check}` with enforcement
  mandatory (a bound without one is a promise).
- R6 probe field: operator identity as identifier (principal + session
  kind), not a boolean "approved".
- R7 probe field: flip-tool pin (declared tool + version + digest).

### Barrier evaluation

Barriers are declared sets of predicate expressions over
`(machine.state, field.evidence_state)`; evaluation is total (no
partial fires); refusal names the first unmet machine in declared
order. Locked joins require the lock-held assertion in the barrier;
unlockable joins require the declared post-join re-verification +
pre-declared conflict/rollback pair (inv 12).

### Implementation phases (each independently verifiable)

| Phase | Deliverable | Success criterion |
|---|---|---|
| P0 | schema module + all fixtures written red | fixtures fail for the right reason; schema validates every fixture's declaration |
| P1 | checker core green on inv-5/6/13 (the Consistency/Non-emptiness spine) | refuse+pass pairs green; false-refusal zero |
| P2 | all 14 v0.1 invariants green + barrier evaluation + record events | full fixture table green; first-unmet naming exact |
| P3 | R2/R6/R7/R8 absorption probes | each: absorbed (field added, fixtures green) or refuted (diff recorded → campanas-lpl input) |
| P4 | liveness: barrier ordering acyclic + measured false-refusal rate over fixture corpus; self-extraction diff | no cycles; false-refusal rate reported, not asserted |

P0–P2 unblock campanas-hqy; P3 output feeds campanas-lpl; the whole
checker is the oracle campanas-53f runs against bogart (must pass) and
vandelay (must find D1/E1/E3).

## Open questions (operator)

1. **Language:** Python as defaulted above — confirm or override.
2. **Predicate grammar size:** minimal (equality/state-membership +
   evidence-state checks) in P1 — enough, or is a known refusal
   predicate already inexpressible?
3. **Repo layout:** checker source home (`checker/` at root? `py/`?)
   — repo is docs-only today.
4. **bd title drift:** campanas-51x says "11 machines and 10
   invariants" (written pre-industry-census); doc is at 17 machines /
   14 invariants + 2 probes. Title updated with the claim; flag if the
   count framing should change again post-P3.

