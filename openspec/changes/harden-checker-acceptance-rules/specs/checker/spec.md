# Spec Delta

## ADDED Requirements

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
