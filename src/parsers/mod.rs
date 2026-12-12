//! Record parsers: JSON Lines, logfmt and plain text.
//!
//! Parsers are total functions over a single logical record: they either
//! return a normalized [`LogEvent`] or a short diagnostic reason. They
//! never panic on malformed input, and diagnostic reasons never contain
//! record content (which may be secret).

pub mod jsonl;
pub mod logfmt;
pub mod plain;

pub use jsonl::parse_json_line;
pub use logfmt::parse_logfmt_line;
pub use plain::parse_plain_line;

use crate::event::{LogEvent, SourceFormat};
use std::collections::BTreeMap;

/// Why a record could not be parsed structurally. The message is a fixed
/// vocabulary of reasons — never derived from record content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub &'static str);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Apply the shared alias mapping from a string map onto an event.
/// Used by the logfmt parser; JSON uses the same aliases on [`serde_json::Value`].
pub fn apply_aliases(ev: &mut LogEvent, map: &BTreeMap<String, String>) {
    let get = |keys: &[&str]| -> Option<String> {
        for k in keys {
            if let Some(v) = map.get(*k) {
                if !v.is_empty() {
                    return Some(v.clone());
                }
            }
        }
        None
    };
    if let Some(v) = get(&["timestamp", "ts", "time", "@timestamp", "datetime", "date"]) {
        ev.set_timestamp(&v);
    }
    if let Some(v) = get(&["severity", "level", "lvl", "sev", "log_level", "priority"]) {
        ev.set_severity(&v);
    }
    if let Some(v) = get(&["message", "msg", "event", "log", "body"]) {
        ev.message = v;
    }
    ev.service = get(&[
        "service",
        "svc",
        "app",
        "application",
        "service_name",
        "name",
    ]);
    ev.host = get(&["host", "hostname", "host_name"]);
    ev.trace_id = get(&["trace_id", "traceId", "trace.id", "trace"]);
    ev.span_id = get(&["span_id", "spanId", "span.id", "span"]);
    ev.request_id = get(&["request_id", "requestId", "request.id", "request"]);
    ev.error_type = get(&[
        "error_type",
        "errorType",
        "error.type",
        "exception",
        "error_name",
    ]);
}

/// Keys consumed as core fields by [`apply_aliases`] (case-sensitive match
/// against the canonical lists plus common camelCase forms).
pub fn is_core_key(k: &str) -> bool {
    matches!(
        k,
        "timestamp"
            | "ts"
            | "time"
            | "@timestamp"
            | "datetime"
            | "date"
            | "severity"
            | "level"
            | "lvl"
            | "sev"
            | "log_level"
            | "priority"
            | "message"
            | "msg"
            | "event"
            | "log"
            | "body"
            | "service"
            | "svc"
            | "app"
            | "application"
            | "service_name"
            | "name"
            | "host"
            | "hostname"
            | "host_name"
            | "trace_id"
            | "traceId"
            | "trace.id"
            | "trace"
            | "span_id"
            | "spanId"
            | "span.id"
            | "span"
            | "request_id"
            | "requestId"
            | "request.id"
            | "request"
            | "error_type"
            | "errorType"
            | "error.type"
            | "exception"
            | "error_name"
    )
}

/// Heuristic format detection for one line (auto mode):
/// * leading `{`            -> JSON Lines (a parse failure is then reported
///   as malformed rather than silently falling back to another format)
/// * first token is `k=v`   -> logfmt (failure likewise malformed)
/// * anything else          -> plain text
pub fn detect_format(line: &str) -> SourceFormat {
    let t = line.trim_start();
    if t.starts_with('{') {
        return SourceFormat::Jsonl;
    }
    if let Some(eq) = t.find('=') {
        let key = &t[..eq];
        if !key.is_empty()
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '@'))
            && !key.contains(char::is_whitespace)
        {
            return SourceFormat::Logfmt;
        }
    }
    SourceFormat::Plain
}

/// Parse one logical record in the given format.
pub fn parse_record(
    line: &str,
    format: SourceFormat,
    source: &str,
    line_no: u64,
) -> Result<LogEvent, ParseError> {
    match format {
        SourceFormat::Jsonl => parse_json_line(line, source, line_no),
        SourceFormat::Logfmt => parse_logfmt_line(line, source, line_no),
        SourceFormat::Plain => Ok(parse_plain_line(line, source, line_no)),
    }
}

/// Parse one logical record with automatic format detection.
pub fn parse_auto(line: &str, source: &str, line_no: u64) -> Result<LogEvent, ParseError> {
    let fmt = detect_format(line);
    parse_record(line, fmt, source, line_no)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;

    #[test]
    fn detect() {
        assert_eq!(detect_format("{\"a\":1}"), SourceFormat::Jsonl);
        assert_eq!(detect_format("level=error msg=x"), SourceFormat::Logfmt);
        assert_eq!(detect_format("2026-01-01 ERROR boom"), SourceFormat::Plain);
        assert_eq!(detect_format("a=b plain words"), SourceFormat::Logfmt);
    }

    #[test]
    fn auto_plain_never_fails() {
        let ev = parse_auto("hello world", "f.log", 1).unwrap();
        assert_eq!(ev.severity, Severity::Unknown);
        assert_eq!(ev.message, "hello world");
    }

    #[test]
    fn auto_bad_json_is_malformed_not_plain() {
        assert!(parse_auto("{not json", "f.log", 1).is_err());
    }
}
