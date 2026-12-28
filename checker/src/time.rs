//! ISO-8601 subset parsing for time-as-data (campanas-51x P2). The checker
//! is pure — it never reads a clock — so freshness is derived from
//! timestamps that arrive as bundle data (§v0.2 constructs: extraction
//! fields carry `observed-at`; the bundle carries `:reference-time`).
//!
//! Total and refusing: anything outside the subset is `None`, and every
//! caller turns `None` into a Presence refusal — never a guess, never a
//! panic. Subset:
//! - durations: `[nD][T[nH][nM][nS]]` (integer components, at least one);
//! - timestamps: RFC3339 `YYYY-MM-DDTHH:MM:SS(.frac)?(Z|±HH:MM)`.

/// Parse an ISO-8601 duration into seconds.
pub fn parse_duration(s: &str) -> Option<i64> {
    let s = s.strip_prefix('P')?;
    let (days_part, time_part) = match s.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None => (s, None),
    };
    let mut total: i64 = 0;
    let mut any = false;
    if !days_part.is_empty() {
        let n = number(days_part, 'D')?;
        // Total: an overflowing duration is outside the subset — refuse, never
        // panic or wrap (a wrapped window would let stale evidence pass).
        total = total.checked_add(n.checked_mul(86_400)?)?;
        any = true;
    } else if time_part.is_none() {
        return None; // "P" alone is not a duration
    }
    if let Some(t) = time_part {
        let mut rest = t;
        let mut consumed = false;
        for (suffix, secs) in [('H', 3600i64), ('M', 60), ('S', 1)] {
            if let Some((n, remainder)) = leading_number(rest, suffix) {
                total = total.checked_add(n.checked_mul(secs)?)?;
                rest = remainder;
                consumed = true;
            }
        }
        if !rest.is_empty() || (!consumed && !any) {
            return None;
        }
        any = true;
    }
    if !any {
        return None;
    }
    Some(total)
}

/// `12D` → Some((12, "")); `12X` → None; `D` → None.
fn number(s: &str, suffix: char) -> Option<i64> {
    leading_number(s, suffix).filter(|(_, rest)| rest.is_empty()).map(|(n, _)| n)
}

/// Parse a leading integer followed by `suffix` from the front of `s`.
fn leading_number(s: &str, suffix: char) -> Option<(i64, &str)> {
    let digits: usize = s.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let (num, rest) = s.split_at(digits);
    let rest = rest.strip_prefix(suffix)?;
    // i64 parse cannot fail on pure ASCII digits, but stay total anyway.
    num.parse::<i64>().ok().map(|n| (n, rest))
}

/// Parse an RFC3339-subset timestamp into epoch seconds (UTC-normalized).
/// Strict: four-digit unsigned years, real calendar dates (month lengths,
/// leap years), offsets bounded to ±23:59 — anything outside the subset is
/// None, never a silently shifted epoch.
pub fn parse_timestamp(s: &str) -> Option<i64> {
    let bytes = s.as_bytes();
    if bytes.len() < 20 {
        return None;
    }
    if !bytes[0..4].iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    if s.as_bytes()[4] != b'-' {
        return None;
    }
    let month: i64 = s.get(5..7)?.parse().ok()?;
    if s.as_bytes()[7] != b'-' {
        return None;
    }
    let day: i64 = s.get(8..10)?.parse().ok()?;
    let b10 = *bytes.get(10)?;
    if b10 != b'T' && b10 != b't' && b10 != b' ' {
        return None;
    }
    let hour: i64 = s.get(11..13)?.parse().ok()?;
    if s.as_bytes()[13] != b':' {
        return None;
    }
    let minute: i64 = s.get(14..16)?.parse().ok()?;
    if s.as_bytes()[16] != b':' {
        return None;
    }
    let second: i64 = s.get(17..19)?.parse().ok()?;
    let mut rest = &s[19..];
    // Optional fractional seconds — accepted, ignored (second granularity).
    if let Some(frac) = rest.strip_prefix('.') {
        let digits: usize = frac.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        rest = &frac[digits..];
    }
    // Offset: Z, or ±HH:MM. The timestamp is normalized to UTC.
    let offset: i64 = match rest {
        "Z" | "z" => 0,
        _ => {
            let sign = match rest.get(0..1) {
                Some("+") => -1i64,
                Some("-") => 1i64,
                _ => return None,
            };
            let oh: i64 = rest.get(1..3)?.parse().ok()?;
            if rest.as_bytes().get(3) != Some(&b':') {
                return None;
            }
            let om: i64 = rest.get(4..6)?.parse().ok()?;
            // RFC3339 time-numoffset bounds — "+99:99" is not an offset.
            if oh > 23 || om > 59 {
                return None;
            }
            // dl0.15: a timestamp is the WHOLE string — "…+00:00junk" is not
            // an RFC3339 timestamp, it is trailing text after an offset.
            if rest.len() != 6 {
                return None;
            }
            sign * (oh * 3600 + om * 60)
        }
    };
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return None;
    }
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second + offset)
}

