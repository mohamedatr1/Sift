//! Streaming aggregation with bounded cardinality.
//!
//! Distinct-key structures (top errors, distinct trace/request ids,
//! incident buckets) are capped at `max_cardinality`. When the cap is hit
//! the aggregator sets `cardinality_overflow` and stops admitting new
//! keys instead of growing without bound; existing keys keep counting.
//! This tradeoff is documented in ARCHITECTURE.md and surfaced in every
//! report, never hidden.

use jiff::Timestamp;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

/// One recurring error pattern.
#[derive(Debug, Clone, Serialize)]
pub struct ErrorStat {
    /// Normalized message (see [`normalize_error_message`]).
    pub message: String,
    /// Occurrences.
    pub count: u64,
    /// First occurrence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen: Option<Timestamp>,
    /// Last occurrence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<Timestamp>,
    /// Services observed with this error (bounded, sorted).
    pub services: Vec<String>,
}

/// A candidate incident window: a run of consecutive time buckets whose
/// error count met the configured threshold. This is a statistical
/// grouping aid, not proof of a single root cause.
#[derive(Debug, Clone, Serialize)]
pub struct IncidentWindow {
    /// Window start (UTC).
    pub start: Timestamp,
    /// Window end (UTC, end of the last bucket + bucket width).
    pub end: Timestamp,
    /// Error-severity-or-higher events in the window.
    pub error_count: u64,
    /// Per-service error counts in the window (sorted keys).
    pub services: BTreeMap<String, u64>,
    /// Top normalized messages in the window.
    pub top_errors: Vec<ErrorStat>,
}

/// Per-file counters.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FileStats {
    /// Basename only.
    pub name: String,
    /// Bytes consumed from the (decompressed) stream.
    pub bytes: u64,
    /// Total logical records.
    pub total_records: u64,
    /// Records that parsed.
    pub parsed_records: u64,
    /// Records that failed structural parsing.
    pub malformed_records: u64,
    /// Records rejected for invalid UTF-8.
    pub invalid_utf8_records: u64,
    /// Records rejected for exceeding the record-size limit.
    pub too_long_records: u64,
}

/// A bounded parser diagnostic sample. Contains no record content.
#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    /// Basename of the source file.
    pub file: String,
    /// 1-based line number.
    pub line_no: u64,
    /// Fixed-vocabulary reason.
    pub reason: String,
}

const MAX_SERVICES_PER_ERROR: usize = 16;
const MAX_MESSAGES_PER_BUCKET: usize = 256;
const MAX_DIAGNOSTIC_SAMPLES: usize = 50;

/// Normalize an error message for grouping: collapse runs of digits and
/// long hex/alnum tokens to `#`, collapse whitespace, bound the length.
/// This groups "timeout after 3000 ms (id 9f3a…)" variants together.
pub fn normalize_error_message(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len().min(256));
    let mut prev_space = false;
    let chars: Vec<char> = msg.chars().collect();
    let mut i = 0;
    while i < chars.len() && out.len() < 240 {
        let c = chars[i];
        if c.is_ascii_alphanumeric() && i + 1 < chars.len() && chars[i + 1].is_ascii_alphanumeric()
        {
            // Whole alphanumeric token: collapse pure-digit tokens of any
            // length, and long (>=8) mixed digit+hex tokens (ids), to '#'.
            // Ordinary words (no digits) are kept verbatim.
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphanumeric() {
                i += 1;
            }
            let tok = &chars[start..i];
            let all_digits = tok.iter().all(|c| c.is_ascii_digit());
            let has_digit = tok.iter().any(|c| c.is_ascii_digit());
            let all_hex = tok.iter().all(|c| c.is_ascii_hexdigit());
            if all_digits || (tok.len() >= 8 && has_digit && all_hex) {
                out.push('#');
            } else {
                out.extend(tok.iter());
            }
            prev_space = false;
            continue;
        }
        if c.is_ascii_digit() {
            out.push('#');
            prev_space = false;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
            }
            prev_space = true;
            i += 1;
            continue;
        }
        out.push(c);
        prev_space = false;
        i += 1;
    }
    out.trim().to_string()
}

/// A run being accumulated in `build_incidents`:
/// (first bucket, last bucket, total errors, per-service, per-message).
type BucketRun = (i64, i64, u64, BTreeMap<String, u64>, HashMap<String, u64>);

