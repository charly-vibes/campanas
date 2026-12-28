# verdict-corpus Specification

## Purpose
The verdict corpus is the pinned should-refuse/must-proceed suite that measures
the admission checker's verdict behavior: every case is a base that proceeds
plus the smallest change that should decide the verdict, known-wrong verdicts
are gap-marked, and the runner fails on any unmarked divergence — so rule fixes
are measured and regressions are loud.

## Requirements

### Requirement: The corpus pins every verdict with a must-proceed twin

The corpus SHALL contain, for every rule it tests, at least one must-refuse case
and a near-identical must-proceed twin, so a checker change cannot satisfy the
suite by refusing everything. Each case carries a stable id (`<rule>/<case>`), the
base it derives from, the change applied, the expected verdict, and a one-line
rule statement.

#### Scenario: twin asymmetry is enforced

- **WHEN** the runner executes the corpus
- **THEN** every rule group contains both `:expect :refuse` and
  `:expect :proceed` cases, and a fix that flips all verdicts to refuse fails
  the suite on the must-proceed twins

### Requirement: Known-wrong verdicts are gap-marked, never silently green

A case the checker currently gets wrong SHALL carry `:gap true`; the suite
stays green only while the runner observes exactly the marked divergence set. The
runner fails when a marked case starts passing without its mark removed (fix
without bookkeeping), when an unmarked case diverges (new wrong verdict), or
when a case cannot run (`:needs`) without a named enabler ticket.

#### Scenario: fix lands with bookkeeping

- **WHEN** a checker fix makes a gap-marked case pass and the mark is removed in
  the same change
- **THEN** the suite stays green and the corpus records the retired gap

#### Scenario: fix lands without bookkeeping

- **WHEN** a gap-marked case passes but its `:gap true` mark remains
- **THEN** the runner fails, naming the case whose mark must be retired

### Requirement: The baseline is pinned and re-derivable

The corpus header SHALL record the measured baseline against the checker at the
import commit — false proceeds, token leaks, false refusals, pending count —
and re-running the runner at that commit reproduces exactly those counts.

#### Scenario: baseline reproduces

- **WHEN** the runner runs at the import commit
- **THEN** it reports 49/57 false proceeds, 2/57 leaks, 3/16 false refusals,
  3 pending — matching the pinned header
