# Disposition — harden-checker-acceptance-rules

Per-case decisions for every existing test the new admission rules touch,
committed BEFORE any rule lands (EDGE-001: no regression-by-re-greening).
Each row is decided against the rules in
`openspec/changes/harden-checker-acceptance-rules/specs/checker/spec.md`;
a fix batch that touches a row must land its disposition in the same commit.

Rules going live, in landing order: ① key closure + closed value vocabularies
(shape), ② passing-state sets + documented-reason exception (state),
③ per-predicate evidence allowlists + default-safety truth (evidence/defaults),
④ feasibility `:expect` content (value), ⑤ operation-keyed required checks +
canonical-baseline flags (required).

## The 11 `liveness_red_first.rs` SHOULD-PROCEED cases

The 2026-12-27 evaluation predicted 8/11 would flip. Actual analysis: **9 of 11
refuse if left untouched** (the two survivors are the :low-risk/rehearsal
cases — the exemption working as designed). Every flip is resolved by making
the case an honest complete declaration, never by relaxing a rule.

| # | Case | Why it flips | Disposition |
|---|------|--------------|-------------|
| 1 | `bogart/live-release` (mirror) | mirror table lacks canonical `:requires-operator` (baseline rule ⑤); declaration gates M-record without `:principal`/`:session-kind` (R6); feasibility lacks `:expect` (④) | **update-mirror**: table gains the canonical flags + `:passing`; declaration gains the identifier fields + `:expect "healthz 200"` |
| 2 | `vandelay/runbook` (mirror) | mirror table lacks canonical flags (⑤) | **update-mirror**: table gains flags + `:passing` (the `:low` runbook itself needs nothing) |
| 3 | `c1-rollback-proceeds` | rollback required set (M-restore, M-verify) satisfied ✓, but feasibility lacks `:expect` (④) | **update-declaration**: add `:expect "healthz 200"`; table gains `:passing` |
| 4 | `c2-freshness-window-proceeds` | deploy :high gating only M-credential — required set missing (⑤) | **update-declaration**: complete the deploy (gate/config/verify/record preconditions + fields + bundle surfaces); construct under test (freshness window) unchanged |
| 5 | `c3-relation-superset-proceeds` | same | **update-declaration**: complete the deploy |
| 6 | `c4-enforcement-propagation-proceeds` | M-gate ✓ but config/verify/record missing (⑤) | **update-declaration**: complete the deploy |
| 7 | `c5-default-safety-record-proceeds` | rehearsal :low — exempt from required set; verification accepts a justified default on :low work | **keep** (table gains `:passing`) — this case pins the low-risk half of the default-vs-drill decision |
| 8 | `c6-declared-empty-untouched-proceeds` | deploy :low — exempt (⑤) | **keep** (table gains `:passing`) |
| 9 | `default-safety-authz-identifiers-proceeds` | deploy :high gating only M-gate (⑤) | **update-declaration**: complete the deploy |
| 10 | `locked-flip-proceeds` | inline table's M-record lacks the canonical flag (⑤); gating M-record without identifier fields (R6); feasibility lacks `:expect` (④) | **update**: table gains flag + `:passing`; declaration gains identifier fields + `:expect` |
| 11 | `unlockable-join-proceeds` | deploy :high missing gate/config/record (⑤); the `:verified` digest has no bundle surface (③) | **update-declaration**: add a `:preflight` locked barrier carrying the required checks + the digest's bundle surface; unlockable construct unchanged |

## Adoption mirrors (semantic decisions this change lands)

- **dl0.22 resolved — adopters inherit, never drop**: `validate_table` refuses
  when a machine present in both the input table and the canonical table omits
  a canonical derivation flag (`:requires-operator`, `:requires-constraints`,
  `:declared-empty`) or weakens `:kind`. The mirrors are updated to carry the
  flags — that is the design's "adopters inherit the canonical default".
- **Design amendment (recorded)**: the design said adopter tables "inherit the
  canonical default" for `:passing`. By-name defaulting breaks on adopter
  vocabulary drift (bogart's M-verify says `:passed`, canonical says `:pass`),
  so inheritance is **explicit per adopter**: every non-declared-empty machine
  entry must declare `:passing` in its own vocabulary. The canonical table
  seeds the values; adopters translate.
- **bogart gains `:principal`/`:session-kind`**: gating `:requires-operator`
  M-record without operator identity refuses (R6) — the honest fix is the
  fields, not a flag drop.

## Other suites (barrier_red_first, compare_red_first, cli_red_first,
## host_free_harness)

Fixtures in these suites are updated in the commit whose rule demands it, each
update being "make the fixture an honest declaration under the new rule" —
never a rule relaxation. The running suite is the enumerator; every update
lands with its rule's commit and the suite is green at every commit. Known
shapes expected:

- inline tables gain `:passing` (rule ②),
- deploy :high fixtures gain the required set or flip to honest refusals (⑤),
- feasibility preconditions gain `:expect` (④),
- fixtures leaning on unknown-key tolerance get the typo fixed (①),
- fixtures asserting `:contradicted`/`:stale` declared evidence proceeds are
  expected-refusal flips, never removed (③).

## Corpus bookkeeping per family commit

Each family commit retires its `:gap` marks and updates `:baseline` in
`verdict_cases.edn` in the same commit (the corpus header's own rule):
shape 9 (49→40 false proceeds), state 4 (→36), required 8 (→28),
evidence 14 (→14), defaults 2 (→12), value 4 proceeds + 2 false refusals
(→8 false proceeds, 1 false refusal remaining — `secret/region-name`,
retired by harden-checker-time-and-secrets).
