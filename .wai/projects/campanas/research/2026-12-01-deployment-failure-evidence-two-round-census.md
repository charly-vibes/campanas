# Deployment failure evidence — two-round census (2026-11-30 → 2026-12-01)

## Question

What actually causes deployment failures — in this ecosystem (empirically,
from pi/omp session corpus) and across the industry (published record) — and
which of those causes are mechanically preventable by refusal-before-mutation?

## Method

- Round 1 (local): terapia-indexed pi+omp sessions, 2026-11 (2 785 sessions;
  omp 2 067 / pi 718). Deep-dived the 9 deployment-titled sessions with the
  highest tool-error counts + release sessions across bogart/catherine/
  vandelay/tambor/vampiro/ddl/specodelic. Extracted refusal guards,
  hardening commits, and "whisper facts" — each names a live witness.
  → 41 failure witnesses, 8 families (docs/investigation/2026-11-deployment-
  failure-census.org; count derived by `just census-check`).
- Round 2 (industry): pinky dossier `deployment-failure-census` dispatched
  through catitas (16 providers → 13 harvests → 12 distillations → **9
  usable**). Providers classified published incidents against the surveyed
  12-invariant model with S/P/N verdicts.
  → docs/investigation/2026-12-industry-deployment-failure-census.md.

## Findings

- Local: failures concentrate on identity drift (A), gate honesty (B),
  races (C), bootstrap (D), config/doc drift (E), registry contracts (F),
  post-apply verification (G), bookkeeping (H). All 41 reduce to refusal
  invariants — but that's partly sampling circularity (corpus found via
  guards).
- Industry: provider-verdict distribution S-pre ≈ 22% / P ≈ 52% / N ≈ 26%
  over ~214 case-classifications (8 trusted providers, **case-duplicated by
  design** — cite the pattern, never the percentages).
- Pattern: S-pre clusters on identity/gates/races/bootstrap/restore/records;
  P concentrates on exposure/compatibility/credentials; N on
  distributed-state/physical/insider classes.
- Anchor falsification case: Knight Capital 2012 (preconditions individually
  satisfied, collectively insufficient — needs fleet-scope behavioral
  verification). Biggest consensus gap: no migration machine (Render 2026:
  code reverted, migration kept running 75 min).
- Method biases (declared): local corpus is single-operator + error-count
  selected (survivorship); industry round carries prompt-echo bias — the
  prompt asked the refusal-vs-blast-radius question, so the "refusal isn't
  the norm" conclusion could not have been falsified by this survey's own
  evidence. Independent falsification delegated to campanas-0di (code 50
  post-mortems against the S-pre taxonomy).
- Live negative controls (guards that fired correctly, from landing the
  harvest itself): NC1 gitleaks refused a harvest corpus until a flagged
  string was decoded and proven a public Power BI embed param (13
  fingerprints allowlisted); NC2 GitHub pre-receive refused a 197 MB
  rebuildable DB (filter-repo purge of unpushed range + gitignore).

## Conclusion (design v0.1)

campanas = **admission-safety layer**, complementary to exposure control.
14 invariants (13: empty destructive scope refuses; 14: credentials
re-validate at moment of use; 7 upgraded to restore-*verified*), 17 machines
(M-migration/M-exposure/M-consumer/M-trust declared, empty-by-design in v0).
Coverage audit: invariants 1–12 tag all 41 local ids; 13–14 map to industry
anchors.