#[derive(Debug, Clone, Default)]
struct Bucket {
    errors: u64,
    services: BTreeMap<String, u64>,
    messages: HashMap<String, u64>,
}

/// Streaming aggregator. Feed events with [`Aggregator::add_event`] and
/// malformed records with [`Aggregator::add_malformed`]; finish with
/// [`Aggregator::finalize`].
#[derive(Debug)]
pub struct Aggregator {
    max_cardinality: usize,
    window_secs: i64,
    incident_threshold: u64,
    total: u64,
    parsed: u64,
    malformed: u64,
    invalid_utf8: u64,
    too_long: u64,
    skipped_empty: u64,
    bytes: u64,
    // severity/formats keys come from fixed enums (8 / 3 variants):
    // inherently bounded. services/hosts are input-controlled strings
    // and are capped at max_cardinality keys with overflow folded
    // into `*_other` (surfaced as "__other__" in the report).
    severity: BTreeMap<String, u64>,
    services: BTreeMap<String, u64>,
    hosts: BTreeMap<String, u64>,
    services_other: u64,
    hosts_other: u64,
    formats: BTreeMap<String, u64>,
    time_min: Option<Timestamp>,
    time_max: Option<Timestamp>,
    top_errors: HashMap<String, ErrorStat>,
    traces: HashSet<String>,
    requests: HashSet<String>,
    buckets: BTreeMap<i64, Bucket>,
    files: Vec<FileStats>,
    diagnostics: Vec<Diagnostic>,
    cardinality_overflow: bool,
}

/// Final scan report (serializable, deterministic ordering).
#[derive(Debug, Clone, Serialize)]
pub struct ScanReport {
    /// Total logical records seen.
    pub total_records: u64,
    /// Records that parsed.
    pub parsed_records: u64,
    /// Records that failed structural parsing (JSON/logfmt).
    pub malformed_records: u64,
    /// Records rejected for invalid UTF-8.
    pub invalid_utf8_records: u64,
    /// Records rejected for exceeding the size limit.
    pub too_long_records: u64,
    /// Blank lines skipped.
    pub skipped_empty_lines: u64,
    /// Bytes consumed (post-decompression).
    pub bytes_read: u64,
    /// Severity distribution.
    pub severity_distribution: BTreeMap<String, u64>,
    /// Service distribution. Bounded to the cardinality cap distinct
    /// keys; counts beyond the cap fold into "__other__" (with
    /// `cardinality_overflow` set) so the total is never lost.
    pub service_distribution: BTreeMap<String, u64>,
    /// Host distribution (same bounding contract as services).
    pub host_distribution: BTreeMap<String, u64>,
    /// Format distribution.
    pub format_distribution: BTreeMap<String, u64>,
    /// Earliest parsed timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_min: Option<Timestamp>,
    /// Latest parsed timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_max: Option<Timestamp>,
    /// Top recurring errors (count desc, message asc).
    pub top_errors: Vec<ErrorStat>,
    /// Distinct trace ids (subject to cardinality cap).
    pub distinct_trace_ids: u64,
    /// Distinct request ids (subject to cardinality cap).
    pub distinct_request_ids: u64,
    /// True when a cardinality cap was hit (counts above are lower bounds
    /// for distinct-id sets and top-error admission).
    pub cardinality_overflow: bool,
    /// Candidate incident windows.
    pub incidents: Vec<IncidentWindow>,
    /// Incident-description parameters, for reproducibility.
    pub incident_window_secs: i64,
    /// Incident threshold used.
    pub incident_threshold: u64,
    /// Per-file statistics, sorted by name.
    pub files: Vec<FileStats>,
    /// Bounded diagnostic samples (no record content).
    pub diagnostics: Vec<Diagnostic>,
}

impl Aggregator {
    /// New aggregator with explicit bounds.
    pub fn new(max_cardinality: usize, window_secs: i64, incident_threshold: u64) -> Self {
        Aggregator {
            max_cardinality: max_cardinality.max(1),
            window_secs: window_secs.max(1),
            incident_threshold,
            total: 0,
            parsed: 0,
            malformed: 0,
            invalid_utf8: 0,
            too_long: 0,
            skipped_empty: 0,
            bytes: 0,
            severity: BTreeMap::new(),
            services: BTreeMap::new(),
            hosts: BTreeMap::new(),
            services_other: 0,
            hosts_other: 0,
            formats: BTreeMap::new(),
            time_min: None,
            time_max: None,
            top_errors: HashMap::new(),
            traces: HashSet::new(),
            requests: HashSet::new(),
            buckets: BTreeMap::new(),
            files: Vec::new(),
            diagnostics: Vec::new(),
            cardinality_overflow: false,
        }
    }

