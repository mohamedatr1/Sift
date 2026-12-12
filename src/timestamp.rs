//! Timestamp parsing and normalization (jiff `Timestamp`, UTC instants).
//!
//! Accepted inputs (documented in FORMAT_SPEC.md):
//! * RFC 3339 with `Z` or numeric offset, fractional seconds optional
//!   (jiff's parser also tolerates lowercase `t`/`z`).
//! * `YYYY-MM-DDTHH:MM:SS[.fff]` without timezone (assumed UTC).
//! * `YYYY-MM-DD HH:MM:SS[.fff]`, `YYYY/MM/DD HH:MM:SS` (assumed UTC).
//! * Epoch seconds / milliseconds / microseconds / nanoseconds as a bare
//!   integer (magnitude-based: ≥18 digits ns, ≥15 µs, ≥12 ms, else s).
//! * Apache common-log style `10/Oct/2000:13:55:36 -0700`.
//! * Syslog `Jan 15 10:30:00` — year is taken from the current UTC year;
//!   this is a documented approximation because syslog carries no year.
//!
//! Migrated from chrono (unmaintained, RUSTSEC-2026-0543) to jiff —
//! the replacement recommended by chrono's maintainer. Behavior parity
//! is covered by the unit tests below (migrated alongside the code).

use jiff::civil::DateTime as CivilDateTime;
use jiff::tz::Offset;
use jiff::{Timestamp, ZonedDateTime};

/// Parse a timestamp string into a UTC instant. Returns `None` on
/// failure; callers keep the raw string so no information is lost.
pub fn parse_timestamp(raw: &str) -> Option<Timestamp> {
    let s = raw.trim().trim_matches('"').trim();
    if s.is_empty() {
        return None;
    }
    // Bare epoch integer (optionally negative).
    if let Ok(v) = s.parse::<i64>() {
        let digits = s.trim_start_matches('-').len();
        // Current-era magnitudes: seconds 10 digits, ms 13, µs 16, ns 19.
        let ts = if digits >= 18 {
            Timestamp::from_nanosecond(v as i128)
        } else if digits >= 15 {
            Timestamp::from_microsecond(v)
        } else if digits >= 12 {
            Timestamp::from_millisecond(v)
        } else {
            Timestamp::from_second(v)
        };
        return ts.ok();
    }
    // Normalize >9-digit fractional seconds (jiff accepts at most 9;
    // chrono truncated — restore that parity by truncating, never
    // rounding, the fraction to nanosecond precision).
    let normalized = truncate_fraction(s);
    let s_norm: &str = &normalized;
    // RFC 3339 (covers Z, offsets and fractional seconds).
    if let Ok(ts) = s_norm.parse::<Timestamp>() {
        return Some(ts);
    }
    // Apache: 10/Oct/2000:13:55:36 -0700
    if let Some(ts) = strptime_timestamp("%d/%b/%Y:%H:%M:%S %z", s_norm) {
        return Some(ts);
    }
    // Naive formats assumed UTC.
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y/%m/%d %H:%M:%S%.f",
        "%Y/%m/%d %H:%M:%S",
    ] {
        if let Some(ts) = strptime_naive_utc(fmt, s_norm) {
            return Some(ts);
        }
    }
    // Naive with offset suffix but no colon help: T...%z forms.
    for fmt in ["%Y-%m-%dT%H:%M:%S%.f%z", "%Y-%m-%dT%H:%M:%S%z"] {
        if let Some(ts) = strptime_timestamp(fmt, s_norm) {
            return Some(ts);
        }
    }
    // Fractional seconds with a comma decimal separator (some JVM logs).
    if s_norm.contains(',') {
        let fixed = truncate_fraction(&s_norm.replace(',', ".")).into_owned();
        if let Some(ts) = strptime_naive_utc("%Y-%m-%d %H:%M:%S%.f", &fixed) {
            return Some(ts);
        }
    }
    // Syslog month-day-time; year from current UTC year (documented).
    // jiff civil parsing needs a full date, so prepend the year.
    {
        let year = Timestamp::now()
            .strftime("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(1970);
        let normalized: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
        let cand = format!("{year} {normalized}");
        if let Some(ts) = strptime_naive_utc("%Y %b %d %H:%M:%S", &cand) {
            return Some(ts);
        }
    }
    None
}

