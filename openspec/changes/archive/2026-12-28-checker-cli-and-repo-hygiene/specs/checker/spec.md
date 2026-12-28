# Spec Delta

## ADDED Requirements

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