    /// Record per-file stats and byte count. Called once per file.
    pub fn add_file(&mut self, stats: FileStats) {
        self.bytes += stats.bytes;
        self.files.push(stats);
    }

    /// Record a blank line.
    pub fn add_empty(&mut self) {
        self.total += 1;
        self.skipped_empty += 1;
    }

    /// Record a malformed record without retaining its content.
    pub fn add_malformed(&mut self, kind: &str, file: &str, line_no: u64, reason: &str) {
        self.total += 1;
        match kind {
            "invalid_utf8" => self.invalid_utf8 += 1,
            "too_long" => self.too_long += 1,
            _ => self.malformed += 1,
        }
        if self.diagnostics.len() < MAX_DIAGNOSTIC_SAMPLES {
            self.diagnostics.push(Diagnostic {
                file: file.to_string(),
                line_no,
                reason: reason.to_string(),
            });
        }
    }

    fn bump(map: &mut BTreeMap<String, u64>, key: &str) {
        let e = map.entry(key.to_string()).or_insert(0);
        *e += 1;
    }

    /// Bounded variant for input-controlled keys (service/host):
    /// admits up to `cap` distinct keys; beyond that, counts fold into
    /// `other` (reported as "__other__") and the caller flags overflow.
    /// Returns true when the count was folded.
    fn bump_bounded(
        map: &mut BTreeMap<String, u64>,
        other: &mut u64,
        key: &str,
        cap: usize,
    ) -> bool {
        if let Some(e) = map.get_mut(key) {
            *e += 1;
            false
        } else if map.len() < cap {
            map.insert(key.to_string(), 1);
            false
        } else {
            *other += 1;
            true
        }
    }

    /// Merge `count` for `key` into a bounded distribution.
    /// Returns true when folded into `other`.
    fn merge_count(
        map: &mut BTreeMap<String, u64>,
        other: &mut u64,
        key: String,
        count: u64,
        cap: usize,
    ) -> bool {
        if let Some(e) = map.get_mut(&key) {
            *e += count;
            false
        } else if map.len() < cap {
            map.insert(key, count);
            false
        } else {
            *other += count;
            true
        }
    }

    /// Feed one parsed event.
    pub fn add_event(&mut self, ev: &crate::event::LogEvent) {
        self.total += 1;
        self.parsed += 1;
        Self::bump(&mut self.severity, ev.severity.as_str());
        Self::bump(&mut self.formats, ev.format.as_str());
        if let Some(s) = &ev.service {
            if Self::bump_bounded(
                &mut self.services,
                &mut self.services_other,
                s,
                self.max_cardinality,
            ) {
                self.cardinality_overflow = true;
            }
        }
        if let Some(h) = &ev.host {
            if Self::bump_bounded(
                &mut self.hosts,
                &mut self.hosts_other,
                h,
                self.max_cardinality,
            ) {
                self.cardinality_overflow = true;
            }
        }
        if let Some(ts) = ev.timestamp {
            self.time_min = Some(self.time_min.map_or(ts, |m| m.min(ts)));
            self.time_max = Some(self.time_max.map_or(ts, |m| m.max(ts)));
        }
        if let Some(t) = &ev.trace_id {
            if !self.traces.contains(t) {
                if self.traces.len() < self.max_cardinality {
                    self.traces.insert(t.clone());
                } else {
                    self.cardinality_overflow = true;
                }
            }
        }
        if let Some(r) = &ev.request_id {
            if !self.requests.contains(r) {
                if self.requests.len() < self.max_cardinality {
                    self.requests.insert(r.clone());
                } else {
                    self.cardinality_overflow = true;
                }
            }
        }
        if ev.severity.rank() >= crate::event::Severity::Error.rank() {
            let norm = normalize_error_message(&ev.message);
            let admit =
                self.top_errors.contains_key(&norm) || self.top_errors.len() < self.max_cardinality;
            if admit {
                let e = self
                    .top_errors
                    .entry(norm.clone())
                    .or_insert_with(|| ErrorStat {
                        message: norm.clone(),
                        count: 0,
                        first_seen: None,
                        last_seen: None,
                        services: Vec::new(),
                    });
                e.count += 1;
                if let Some(ts) = ev.timestamp {
                    e.first_seen = Some(e.first_seen.map_or(ts, |m| m.min(ts)));
                    e.last_seen = Some(e.last_seen.map_or(ts, |m| m.max(ts)));
                }
                if let Some(s) = &ev.service {
                    if !e.services.contains(s) && e.services.len() < MAX_SERVICES_PER_ERROR {
                        e.services.push(s.clone());
                    }
                }
            } else {
                self.cardinality_overflow = true;
            }
            if let Some(ts) = ev.timestamp {
                let bucket = ts.as_second().div_euclid(self.window_secs) * self.window_secs;
                if self.buckets.contains_key(&bucket) || self.buckets.len() < self.max_cardinality {
                    let b = self.buckets.entry(bucket).or_default();
                    b.errors += 1;
                    if let Some(s) = &ev.service {
                        *b.services.entry(s.clone()).or_insert(0) += 1;
                    }
                    if b.messages.contains_key(&norm) || b.messages.len() < MAX_MESSAGES_PER_BUCKET
                    {
                        *b.messages.entry(norm).or_insert(0) += 1;
                    }
                } else {
                    self.cardinality_overflow = true;
                }
            }
        }
    }

