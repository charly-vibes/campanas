# Design

## Context

dl0.1's blocker is a design decision, not missing code: the checker is pure and
must not read a clock, while "an old bundle never looks old" because the only
age comparison (`:freshness`) uses `:reference-time` supplied by the bundle
itself. Secrets are two distinct defects — emission (dl0.17: verdict EDN,
record events, stderr print secret-shaped material) and detection coverage
(dl0.18: scan misses `:operation` values, default records, string map keys).

## Goals / Non-Goals

**Goals:**
- A default age rule over declared inputs (no clock), waking the 3 dormant
  `:needs` corpus cases.
- Emission redaction at every site that renders verdict/record/stderr.
- Detection across all value surfaces, with the corpus's secret family
  (7 gaps + 2 leaks) retired.

**Non-Goals:**
- Credential-lifecycle machinery (rotation, leases — the industry side of
  dl0.17's cousin class; the checker can only refuse inputs it sees).
- Clock-skew as a general substrate concern (unverified class, deferred in the
  industry census synthesis).

## Decisions

- **`:reference-time` is an invocation input, not a bundle field**: the CLI
  gains a declared input path (flag or fourth input defaulting to refuse when
  absent). Bundles may not vouch for their own freshness — that is the dl0.1
  hole. **The migration is global**: the existing `:freshness` predicate
  re-points to the same invocation input, so a bundle-supplied
  `:reference-time` stops being authoritative for every age-deriving rule, not
  only the new default — the corpus's `time/old-bundle` and
  `time/old-gate-in-new-bundle` cases (`:why` "a bundle must not vouch for its
  own age") pin exactly this. Purity holds: the rule is a derived
  precondition over declared inputs; missing input refuses (fail-closed),
  matching the existing default-safety shape.
- **The age limit lives in the machine table and activates per table**
  (`:max-bundle-age`, adopter-overridable upward only — same add-only rule as
  required checks). Where the table declares a limit, a stale bundle refuses
  and a missing `:reference-time` refuses (fail-closed evaluation); where it
  does not, the rule is inert. This sequences adopter activation —
  bogart/vandelay flip via dl0.26/dl0.27 once their callers pass
  `:reference-time` — instead of hard-stopping every adoption check at merge
  time; the canonical table declares the limit only after both adoption
  pipelines pass the input.
- **Future-dated evidence refuses unconditionally**: `:observed-at` after
  `:reference-time` is input contradiction (negative age), a refusal with both
  timestamps named — separate rule from the age limit so a too-young limit can
  never mask time travel.
- **Redaction at the single rendering layer**: verdict EDN, record events and
  stderr all render through one code path (the record-event renderer and the
  stderr formatter); redaction applies by the detection patterns at that layer.
  Per-site scrubbing was rejected — a new emission site silently reintroduces
  the leak.
- **Detection follows the corpus's secret family**: patterns from
  `secret/*` cases (dl0.17 echo shapes, dl0.18 surfaces, dl0.19 region `akia`)
  become the declared pattern set; adopter tables may add patterns.
- **Token leak first**: dl0.17 emission redaction lands before the detection
  widening — it is independent (evaluation's note) and is the only
  consumer-visible leak today.

## Risks / Trade-offs

- **CLI contract grows an input**: the fourth input (or flag) changes the
  invocation surface — the CLI contract section of the design doc
  (`docs/design/machine-table-barrier-dsl.md` §CLI contract) must be updated in
  the same change; adopters (bogart/vandelay) pass `--reference-time` from
  their own clock at call time, which is outside the checker's purity boundary.
- **Adopter sequencing is bounded by per-table activation**: because the rule
  is inert until a table declares `:max-bundle-age`, a pipeline without the
  input keeps its current behavior — the refusal arrives for an adopter only
  when that adopter opts in, never as a side effect of this change merging.
- **Redaction false positives**: a benign value matching a pattern renders
  redacted — acceptable asymmetry (leaks are worse than redacted diagnostics);
  the corpus's must-proceed twins keep verdicts themselves unaffected.
- **`:needs` wake-up re-baselines the corpus**: enabling 3 cases changes the
  denominators (57/16) — the corpus header updates in the same commit as the
  wake-up, and the runner output is quoted in the change's evidence.

## Open Questions

- Flag vs fourth input file for `:reference-time` — default assumption: flag
  (fewer file plumbing changes for adopters); confirm when touching the CLI
  contract.
- Does the record registry's own `:observed-at` govern, or the bundle's
  top-level timestamp? Assumed per-surface `:observed-at` with bundle-level
  fallback; verify against the dl0.1 repro bundle during apply.
