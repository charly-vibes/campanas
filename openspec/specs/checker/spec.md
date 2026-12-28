---
id: checker
kind: intent
statement: WHEN the checker validates a declaration THE checker SHALL read only the invocation's declared inputs and SHALL emit exactly one of proceed or refuse without touching anything else
---

# Checker purity

## Purpose

The admission-safety checker's purity contract (design:
`docs/design/machine-table-barrier-dsl.md` §Core verdict contract): one
pure call, three EDN inputs, a closed verdict shape. Purity is what makes
"refusal before mutation" structural — the checker cannot mutate, so every
refusal happens before any mutation by construction.

The CLI-level contract (exit codes, span-named refusals, `--extraction`
default-safety) is pinned in the design doc §CLI contract and lands in this
spec when the CLI binary exists (checker P1) — a scenario without a
runnable subject is a gate that cannot pass, and a gate that cannot pass
gets bypassed (bogart D8 sequencing).

## Constraints
| id | kind | expr | traces_to |
|---|---|---|---|
| declared_inputs_only | invariant | The checker reads at most the three declared EDN paths — machine table, declaration, extraction bundle — and nothing else: no environment, no clock, no host access. | [[checker]] |
| closed_verdict | invariant | The verdict is exactly proceed or refuse; no third outcome exists. | [[checker]] |

## Model
### States
- `input-open` — invocation received; the declared paths not yet fully read
- `input-read` — the declared EDN inputs consumed; nothing else read
- `verdict-emitted` — exactly one of proceed or refuse emitted

### Transitions
| id | from | to | guard |
|---|---|---|---|
| read-declared | input-open | input-read | [[checker.declared_inputs_only]] |
| emit-verdict | input-read | verdict-emitted | [[checker.closed_verdict]] |

## Properties
| id | kind | derives_from | generator | predicate |
|---|---|---|---|---|
| purity_holds | unit | [[checker.declared_inputs_only]] | `any::(declaration, table, bundle)` | `Rust suite: the checker's validate surface derives verdicts only from its inputs; no host, env or clock access on any path.` |
| verdict_closed_holds | unit | [[checker.closed_verdict]] | `any::(unmet-precondition)` | `Rust suite: refusal fixtures assert the verdict names machine, invariant, predicate class and evidence state — no outcome outside the closed set exists in the fixture corpus.` |

## Requirements

### Requirement: The checker reads nothing but its declared inputs

The checker reads at most three EDN files — the machine table, the
declaration, the extraction bundle — and nothing else. An absent extraction
bundle means every extracted surface is `unknown`, which refuses via
default-safety (fail-closed, not a crash).

#### Scenario: purity_holds

- **WHEN** the checker validates a declaration against a machine table
- **THEN** it reads only the inputs named in the invocation, the verdict is
  exactly `proceed` or `refuse`, and no file outside the invocation is
  touched
- **VERIFIES** [[checker.purity_holds]]

#### Scenario: undeclared_input_read_fails_the_suite

- **WHEN** a code path reads anything beyond the invocation's declared
  inputs — environment, clock, host state
- **THEN** that path has no fixture and no contract, and the suite's pure
  surface (validate over inputs only) fails it as a purity violation
- **VERIFIES** [[checker.purity_holds]]

### Requirement: The verdict set is closed

Every validation ends in exactly one outcome of the closed set — proceed,
or refuse carrying machine, invariant, predicate class and evidence state.
Partial states are not outcomes (design invariant 3).

#### Scenario: verdict_closed_holds

- **WHEN** a declaration with an unmet precondition is validated
- **THEN** the refusal names the first unmet machine, the invariant, the
  predicate class and the evidence state, and no fixture in the corpus
  produces an outcome outside the closed set
- **VERIFIES** [[checker.verdict_closed_holds]]

#### Scenario: verdict_outside_closed_set_fails_the_suite

- **WHEN** a validation produces neither `proceed` nor a shaped `refuse`
  naming machine, invariant, predicate class and evidence state
- **THEN** the fixture corpus has no representation for it and the suite
  fails — a partial state is never an outcome (design invariant 3)
- **VERIFIES** [[checker.verdict_closed_holds]]

### Requirement: Only passing states satisfy a machine-state precondition

