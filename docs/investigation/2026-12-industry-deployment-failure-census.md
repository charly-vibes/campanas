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

- Aggregate verdict tally across 9 usable providers (~228 classified cases):
  **S ≈ 53 (23%) · P ≈ 117 (51%) · N ≈ 58 (25%)** — one in four industry
  failures is out of the v0 model's reach; half need machines the model
  doesn't declare yet.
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
  The local corpus over-weighted registry-side failures relative to base
  rates; the merged census corrects this.

## Cross-provider tally

| Provider | Cases | S | P | N | Usable | Trust |
|---|---|---|---|---|---|---|
| nemotron-lightning | 47 | 11 | 21 | 15 | yes | medium |
| mistral-work | 33 | 9 | 19 | 5 | yes | medium |
| chatgpt | ~30 | 3 | 23 | 3 | yes | medium |
| grok | ~28 | 8 | 11 | 9 | yes | medium |
| kimi | 25 | 4 | 15 | 6 | yes | high (primary-source citations) |
| perplexity | 24 | 8 | 10 | 6 | yes | high |
| mistral | 14 | 6 | 5 | 3 | low value | **LOW** (unverifiable corporate citations) |
| gemini | 14 | 2 | 8 | 4 | yes | medium |
| deepseek | 14 | 2 | 5 | 7 | yes | high (flags own UNVERIFIEDs) |
| claude / meta / qwen / zai | — | — | — | — | **no usable content** | n/a |

## Anchor cases (consensus across ≥2 providers)

| # | Case | Failure | V | Handling (consensus) |
|---|---|---|---|---|
| 1 | Knight Capital 2012 (SEC order) | Partial deploy 7/8 servers; repurposed flag fired dead code; $460M/45min | **P** | invariants cover record/identity slices; needs fleet-scope behavioral verification + stale-flag law |
| 2 | Cloudflare 2019 (regex backtracking) | Procedurally perfect deploy; global in ~2.3s; tests measured blocking not CPU | **P** | bounded-resource budgets are halt conditions, not preflight proofs; canary/traffic-slice machine |
| 3 | GitLab 2017 | Backups silently failing for weeks (pg_dump version mismatch); 300GB wiped; restore never drilled | **P→S-pre** | "restore declared" insufficient → **verified restore** (drill/probe as invariant) |
| 4 | Render Oct 2026 | Code reverted but migration kept running; 75 extra outage minutes | **P** | migration machine: compat-proof precondition, migration runs in its own record window |
| 5 | GitHub 2025–2026 (multiple) | Schema migration saturating DB connections under normal traffic; green check wouldn't stop it | **P** | runtime budgets (connections, CPU) as exposure halt conditions |
| 6 | Google SRE satellite wipe / Cloudflare BYOIP | Empty selector interpreted as "unbounded" → destructive mass action | **S-pre** | new law: **empty destructive scope refuses** (failure-closed inputs) |
| 7 | AWS S3 2017 | Admin console removal cap shipped as barrier precondition | **near-S** | evidence barriers generalize to destructive ops (but needs multi-actor authorization) |
| 8 | Heroku 2022 / CircleCI 2023 / Codecov 2021 / tj-actions 2025 | Credential theft or build-tool substitution inside the deploy window | **P** | short-lived scoped credentials, re-validation at moment of use, digest-pinned fetches; determined insider = **N** |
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

## Design changes (adopted into parallel-deployment-machines.md v0.1)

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
- Negative controls: two live guards-that-fired recorded in the local
  census (§ Controls that fired); the survey prompt's negative-control
  requirement is satisfied by §Anchor-case 6/7 (S-pre confirmations from
  successful industry guards: S3's removal cap, failure-closed empty-scope
  fixes) plus the local NC1/NC2.
