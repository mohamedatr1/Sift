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
    // RFC 3339 (covers Z, offsets and fractional seconds).
    if let Ok(ts) = s.parse::<Timestamp>() {
        return Some(ts);
    }
    // Apache: 10/Oct/2000:13:55:36 -0700
    if let Some(ts) = strptime_timestamp("%d/%b/%Y:%H:%M:%S %z", s) {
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
        if let Some(ts) = strptime_naive_utc(fmt, s) {
            return Some(ts);
        }
    }
    // Naive with offset suffix but no colon help: T...%z forms.
    for fmt in ["%Y-%m-%dT%H:%M:%S%.f%z", "%Y-%m-%dT%H:%M:%S%z"] {
        if let Some(ts) = strptime_timestamp(fmt, s) {
            return Some(ts);
        }
    }
    // Fractional seconds with a comma decimal separator (some JVM logs).
    if s.contains(',') {
        let fixed = s.replace(',', ".");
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
    fn garbage_is_none() {
        assert!(parse_timestamp("not a date").is_none());
        assert!(parse_timestamp("").is_none());
    }
}
