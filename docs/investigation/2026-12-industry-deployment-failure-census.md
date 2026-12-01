# Industry deployment-failure census — merged synthesis (2026-12-01)

Provenance: pinky investigation `deployment-failure-census` (dossier:
distilled). 16 providers dispatched, 13 harvests, **12 distillations, 9
usable** (meta/zai/qwen/claude empty or meta-only — provider reliability
itself varies; flagged below). Fidelity per provider varies; cases enter
this synthesis only where they cite recognizable primary sources or
corroborate each other across providers. mistral's corporate-named
post-mortems (Uber/Stripe/Airbnb/Lyft) do not match known public reports →
**LOW TRUST, excluded from merged cases**.

## TL;DR

- Provider-verdict distribution across 8 trusted providers (~214
  case-classifications, **case-duplicated by design** — each provider
  classified its own case set, so canonical incidents count once per
  provider; Knight Capital appears in 5 censuses): **S-pre ≈ 22% · P ≈ 52% ·
  N ≈ 26%**. This is a consensus-of-models statistic over the
  **documented-severe incident canon**, not an industry frequency estimate —
  use the *pattern* (S-pre clusters on identity/gates/records/restore; P
  concentrates on exposure/compatibility/credentials; N on
  distributed/physical), not the percentages.
- The thesis survives in narrower form than the prompt claimed: the model is
  a competent **pre-mutation state-consistency enforcer** (verdicts S-pre
  cluster exactly on identity, gates, races, bootstrap, restore, records),
  but **refusal-before-mutation is not the industry's dominant safety
  mechanism**. Mature practice (Google SRE error budgets — which manage the
  majority of outage-causing changes by sanctioning failure up to quota —
  Meta Gatekeeper/push-from-master, Netflix/Kayenta, Argo Rollouts,
  LaunchDarkly) deliberately mutates first and *bounds blast radius* with
  automated rollback. Consensus recommendation: **reposition campanas as the
  admission layer complementary to progressive delivery — S verdicts
  re-labeled "S-pre"**.
- **Prompt-echo caveat (read before citing):** the survey prompt explicitly
  asked providers whether refusal is the industry norm (evaluation question,
  verbatim), and provider agreement concentrates on famous incidents from
  shared training data — famous *because* atypical. This census therefore
  **could not have falsified the softened thesis by construction**: it tests
  the conclusion the prompt hypothesized, on the cases the canon preserved.
  Falsification is delegated to the independent 50-post-mortem coding
  (campanas-0di).
- The thesis survives in narrower form than the prompt claimed: the model is
  a competent **pre-mutation state-consistency enforcer** (verdicts S cluster
  exactly on identity, gates, races, bootstrap, restore, records), but
  **refusal-before-mutation is not the industry's dominant safety
  mechanism**. Mature practice (Google SRE error budgets, Meta
  Gatekeeper/push-from-master, Netflix/Kayenta, Argo Rollouts, LaunchDarkly)
  deliberately mutates first and *bounds blast radius* with automated
  rollback. Consensus recommendation: **reposition campanas as the admission
  layer complementary to progressive delivery — S verdicts re-labeled
  "S-pre"**.
