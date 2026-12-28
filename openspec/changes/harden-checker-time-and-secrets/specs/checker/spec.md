# Spec Delta

## ADDED Requirements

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
