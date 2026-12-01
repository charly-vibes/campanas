# Build recommendation — what the evidence says is worth building

## Decision

Build the **smallest admission-safety checker that fails on vandelay's three
known gaps**, not a deployment platform.

## Ranked

1. `campaign` declaration + `campanas check` — S-pre invariants only
   (identity-travels, gate-set non-empty + extracted, publish-list diff,
   tag↔workflow chaining, restore-verified, credentials-at-use, empty-scope
   refusal, closed outcome taxonomy per machine kind).
2. Enforcement-diff runner (invariant 11): extract what actually enforced
   (hook logs/CI API) vs what was declared. No existing tool does this;
   distribution channel = a `ddl doctor` row across 17 ecosystem repos.
3. Seeded-gap validation as go/no-go (campanas-53f, TDD red first): bogart
   declaration passes unchanged; vandelay fails on D1/E1/E3. If it can't,
   kill criteria trigger (BRIEF §Kill criteria).

## Explicitly not building (census-priced out)

Exposure/rollout engine (Argo/Kayenta/LaunchDarkly own it), migration engine
(wrong layer — only the compat-proof precondition is ours), fleet
orchestration, feature flags, secret storage, monitoring, pipeline runner.
M-exposure/M-migration/M-consumer/M-trust stay declared-empty: a declaration
may *reference* external systems; campanas never implements them.

## Why (evidence basis)

Industry round: exposure control is the mature primary safety primitive
(error budgets sanction failure; Meta/Google/Netflix mutate first); refusal
is the pre-mutation admission layer only. Local round: every real ecosystem
failure was admission-class. The novel contribution is invariant 11
(enforcement extracted and diffed — the B6 witness: a gate that ran, failed,
and let the commit land), not re-implementing progressive delivery.

## Falsifiability

Kill criteria live in BRIEF (coverage on seeded gaps; false-refusal rate < 1
per 10 applies; enforcement honesty self-check). campanas-0di (50-post-mortem
coding) gates the invariant set before the schema hardens.