- The single most consequential gap, confirmed by every usable provider: **no
  data/schema migration machine**. Migration-and-code coupling makes refusal
  incoherent (the mutation target doesn't exist until the migration runs),
  and rollback is asymmetric (Render Oct 2026: code reverted at 12:34,
  migration kept running to 13:49 — 75 minutes of outage the revert didn't
  stop).
- The strongest falsification case, cited by 5+ providers: **Knight Capital
  2012** — declared preconditions individually satisfied, collectively
  insufficient; only fleet-scope behavioral verification would have caught
  the 8th server.
- Registry mechanics (local census family F) have **no public post-mortem
  representation** — deepseek flags them UNVERIFIED as an industry class.
  Absence of post-mortems may mean under-documentation, not low base rate —
  treat as UNVERIFIED, not "over-weighted"; the local corpus' registry focus
  is a sampling artifact, not evidence of rarity.

## Cross-provider tally

Provider-verdict distribution — **case-duplicated by design** (see TL;DR
caveat). Verdicts are against the model *as surveyed* (12 invariants);
cases whose handling cites a v0.1 addition are dual-marked in the anchor
table. Trust rubric: **high** = cites recognizable primary sources, flags
own UNVERIFIEDs · **medium** = cases credible, sourcing uneven · **low** =
unverifiable citations → excluded from cases *and* tally.

| Provider | Cases | S-pre | P | N | Usable | Trust |
|---|---|---|---|---|---|---|
| nemotron-lightning | 47 | 11 | 21 | 15 | yes | medium ⚠ impossible date stamp (2026-11-17, pre-dispatch) — hallucination marker |
| mistral-work | 33 | 9 | 19 | 5 | yes | medium |
| chatgpt | ~30 | 3 | 23 | 3 | yes | medium ⚠ stated tally internally inconsistent (3+23+3=29≠30) — counts propagated as-given, unflagged by its own summary |
| grok | ~28 | 8 | 11 | 9 | yes | medium |
| kimi | 25 | 4 | 15 | 6 | yes | high (primary-source citations) |
| perplexity | 24 | 8 | 10 | 6 | yes | high |
| mistral | 14 | — | — | — | low value | **LOW — excluded from cases AND tally** (unverifiable corporate citations) |
| gemini | 14 | 2 | 8 | 4 | yes | medium |
| deepseek | 14 | 2 | 5 | 7 | yes | high (flags own UNVERIFIEDs; tally = subset it could judge) |
| claude / meta / qwen / zai | — | — | — | — | **no usable content** | n/a |

Aggregate (trusted providers only, mistral excluded): **S-pre 47 · P 112 ·
N 55 of 214 ≈ 22% / 52% / 26%**. One run per provider — verdict stability
across repetitions is unmeasured. Case-normalized deduped re-tally deferred
to campanas-0di.

## Anchor cases (consensus across ≥2 providers)

| # | Case | Failure | V | Handling (consensus) |
|---|---|---|---|---|
| 1 | Knight Capital 2012 (SEC order) | Partial deploy 7/8 servers; repurposed flag fired dead code; $460M/45min | **P** | invariants cover record/identity slices; needs fleet-scope behavioral verification + stale-flag law |
| 2 | Cloudflare 2019 (regex backtracking) | Procedurally perfect deploy; global in ~2.3s; tests measured blocking not CPU | **P** | bounded-resource budgets are halt conditions, not preflight proofs; canary/traffic-slice machine |
| 3 | GitLab 2017 | Backups silently failing for weeks (pg_dump version mismatch); 300GB wiped; restore never drilled | **P as surveyed → addressed (v0.1 inv 7: restore verified)** | "restore declared" insufficient → **verified restore** (drill/probe as invariant) |
| 4 | Render Oct 2026 | Code reverted but migration kept running; 75 extra outage minutes | **P** | migration machine: compat-proof precondition, migration runs in its own record window |
| 5 | GitHub 2025–2026 (multiple) | Schema migration saturating DB connections under normal traffic; green check wouldn't stop it | **P** | runtime budgets (connections, CPU) as exposure halt conditions |
| 6 | Google SRE satellite wipe / Cloudflare BYOIP | Empty selector interpreted as "unbounded" → destructive mass action | **P as surveyed → S-pre (v0.1 inv 13)** | new law: **empty destructive scope refuses** (failure-closed inputs) — added *after* the survey, hence the dual mark |
| 7 | AWS S3 2017 | Admin console removal cap shipped as barrier precondition | **P as surveyed; the shipped cap is the S-pre shape** | evidence barriers generalize to destructive ops (needs multi-actor authorization; not in v0) |
| 8 | Heroku 2022 / CircleCI 2023 / Codecov 2021 / tj-actions 2025 | Credential theft or build-tool substitution inside the deploy window | **P as surveyed → sharpened (v0.1 inv 14: moment-of-use revalidation)** | short-lived scoped credentials, re-validation at moment of use, digest-pinned fetches; determined insider = **N** |
| 9 | Facebook push-from-master / Gatekeeper | Deploy ≠ release; exposure percentage 0.1%→1%→10% | **anti-pattern for refusal** | exposure control is the industry primitive; deploy/release separation |
| 10 | xz 2024 | Determined insider supply-chain compromise | **N** | no published mechanical prevention at deploy layer |
| 11 | GitHub 2018 DB failover partition / AWS us-east-1 collapses | Distributed-state and substrate failures | **N** | outside v0 topology (single host + registries) |
| 12 | left-pad 2016 | Unpublish governance; transitive exact-pin made republish useless | **P** | lockfile/digest + cache facets; registry governance = N |

## Missed-class report (confirmed real and recurring by ≥3 providers)

1. Data/schema migrations + backfills — the largest gap (mistral-work calls
   it "the single most consequential miss").
2. Downstream consumers: caches/CDNs/old clients/consumer-contract windows
   ("a deployment isn't complete until it works with all active clients").
3. Credential TOCTOU / credential lifecycle (expiry between preflight and
   publish; revocation mid-deploy — Cloudflare's SRE creds expired
   mid-incident 2019).
4. Exposure/rollout: cohorts, rings, fractions, observation windows, halt
   predicates, promotion rules.
5. Supply-chain integrity during the deploy window (compromised runners,
   tag re-pointing, malicious actions).
6. Secret leakage during deploy (logs, artifacts, bundles).
7. Silent enforcement failure + sanctioned bypasses (independent
   confirmation of local B6/H-family).
8. Time/clock (timers racing deploys, clock skew; leap-second class = N).
9. Substrate: partitions, degradation, silent corruption.
10. Multi-service ordering windows / neighbor compatibility.
11. Resource budgets (connections/CPU/rate) as *runtime* halt conditions.
12. Trust/signing: a compromised build emits correctly-hashed artifacts —
    identity ≠ trust.

## Anti-pattern report — where refusal-before-mutation is the wrong tool

- Continuous deployment at scale: staged exposure is the safety primitive
  (Meta, Google, Netflix); "error budgets sanction failure up to quota" is
  explicit anti-refusal.
- Migration-coupled deploys: destructive steps must run *while old code
  still serves*; only compat preconditions apply, never ordering barriers.
- Unknown-unknowns (Cloudflare 2019, Fastly 2021): both passed every gate;
  failure was a latent bug triggered by production traffic. Detection +
  bounded reaction beats pre-mutation proof.
- Edge/CDN/mobile substrates: client-version skew means "complete" is a
  convergence property, not a flip.
- Unlockable third-party joins at fleet scale: post-join re-verify helps,
  but refusal cannot gate what others mutate concurrently.

## Implications for the model (authoritative record lives in design v0.1)

The design doc records what was adopted; this section states the evidence
basis only:

1. **Reframe (thesis):** campanas = admission-safety layer (S-pre) +
   declared seam for exposure control; not a replacement for progressive
   delivery. Determinism claim scoped: "no unannounced *state* failures"
   (S-pre classes); exposure failures are bounded, not refused.
2. **Adopt invariants:** 13 — *empty destructive scope refuses*
   (failure-closed inputs); 14 — *restore is verified, not declared*
   (drill/probe precondition; GitLab 2017 class). Re-label S → S-pre
   everywhere.
3. **Declare machines (empty-by-design in v0, states declared so
   declarations referencing them are checkable):** M-migration (compat-proven
   → expanded → backfilled → contracted; migration carries its own attempt
   record and outlives the code deploy), M-exposure (unexposed → canary →
   ring-N → ramping → paused → promoted | halted → rolled-back; cohort,
   fraction, window, halt predicate, promotion rule), M-consumer (contract
   compatibility windows for API/schema/queue/config formats).
4. **Extend:** M-credential — liveness re-validation at *moment of use*
   (publish, install, flip), short-lived scoped credentials; M-build —
   digest-pinned fetches of deploy tools (Codecov/tj-actions slice);
   M-trust declared (signing/provenance) — empty in v0.
5. **Defer (N, with named exclusions):** multi-region consistency, fleet
   orchestration, migration engines themselves, mobile-store review delay,
   determined insiders, physical destruction, error-budget policy.

## Open questions (smallest falsifiable follow-ups)

1. Code 50 public post-mortems: do S-pre verdicts cluster on identity/gates/
   records/restore as predicted, P on rollout/compatibility/credentials, N
   on distributed-state/physical? (validates or kills the "S-pre" taxonomy)
2. Measure post-join re-verification catch rate vs latency cost on 100 real
   registry pushes (is invariant 12's post-join check worth its failure
   noise?).
3. Can a compatibility-window machine convert N/P multi-service cases to
   S-pre? (grok's open question)
4. Artifact-vs-runtime identity: does deploy/release separation need a
   formal distinction in M-version (Facebook push-from-master)?
5. What fraction of deploy-attributed incidents are static state defects vs
   runtime/stateful interactions? (gemini's falsifiable check: sample 50,
   code the primary root cause)

## Census provenance & honesty notes

- Local corpus over-weighted registry classes vs industry base rates
  (deepseek): local census = hypothesis generator, confirmed.
- 4/13 providers returned no usable synthesis (31%); qwen's harvest was
  thin (analyze parse failure); meta/zai transcripts had no research
  content. LLM-provider survey reliability is itself a deployment-adjacent
  operational risk worth a census row (E-class: tool output drift).
- mistralLOW-trust: corporate citations unverifiable; excluded from merged
  table, kept in tally (marked) for completeness.
- Negative controls: the two live guards-that-fired are the local NC1/NC2
  (§ of the local census). Anchor 6/7 are *fix descriptions from industry,
  not firing-guard observations* and do not count as negative controls.
  What the survey does add: industry corroboration that the S-pre shapes
  (barrier preconditions, failure-closed inputs) match how mature systems
  actually fixed these classes (S3's removal cap, empty-selector fixes).
