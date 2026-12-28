# Tasks

Token leak first (independent), then the default age rule, then detection
widening. Each group is a red→green cycle measured by the corpus's secret and
time families (9 secret marks incl. 2 leaks, 4 time marks, 3 dormant cases).

## 1. Emission redaction — dl0.17 (2 LEAK marks)

- [x] 1.1 RED: run `secret/attempt-id-echoed` + `secret/mismatch-echoed` with redaction absent — leaks reproduce; capture the two emission sites (record event renderer, stderr formatter) as the single rendering layer
- [x] 1.2 GREEN: redact by the detection patterns at the rendering layer; both LEAK marks retire; verdicts of must-proceed twins unchanged
- [x] 1.3 dl0.17 closes with runner evidence; dl0.17 stays closed when §3 widens detection (same pattern set feeds both)

## 2. Default bundle age — dl0.1 (time family: 4 gaps + 3 `:needs` wake)

- [x] 2.1 Decide the invocation surface (flag vs fourth input, design Open Question) and update `docs/design/machine-table-barrier-dsl.md` §CLI contract in the same commit
- [x] 2.2 Add `:max-bundle-age` schema support (adopter-overridable upward only); fixture tables declare it for the corpus's time cases — RED: dl0.1 repro (2026-12-03 bundle) proceeds; the canonical table's own declaration waits on task 2.7
- [x] 2.3 GREEN: age = `:reference-time − :observed-at` over declared inputs only; over-limit refuses (`time/old-bundle`, `time/old-gate-in-new-bundle` retire); missing `:reference-time` refuses (fail-closed); undated surfaces refuse where the table declares a limit (`time/state-undated` retires)
- [x] 2.4 Wake the 3 `:needs` cases through the same input path; corpus denominators (57/16) and header updated in the same commit
- [x] 2.5 Future-dated evidence refuses (`:observed-at` > `:reference-time`) — retires `time/observed-in-future` and `time/trailing-text` (strict timestamp parsing); dl0.10 and dl0.15 close with runner evidence
- [x] 2.6 dl0.1 closes; CLI plumbing update in bogart/vandelay callers noted as adoption follow-up (dl0.26/dl0.27 track the re-extract path)
- [x] 2.7 Sequencing: canonical table declares `:max-bundle-age` only after both adoption pipelines' callers pass `:reference-time` (coordinate via dl0.26/dl0.27); until then the rule is active only in fixture tables, so no adopter check changes behavior at merge time

## 3. Detection widening — dl0.18 + dl0.19 (5 secret marks)

- [x] 3.1 RED: `secret/in-operation`, `secret/in-default`, `secret/string-key`, `secret/in-source` reproduce
- [x] 3.2 GREEN: scan covers operation values, default records, string map keys, and `:extraction-source` surfaces; found material refuses with location and never reaches emission
- [x] 3.3 Region-name adoption pattern (`akia`, dl0.19) stays pinned; retire the dl0.19 false-refusal mark; dl0.19 closes
- [x] 3.4 dl0.18/dl0.19 close; secret family clean (7 marks retired total incl. §1)

## 4. Verification

- [x] 4.1 Runner: secret family 0 wrong, time family 0 wrong + 3 cases live; header updated (remaining marks: only families outside this change)
- [x] 4.2 Full workspace green; purity audit: `rg 'now\(|clock|Instant|SystemTime' checker/src` empty (age derives from inputs only)
- [x] 4.3 dl0.1 repro bundle (bogart, observed 2026-12-03) now refuses at the CLI
