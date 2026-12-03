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
