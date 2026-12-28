# Proposal

## Why

Two failure families survive the acceptance-rule hardening because they need
different machinery. Time: only `:freshness` preconditions look at age and they
compare against `:reference-time`, which the bundle itself supplies — "an old
bundle never looks old" (dl0.1); a green gate observed in 1999 proceeds, and 3
corpus time cases stay dormant because no caller supplies a current time.
Secrets: the checker prints secret-shaped material in record events and stderr
(dl0.17, 2 corpus LEAKs), and its scan misses `:operation` values, `:default`
values and string map keys (dl0.18; secret family 7/9 wrong). The 2026-12-27
evaluation marks the token leak independent — it can go first.

## What Changes

- **Default bundle age limit** (dl0.1): a refusal when the extraction bundle's
  age exceeds the table's declared limit. Purity is preserved — age derives from
  the declared `:reference-time` input minus the bundle's `:observed-at`; a
  missing or future-dated `:reference-time` refuses (fail-closed, never guessed
  from a clock). Enables the 3 dormant `:needs` time cases.
- **Future-dated evidence refuses**: `:observed-at` after `:reference-time` is a
  refusal, not a negative age.
- **Secret non-emission contract** (dl0.17): verdict EDN, record events and the
  stderr line never contain secret-shaped material — redaction at emission, not
  at detection.
- **Wider secret scan** (dl0.18): detection covers `:operation` values, default
  records, and string map keys, not only field values; adoption patterns
  (region-name `akia`, dl0.19) stay pinned.
- Secret family gap marks (7) and time family marks (4 + 3 pending) retire as
  each rule lands.

## Capabilities

### Modified Capabilities

- `checker`: adds the time-limit and secret-emission requirements; the purity
  contract (no clock, declared inputs only) is explicitly preserved — the age
  rule is a derived precondition over inputs, not a clock read.

## Impact

- `checker/src/compare.rs` (age rule, future-dated refusal),
  `checker/src/bin/campanas.rs` + record-event rendering (redaction),
  `checker/src/schema.rs` (declared limit key), `checker/src/time.rs`.
- **Ticket closure**: dl0.1 (age), dl0.10 (future-dated), dl0.15 (timestamp
  parsing), dl0.17 (emission redaction), dl0.18 (detection widening), dl0.19
  (adoption pattern); adopter activation sequencing rides dl0.26/dl0.27.
- Depends on the `verdict-corpus` import for measurement (gap marks to retire);
  independent of `harden-checker-acceptance-rules` — either order works, token
  leak first is acceptable.
