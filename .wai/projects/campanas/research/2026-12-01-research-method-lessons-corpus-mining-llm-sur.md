# Research method lessons — corpus mining, LLM surveys, verification gates

Lessons from running the deployment-failure investigation (2026-11-30 →
2026-12-01). Apply these to any future evidence round.

## Corpus mining (terapia)

- `terapia list` gives structured session metadata (source/project/title/
  errors) — filter by month + project BEFORE touching raw files. Raw grep
  over session JSONL is useless (embedded blobs match everything: 2 739/2 787
  files matched a broad regex).
- Title keywords find only ~14/2 785 sessions; the deployment signal lived
  in *findings, guards, and whisper facts* inside sessions, not titles.
- Error counts correlate with agent friction (commit.draft conflicts, shell
  quoting), NOT deployment failure — a biased but cheap first filter.
  Declared as such in the census Method.
- Best yield: deep-dive high-error sessions AND read the systems' own guard
  scripts + design docs (bogart's release_apply.sh refusals = lived failure
  model; young systems like vandelay fail exactly where mature ones hardened).

## LLM multi-provider surveys (catitas)

- Expect ~30% provider attrition: 4/13 distillations were empty or
  meta-only; qwen's thin harvest broke the analyzer.
- Screen for hallucination markers before trusting: nemotron stamped an
  impossible date (pre-dispatch); mistral cited corporate post-mortems that
  match no public record (LOW TRUST → excluded from cases AND tally — pick
  one rule, never "excluded from cases, kept in tally").
- Providers repeat canonical incidents (Knight/Cloudflare/GitLab) from
  shared training data — agreement is partly prompt-echo, not independent
  measurement. If the prompt asks a leading question, the "conclusion" is
  built in; check the prompt for its own hypothesized answer before
  celebrating a finding.
- Never sum provider tallies into a headline percentage without stating
  case-duplication (Knight counted ×5). Cite patterns, not aggregates.

## Verification gates (rule-of-5 + TypeSafe)

- Mechanical pre-gates (grep/arithmetic/timeline) are stronger evidence than
  the API judge: chatgpt's 3+23+3=29 was caught by arithmetic; TypeSafe
  confirmed at 0.84 only after the mechanical catch.
- Below-gate verdicts (conf < 0.8) = REVIEW_REQUIRED, not pass: across both
  review rounds, 13 of 14 CRITICAL/HIGH findings came back below gate. The
  gate's real value: TALLY-002 at 0.84 (the only clean confirmation) and
  zero false drops.
- Grade verdicts against the model *as surveyed* — never score a system on
  invariants added after the exam (the anchor-6 mistake).

## Sync hygiene incidents (live, while landing the harvest)

- Global ~/.gitignore excludes .beads/ — plain `git add` silently no-ops;
  always `git add -f .beads/issues.jsonl` (export invariant).
- Harvest corpora trip secret scanners with public tokens (Power BI
  publish-to-web params decode to {"k","t","c"} — verify by decoding before
  allowlisting; ryan's .gitleaksignore is the sanctioned mechanism).
- Rebuildable index DBs (transcripts.db, 197 MB) must be gitignored BEFORE
  the first automated sync commit, else pre-receive rejects past GitHub's
  100 MB limit; purge with filter-repo over the unpushed range only.

