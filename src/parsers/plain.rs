//! Plain-text parser.
//!
//! Best-effort extraction, explicitly documented as heuristic:
//! * Leading timestamp: RFC 3339-ish token, `YYYY-MM-DD HH:MM:SS[.fff]`,
//!   or syslog `Mon DD HH:MM:SS` (also inside `[...]`).
//! * Severity: first standalone token (among the first 12 tokens) that
//!   normalizes to a known level. Tokens are split on characters that are
//!   not alphanumeric/underscore, so `[ERROR]`, `level=error:`-style and
//!   `|WARN|` forms are recognized.
//! * Service: a bracketed `[name]` immediately after the timestamp.
//! * Message: the remainder of the line after the timestamp prefix (or the
//!   whole line when no timestamp prefix matches). Nothing is stripped
//!   beyond the timestamp, so no text is silently lost.
//!
//! Plain records always parse successfully; unrecognized lines simply have
//! `Unknown` severity. Use `--input-format jsonl|logfmt` when strict
//! structural validation is wanted.

use crate::event::{LogEvent, Severity, SourceFormat};
use crate::timestamp::parse_timestamp;

/// Try to consume a timestamp prefix. Returns (parsed, raw, bytes consumed).
fn consume_timestamp(line: &str) -> (Option<chrono::DateTime<chrono::Utc>>, String, usize) {
    let t = line.trim_start();
    let offset = line.len() - t.len();
    // Bracketed: [2026-01-15T10:30:00Z] ...
    if let Some(rest) = t.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            let raw = &rest[..end];
            if let Some(dt) = parse_timestamp(raw) {
                return (Some(dt), raw.to_string(), offset + 1 + end + 1);
            }
        }
    }
    // Token-based attempts: 1 token, then 2 tokens, then 3 tokens (syslog).
    let mut idx = 0usize;
    let mut tokens: Vec<&str> = Vec::new();
    for tok in t.split_whitespace() {
        tokens.push(tok);
        idx += tok.len();
        // try progressively longer candidates
        for take in 1..=tokens.len().min(3) {
            let cand: String = tokens[..take].join(" ");
            // A bare short integer (e.g. "15 errors") is not a timestamp
            // prefix; epoch prefixes must carry >= 10 digits.
            if cand.bytes().all(|b| b.is_ascii_digit()) && cand.len() < 10 {
                continue;
            }
            if let Some(dt) = parse_timestamp(&cand) {
                // Stop early once a candidate spans the consumed prefix.
                let consumed: usize =
                    tokens[..take].iter().map(|x| x.len()).sum::<usize>() + (take - 1);
                let _ = idx;
                return (Some(dt), cand, offset + consumed);
            }
        }
        if tokens.len() >= 3 {
            break;
        }
    }
    (None, String::new(), 0)
}

/// Find severity in the first tokens of `s`.
fn scan_severity(s: &str) -> Option<(Severity, String)> {
    for tok in s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if tok.is_empty() {
            continue;
        }
        let sev = Severity::parse(tok);
        if sev != Severity::Unknown {
            return Some((sev, tok.to_string()));
        }
    }
    None
}

/// Parse one plain-text record. Infallible by design (see module docs).
pub fn parse_plain_line(line: &str, source: &str, line_no: u64) -> LogEvent {
    let mut ev = LogEvent::new(source, line_no, SourceFormat::Plain);
    let (ts, raw, consumed) = consume_timestamp(line);
    let mut rest = line;
    if consumed > 0 {
        ev.timestamp = ts;
        ev.timestamp_raw = Some(raw);
        rest = line[consumed..].trim_start();
    }
    // [service] immediately after the timestamp.
    if consumed > 0 && rest.starts_with('[') {
        if let Some(end) = rest.find(']') {
            let name = &rest[1..end];
            if !name.is_empty() && !name.contains(char::is_whitespace) {
                ev.service = Some(name.to_string());
            }
        }
    }
    // Severity: search the head of the remainder first, then the whole line
    // head (timestamps like "10:30:00" contain no severity tokens).
    let head: String = rest.chars().take(160).collect();
    let found = scan_severity(&head).or_else(|| {
        let whole: String = line.chars().take(160).collect();
        scan_severity(&whole)
    });
    if let Some((sev, raw_tok)) = found {
        ev.severity = sev;
        ev.level_raw = Some(raw_tok);
    }
    ev.message = rest.trim().to_string();
    ev
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;

    #[test]
    fn iso_prefix_and_level() {
        let ev = parse_plain_line("2026-01-15T10:30:00Z ERROR payment failed", "a.log", 1);
        assert_eq!(ev.severity, Severity::Error);
        assert!(ev.timestamp.is_some());
        assert_eq!(ev.message, "ERROR payment failed");
    }

    #[test]
    fn bracketed_ts_and_service() {
        let ev = parse_plain_line("[2026-01-15 10:30:00] [payments] WARN slow", "a.log", 1);
        assert_eq!(ev.severity, Severity::Warn);
        assert_eq!(ev.service.as_deref(), Some("payments"));
    }

    #[test]
    fn syslog_prefix() {
        let ev = parse_plain_line(
            "Jan 15 10:30:00 host app: =>68 connection reset",
            "a.log",
            1,
        );
        assert!(ev.timestamp.is_some());
    }

    #[test]
    fn no_timestamp_no_severity() {
        let ev = parse_plain_line("random free text here", "a.log", 1);
        assert_eq!(ev.severity, Severity::Unknown);
        assert_eq!(ev.message, "random free text here");
    }

    #[test]
    fn level_token_with_punctuation() {
        let ev = parse_plain_line("2026-01-15 10:30:00 |error| disk full", "a.log", 1);
        assert_eq!(ev.severity, Severity::Error);
    }
}