A `:state` precondition on a machine barrier SHALL be satisfied only when the
bundle observes a state in that machine's declared passing set. States a machine
declares as failures (`:red`, `:fail`, `:expired-refused`, and any outcome the
table does not mark passing) refuse the precondition even though they are in the
machine's outcome vocabulary — observing a failed state is not satisfying the
gate.

#### Scenario: red gate refuses a red-gated deploy

- **WHEN** a declaration gates `:M-gate` on `:state :red` and the bundle
  observes `:red`
- **THEN** the checker refuses, naming the machine, the predicate class and the
  observed state

#### Scenario: passing states still proceed

- **WHEN** a declaration gates `:M-gate` on `:state :green` and the bundle
  observes `:green`
- **THEN** the precondition is satisfied and the barrier evaluates on

### Requirement: Each predicate accepts only its declared evidence states

Every predicate class SHALL declare the evidence states it accepts; evidence
outside that allowlist refuses, regardless of the value carried. `:unknown`
without a default-safety record refuses everywhere (existing fail-closed
behavior).

#### Scenario: contradicted principal refuses authorization

- **WHEN** a bundle reports `:contradicted` evidence for an authorization
  principal field with a non-empty value
- **THEN** the checker refuses the `:authorization` precondition

#### Scenario: verification keeps its broader contract

- **WHEN** a `:verification` precondition evaluates `:declared` evidence it
  accepts by contract
- **THEN** the predicate evaluates on (no regression of the existing dl0.6
  semantics beyond what its own rule declares)

#### Scenario: non-empty-set ignores evidence-state only

- **WHEN** a `:non-empty-set` precondition's field carries `:contradicted`
  evidence with a non-empty declared value
- **THEN** the checker refuses — emptiness of the declared value alone does not
  satisfy the predicate

### Requirement: Unknown keys refuse at every level

Every map the checker reads — operation, barrier, precondition, field
specification, bundle surface, machine table entry — SHALL be closed: a key the
schema does not declare refuses with the offending key and location. A
typo (`:flip-tol` for `:flip-tool`) can never silently skip the check the
intended key would have triggered, including outside preconditions.

#### Scenario: typo skips nothing

- **WHEN** an operation carries `:flip-tol` and no `:flip-tool`
- **THEN** the checker refuses on the unknown key `:flip-tol` instead of
  proceeding without a tool-pin check

### Requirement: The operation kind decides the required checks

The declaration's operation kind SHALL select the set of machines that must
appear as checked preconditions for the transition to be evaluable; a deploy
missing its required gate, config, verify or record checks refuses before
barrier evaluation. Adopter tables may add required checks but cannot drop canonical
ones; a lower risk class may exempt checks only where the table explicitly
declares the exemption, and the exemption is visible in the refusal diagnostic
when a required check is absent.

#### Scenario: gate-less deploy refuses

- **WHEN** a high-risk deploy declaration carries no `:M-gate` check and the
  table requires one for deploys
- **THEN** the checker refuses naming the missing required machine

#### Scenario: adopter cannot drop a canonical rule

- **WHEN** an adopter table omits a canonical required-check rule the checker's
  own table declares
- **THEN** the checker refuses the table (adoption refusal), not the
  declaration

### Requirement: Observing a failed value is not passing the check

A precondition that resolves an observed value SHALL evaluate the value's
content against the predicate's rule — a `:feasibility`-style check whose
observed value indicates failure refuses even though the observation itself is
fresh and known; exclusivity and uniqueness predicates evaluate the observed
contents, not just their presence.

#### Scenario: failing health probe refuses

- **WHEN** a health-check precondition observes a value indicating failure
  (`healthz 503`) and the predicate declares an expectation
- **THEN** the checker refuses naming the observed value and the expectation

### Requirement: Defaults are safe-side and never prove a drill

A default-safety record SHALL satisfy a precondition only when its declared
flags carry the safety the predicate requires; a record with every flag false cannot
prove a restore drill, and a default value substituted for missing evidence
refuses any predicate whose contract does not explicitly accept defaults.

#### Scenario: all-false default cannot prove a drill

- **WHEN** a missing restore-drill observation is replaced by a default-safety
  record with all flags false on a high-risk deploy
- **THEN** the checker refuses instead of proceeding on the default

### Requirement: Bundles older than the declared limit refuse by default

