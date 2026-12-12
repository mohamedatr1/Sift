//! Normalized log event model and severity handling.

use serde::Serialize;
use std::collections::BTreeMap;

/// Severity levels in increasing order. `Unknown` is below every known
/// level so a `--level error` filter never matches unclassified records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Not recognized / absent.
    #[default]
    Unknown,
    /// Verbose tracing.
    Trace,
    /// Debug diagnostics.
    Debug,
    /// Normal operation.
    Info,
    /// Something unexpected but handled.
    Warn,
    /// A failure.
    Error,
    /// Unrecoverable failure.
    Fatal,
    /// Panic.
    Panic,
}

impl Severity {
    /// Numeric rank for comparisons and CSV output.
    pub fn rank(self) -> i32 {
        match self {
            Severity::Unknown => -1,
            Severity::Trace => 0,
            Severity::Debug => 1,
            Severity::Info => 2,
            Severity::Warn => 3,
            Severity::Error => 4,
            Severity::Fatal => 5,
            Severity::Panic => 6,
        }
    }

    /// Lowercase canonical name.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Unknown => "unknown",
            Severity::Trace => "trace",
            Severity::Debug => "debug",
            Severity::Info => "info",
            Severity::Warn => "warn",
            Severity::Error => "error",
            Severity::Fatal => "fatal",
            Severity::Panic => "panic",
        }
    }

    /// Normalize a raw severity token. Handles long/short names, syslog
    /// abbreviations, numeric levels (including syslog 0–7 and common
    /// 10/20/30/40/50 scales) case-insensitively.
    pub fn parse(raw: &str) -> Severity {
        parse_severity(raw)
    }
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Normalize a raw severity string to [`Severity::Unknown`] when unrecognized.
pub fn parse_severity(raw: &str) -> Severity {
    let t = raw
        .trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == '[' || c == ']');
    if t.is_empty() {
        return Severity::Unknown;
    }
    // Pure integers: syslog (0 emerg..7 debug) and Python/logging-style
    // scales (10 debug, 20 info, 30 warn, 40 error, 50 critical).
    if let Ok(n) = t.parse::<i32>() {
        return match n {
            // Syslog: 0 emerg, 1 alert, 2 crit, 3 err, 4 warn, 5 notice, 6 info, 7 debug.
            0 | 1 => Severity::Panic,
            2 => Severity::Fatal,
            3 => Severity::Error,
            4 => Severity::Warn,
            5 => Severity::Info,
            6 => Severity::Info,
            7 => Severity::Debug,
            // Python/logging-style tens scale.
            50 => Severity::Fatal,
            40 => Severity::Error,
            30 => Severity::Warn,
            20 => Severity::Info,
            10 => Severity::Debug,
            i32::MIN..=9 => Severity::Trace,
            _ => Severity::Unknown,
        };
    }
    match t.to_ascii_uppercase().as_str() {
        "TRACE" | "TRC" | "VERBOSE" => Severity::Trace,
        "DEBUG" | "DBG" => Severity::Debug,
        "INFO" | "INFORMATION" | "NOTICE" | "INF" => Severity::Info,
        "WARN" | "WARNING" | "WRN" => Severity::Warn,
        "ERROR" | "ERR" | "SEVERE" => Severity::Error,
        "FATAL" | "CRITICAL" | "CRIT" | "EMERG" | "EMERGENCY" => Severity::Fatal,
        "PANIC" => Severity::Panic,
        _ => Severity::Unknown,
    }
}

/// Input record format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceFormat {
    /// JSON Lines.
    Jsonl,
    /// logfmt key=value lines.
    Logfmt,
    /// Plain text.
    Plain,
}

impl SourceFormat {
    /// Lowercase canonical name.
    pub fn as_str(self) -> &'static str {
        match self {
            SourceFormat::Jsonl => "jsonl",
            SourceFormat::Logfmt => "logfmt",
            SourceFormat::Plain => "plain",
        }
    }
}

/// A normalized log event.
///
/// `fields` holds all non-core structured attributes as strings in a
/// `BTreeMap`, so serialization order is deterministic.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LogEvent {
    /// Parsed timestamp (UTC), if one could be recognized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// Timestamp exactly as it appeared in the source, if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_raw: Option<String>,
    /// Normalized severity.
    pub severity: Severity,
    /// Severity token exactly as it appeared, if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_raw: Option<String>,
    /// Human-readable message.
    pub message: String,
    /// Service/app name, if recognized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// Host name, if recognized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Trace identifier, if recognized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    /// Span identifier, if recognized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    /// Request identifier, if recognized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Error type/class, if recognized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_type: Option<String>,
    /// Remaining structured attributes (string-valued, deterministic order).
    pub fields: std::collections::BTreeMap<String, String>,
    /// Basename of the source (never a full path: exports must not leak
    /// the operator's directory layout).
    pub source: String,
    /// 1-based line number within the source file (logical record number
    /// when multiline framing is enabled).
    pub line_no: u64,
    /// Detected format of this record.
    pub format: SourceFormat,
    /// True when this event was emitted only as surrounding context for a
    /// correlated match.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_context: bool,
}

impl LogEvent {
    /// Create an empty event skeleton; parsers fill in fields.
    pub fn new(source: &str, line_no: u64, format: SourceFormat) -> Self {
        LogEvent {
            timestamp: None,
            timestamp_raw: None,
            severity: Severity::Unknown,
            level_raw: None,
            message: String::new(),
            service: None,
            host: None,
            trace_id: None,
            span_id: None,
            request_id: None,
            error_type: None,
            fields: BTreeMap::new(),
            source: source.to_string(),
            line_no,
            format,
            is_context: false,
        }
    }

    /// Set timestamp from a raw string, keeping the raw copy either way.
    pub fn set_timestamp(&mut self, raw: &str) {
        let raw = raw.trim();
        if raw.is_empty() {
            return;
        }
        self.timestamp_raw = Some(raw.to_string());
        self.timestamp = crate::timestamp::parse_timestamp(raw);
    }

    /// Set severity from a raw token.
    pub fn set_severity(&mut self, raw: &str) {
        let raw = raw.trim();
        if raw.is_empty() {
            return;
        }
        self.level_raw = Some(raw.to_string());
        self.severity = parse_severity(raw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_names_and_aliases() {
        assert_eq!(Severity::parse("ERROR"), Severity::Error);
        assert_eq!(Severity::parse("err"), Severity::Error);
        assert_eq!(Severity::parse("Warning"), Severity::Warn);
        assert_eq!(Severity::parse("CRITICAL"), Severity::Fatal);
        assert_eq!(Severity::parse("notice"), Severity::Info);
    }

    #[test]
    fn severity_numeric() {
        assert_eq!(Severity::parse("3"), Severity::Error); // syslog
        assert_eq!(Severity::parse("20"), Severity::Info); // python logging
        assert_eq!(Severity::parse("50"), Severity::Fatal);
    }

    #[test]
    fn severity_unknown_below_all() {
        assert!(Severity::Unknown < Severity::Trace);
        assert_eq!(Severity::parse("banana"), Severity::Unknown);
    }
}