    /// Merge another aggregator (e.g. from a parallel worker) into this one.
    pub fn merge(&mut self, other: Aggregator) {
        self.total += other.total;
        self.parsed += other.parsed;
        self.malformed += other.malformed;
        self.invalid_utf8 += other.invalid_utf8;
        self.too_long += other.too_long;
        self.skipped_empty += other.skipped_empty;
        self.bytes += other.bytes;
        for (k, v) in other.severity {
            *self.severity.entry(k).or_insert(0) += v;
        }
        self.services_other += other.services_other;
        if other.services_other > 0 {
            self.cardinality_overflow = true;
        }
        for (k, v) in other.services {
            if Self::merge_count(
                &mut self.services,
                &mut self.services_other,
                k,
                v,
                self.max_cardinality,
            ) {
                self.cardinality_overflow = true;
            }
        }
        self.hosts_other += other.hosts_other;
        if other.hosts_other > 0 {
            self.cardinality_overflow = true;
        }
        for (k, v) in other.hosts {
            if Self::merge_count(
                &mut self.hosts,
                &mut self.hosts_other,
                k,
                v,
                self.max_cardinality,
            ) {
                self.cardinality_overflow = true;
            }
        }
        for (k, v) in other.formats {
            *self.formats.entry(k).or_insert(0) += v;
        }
        if let Some(t) = other.time_min {
            self.time_min = Some(self.time_min.map_or(t, |m| m.min(t)));
        }
        if let Some(t) = other.time_max {
            self.time_max = Some(self.time_max.map_or(t, |m| m.max(t)));
        }
        self.cardinality_overflow |= other.cardinality_overflow;
        for (k, stat) in other.top_errors {
            if let Some(e) = self.top_errors.get_mut(&k) {
                e.count += stat.count;
                if let Some(ts) = stat.first_seen {
                    e.first_seen = Some(e.first_seen.map_or(ts, |m| m.min(ts)));
                }
                if let Some(ts) = stat.last_seen {
                    e.last_seen = Some(e.last_seen.map_or(ts, |m| m.max(ts)));
                }
                for s in stat.services {
                    if !e.services.contains(&s) && e.services.len() < MAX_SERVICES_PER_ERROR {
                        e.services.push(s);
                    }
                }
            } else if self.top_errors.len() < self.max_cardinality {
                self.top_errors.insert(k, stat);
            } else {
                self.cardinality_overflow = true;
            }
        }
        for t in other.traces {
            if !self.traces.contains(&t) {
                if self.traces.len() < self.max_cardinality {
                    self.traces.insert(t);
                } else {
                    self.cardinality_overflow = true;
                }
            }
        }
        for r in other.requests {
            if !self.requests.contains(&r) {
                if self.requests.len() < self.max_cardinality {
                    self.requests.insert(r);
                } else {
                    self.cardinality_overflow = true;
                }
            }
        }
        for (k, b) in other.buckets {
            if let Some(dst) = self.buckets.get_mut(&k) {
                dst.errors += b.errors;
                for (s, c) in b.services {
                    *dst.services.entry(s).or_insert(0) += c;
                }
                for (m, c) in b.messages {
                    *dst.messages.entry(m).or_insert(0) += c;
                }
            } else if self.buckets.len() < self.max_cardinality {
                self.buckets.insert(k, b);
            } else {
                self.cardinality_overflow = true;
            }
        }
        self.files.extend(other.files);
        for d in other.diagnostics {
            if self.diagnostics.len() < MAX_DIAGNOSTIC_SAMPLES {
                self.diagnostics.push(d);
            }
        }
    }