A check SHALL evaluate the extraction bundle's age against the table's declared
`:max-bundle-age` without any per-declaration `:freshness` precondition having
to opt in; a bundle older than the limit refuses before barrier evaluation. The
age derives only from declared inputs — the invocation's `:reference-time` minus
the bundle's `:observed-at`; no clock is read, and a missing `:reference-time`
refuses (fail-closed).

#### Scenario: stale bundle refuses without opting in

- **WHEN** a check runs against a table that declares `:max-bundle-age`, with
  `:reference-time` later than the bundle's `:observed-at` by more than the
  limit
- **THEN** the checker refuses naming the age, the limit and the surface

#### Scenario: missing reference-time refuses rather than guesses

- **WHEN** the table declares a limit and the invocation carries no
  `:reference-time`
- **THEN** the checker refuses on the missing input instead of reading a clock

#### Scenario: freshness stops trusting the bundle

- **WHEN** a `:freshness` precondition evaluates a surface whose `:observed-at`
  is older than the invocation's `:reference-time` by more than `:stale-after`,
  while the bundle supplies its own `:reference-time` claiming freshness
- **THEN** the checker refuses — the bundle-supplied timestamp is not
  authoritative for any age-deriving rule

#### Scenario: dormant time cases wake

- **WHEN** the corpus's three `:needs` time cases receive caller-supplied
  `:reference-time` through the same input path
- **THEN** they run and their verdicts count in the baseline, with gap marks
  retired as the rule satisfies them

### Requirement: Future-dated evidence refuses

Evidence whose `:observed-at` is after the invocation's `:reference-time` SHALL
refuse — a negative age is a contradiction in the inputs, not a pass.

#### Scenario: evidence from the future refuses

- **WHEN** a bundle surface carries `:observed-at` after `:reference-time`
- **THEN** the checker refuses naming the surface and both timestamps

### Requirement: Secret-shaped material is never emitted

The verdict EDN, record events and the stderr diagnostic line SHALL never
contain secret-shaped material: emission redacts by the same patterns detection uses,
so a token that reaches a verdict path is rendered redacted at every emission
site — detection without emission redaction is an incomplete fix.

#### Scenario: token leak closes

- **WHEN** a declaration carries a secret-shaped value in an attempt id or
  mismatch detail that a refusal would render
- **THEN** the verdict and stderr line show the redacted form and the raw
  material appears nowhere in the emission

### Requirement: Secret detection covers every value surface

The secret scan SHALL inspect field values, operation values, default records
and string map keys, not only top-level field values; any secret-shaped
material found in a checked input refuses with its location before emission.

#### Scenario: secret in operation value refuses

- **WHEN** an `:operation` value, a default record's value, or a string map key
  carries secret-shaped material matching the declared patterns
- **THEN** the checker refuses naming the surface, and nothing of the material
  reaches the verdict, the record event or stderr

### Requirement: The CLI refuses a cyclic barrier order

`campanas check` SHALL evaluate barrier-order acyclicity (the declaration's
declared-order graph over its `:barriers`) before barrier evaluation. The
machine table cannot carry a cycle: since the acceptance-rules apply, tables
are closed-shape and refuse an unknown `:barriers` key outright — the cycle
source is the declaration. A cyclic declaration refuses with the cycle path
named and never proceeds to barrier evaluation.

#### Scenario: cyclic declaration refuses at the CLI

- **WHEN** a check runs against a declaration whose barrier order contains a
  cycle (a barrier's later precondition gated by a machine an earlier
  precondition already ordered downstream, around the cycle)
- **THEN** the CLI exits with the refusal verdict carrying invariant
  `"liveness"` and the cycle path named (`:M-a -> :M-b -> :M-a`)

#### Scenario: acyclic adoption declarations still pass

- **WHEN** a check runs against the pinned adoption declarations (bogart,
  vandelay mirrors), which are acyclic
- **THEN** the cycle evaluation passes silently and the check proceeds to
  barrier evaluation

## Non-Goals

- The *content* of gates (what to test) — each repo's business; campanas
  owns the shape (design §out-of-scope).
- Business-level go/no-go — the authorization identifier models the
  approver's identity, never the judgment.
- Host extraction (reading the live box) — the extraction bundle is an
  input owned by the adopting repo (campanas-53f), never checker action.
- Exposure control / progressive delivery — M-exposure is the declared v1
  seam; campanas refuses before mutation, exposure systems bound blast
  radius after it.
