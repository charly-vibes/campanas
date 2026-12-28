# Tasks

Fix order follows the evaluation: shape → state → evidence+defaults → value →
required. Each group is a red→green→refactor cycle: flip the family's corpus
expectations only when its gaps retire, and land the disposition table with the
first commit that turns `liveness_red_first.rs` red.

## 1. Disposition first (EDGE-001)

- [ ] 1.1 Write the disposition table for the 11 `liveness_red_first.rs` should-proceed cases + both adoption mirrors: per case, update-expected / gap-mark / delete, decided against the new rules (expected: 8 update, mirror semantics per design)
- [ ] 1.2 Commit the table as `checker/tests/DISPOSITION.md`; each later family commit references its rows

## 2. Key closure — shape family (campanas-cse; 9 gaps: shape/*)

- [ ] 2.1 RED: confirm the 9 shape cases fail as expected (runner output as evidence)
- [ ] 2.2 Implement the shared closed-map validator; apply at operation, barrier, precondition, field spec, bundle surface, table entry levels; refusal names key + path
- [ ] 2.3 GREEN: retire the 9 shape gap marks; runner reports shape family clean; campanas-cse and dl0.11 close (only shape/max-wait carries dl0.11; shape/risk-class's ticket was filed by the corpus import)
- [ ] 2.4 Update disposition rows for tests the closure affects; full suite green

## 3. Passing states — state family (campanas-4y0; 4 gaps: state/*)

- [ ] 3.1 Add `:passing` subsets to the canonical table + both adoption mirrors (same commit as the rule)
- [ ] 3.2 RED: state family fails; implement passing-set membership in the state eval (`compare.rs:455-530`); observed failing state refuses
- [ ] 3.3 GREEN: retire the 4 state marks; disposition rows updated (bogart mirror case decided here)
- [ ] 3.4 Resolve design Open Question 1 (rehearsal carve-out) against the rehearsal fixtures; record the decision in design.md

## 4. Evidence allowlists + defaults — evidence and default families (campanas-8ri, dl0.6, dl0.7; 16 gaps: evidence/* + default/*)

- [ ] 4.1 RED: evidence (14) + default (2) families fail; implement per-predicate evidence-state allowlists (`:authorization`, `:presence`, `:non-empty-set` refuse `:contradicted`); keep `:verification`'s own contract (dl0.6 closes here too)
- [ ] 4.2 Implement default-safety semantics: all-false defaults never prove a drill on high-risk deploys (dl0.7; dl0.7/dl0.8 contradiction resolved per design)
- [ ] 4.3 GREEN: retire the 16 marks; dl0.6/dl0.7/dl0.8 close with runner evidence

## 5. Value semantics — value family (dl0.12, dl0.13, dl0.21; 6 gaps: value/*)

- [ ] 5.1 RED: value family fails; evaluate observed value content against declared expectations (`:expect` key lands here per design); exclusivity/uniqueness evaluate contents
- [ ] 5.2 GREEN: retire the 6 marks; dl0.12/dl0.13/dl0.21 close

## 6. Required sets — required family (dl0.9, dl0.22; 8 gaps: required/*)

- [ ] 6.1 RED: required family fails; implement operation-kind-keyed required sets from the canonical table (deploy ⇒ gate + config + verify + record; sets per design Open Question 2 verified against the bogart bootstrap fixture)
- [ ] 6.2 Adopter tables add-only: canonical rules cannot be dropped (`required/adopter-drops-operator-rule` refuses the table)
- [ ] 6.3 GREEN: retire the 8 marks; dl0.9/dl0.22 close; low-risk exemption visible in diagnostics (`:check` operation deferred — note the follow-up)

## 7. Verification

- [ ] 7.1 Runner: 43 marks retired (41 false proceeds + 2 false refusals — the `value/unique-*` pair [dl0.21]); baseline header updated (49→8 false proceeds, 2/3 false refusals resolved; `secret/region-name` [dl0.19] remains, retired by harden-checker-time-and-secrets); 11 remaining marks are the secret+time families (7 secret incl. 2 leaks + 4 time)
- [ ] 7.2 Full workspace green; `liveness_red_first.rs` dispositions all applied (no relaxed rules to re-green)
- [ ] 7.3 Adoption smoke: bogart + vandelay declarations still produce their expected verdicts (mirrors updated in §3)