    /// Build candidate incident windows from error buckets: maximal runs of
    /// consecutive buckets each meeting the threshold.
    fn build_incidents(&self) -> Vec<IncidentWindow> {
        let mut out: Vec<IncidentWindow> = Vec::new();
        let mut run: Option<BucketRun> = None;
        let flush =
            |run: &mut Option<BucketRun>, out: &mut Vec<IncidentWindow>, window_secs: i64| {
                if let Some((start, last_bucket, errors, services, messages)) = run.take() {
                    let mut tops: Vec<ErrorStat> = messages
                        .into_iter()
                        .map(|(m, c)| ErrorStat {
                            message: m,
                            count: c,
                            first_seen: None,
                            last_seen: None,
                            services: Vec::new(),
                        })
                        .collect();
                    tops.sort_by(|a, b| {
                        b.count
                            .cmp(&a.count)
                            .then_with(|| a.message.cmp(&b.message))
                    });
                    tops.truncate(10);
                    let start_dt = Timestamp::from_second(start).unwrap_or(Timestamp::UNIX_EPOCH);
                    let end_dt = Timestamp::from_second(last_bucket + window_secs)
                        .unwrap_or(Timestamp::UNIX_EPOCH);
                    out.push(IncidentWindow {
                        start: start_dt,
                        end: end_dt,
                        error_count: errors,
                        services,
                        top_errors: tops,
                    });
                }
            };
        for (bucket, b) in &self.buckets {
            if b.errors >= self.incident_threshold {
                match &mut run {
                    Some((_, last, errors, services, messages))
                        if *bucket == *last + self.window_secs =>
                    {
                        *last = *bucket;
                        *errors += b.errors;
                        for (s, c) in &b.services {
                            *services.entry(s.clone()).or_insert(0) += *c;
                        }
                        for (m, c) in &b.messages {
                            *messages.entry(m.clone()).or_insert(0) += *c;
                        }
                    }
                    _ => {
                        flush(&mut run, &mut out, self.window_secs);
                        run = Some((
                            *bucket,
                            *bucket,
                            b.errors,
                            b.services.clone(),
                            b.messages.clone(),
                        ));
                    }
                }
            } else {
                flush(&mut run, &mut out, self.window_secs);
            }
        }
        flush(&mut run, &mut out, self.window_secs);
        out
    }