/// Days in a calendar month, Gregorian leap rules (a date that does not
/// exist must refuse, not wrap into the next month).
fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
            if leap {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Days since 1970-01-01 from a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let mp = (m + 9) % 12; // [0, 11]
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_parse() {
        assert_eq!(parse_duration("PT2M"), Some(120));
        assert_eq!(parse_duration("PT1H30M"), Some(5400));
        assert_eq!(parse_duration("P7D"), Some(604_800));
        assert_eq!(parse_duration("P1DT2H"), Some(93_600));
        assert_eq!(parse_duration("PT30S"), Some(30));
    }

    #[test]
    fn duration_junk_refuses() {
        assert_eq!(parse_duration("P"), None);
        assert_eq!(parse_duration("PT"), None);
        assert_eq!(parse_duration("2M"), None);
        assert_eq!(parse_duration("PT2X"), None);
        assert_eq!(parse_duration("PT2M3"), None);
        assert_eq!(parse_duration(""), None);
    }

    #[test]
    fn timestamps_parse() {
        let t = parse_timestamp("2026-12-03T12:00:00Z").expect("zulu");
        assert_eq!(parse_timestamp("2026-12-03T13:30:00+01:30"), Some(t));
        assert_eq!(parse_timestamp("2026-12-03T10:30:00-01:30"), Some(t));
        assert_eq!(parse_timestamp("2026-12-03T12:00:00.500Z"), Some(t));
        assert_eq!(parse_timestamp("1970-01-01T00:00:00Z"), Some(0));
    }

    #[test]
    fn timestamp_junk_refuses() {
        assert_eq!(parse_timestamp("2026-12-03"), None);
        assert_eq!(parse_timestamp("2026-13-03T00:00:00Z"), None);
        assert_eq!(parse_timestamp("2026-12-03 25:00:00Z"), None);
        assert_eq!(parse_timestamp("not a time"), None);
        assert_eq!(parse_timestamp("2026-12-03T12:00:00"), None);
    }

    #[test]
    fn duration_overflow_refuses_never_wraps() {
        // 123456789012345 days cannot sit in i64 seconds — a parse refusal,
        // not a panic (debug) or a wrapped window (release, fail-open).
        assert!(parse_duration("P123456789012345D").is_none());
        assert!(parse_duration("PT9007199254740993H").is_none());
        // The valid boundary still parses.
        assert!(parse_duration("PT2562047788015215H").is_some());
    }

    #[test]
    fn impossible_dates_refuse() {
        // Feb 31 wraps into March without month-length validation.
        assert!(parse_timestamp("2026-02-31T00:00:00Z").is_none());
        assert!(parse_timestamp("2023-02-29T00:00:00Z").is_none());
        assert!(parse_timestamp("2024-02-29T00:00:00Z").is_some()); // leap
        assert!(parse_timestamp("2026-04-31T00:00:00Z").is_none());
        // Offsets are bounded; unbounded offsets shift epochs by days.
        assert!(parse_timestamp("2026-12-03T00:00:00+99:99").is_none());
        assert!(parse_timestamp("2026-12-03T00:00:00-23:59").is_some());
        // RFC3339 date-fullyear is exactly four unsigned digits.
        assert!(parse_timestamp("+202-12-03T00:00:00Z").is_none());
        assert!(parse_timestamp("202-12-03T00:00:00Z").is_none());
    }
}
