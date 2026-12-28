# Spec Delta

## ADDED Requirements

### Requirement: The CLI refuses a cyclic machine table

`campanas check` SHALL evaluate barrier-order acyclicity on the machine table
before barrier evaluation; a table whose barrier order contains a cycle refuses
with the cycle path named, and never proceeds to barrier evaluation on a cyclic
table.

#### Scenario: cyclic table refuses at the CLI

- **WHEN** a check runs against a table whose barrier order contains a cycle
- **THEN** the CLI exits with the refusal verdict naming the cycle path

#### Scenario: acyclic adoption tables still pass

- **WHEN** a check runs against the pinned adoption tables (bogart, vandelay
  mirrors), which are acyclic
- **THEN** the cycle evaluation passes silently and the check proceeds to
  barrier evaluation
