//! JSON Lines parser.
//!
//! Extracts the well-known aliases documented in FORMAT_SPEC.md. All other
//! fields are preserved (stringified, each bounded to
//! [`MAX_FIELD_CHARS`] chars) in `fields`. Nested objects/arrays are
//! serialized compactly.

use super::{ParseError, is_core_key};
use crate::event::{LogEvent, SourceFormat};
use std::collections::BTreeMap;

/// Maximum retained length of a single non-core field value (chars).
/// Longer values are truncated *and* flagged with a `+truncated` suffix
/// marker field so the loss is visible, not silent.
pub const MAX_FIELD_CHARS: usize = 4096;

fn value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Null => String::new(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn truncate(s: &str) -> (String, bool) {
    if s.chars().count() > MAX_FIELD_CHARS {
        let t: String = s.chars().take(MAX_FIELD_CHARS).collect();
        (t, true)
    } else {
        (s.to_string(), false)
    }
}

/// Parse one JSON Lines record.
pub fn parse_json_line(line: &str, source: &str, line_no: u64) -> Result<LogEvent, ParseError> {
    let value: serde_json::Value =
        serde_json::from_str(line).map_err(|_| ParseError("invalid JSON"))?;
    let obj = value
        .as_object()
        .ok_or(ParseError("JSON record is not an object"))?;
    let mut ev = LogEvent::new(source, line_no, SourceFormat::Jsonl);

    let get = |keys: &[&str]| -> Option<String> {
        for k in keys {
            if let Some(v) = obj.get(*k) {
                let s = value_to_string(v);
                if !s.is_empty() {
                    return Some(s);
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
    if ev.error_type.is_none() {
        if let Some(err) = obj.get("error") {
            if let Some(m) = err.as_object() {
                if let Some(t) = m.get("type").or_else(|| m.get("name")) {
                    ev.error_type = Some(value_to_string(t));
                }
            }
        }
    }
    // A string `error` field is a common alternate message carrier.
    if ev.message.is_empty() {
        if let Some(err) = obj.get("error") {
            if err.is_string() {
                ev.message = value_to_string(err);
            }
        }
    }

    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let mut truncated_any = false;
    for (k, v) in obj {
        if is_core_key(k) || k == "error" {
            continue;
        }
        let (val, cut) = truncate(&value_to_string(v));
        truncated_any |= cut;
        fields.insert(k.clone(), val);
    }
    if truncated_any {
        fields.insert("_sift_truncated".to_string(), "true".to_string());
    }
    ev.fields = fields;
    Ok(ev)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;

    #[test]
    fn extracts_core_fields() {
        let line = r#"{"ts":"2026-01-15T10:30:00Z","level":"error","msg":"boom","service":"pay","trace_id":"abc","request_id":"r1","code":500,"order":{"id":7}}"#;
        let ev = parse_json_line(line, "a.jsonl", 3).unwrap();
        assert_eq!(ev.severity, Severity::Error);
        assert_eq!(ev.message, "boom");
        assert_eq!(ev.service.as_deref(), Some("pay"));
        assert_eq!(ev.trace_id.as_deref(), Some("abc"));
        assert_eq!(ev.request_id.as_deref(), Some("r1"));
        assert_eq!(ev.fields.get("code").map(String::as_str), Some("500"));
        assert_eq!(ev.line_no, 3);
        assert!(ev.timestamp.is_some());
    }

    #[test]
    fn non_object_and_garbage_are_errors() {
        assert!(parse_json_line("[1,2]", "a", 1).is_err());
        assert!(parse_json_line("{oops", "a", 1).is_err());
        assert!(parse_json_line("\"str\"", "a", 1).is_err());
    }

    #[test]
    fn numeric_severity_and_epoch_ts() {
        let ev = parse_json_line(
            r#"{"timestamp":1768479000,"severity":3,"message":"x"}"#,
            "a",
            1,
        )
        .unwrap();
        assert_eq!(ev.severity, Severity::Error);
        assert_eq!(ev.timestamp.unwrap().as_second(), 1768479000);
    }
}
