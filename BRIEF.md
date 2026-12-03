# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- campanas-51x — model: formalize machine table + barrier DSL (design v0 landed at docs/design/machine-table-barrier-dsl.md) — declaration schema, then a checker validating declarations against the 17 machines, 14 invariants + R2/R6/R7/R8 schema probes (status: in_progress; priority: 1; age: 3d; blocked by: campanas-823)
- campanas-823 — dep: external EDN reader crate — fail-closed subset contract (supported: ints/floats/strings/keywords/vectors/maps/sets/#inst/#uuid; refused never coerced: ratios/bigint/bigdecimal/metadata/unknown tags; spans preserved; parse error = refusal verdict, not panic) — per docs/design/machine-table-barrier-dsl.md §EDN reader; built in a separate repo, consumed by checker P1, never vendored (status: open; priority: 1; age: 2d)
- campanas-snz — model follow-on: falsification order inverted — run 0di + 53f red-first before further schema hardening (status: in_progress; priority: 1; age: 2d)
- campanas-53f — P2 adopt: run checker against bogart release pipeline (must pass) and vandelay release_flip (must find D1 bootstrap, E1 digest-path, E3 stale-doc gaps) — the model proving it catches real gaps (status: open; priority: 2; age: 3d; blocked by: campanas-51x)
- campanas-hqy — harness: host-free test harness (temp tree, stub systemctl) proving each refusal fires before any mutation; TDD red-green per invariant (status: open; priority: 2; age: 3d; blocked by: campanas-51x)
- campanas-jla — checker: refuse :non-empty-set without :field and :verification without :field+:not — presence rules aligning schema to spec §Normative data shape (status: open; priority: 2; age: 0d)
- campanas-lpl — Fold devops-requirements survey survivors into design v0.2 + schema probes (status: open; priority: 2; age: 2d)
- campanas-0di — model follow-on: code 50 public post-mortems against the S-pre/P/N taxonomy to validate or kill the admission-safety classification (industry synthesis open question 1) (status: open; priority: 3; age: 2d)

## Blocked / waiting

- campanas-51x — model: formalize machine table + barrier DSL (design v0 landed at docs/design/machine-table-barrier-dsl.md) — declaration schema, then a checker validating declarations against the 17 machines, 14 invariants + R2/R6/R7/R8 schema probes (status: in_progress; priority: 1; age: 3d; blocked by: campanas-823)
- campanas-53f — P2 adopt: run checker against bogart release pipeline (must pass) and vandelay release_flip (must find D1 bootstrap, E1 digest-path, E3 stale-doc gaps) — the model proving it catches real gaps (status: open; priority: 2; age: 3d; blocked by: campanas-51x)
- campanas-hqy — harness: host-free test harness (temp tree, stub systemctl) proving each refusal fires before any mutation; TDD red-green per invariant (status: open; priority: 2; age: 3d; blocked by: campanas-51x)

## Next / ready

- campanas-823 — dep: external EDN reader crate — fail-closed subset contract (supported: ints/floats/strings/keywords/vectors/maps/sets/#inst/#uuid; refused never coerced: ratios/bigint/bigdecimal/metadata/unknown tags; spans preserved; parse error = refusal verdict, not panic) — per docs/design/machine-table-barrier-dsl.md §EDN reader; built in a separate repo, consumed by checker P1, never vendored (status: open; priority: 1; age: 2d)
- campanas-jla — checker: refuse :non-empty-set without :field and :verification without :field+:not — presence rules aligning schema to spec §Normative data shape (status: open; priority: 2; age: 0d)
- campanas-lpl — Fold devops-requirements survey survivors into design v0.2 + schema probes (status: open; priority: 2; age: 2d)
- campanas-0di — model follow-on: code 50 public post-mortems against the S-pre/P/N taxonomy to validate or kill the admission-safety classification (industry synthesis open question 1) (status: open; priority: 3; age: 2d)

## Parked

none

### Needs re-triage

none

## Recent

- 6e600bca81e64fdb0c5b2a58055c3d336c23c251 docs(beads): beads block states export/sync semantics, not source-of-truth (DDL-os27 sweep) (2026-12-03T15:27:20Z)
- 8a4a83c9264cad1d418a224b90675ccddebce759 campanas-8cf: beads export (8cf closed, 53f title D1/E1 swap fixed) (2026-12-03T15:24:01Z)
- c0d79f3f5daad2974abbce1a748ba2ab31a3fcd7 campanas-8cf,53f: bogart/vandelay witness audit + adoption drift guard (2026-12-03T15:23:52Z)
- 54a956a905baa40176c199d49cf1195d11ff9fa1 beads: snz quick-stash park note (53f run at ship approval; spec e2e hardened at 679096d); export. campanas-snz (2026-12-03T14:46:14Z)
- 679096d9f422f72a4252548b6f7e3f22ce21a56b design: spec-review pass — all findings fixed: §CLI contract + §Adoption pipeline (e2e: extractor owned by 53f, canonical table.edn, exit-code semantics), verdict-record symmetry (inv-8 on proceed), time-as-data freshness, kind→barrier mapping + :requires derivation home, liveness graph, normative example :field aligned, inv-11 purity wording, proceed GWT, status/open-question refresh; follow-up bead campanas-jla (schema presence rules). campanas-51x campanas-53f campanas-jla campanas-snz (2026-12-03T14:43:30Z)
(51 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 19 commits in the 14-day window link no tracker id or open work-item path: 01a62cf853ebcec0df6f45ab43640a37340dcf34 (wai: register campanas project in the workspace tracker); 167fb20f46e71530c98b62ea1ab6cea62fc8730f (census: merge industry synthesis — design v0.1 (admission-safety framing, 14 invariants, 17 machines)); 248ed76ebfb7a80a34e76568bb30e5fcdda74055 (chore: init wai workspace); 36e7e7c7e2737478846d5126387e76294b868eb7 (beads: force-add issues.jsonl + config + hooks (global gitignore excludes .beads/ — export invariant requires tracking)); 395a63191f26f7b4fd261e360e9a928ef067d5b8 (fix(beads): track issues.jsonl per no-db export invariant; ignore runtime junk); 3e87984ceadca84a42562b695873bda8b7a49ad2 (gates: ah + testaruda configs so lefthook pre-commit passes; ignore .espectacular/state/); 42646f08b932ff0cb606e69b55a6ddf6e64f1562 (ddl: wire repo conventions — lefthook gates, LICENSE, CHANGELOG, managed block, gitignore); 4a6e1b900b9ed2ec2e45a0f83e736351dda31fc6 (census: correct B6 witness hash — the failing-gates commit was 42646f0 itself); 5213474b9ebfc07d57d7e9b669ec27946e9a9a24 (docs: apply rule-of-5 review fixes to industry synthesis + design v0.1 conclusions); 5a28b88b7ebcf95f314d5d7c91316a82534cb28f (init: campanas as ecosystem deployment-management repo); 5e7d2478d8a488b7e074a643ef2d94c86f7f263f (Initial commit); 6e600bca81e64fdb0c5b2a58055c3d336c23c251 (docs(beads): beads block states export/sync semantics, not source-of-truth (DDL-os27 sweep)); 75df40443ebd5d895e94ef208f7fde773a4379eb (wai: document deployment-failure research — evidence census, build recommendation, method lessons); 7e93ea1b75592c9f49280252373262008d7bc38a (census: add B6 — pre-commit gate failed yet commit proceeded (shim chain swallowed exit); witness from campanas init itself); c2a1fc15eced9164b65f31d5051a7b623cd8bfad (census: add negative-control section — two live guards that fired while landing the survey harvest (secrets gate, size gate)); c3e047a20f70b2dd4f26ecd5b11f3c08ae073fa5 (docs: apply rule-of-5 review fixes — 12 invariants covering all 41 census ids); ce7b47b36a23ea8040812104496a3e370f70577e (beads: drop hook .backup artifacts from tracking; fresh export); da24d56eae8e3cbcd0bffbf9d8198aceac441531 (chore: gate-blocking probe — this commit must fail if pre-commit refuses); fc8396007c2f0ca448071183288227a5c15e86e7 (survey: devops requirements beyond deployment admission-safety — 7 witness-tagged candidates (R1-R7), 4 anti-recommendations)
- signal: orphan commits — 19 commits in the 14-day window link no tracker id or open work-item path: 01a62cf853ebcec0df6f45ab43640a37340dcf34 (wai: register campanas project in the workspace tracker); 167fb20f46e71530c98b62ea1ab6cea62fc8730f (census: merge industry synthesis — design v0.1 (admission-safety framing, 14 invariants, 17 machines)); 248ed76ebfb7a80a34e76568bb30e5fcdda74055 (chore: init wai workspace); 36e7e7c7e2737478846d5126387e76294b868eb7 (beads: force-add issues.jsonl + config + hooks (global gitignore excludes .beads/ — export invariant requires tracking)); 395a63191f26f7b4fd261e360e9a928ef067d5b8 (fix(beads): track issues.jsonl per no-db export invariant; ignore runtime junk); 3e87984ceadca84a42562b695873bda8b7a49ad2 (gates: ah + testaruda configs so lefthook pre-commit passes; ignore .espectacular/state/); 42646f08b932ff0cb606e69b55a6ddf6e64f1562 (ddl: wire repo conventions — lefthook gates, LICENSE, CHANGELOG, managed block, gitignore); 4a6e1b900b9ed2ec2e45a0f83e736351dda31fc6 (census: correct B6 witness hash — the failing-gates commit was 42646f0 itself); 5213474b9ebfc07d57d7e9b669ec27946e9a9a24 (docs: apply rule-of-5 review fixes to industry synthesis + design v0.1 conclusions); 5a28b88b7ebcf95f314d5d7c91316a82534cb28f (init: campanas as ecosystem deployment-management repo); 5e7d2478d8a488b7e074a643ef2d94c86f7f263f (Initial commit); 6e600bca81e64fdb0c5b2a58055c3d336c23c251 (docs(beads): beads block states export/sync semantics, not source-of-truth (DDL-os27 sweep)); 75df40443ebd5d895e94ef208f7fde773a4379eb (wai: document deployment-failure research — evidence census, build recommendation, method lessons); 7e93ea1b75592c9f49280252373262008d7bc38a (census: add B6 — pre-commit gate failed yet commit proceeded (shim chain swallowed exit); witness from campanas init itself); c2a1fc15eced9164b65f31d5051a7b623cd8bfad (census: add negative-control section — two live guards that fired while landing the survey harvest (secrets gate, size gate)); c3e047a20f70b2dd4f26ecd5b11f3c08ae073fa5 (docs: apply rule-of-5 review fixes — 12 invariants covering all 41 census ids); ce7b47b36a23ea8040812104496a3e370f70577e (beads: drop hook .backup artifacts from tracking; fresh export); da24d56eae8e3cbcd0bffbf9d8198aceac441531 (chore: gate-blocking probe — this commit must fail if pre-commit refuses); fc8396007c2f0ca448071183288227a5c15e86e7 (survey: devops requirements beyond deployment admission-safety — 7 witness-tagged candidates (R1-R7), 4 anti-recommendations)

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-03T15:19:18Z | fresh | none |
| git | present | 2026-12-03T15:27:20Z | fresh | none |
| openspec | present | 2026-12-03T16:22:13Z | fresh | none |
| whisper | present | 2026-12-03T14:46:29Z | fresh | none |
| curation | missing | none | unknown | .podras/curation.toml does not exist |

Curation: updated_at none; confirmed_at none.

Freshness: generated_at 2026-12-03T16:22:45Z; per-source observed_at and staleness are listed above.
