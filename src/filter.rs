//! Composable event filters.

use crate::event::{LogEvent, Severity};
use chrono::{DateTime, Utc};
use std::collections::HashSet;

/// A filter is a conjunction (AND) of its set conditions. Empty sets match
/// everything for that dimension.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// Minimum severity (inclusive). `Unknown` records never match a
    /// minimum above `Unknown`.
    pub min_level: Option<Severity>,
    /// Exact severity, if set (overrides `min_level` when both are set...
    /// actually both must hold: exact equality AND >= min).
    pub exact_level: Option<Severity>,
    /// Allowed services (exact, case-sensitive).
    pub services: HashSet<String>,
    /// Allowed hosts (exact, case-sensitive).
    pub hosts: HashSet<String>,
    /// Earliest timestamp (inclusive). Events without a timestamp do not
    /// match a time-bounded filter.
    pub since: Option<DateTime<Utc>>,
    /// Latest timestamp (inclusive).
    pub until: Option<DateTime<Utc>>,
    /// Exact trace id.
    pub trace_id: Option<String>,
    /// Exact span id.
    pub span_id: Option<String>,
    /// Exact request id.
    pub request_id: Option<String>,
    /// Exact error type.
    pub error_type: Option<String>,
    /// Substring match against the message (byte-level via memchr).
    pub text: Option<String>,
    /// Lowercase both sides before the text comparison. The needle is
    /// lowercased once per `matches` call on the *needle* only when this
    /// is set — callers should prefer [`Filter::new_text`] which reserves
    /// the lowercased needle. Here we lowercase both sides lazily.
    pub ignore_case: bool,
}

impl Filter {
    /// True when the filter imposes no condition at all.
    pub fn is_empty(&self) -> bool {
        self.min_level.is_none()
            && self.exact_level.is_none()
            && self.services.is_empty()
            && self.hosts.is_empty()
            && self.since.is_none()
            && self.until.is_none()
            && self.trace_id.is_none()
            && self.span_id.is_none()
            && self.request_id.is_none()
            && self.error_type.is_none()
            && self.text.is_none()
    }

    /// Test one event.
    pub fn matches(&self, ev: &LogEvent) -> bool {
        if let Some(min) = self.min_level {
            if ev.severity.rank() < min.rank() {
                return false;
            }
        }
        if let Some(exact) = self.exact_level {
            if ev.severity != exact {
                return false;
            }
        }
        if !self.services.is_empty() {
            match &ev.service {
                Some(s) if self.services.contains(s) => {}
                _ => return false,
            }
        }
        if !self.hosts.is_empty() {
            match &ev.host {
                Some(h) if self.hosts.contains(h) => {}
                _ => return false,
            }
        }
        if self.since.is_some() || self.until.is_some() {
            let Some(ts) = ev.timestamp else {
                return false;
            };
            if let Some(since) = self.since {
                if ts < since {
                    return false;
                }
            }
            if let Some(until) = self.until {
                if ts > until {
                    return false;
                }
            }
        }
        if let Some(t) = &self.trace_id {
            if ev.trace_id.as_deref() != Some(t.as_str()) {
                return false;
            }
        }
        if let Some(s) = &self.span_id {
            if ev.span_id.as_deref() != Some(s.as_str()) {
                return false;
            }
        }
        if let Some(r) = &self.request_id {
            if ev.request_id.as_deref() != Some(r.as_str()) {
                return false;
            }
        }
        if let Some(e) = &self.error_type {
            if ev.error_type.as_deref() != Some(e.as_str()) {
                return false;
            }
        }
        if let Some(needle) = &self.text {
            if self.ignore_case {
                let hay = ev.message.to_lowercase();
                if memchr::memmem::find(hay.as_bytes(), needle.to_lowercase().as_bytes()).is_none()
                {
                    return false;
                }
            } else if memchr::memmem::find(ev.message.as_bytes(), needle.as_bytes()).is_none() {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::SourceFormat;

    fn ev(sev: Severity) -> LogEvent {
        let mut e = LogEvent::new("a.log", 1, SourceFormat::Plain);
        e.severity = sev;
        e.message = "Payment FAILED for order".to_string();
        e.service = Some("payments".to_string());
        e
    }

    #[test]
    fn level_and_service() {
        let mut f = Filter {
            min_level: Some(Severity::Error),
            ..Default::default()
        };
        f.services.insert("payments".to_string());
        assert!(f.matches(&ev(Severity::Error)));
        assert!(!f.matches(&ev(Severity::Info)));
        let mut other = ev(Severity::Error);
        other.service = Some("auth".to_string());
        assert!(!f.matches(&other));
    }

    #[test]
    fn text_case() {
        let mut f = Filter {
            text: Some("failed".to_string()),
            ..Default::default()
        };
        assert!(!f.matches(&ev(Severity::Info)));
        f.ignore_case = true;
        assert!(f.matches(&ev(Severity::Info)));
    }
}
