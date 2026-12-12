//! Timestamp parsing and normalization.
//!
//! Accepted inputs (documented in FORMAT_SPEC.md):
//! * RFC 3339 with `Z` or numeric offset, fractional seconds optional.
//! * `YYYY-MM-DDTHH:MM:SS[.fff]` without timezone (assumed UTC).
//! * `YYYY-MM-DD HH:MM:SS[.fff]`, `YYYY/MM/DD HH:MM:SS` (assumed UTC).
//! * Epoch seconds / milliseconds / microseconds / nanoseconds as a bare
//!   integer (10+ digits; shorter magnitudes are treated as seconds).
//! * Apache common-log style `10/Oct/2000:13:55:36 -0700`.
//! * Syslog `Jan 15 10:30:00` — year is taken from the current UTC year;
//!   this is a documented approximation because syslog carries no year.

use chrono::{DateTime, Datelike, NaiveDateTime, TimeZone, Utc};

/// Parse a timestamp string into UTC. Returns `None` on failure; callers
/// keep the raw string so no information is lost.
pub fn parse_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    let s = raw.trim().trim_matches('"').trim();
    if s.is_empty() {
        return None;
    }
    // Bare epoch integer (optionally negative).
    if let Ok(v) = s.parse::<i64>() {
        let digits = s.trim_start_matches('-').len();
        let (secs, nanos) = if digits >= 18 {
            (
                v.div_euclid(1_000_000_000),
                v.rem_euclid(1_000_000_000) as u32,
            )
        } else if digits >= 15 {
            // Microseconds (16 digits in the current era).
            (
                v.div_euclid(1_000_000),
                (v.rem_euclid(1_000_000) * 1_000) as u32,
            )
        } else if digits >= 12 {
            // Milliseconds (13 digits in the current era).
            (
                v.div_euclid(1_000),
                (v.rem_euclid(1_000) * 1_000_000) as u32,
            )
        } else {
            (v, 0)
        };
        return Utc.timestamp_opt(secs, nanos).single();
    }
    // RFC 3339 (covers Z, offsets and fractional seconds).
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    // Apache: 10/Oct/2000:13:55:36 -0700
    if let Ok(dt) = DateTime::parse_from_str(s, "%d/%b/%Y:%H:%M:%S %z") {
        return Some(dt.with_timezone(&Utc));
    }
    // Naive formats assumed UTC.
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y/%m/%d %H:%M:%S%.f",
        "%Y/%m/%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S%.f%z",
        "%Y-%m-%dT%H:%M:%S%z",
    ] {
        if let Ok(nd) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(Utc.from_utc_datetime(&nd));
        }
    }
    // Fractional seconds with a comma decimal separator (some JVM logs).
    if s.contains(',') {
        let fixed = s.replace(',', ".");
        if let Ok(nd) = NaiveDateTime::parse_from_str(&fixed, "%Y-%m-%d %H:%M:%S%.f") {
            return Some(Utc.from_utc_datetime(&nd));
        }
    }
    // Syslog month-day-time; year from current UTC year (documented).
    // Chrono cannot build a NaiveDate without a year, so prepend it.
    {
        let year = Utc::now().year();
        let normalized: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
        let cand = format!("{year} {normalized}");
        if let Ok(nd) = NaiveDateTime::parse_from_str(&cand, "%Y %b %d %H:%M:%S") {
            return Some(Utc.from_utc_datetime(&nd));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_z() {
        let dt = parse_timestamp("2026-01-15T10:30:00Z").unwrap();
        assert_eq!(
            dt.format("%Y-%m-%d %H:%M:%S").to_string(),
            "2026-01-15 10:30:00"
        );
    }

    #[test]
    fn rfc3339_offset() {
        let dt = parse_timestamp("2026-01-15T12:30:00+02:00").unwrap();
        assert_eq!(dt.format("%H:%M").to_string(), "10:30");
    }

    #[test]
    fn naive_assumed_utc() {
        let dt = parse_timestamp("2026-01-15 10:30:00.123").unwrap();
        assert_eq!(dt.timestamp_millis() % 1000, 123);
    }

    #[test]
    fn epoch_seconds_and_ms() {
        assert_eq!(
            parse_timestamp("1768479000").unwrap().timestamp(),
            1768479000
        );
        assert_eq!(
            parse_timestamp("1768479000123").unwrap().timestamp(),
            1768479000
        );
    }

    #[test]
    fn garbage_is_none() {
        assert!(parse_timestamp("not a date").is_none());
        assert!(parse_timestamp("").is_none());
    }
}