/// Truncate a fractional-second run longer than 9 digits to 9
/// (nanosecond precision), leaving everything else untouched.
fn truncate_fraction(s: &str) -> std::borrow::Cow<'_, str> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'.' && i > 0 && bytes[i - 1].is_ascii_digit() {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j - start > 9 {
                let mut out = String::with_capacity(s.len());
                out.push_str(&s[..start + 9]);
                out.push_str(&s[j..]);
                return std::borrow::Cow::Owned(out);
            }
        }
        i += 1;
    }
    std::borrow::Cow::Borrowed(s)
}

/// Parse with strptime where the format carries an offset (%z);
/// convert via the parsed offset to an instant.
fn strptime_timestamp(fmt: &str, s: &str) -> Option<Timestamp> {
    let zdt: ZonedDateTime = ZonedDateTime::strptime(fmt, s).ok()?;
    Some(zdt.timestamp())
}

/// Parse a naive civil datetime and interpret it as UTC.
fn strptime_naive_utc(fmt: &str, s: &str) -> Option<Timestamp> {
    let dt: CivilDateTime = CivilDateTime::strptime(fmt, s).ok()?;
    Offset::UTC.to_timestamp(dt).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_z() {
        let dt = parse_timestamp("2026-01-15T10:30:00Z").unwrap();
        assert_eq!(
            dt.strftime("%Y-%m-%d %H:%M:%S").to_string(),
            "2026-01-15 10:30:00"
        );
    }

    #[test]
    fn rfc3339_offset() {
        let dt = parse_timestamp("2026-01-15T12:30:00+02:00").unwrap();
        assert_eq!(dt.strftime("%H:%M").to_string(), "10:30");
    }

    #[test]
    fn naive_assumed_utc() {
        let dt = parse_timestamp("2026-01-15 10:30:00.123").unwrap();
        assert_eq!(dt.as_millisecond() % 1000, 123);
    }

    #[test]
    fn epoch_seconds_and_ms() {
        assert_eq!(
            parse_timestamp("1768479000").unwrap().as_second(),
            1768479000
        );
        assert_eq!(
            parse_timestamp("1768479000123").unwrap().as_second(),
            1768479000
        );
    }

    #[test]
    fn syslog_current_year() {
        let dt = parse_timestamp("Jan 15 10:30:00").unwrap();
        assert_eq!(dt.strftime("%m-%d %H:%M:%S").to_string(), "01-15 10:30:00");
    }

    #[test]
    fn dst_offset_pairs_denote_correct_instants() {
        // Spring forward 2026-03-08 (US): 02:30 EST(-05) and 03:30 EDT(-04)
        // are the same instant; fall-back 2026-11-01: the two 01:30s are
        // one hour apart, EDT first. Offsets are fixed at parse time, so
        // no civil-time gap/ambiguity can arise.
        let a = parse_timestamp("2026-03-08T02:30:00-05:00").unwrap();
        let b = parse_timestamp("2026-03-08T03:30:00-04:00").unwrap();
        assert_eq!(a, b);
        let c = parse_timestamp("2026-11-01T01:30:00-04:00").unwrap();
        let d = parse_timestamp("2026-11-01T01:30:00-05:00").unwrap();
        assert!(c < d);
        assert_eq!(d.as_second() - c.as_second(), 3600);
    }

    #[test]
    fn leap_second_normalizes_and_long_fractions_truncate() {
        // jiff: a leap-second :60 is clamped to :59 (documented behavior).
        let leap = parse_timestamp("2026-01-15T23:59:60Z").unwrap();
        assert_eq!(leap.strftime("%H:%M:%S").to_string(), "23:59:59");
        // >9 fractional digits are truncated (not rounded) to nanoseconds.
        let f = parse_timestamp("2026-01-15T10:30:00.123456789123Z").unwrap();
        assert_eq!(f.as_millisecond() % 1000, 123);
        // Pre-epoch and far-future ordering sanity.
        assert!(parse_timestamp("1969-12-31T23:59:59Z").unwrap().as_second() == -1);
        assert!(parse_timestamp("2038-01-19T03:14:07Z").unwrap().as_second() == 2_147_483_647);
    }

    #[test]
    fn garbage_is_none() {
        assert!(parse_timestamp("not a date").is_none());
        assert!(parse_timestamp("").is_none());
    }
}
