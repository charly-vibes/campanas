# Machine table + barrier DSL — design draft v0 (campanas-51x)

Status: draft v0.1, 2026-12-01 — rule-of-5 fixes applied; format and
language pinned same day (EDN-as-data, Rust + external reader).
Written with the design-practice method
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
4. **Checker core** — input: deployment declaration (EDN) + extraction
   bundle (stubbed in tests); output: verdict (below). Pure, host-free.
5. **Schema absorption probes** — the falsifiable next step from the
   survey: does the schema absorb R2 (secret-free payload), R6
   (operator identity), R7 (flip-tool pinning), R8 (constraint block
   {surface, declared bound, extraction source, enforcement mechanism,
   feasibility check}) without new machine kinds? Absorb or refute,
   with the diff recorded to campanas-lpl (issue body) — the ticket
   that folds survivors into v0.2.
6. **Liveness meta-property** — deadlock-freedom ordering over
   barriers + a measured false-refusal rate (v0.1 roadmap 2); a
   barrier that refuses without cause is a defect symmetric to B6
   (v0.1 census: gate ran-but-didn't-enforce).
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
| R2/R6/R7/R8 absorption | impossible (no contract) | DSL syntax may predate schema; probe blocked | probe is a schema diff, run in phase P3 |
| Operator/agent authorship of declarations | hand-checked prose | new syntax to learn; audit = parse | diffable data files; audit = schema validation |
| Host-free testability (hqy) | none | interpreter needs full parser before first test | fixtures are data; checker is pure |
| Evidence-state tracking (taxonomy fnd 2) | none | second DSL dimension compounds syntax | one enum field per assertion |
| Dogfood cost (justfile/lefthook wiring) | n/a | parser in every touchpoint | one binary call on a declaration path |
| Refusal-record fidelity | n/a | fine once built | verdict struct carries machine/invariant/predicate/evidence from day one |

**Selected: B — data-first, in EDN.** The taxonomy's central finding
("blocks are vocabulary, not checklists; the unit is the field") is a
schema claim, and the survey's smallest falsifiable step is literally
"does the 51x declaration schema absorb R2/R6/R7 without new machine
kinds". No new format and no expression syntax (pinned 2026-12-01):
declarations and barrier preconditions are plain EDN data — an ordered
vector of maps per barrier, each entry a predicate enum plus field
references. If a refusal predicate cannot be expressed as data, the
predicate vocabulary is wrong, not the format.

**Trade-offs accepted:** declarations are data files; the predicate
*vocabulary* is deliberately shallow and grows only when a probe cannot
express a refusal predicate as data.

**Language: Rust (pinned 2026-12-01).** One static binary that the
justfile/lefthook/harness call; purity by construction (no runtime, no
escape hatches to mutate from a "pure" checker); cargo test is the
declared contract-test command. The EDN reader is an **external
crate** (separate repo, operator-built) conforming to the subset
contract in §EDN reader below; this repo consumes it, never vendors
it.

## Design (test shapes first)

### Normative data shape (EDN — no new format)

The FLIP barrier preconditions, as the reader and checker see them
(the normative shape every fixture follows):

```clojure
{:barriers {:flip
            {:kind :locked                       ;; locked | unlockable
             :preconditions
             [{:machine :M-gate :state :green :predicate :non-empty-set}
              {:machine :M-config :predicate :consistency
               :declared :install-table-digest
               :extracted :live-install-table}
              {:machine :M-restore :predicate :verification
               :field :drill-evidence :not :stale}]}}}
```

No expression language: `:predicate` is an enum of the eight refusal
classes; every other key is a field reference into the declaration or
the extraction bundle.

### EDN reader — external dependency, subset contract

The reader lives in its own repo (operator-built, 2026-12-01 decision)
and is consumed as a crate dependency — never vendored. The contract
this repo depends on:

- **Supported:** nil, booleans, i64 integers (u64 deliberately absent —
  the pinned reader crate cannot produce them; larger literals fail
  located at parse; do not widen without re-pinning the crate), floats,
  strings, keywords, symbols (opaque), vectors, maps, sets, comments,
  discard `#_`, tagged literals `#inst`/`#uuid` (typed or tagged-opaque).
- **Refused, never coerced:** ratios, bigint/bigdecimal literals,
  `^metadata`, unknown tags, `##Inf`/`##-Inf`/`##NaN` (an infinite bound
  is semantically "unbounded" — inv-16 keeps empty set ≠ unbounded),
  chars, lists. Fail-closed reading: a value the reader
  accepted is a value the checker compares without semantic loss; the
  failure-open direction (silent truncation, e.g. a ratio parsed as a
  float) is structurally closed.
- **Spans:** every parsed value carries source location, so refusals
  can name the machine, invariant, *and* file:line.
- **Conformance:** the P0 fixture corpus doubles as the reader's
  integration corpus; a parse error must yield a refusal verdict, not
  a panic.
- **Delivery:** P1 depends on the reader existing; tracked as a
  dependency bead on campanas-51x.
- **Implementation basis (investigated 2026-12-01, campanas-823):** the
  wrapper is built on the `clojure-reader` crate (v0.7.2, pinned
  exactly — its span-bearing `parse` module is feature-unstable).
  Feature pin: `default-features = false, features = ["std", "floats",
  "unstable"]` — no `arbitrary-nums` (so `1N`/`1M`/`1M` decimals fail
  located at parse) and no serde derive (upstream documents that derive
  silently drops unrepresentable pairs — the failure-open direction).
  The crate structurally preserves ratios as `Rational((i64,i64))`
  (never coerced), errors on duplicate map/set keys, locates every
  parse error (line/column/ptr), and handles `#_` natively. The
  wrapper's conformance corpus must pin: metadata `^` refuses
  (unsupported upstream — verify, don't assume), unknown tags refuse,
  `Rational`/`Char`/`List` variants refuse, and every fixture parses
  to the expected span-tagged Value.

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
refusal ships its record event (inv 1, inv 8). Refusal origin is
explicit: barrier-level refusals carry the first unmet machine; a
machine-internal invariant check surfaces as that machine's own barrier
precondition, so every refusal is attributable to a named machine's
unmet precondition.

Default-safety is contract, not commentary: a required field whose
evidence is `unknown` or absent refuses unless the operation's implicit
default is deterministic, documented, reproducible, non-destructive,
environment-independent, and safe for its risk class — failure-open
unobservable defaults are the refusing class (taxonomy finding 7).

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
| inv-16 runtime constraints declared + enforcement-extracted (R8, probe) | Presence + Enforcement | mutating transition over a resource surface with no/empty declared constraint set (empty set ≠ unbounded); declared-but-unenforced constraint is a finding; the set travels with the artifact |

False-refusal cases ride each pass-fixture: a declaration that *should*
proceed and refuses is the same-weight defect (B6 symmetry), asserted
in the same test. The default-safety pair rides the contract itself: a
required field with unknown evidence and a safe implicit default must
proceed; the same field behind a failure-open default must refuse.

Concurrency boundary: the checker is pure and never observes concurrent
attempts — inv-8's checker-side duty is a unique attempt id (Presence);
slot arbitration across concurrent attempts is host/harness
responsibility.

### Schema shape (field-level, per taxonomy)

- Declaration units are **fields**, not blocks: each field carries
  `epistemic_class` + `evidence_state` + source pointer.
- The **extraction bundle** — the checker's second input — gets the
  same field-level treatment: each extracted surface (install table,
  gate/enforcement chain, drill evidence, credential liveness, record
  registry, live baseline for drift) is a typed field with
  `evidence_state` and a source pointer, so every declared-vs-extracted
  comparison (inv-5/6/7/11/14) has a defined right-hand side.
- A declaration referencing a machine absent from the table (unknown
  or typo'd kind) is itself a refusal (Presence, fail-closed) — never a
  silently ignored reference; fixture: unknown-machine declaration.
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

Barriers are declared *ordered* lists of predicate expressions over
`(machine.state, field.evidence_state)` — the order is load-bearing
because it decides which machine a refusal names, so it is part of the
schema, not an evaluation accident. Evaluation is total (no partial
fires); refusal names the first unmet machine in that declared order
(fixture: two unmet preconditions, assert the named machine is
order-stable). Locked joins require the lock-held assertion in the barrier;
unlockable joins require the declared post-join re-verification +
pre-declared conflict/rollback pair (inv 12).

### Implementation phases (each independently verifiable)

| Phase | Deliverable | Success criterion |
|---|---|---|
| P0 | schema module + all fixtures written red | fixtures fail for the right reason; schema validates every fixture's declaration |
| P1 | checker core green on inv-5/6/13 (the Consistency/Non-emptiness spine: pure declaration-vs-extraction checks needing no barrier machinery — the minimal green core), on the external reader crate | refuse+pass pairs green; false-refusal zero |
| P2 | all 14 v0.1 invariants green + barrier evaluation + record events | full fixture table green; first-unmet naming exact |
| P3 | R2/R6/R7/R8 absorption probes | binary bar — absorbed = required field(s) added with no new machine kind; anything else = refuted (diff → campanas-lpl) |
| P4 | liveness: barrier ordering acyclic + false-refusal rate measured over an independent corpus (53f adoption trees + separately authored adversarial declarations — the author-labeled fixture corpus alone is circular); self-extraction diff | no cycles; false-refusal rate reported, not asserted |

Execution gate: format and language are pinned (EDN-as-data, Rust,
external reader) — P0's remaining gate is the layout confirmation
(default binds unless overridden). P0–P2 unblock campanas-hqy;
P3 output feeds campanas-lpl; the whole checker is the oracle
campanas-53f runs against bogart (must pass) and vandelay (must find
D1/E1/E3).

## Open questions (operator)

1. **Repo layout** (the one remaining gate): checker crate at
   `checker/` in this repo — confirm or override; binding default.
2. **bd title drift:** campanas-51x says "11 machines and 10
   invariants" (written pre-industry-census); doc is at 17 machines /
   14 invariants + 2 probes. Title updated with the claim; flag if the
   count framing should change again post-P3.

Resolved 2026-12-01 (this walkthrough): language — Rust with an
external fail-closed EDN reader (separate repo); expression syntax —
none, EDN data only; reader subset contract pinned (§EDN reader).
