//! logfmt parser.
//!
//! Grammar: whitespace-separated `key=value` pairs. Values may be bare
//! (no whitespace/`"`) or double-quoted with `\"`, `\\`, `\n`, `\t`
//! escapes. A bare key without `=` yields boolean `true`. Duplicate keys:
//! last one wins (documented). Malformed quoting is a parse error, never a
//! silent guess.

use super::{ParseError, apply_aliases, is_core_key};
use crate::event::{LogEvent, SourceFormat};
use std::collections::BTreeMap;

fn valid_key(k: &str) -> bool {
    !k.is_empty()
        && k.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '@'))
}

/// Parse raw logfmt pairs into an ordered-key map.
pub fn parse_pairs(line: &str) -> Result<BTreeMap<String, String>, ParseError> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    let n = chars.len();
    while i < n {
        // Skip separators.
        while i < n && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= n {
            break;
        }
        // Key.
        let start = i;
        while i < n && !chars[i].is_whitespace() && chars[i] != '=' {
            i += 1;
        }
        let key: String = chars[start..i].iter().collect();
        if !valid_key(&key) {
            return Err(ParseError("invalid logfmt key"));
        }
        if i < n && chars[i] == '=' {
            i += 1;
            if i < n && chars[i] == '"' {
                i += 1;
                let mut val = String::new();
                let mut closed = false;
                while i < n {
                    match chars[i] {
                        '\\' if i + 1 < n => {
                            i += 1;
                            match chars[i] {
                                'n' => val.push('\n'),
                                't' => val.push('\t'),
                                'r' => val.push('\r'),
                                other => val.push(other),
                            }
                            i += 1;
                        }
                        '"' => {
                            closed = true;
                            i += 1;
                            break;
                        }
                        c => {
                            val.push(c);
                            i += 1;
                        }
                    }
                }
                if !closed {
                    return Err(ParseError("unterminated quoted logfmt value"));
                }
                map.insert(key, val);
            } else {
                let vstart = i;
                while i < n && !chars[i].is_whitespace() {
                    i += 1;
                }
                let val: String = chars[vstart..i].iter().collect();
                map.insert(key, val);
            }
        } else {
            // Bare key -> true.
            map.insert(key, "true".to_string());
        }
    }
    if map.is_empty() {
        return Err(ParseError("empty logfmt record"));
    }
    Ok(map)
}

/// Format a value for logfmt output, quoting when needed.
pub fn format_value(v: &str) -> String {
    if v.is_empty() || v.chars().any(|c| c.is_whitespace() || c == '"' || c == '=') {
        let mut out = String::with_capacity(v.len() + 2);
        out.push('"');
        for c in v.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    } else {
        v.to_string()
    }
}

/// Parse one logfmt record.
pub fn parse_logfmt_line(line: &str, source: &str, line_no: u64) -> Result<LogEvent, ParseError> {
    let map = parse_pairs(line)?;
    let mut ev = LogEvent::new(source, line_no, SourceFormat::Logfmt);
    apply_aliases(&mut ev, &map);
    ev.fields = map.into_iter().filter(|(k, _)| !is_core_key(k)).collect();
    Ok(ev)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;

    #[test]
    fn basic_pairs() {
        let ev = parse_logfmt_line(
            "level=error msg=\"connection failed\" service=pay retries=3",
            "a.log",
            1,
        )
        .unwrap();
        assert_eq!(ev.severity, Severity::Error);
        assert_eq!(ev.message, "connection failed");
        assert_eq!(ev.service.as_deref(), Some("pay"));
        assert_eq!(ev.fields.get("retries").map(String::as_str), Some("3"));
    }

    #[test]
    fn bare_key_and_escapes() {
        let ev = parse_logfmt_line("ok msg=\"a \\\"quoted\\\" word\" flag", "a", 1).unwrap();
        assert_eq!(ev.message, "a \"quoted\" word");
        assert_eq!(ev.fields.get("flag").map(String::as_str), Some("true"));
    }

    #[test]
    fn unterminated_quote_is_error() {
        assert!(parse_logfmt_line("msg=\"oops", "a", 1).is_err());
    }

    #[test]
    fn roundtrip_format_value() {
        let ev = parse_logfmt_line("msg=\"hello world\"", "a", 1).unwrap();
        assert_eq!(ev.message, "hello world");
        assert_eq!(format_value("hello world"), "\"hello world\"");
        assert_eq!(format_value("plain"), "plain");
    }
}