    /// Produce the final report. `top_k` bounds the returned error list.
    pub fn finalize(mut self, top_k: usize) -> ScanReport {
        self.files.sort_by(|a, b| a.name.cmp(&b.name));
        self.diagnostics
            .sort_by(|a, b| a.file.cmp(&b.file).then(a.line_no.cmp(&b.line_no)));
        let incidents = self.build_incidents();
        let mut top_errors: Vec<ErrorStat> = self.top_errors.into_values().collect();
        for e in &mut top_errors {
            e.services.sort();
        }
        top_errors.sort_by(|a, b| {
            b.count
                .cmp(&a.count)
                .then_with(|| a.message.cmp(&b.message))
        });
        top_errors.truncate(top_k);
        // Surface folded overflow counts under "__other__" (visible,
        // never silently dropped; see cardinality_overflow flag).
        let mut services = self.services;
        if self.services_other > 0 {
            *services.entry("__other__".to_string()).or_insert(0) += self.services_other;
        }
        let mut hosts = self.hosts;
        if self.hosts_other > 0 {
            *hosts.entry("__other__".to_string()).or_insert(0) += self.hosts_other;
        }
        ScanReport {
            total_records: self.total,
            parsed_records: self.parsed,
            malformed_records: self.malformed,
            invalid_utf8_records: self.invalid_utf8,
            too_long_records: self.too_long,
            skipped_empty_lines: self.skipped_empty,
            bytes_read: self.bytes,
            severity_distribution: self.severity,
            service_distribution: services,
            host_distribution: hosts,
            format_distribution: self.formats,
            time_min: self.time_min,
            time_max: self.time_max,
            top_errors,
            distinct_trace_ids: self.traces.len() as u64,
            distinct_request_ids: self.requests.len() as u64,
            cardinality_overflow: self.cardinality_overflow,
            incidents,
            incident_window_secs: self.window_secs,
            incident_threshold: self.incident_threshold,
            files: self.files,
            diagnostics: self.diagnostics,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{LogEvent, Severity, SourceFormat};

    fn ev(sev: Severity, msg: &str, ts_secs: i64) -> LogEvent {
        let mut e = LogEvent::new("a.log", 1, SourceFormat::Plain);
        e.severity = sev;
        e.message = msg.to_string();
        e.service = Some("pay".to_string());
        e.timestamp = Timestamp::from_second(ts_secs).ok();
        e
    }

    #[test]
    fn normalization_groups_digit_variants() {
        assert_eq!(
            normalize_error_message("timeout after 3000 ms"),
            normalize_error_message("timeout after 42 ms")
        );
        assert_eq!(
            normalize_error_message("id deadbeefcafe1234 failed"),
            "id # failed"
        );
    }

    #[test]
    fn counts_and_incident_window() {
        let mut a = Aggregator::new(10_000, 300, 3);
        for i in 0..5 {
            a.add_event(&ev(Severity::Error, "boom 1", 1_000 + i));
        }
        a.add_event(&ev(Severity::Info, "ok", 1_000));
        let r = a.finalize(10);
        assert_eq!(r.parsed_records, 6);
        assert_eq!(r.top_errors.len(), 1);
        assert_eq!(r.top_errors[0].count, 5);
        assert_eq!(r.incidents.len(), 1);
        assert_eq!(r.incidents[0].error_count, 5);
    }

    #[test]
    fn merge_adds_counts() {
        let mut a = Aggregator::new(100, 300, 5);
        a.add_event(&ev(Severity::Error, "boom", 1000));
        let mut b = Aggregator::new(100, 300, 5);
        b.add_event(&ev(Severity::Error, "boom", 1010));
        b.add_event(&ev(Severity::Error, "boom", 1020));
        a.merge(b);
        let r = a.finalize(10);
        assert_eq!(r.top_errors[0].count, 3);
    }

    #[test]
    fn cardinality_cap_flags_overflow() {
        let mut a = Aggregator::new(2, 300, 5);
        for i in 0..5 {
            let mut e = ev(Severity::Info, "x", 1000);
            e.trace_id = Some(format!("trace-{i}"));
            a.add_event(&e);
        }
        let r = a.finalize(10);
        assert!(r.cardinality_overflow);
        assert_eq!(r.distinct_trace_ids, 2);
    }

    #[test]
    fn service_and_host_distributions_are_bounded_with_other_bucket() {
        let mut a = Aggregator::new(2, 300, 5);
        for i in 0..6 {
            let mut e = ev(Severity::Info, "x", 1000);
            e.service = Some(format!("svc-{i}"));
            e.host = Some(format!("host-{i}"));
            a.add_event(&e);
        }
        // Repeat an admitted key: must keep counting exactly.
        let mut e = ev(Severity::Info, "x", 1000);
        e.service = Some("svc-0".to_string());
        a.add_event(&e);
        let r = a.finalize(10);
        assert!(r.cardinality_overflow);
        // At most cap named keys + the __other__ fold bucket.
        assert!(r.service_distribution.len() <= 3);
        assert!(r.host_distribution.len() <= 3);
        assert_eq!(r.service_distribution.get("__other__"), Some(&4));
        assert_eq!(r.host_distribution.get("__other__"), Some(&4));
        assert_eq!(r.service_distribution.get("svc-0"), Some(&2));
        // Nothing is lost: folded + named counts sum to the event count.
        let svc_total: u64 = r.service_distribution.values().sum();
        assert_eq!(svc_total, 7);
    }

    #[test]
    fn bounded_distributions_merge_respects_cap() {
        let mut a = Aggregator::new(2, 300, 5);
        let mut ea = ev(Severity::Info, "x", 1000);
        ea.service = Some("a".to_string());
        a.add_event(&ea);
        let mut b = Aggregator::new(2, 300, 5);
        for s in ["b", "c", "d"] {
            let mut e = ev(Severity::Info, "x", 1000);
            e.service = Some(s.to_string());
            b.add_event(&e);
        }
        a.merge(b);
        let r = a.finalize(10);
        assert!(r.cardinality_overflow);
        assert!(r.service_distribution.len() <= 3);
        let total: u64 = r.service_distribution.values().sum();
        assert_eq!(total, 4);
    }
}
