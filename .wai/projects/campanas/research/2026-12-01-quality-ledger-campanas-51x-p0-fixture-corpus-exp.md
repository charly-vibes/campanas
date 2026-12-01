---
tags: [pipeline-run:tdd-ro5-2026-12-01-campanas-51x-p0-remainder-expand-fixture-corpus-toward-16-invariant-table, pipeline-step:quality-ledger]
---

QUALITY LEDGER: campanas-51x P0 fixture corpus expansion.

RO5U status: pass. 2 findings (1 High, 1 Medium) found and FIXED red→green this run (misplaced :approved/:principal/:session-kind on non-authorization preconditions now refuse — validate_evidence_params guard loop); 1 Low accepted (corpus index comment drift, tracked). No open critical/high/medium findings.

State: checker 39/39 green (was 26), zero warnings. Corpus now covers all 16 invariants in the index comment: 10 schema-green with named pairs (inv-1/3/4/5/7/9/10/13/14/15), 4 comparison-time with schema pair or explicit deferral note (inv-2/6/11 partial), 3 explicit deferrals with owners (inv-8 record registry — no declaration surface yet; inv-12 comparison P2 + R7 pin P3; inv-16 R8 probes P3). Two new schema rules: authorization requires :principal + :session-kind field refs and refuses :approved (R6 pin); :state must be a symbol (shape-only, membership stays RO5U-002).

Risks: known — (1) authorization identity shape pinned from R6 one-liner + fixture index; if operator disagrees the fix is a closed-vocabulary tweak, refusal strings already name inv-10; (2) fixture corpus still constructor-built until campanas-823 reader lands (corpus doubles as reader integration corpus then); (3) fixture corpus is author-labeled — false-refusal rate measurement stays P4 (design phase table). Otherwise none known.

Next: exact — commit the increment (reference campanas-51x), then wai pipeline next to reach ship step; commit also carries the uncommitted .whisper notes entry from the prior session's park.
