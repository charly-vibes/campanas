# Machine table + barrier DSL — design draft v0.2 (campanas-51x)

Status: draft v0.2, 2026-12-01 — rule-of-5 fixes applied; format and
language pinned same day (EDN-as-data, Rust + external reader).
Specification-review pass applied 2026-12-02: e2e gaps closed (§CLI
contract, §Adoption pipeline, time-as-data pinned), verdict–record
symmetry fixed, normative example aligned to the fixture convention.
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
7. **Invariant-11 self-extraction** — the checker diffs declared
   enforcement against the bundle-extracted enforcement evidence (what
   actually enforced: hook logs / CI API); it never touches the host
   (purity holds — extraction is input, not action).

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
*vocabulary* is deliberately shallow — the eight-class enum plus the
`:relation` qualifier is its entire surface — and grows only when a
probe cannot express a refusal predicate as data.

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
             [{:machine :M-gate :state :green :predicate :non-empty-set
              :field :gate-set}
              {:machine :M-config :predicate :consistency
               :declared :install-table-digest
               :extracted :live-install-table}
              {:machine :M-restore :predicate :verification
               :field :drill-evidence :not :stale}]}}}
```

No expression language: `:predicate` is an enum of the eight refusal
classes; every other key is a field reference into the declaration or
the extraction bundle. Required companions per class: `:non-empty-set`
carries `:field` (the set it checks — the example above names one);
`:verification` carries `:field` + `:not`; `:consistency` carries
`:declared` + `:extracted`. These land as schema presence rules with
P1 comparison — every fixture already follows this convention.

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
verdict ::= proceed {record_event}  ;; inv-8: one record per ATTEMPT —
                                    ;; green attempts record too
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

The proceed path is its own fixture shape: GIVEN a declaration whose
preconditions all hold against the bundle, WHEN checked, THEN the
verdict is proceed carrying a record event (inv-8 on the green path)
and no mutation — one proceed fixture per barrier kind (locked,
unlockable), plus the default-safety pair.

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

### v0.2 constructs (expressibility census, campanas-ebq)

The 2026-12-01 expressibility census (11 usable providers) met the
falsification bar: four failure families the census mapped to declared
machines/invariants are inexpressible in v0.1's grammar. Fixes below —
each a *typed construct with fixed checker semantics*, never an
expression language. Each lands schema-level (P0) with refuse/pass
fixture pairs; comparison-time semantics stay P1/P2.

**C1 — declared operation kinds** (census F1; witnesses D1 bootstrap,
D2 rehearsal; false-refusal probes: rollback, idempotent retry).
`:operation :kind` is a closed vocabulary: `:deploy | :bootstrap |
:rollback | :rehearsal`. The kind selects the declaration's applicable
barrier set + required fields (required-set derivation, previously
P1-deferred, is now kind-keyed; per-machine derivation still lands with
the checker). Provisional kind→barrier mapping: `:deploy` → flip
barrier, standard fields (gate-set, install-digest); `:bootstrap` →
flip barrier over the `:never-live → :staged-first` path, no
previous-live preconditions; `:rollback` → restore/verify pair, inv-7
drill evidence required; `:rehearsal` → rehearsal barrier against a
non-live target (D2), record event required, no flip. The mapping is
table data — machine defs may carry `:requires {<kind> [:field ...]}`
(required-set home) — the table owns derivation, the kind keys it.
M-flip's state vocabulary gains `:never-live →
:staged-first` so inv-9 (first deploy first-class) is nameable in
preconditions. Barrier evaluation semantics per kind stay P2.

**C2 — typed bounds** (census F2; inv-4 was undeclarable — witnesses
G3 hung lock, G5 ordering, H2 freshness window, G4 resource floor).
Any precondition carrying `:wait` must carry
`{:bounds {:max-wait <duration string> :on-expiry :refuse | :escalate}}`;
an unbounded wait is a Presence refusal *at schema level* — inv-4
becomes mechanical without value comparison. Freshness preconditions
take `:stale-after <duration>`; deterministic ordering takes an
`:ordered-by` field reference. Duration strings are ISO-8601; the
reader contract is unchanged (durations are strings).

**Time-as-data (freshness):** the checker is pure and never reads a
clock. Extraction fields carry an `observed-at` ISO-8601 timestamp in
their source-pointer record; `:stale-after` windows and inv-14
freshness comparisons are computed declared-window vs
extracted-timestamp, so `evidence-state :stale` is *derived* by the
checker from data, never asserted by the bundle alone (a bundle cannot
defeat inv-14 by self-declaring freshness). A freshness-checked field
whose extraction lacks `observed-at` refuses (Presence — fail-closed).

**C3 — set-relation qualifier** (census F4; consistency was
equality-only — witnesses E4 never-both, F4/F7 completeness, H4
uniqueness). `:predicate :consistency` takes an optional `:relation`
from the closed set `:equal | :mutually-exclusive | :superset-of |
:unique`; absent `:relation` defaults to `:equal` (deterministic,
documented, non-destructive default — passes the default-safety
contract). The eight-class predicate enum is unchanged; relation is a
qualifier, not a ninth class.

**C4 — enforcement propagation** (census F3; witness B6 exit-code
swallowing). A `:predicate :enforcement` precondition must carry a
`:propagation` field reference — the declared chain that carries the
gate's verdict to the transition guard. An enforcement precondition
without propagation is a Feasibility refusal at schema level ("a print
is not a gate", census B2, now mechanical). Comparison of declared vs
observed propagation stays P1/P2 (inv-11).

**C5 — default-safety as a record** (census F6, qwen's safe-default
trap). A field may declare
`{:default {:value v :justification {:deterministic b :documented b
:reproducible b :non-destructive b :environment-independent b
:risk-safe b}}}` — the checker validates the record's *completeness*
(Presence: all six flags present and boolean), never their truth.
Absent `:default` on a required field with unknown evidence still
refuses (unchanged v0.1 rule).

**C6 — declared-empty machines refuse loudly.** A table machine def
may carry `:declared-empty true` (M-trust, M-target in v0). A
declaration referencing a declared-empty machine is a Presence refusal
naming it — the qwen catch-22 (empty machine forces bootstrap
contradiction) becomes a loud, attributable refusal instead of a
silent pass or a trap.

Census-method notes carried forward: inv-13 generalized to "any
refusal-bearing declared set refuses when empty" (B1's empty gate set now
witnesses it); inv-15 stayed declared-witnessless until P3 absorbed it
(2026-12-03 — its own invariant id plus the payload scan, §P3 results).
Next census round: pin the S-definition, require machine-readable
verdict rows, down-weight nemotron-lightning (repeat hallucination
marker).

### Implementation phases (each independently verifiable)

| Phase | Deliverable | Success criterion |
|---|---|---|
| P0 | schema module + all fixtures written red | fixtures fail for the right reason; schema validates every fixture's declaration |
| P1 | checker core green on inv-5/6/13 (the Consistency/Non-emptiness spine: pure declaration-vs-extraction checks needing no barrier machinery — the minimal green core), on the external reader crate | refuse+pass pairs green; false-refusal zero |
| P2 | all 14 v0.1 invariants green + barrier evaluation + record events | full fixture table green; first-unmet naming exact |
| P3 | R2/R6/R7/R8 absorption probes | binary bar — absorbed = required field(s) added with no new machine kind; anything else = refuted (diff → campanas-lpl). **Result (2026-12-03):** all four absorbed as required fields, zero new machine kinds — see §P3 results below |
| P4 | liveness: barrier ordering acyclic + false-refusal rate measured over an independent corpus (53f adoption trees + separately authored adversarial declarations — the author-labeled fixture corpus alone is circular); self-extraction diff. Acyclicity graph: nodes = machines; edges = declared barrier order (edge A→B when the barrier ordered after A names B's state as a precondition); a cycle is a barrier ordering that gates on its own machine-state downstream | no cycles; false-refusal rate reported, not asserted. **Result (2026-12-03, campanas-51x):** 0 cycles across all three tables and all four adoption declarations; false-refusal 0/11 = 0.000, reported — measured numbers and caveats in §P4 results below |

### P3 results (2026-12-03, campanas-lpl)

Binary bar applied: absorbed = required field(s) added with no new
machine kind. All four survivors absorbed; zero new machine kinds (the
canonical table still validates with its 17 machines — asserted by
`canonical_table_edn_validates_with_all_17_machines`). The required-set
derivation is owned by the machine table, per §v0.2 constructs C1:
`:requires-operator` / `:requires-constraints` flags, exact true when
present (the C6 discipline).

- **R2 → absorbed** (inv-15, Consistency): the probe's own invariant id
  landed — the payload scan (gitleaks-class secret-shape check over every
  declared field value and extracted surface value, refusing after the
  ordered barriers hold; the refusal names the matched pattern, never the
  payload) plus the `:mutually-exclusive` attribution (the relation IS the
  R2 shape, so its violations carry inv-15, not the shape-derived
  inv-5/inv-6). No new machine kind.
- **R6 → absorbed** (operator identity, Presence): operator identity as
  identifier — the declaration gating a `:requires-operator` machine
  (M-record: gating it writes the record) must declare `:principal` +
  `:session-kind` fields; the identifiers' value shape stays with inv-10's
  comparison checks. No new machine kind.
- **R7 → absorbed** (flip-tool pin, Presence + Consistency): an operation
  naming `:flip-tool` must declare a `:flip-tool-pin` field {tool,
  version, digest}; the preflight diff against the tool's self-report is
  the consistency precondition the declaration itself carries (shape-based
  inv-5/inv-6 attribution — no new machinery). No new machine kind.
- **R8 → absorbed** (inv-16, Presence + Enforcement): the runtime-constraint
  block required at dispatch for machines the table marks
  `:requires-constraints` (M-install): `:runtime-constraints` = non-empty
  collection of entries, each carrying {surface, declared-bound,
  extraction-source, enforcement-mechanism, feasibility-check} with
  enforcement mandatory (a bound without one is a promise); empty set ≠
  unbounded (fail-closed); declared-but-unenforced is a finding (inv-11
  semantics, Enforcement). The invariant identity lives at the dispatch
  point — schema-level refusals render "schema" — which is what gives the
  CLI its inv-16 surface (the hqy finding). No new machine kind.

Attribution fixes riding P3: `eval_non_empty_set`'s empty-scope refusal
now carries invariant id "inv-13" (was mislabeled "schema" while the
detail named inv-13 — hqy harness finding). Iteration: `cargo test
--test schema_red --test compare_red_first --test barrier_red_first
--test host_free_harness` (schema_red 52, compare_red_first 21,
barrier_red_first 57, host_free_harness 19 — the 18 hqy tests green with
the sanctioned inv-13/inv-15 attribution drift, plus the new inv-16
end-to-end refuse case).

### P4 results (2026-12-03, campanas-51x)

Measured by `checker/src/liveness.rs` +
`checker/tests/liveness_red_first.rs` (iteration command:
`cargo test --test liveness_red_first`; the module is pure — the
adoption fixtures are read by the test, never by the checker).

**Adoption fixtures (2026-12-22, campanas-dl0.3).** The numbers below were
measured on 2026-12-03 against the adopters' own files, read from disk.
The suite now reads synthetic mirrors in `checker/tests/fixtures/adoption/`,
because the adopter repos are private and CI cannot see them. The mirrors
keep the machines, fields, barriers, evidence states and verdicts; every
host, path, digest and id is made up. `just adopt-drift-check` pins the real
tables and declarations. Bundles are frozen snapshots and are not pinned.

**Acyclicity: 0 cycles.** Barriers iterate in EDN map key order (the
evaluator's order); edges run pairwise from each precondition to every
machine named later in the same barrier. Cycle-free: canonical
`checker/table.edn`, bogart's and vandelay's adoption tables, and all
four adoption declarations (bogart live-release; vandelay
runbook/deploy/first-deploy). Red-first evidence: the test failed
pre-implementation with unresolved `campanas_checker::liveness`
(E0432/E0433), and the cycle assertions stay red unless detection
actually finds the authored cycles — two authored deadlocks (a
two-barrier circular wait, gate→flip vs restore→gate; a single barrier
naming one machine's state twice, A→A) are each found exactly once,
carrying the declaring barrier and precondition positions as data.

**False-refusal rate: 0/11 = 0.000, reported, not asserted** (the test
bounds it only to [0,1] and prints it). Corpus: 13 cases. 11
SHOULD-PROCEED — the bogart live-release and vandelay runbook pairs read
read-only from disk (both proceed), plus 9 separately authored
adversarial declarations: one per C1–C6 family (rollback; bounded
freshness window; `:superset-of` relation; enforcement propagation;
default-safety record; declared-empty-untouched), the default-safety
safe-default case (authorization identifiers on unknown evidence with
complete default records), and the locked (normative four-precondition
flip) and unlockable (re-verification + pre-declared rollback path)
proceed shapes — each with its own inline table + bundle. 2 SHOULD-REFUSE
pairs honored (vandelay first-deploy → inv-11, "a print is not a gate";
vandelay deploy → inv-6 digest mismatch), excluded from the denominator.
The measurement caught one corpus-authoring bug before it could
masquerade as a metric: the first C1 rollback case omitted the bundle's
M-restore state observation its locked barrier asserts, and the checker
refused fail-closed (inv-2) — fixed by authoring the bundle honestly,
not by loosening the checker. **Circularity caveat (declared
limitation):** the adversarial corpus is authored by the same project
(and partly the same session) as the checker; its SHOULD-PROCEED labels
are opinions, not ground truth. The adoption trees are the only
independent voice; the rate over them alone is 0/2.

**Self-extraction diff (inv-11 adjacent).** Each adoption declaration's
required evidence — `:extracted` comparison surfaces, bounded `:wait`
reads, the M-record registry, lock-held state observations — is
classified by whether its bundle source is repo-local (both sides
re-derivable offline) or reads the live host. Bogart: 4/4 host-bound —
the gate report + `/var/lib/bogart/releases.jsonl` behind M-gate's
state; ssh'd sha256sums of `/etc` configs (the declared half re-derives
from the shipped tree; the extracted half genuinely needs the box); the
bounded healthz curl; the sudo cat of the record registry. Its
checked-in bundle keeps runs reproducible, but the check is only as
fresh as its extraction — self-extraction cannot substitute for
re-extraction on a host-bound pipeline. Vandelay's runbook pair: 2/2
self-extractable — the runbook digest pin and the doc-probe are the same
repo-local sha256sum, so its inv-5 drift refusal fires without a host
(which is also why E3 cannot fire honestly today: there is nothing live
to diverge from).

Execution gate: format and language are pinned (EDN-as-data, Rust,
external reader) — P0's remaining gate is the layout confirmation
(default binds unless overridden). P0–P2 unblock campanas-hqy;
P3 output feeds campanas-lpl; the whole checker is the oracle
campanas-53f runs against bogart (must pass) and vandelay (must find
D1/E1/E3).

## CLI contract (the one binary call)

The Direction table's distribution row is a contract, not a slogan:

```
campanas check [--table <path>] --declaration <path> [--extraction <path>] [--reference-time <RFC3339>]
```

- Inputs are three EDN files plus the caller's reference moment; the
  checker reads nothing else (purity by construction — no host access,
  no env, no clock). `--table` defaults to the canonical artifact
  `checker/table.edn` (§Adoption pipeline). `--extraction` is optional
  at P1: an absent bundle means every extracted surface is `unknown`,
  which refuses via default-safety (fail-closed, not a crash).
- `--reference-time` (dl0.1) is the caller's declared "now": the ONLY
  time input. Age derives from it minus each entry's `:observed-at` —
  a bundle must not vouch for its own age, so the bundle's own
  `:reference-time` key is inert data. Where the table declares
  `:max-bundle-age`, a missing `--reference-time` refuses (fail-closed)
  and a stale bundle refuses naming the age, the limit and the surface;
  future-dated evidence refuses unconditionally. Adopters derive the
  flag's value from their own clock at call time — outside the
  checker's purity boundary.
- `--help` / `--version` (dl0.23) print the contract and exit 0.
- The default `--table` is the CANONICAL TABLE EMBEDDED IN THE BINARY
  (dl0.24) — the same bytes `checker/table.edn` holds at build time — so
  an adopter check runs from any working directory. Passing `--table`
  overrides it.
- The reader bounds bracket nesting (dl0.20): a form nested deeper than
  the bound refuses as a parse error instead of overflowing the
  recursive parser's stack — a parse error is a refusal verdict, never
  an abort.
- Exit codes: 0 = proceed (or `--help`/`--version`); 1 = refuse
  (including parse errors — the reader contract's "parse error yields a
  refusal verdict, not a panic"); 2 = usage error (bad flags, missing
  file — not a verdict).
- The binary adopters run is an explicit release install (`just
  campanas-install` → `~/.local/bin/campanas`, version via
  `campanas --version`, dl0.30) — never `target/debug`, which any
  build or test run in the checker repo mutates.
- stdout: the verdict as EDN data, exactly the §Core verdict contract
  shapes — `(proceed {:record-event {...}})` / `(refuse
  {:first-unmet-machine :M-gate ... :record-event {...}})`.
- stderr: one human-readable line naming machine, invariant, and
  file:line (reader span) on refusal.
- Touchpoints (justfile, lefthook, hqy harness) must propagate the
  exit code — an invocation that swallows a nonzero exit is the B6
  anti-pattern in the plumbing and is itself an inv-11 finding at
  adoption.

## Adoption pipeline (53f: real host → verdict)

The chain this section owns: live box → extraction bundle → checker →
verdict + record event. The checker's purity means every real-world
fact enters as bundle data; the extractor is a named deliverable
(owner: campanas-53f), never an assumption.

- **Canonical table artifact:** `checker/table.edn` — the 17 machines /
  14 invariants + 2 probes as table data (`validate_table`-clean), the
  CLI's default `--table`. Lands with the first real-declaration run
  (P1); fixtures keep inline tables until then (53f red-first already
  exercises real-shaped tables).
- **Extractor recipes** — one per extraction surface, each emitting
  extraction-bundle EDN where every field carries its evidence_state +
  source pointer + `observed-at` timestamp:
  - live-install-table / installed-configs (file digests on the host),
  - live-symlink-target (readlink),
  - gate/enforcement chain (hook logs, CI API — the inv-11 diff),
  - drill evidence (restore-drill artifacts, inv-7),
  - credential liveness (inv-14),
  - record registry (attempt ids, inv-8).
  Recipes live in the adopting repo's justfile (bogart, vandelay) and
  write the bundle to a path the CLI call consumes; checked-in bundles
  keep adoption runs reproducible.
- **v0 adoption scope:** bogart needs live-install-table + record
  registry; vandelay needs live-symlink-target + installed-configs +
  record registry. Every other surface arrives with its invariant's
  phase.
- **Declaration authorship/maintenance:** declarations are data files
  in the adopting repo, diffable in review. Drift is caught at every
  check by inv-6 (declaration == extraction) and inv-11 (enforcement
  diff) — a stale declaration fails its own check instead of validating
  a fantasy (the E3 class, closed by construction).

## Open questions (operator)

1. ~~Repo layout~~ **RESOLVED (default bound):** checker crate at
   `checker/` in this repo — P0 shipped there 2026-12-01.
2. **bd title drift:** campanas-51x says "11 machines and 10
   invariants" (written pre-industry-census); doc is at 17 machines /
   14 invariants + 2 probes. Title updated with the claim; flag if the
   count framing should change again post-P3.

Resolved 2026-12-01 (this walkthrough): language — Rust with an
external fail-closed EDN reader (separate repo); expression syntax —
none, EDN data only; reader subset contract pinned (§EDN reader).
