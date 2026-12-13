//! Output rendering: human-readable, JSON, JSONL and CSV.
//!
//! Human output is deliberately restrained: no colors are ever emitted
//! (so `NO_COLOR` is trivially respected), and long messages are clipped
//! in human mode only — machine formats always carry full values.

use crate::aggregate::ScanReport;
use crate::pipeline::QueryReport;

/// Clip a string to `n` chars with an ellipsis marker.
fn clip(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        let t: String = s.chars().take(n).collect();
        format!("{t}…")
    } else {
        s.to_string()
    }
}

fn fmt_ts(ts: Option<jiff::Timestamp>) -> String {
    match ts {
        Some(t) => t.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        None => "-".to_string(),
    }
}

/// Human-readable scan summary.
pub fn scan_human(report: &ScanReport) -> String {
    let mut s = String::new();
    s.push_str("Sift scan summary\n");
    s.push_str(&format!(
        "  records        : {} (parsed {}, malformed {}, invalid-utf8 {}, over-long {})\n",
        report.total_records,
        report.parsed_records,
        report.malformed_records,
        report.invalid_utf8_records,
        report.too_long_records
    ));
    s.push_str(&format!(
        "  blank lines    : {}\n",
        report.skipped_empty_lines
    ));
    s.push_str(&format!("  bytes read     : {}\n", report.bytes_read));
    s.push_str(&format!(
        "  time range     : {} .. {}\n",
        fmt_ts(report.time_min),
        fmt_ts(report.time_max)
    ));
    s.push_str(&format!(
        "  distinct traces: {}  requests: {}\n",
        report.distinct_trace_ids, report.distinct_request_ids
    ));
    if report.cardinality_overflow {
        s.push_str(
            "  WARNING: distinct-key cardinality cap reached; distinct counts and top-error\n",
        );
        s.push_str("           admission are lower bounds (see --max-cardinality).\n");
    }
    if !report.severity_distribution.is_empty() {
        s.push_str("\nSeverity:\n");
        for (k, v) in &report.severity_distribution {
            s.push_str(&format!("  {k:<8} {v}\n"));
        }
    }
    if !report.service_distribution.is_empty() {
        s.push_str("\nServices:\n");
        let mut svcs: Vec<(&String, &u64)> = report.service_distribution.iter().collect();
        svcs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in svcs.into_iter().take(20) {
            s.push_str(&format!("  {k:<24} {v}\n"));
        }
    }
    if !report.top_errors.is_empty() {
        s.push_str("\nTop errors:\n");
        for e in &report.top_errors {
            let svc = if e.services.is_empty() {
                String::new()
            } else {
                format!(" [{}]", e.services.join(", "))
            };
            s.push_str(&format!(
                "  {:>6}  {}{} ({} .. {})\n",
                e.count,
                clip(&e.message, 100),
                svc,
                fmt_ts(e.first_seen),
                fmt_ts(e.last_seen)
            ));
        }
    }
    if !report.incidents.is_empty() {
        s.push_str(&format!(
            "\nCandidate incident windows ({}s buckets, >= {} errors; statistical grouping, not causal proof):\n",
            report.incident_window_secs, report.incident_threshold));
        for w in &report.incidents {
            let svcs: Vec<String> = w.services.iter().map(|(k, v)| format!("{k}={v}")).collect();
            s.push_str(&format!(
                "  {} .. {}  errors={}  {}\n",
                fmt_ts(Some(w.start)),
                fmt_ts(Some(w.end)),
                w.error_count,
                svcs.join(" ")
            ));
            for e in w.top_errors.iter().take(3) {
                s.push_str(&format!(
                    "      {:>5}  {}\n",
                    e.count,
                    clip(&e.message, 100)
                ));
            }
        }
    }
    if !report.files.is_empty() {
        s.push_str("\nFiles:\n");
        for f in &report.files {
            s.push_str(&format!(
                "  {}  records={} parsed={} malformed={}\n",
                f.name, f.total_records, f.parsed_records, f.malformed_records
            ));
        }
    }
    if !report.diagnostics.is_empty() {
        s.push_str(&format!(
            "\nParser diagnostics (first {}):\n",
            report.diagnostics.len()
        ));
        for d in &report.diagnostics {
            s.push_str(&format!("  {}:{} {}\n", d.file, d.line_no, d.reason));
        }
    }
    s
}

/// JSON scan summary (stable schema, pretty-printed).
pub fn scan_json(report: &ScanReport) -> String {
    serde_json::to_string_pretty(report).unwrap_or_else(|_| "{}".to_string())
}

/// CSV scan summary: severity rows followed by service rows.
pub fn scan_csv(report: &ScanReport) -> String {
    let mut out: Vec<u8> = Vec::new();
    {
        let mut w = csv::Writer::from_writer(&mut out);
        let _ = w.write_record(["dimension", "key", "count"]);
        for (k, v) in &report.severity_distribution {
            let _ = w.write_record(["severity", k.as_str(), &v.to_string()]);
        }
        for (k, v) in &report.service_distribution {
            let _ = w.write_record(["service", k.as_str(), &v.to_string()]);
        }
        for (k, v) in &report.host_distribution {
            let _ = w.write_record(["host", k.as_str(), &v.to_string()]);
        }
        for e in &report.top_errors {
            let _ = w.write_record(["top_error", e.message.as_str(), &e.count.to_string()]);
        }
        let _ = w.flush();
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Human-readable query results (one event per line block).
pub fn query_human(report: &QueryReport) -> String {
    let mut s = String::new();
    for ev in &report.events {
        let marker = if ev.is_context { "  (context)" } else { "" };
        s.push_str(&format!(
            "{} {:<6} {:<18} {}:{} {}{}\n",
            fmt_ts(ev.timestamp),
            ev.severity.as_str(),
            ev.service.as_deref().unwrap_or("-"),
            ev.source,
            ev.line_no,
            clip(&ev.message, 200),
            marker,
        ));
        let mut ids: Vec<String> = Vec::new();
        if let Some(t) = &ev.trace_id {
            ids.push(format!("trace={t}"));
        }
        if let Some(r) = &ev.request_id {
            ids.push(format!("request={r}"));
        }
        if let Some(sp) = &ev.span_id {
            ids.push(format!("span={sp}"));
        }
        if !ids.is_empty() {
            s.push_str(&format!("  {}\n", ids.join(" ")));
        }
    }
    s.push_str(&format!(
        "matched: {} (returned {},{}) parsed: {} malformed: {}\n",
        report.matched_total,
        report.events.len(),
        if report.truncated {
            ", truncated by --limit"
        } else {
            ""
        },
        report.parsed_records,
        report.malformed_records + report.invalid_utf8_records + report.too_long_records,
    ));
    if report.replacements > 0 {
        s.push_str(&format!("redactions applied: {}\n", report.replacements));
    }
    s
}

/// JSON (array) query output including report counters.
pub fn query_json(report: &QueryReport) -> String {
    let v = serde_json::json!({
        "matched_total": report.matched_total,
        "returned": report.events.len(),
        "truncated": report.truncated,
        "total_records": report.total_records,
        "parsed_records": report.parsed_records,
        "malformed_records": report.malformed_records,
        "invalid_utf8_records": report.invalid_utf8_records,
        "too_long_records": report.too_long_records,
        "replacements": report.replacements,
        "files": report.files,
        "events": report.events,
    });
    serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".to_string())
}

/// JSONL event output (one event per line).
pub fn query_jsonl(report: &QueryReport) -> String {
    let mut s = String::new();
    for ev in &report.events {
        s.push_str(&serde_json::to_string(ev).unwrap_or_default());
        s.push('\n');
    }
    s
}

/// CSV event output.
pub fn query_csv(report: &QueryReport) -> String {
    let mut out: Vec<u8> = Vec::new();
    {
        let mut w = csv::Writer::from_writer(&mut out);
        let _ = w.write_record([
            "timestamp",
            "severity",
            "service",
            "host",
            "trace_id",
            "span_id",
            "request_id",
            "error_type",
            "message",
            "source",
            "line_no",
            "format",
            "context",
        ]);
        for ev in &report.events {
            let _ = w.write_record([
                fmt_ts(ev.timestamp),
                ev.severity.as_str().to_string(),
                ev.service.clone().unwrap_or_default(),
                ev.host.clone().unwrap_or_default(),
                ev.trace_id.clone().unwrap_or_default(),
                ev.span_id.clone().unwrap_or_default(),
                ev.request_id.clone().unwrap_or_default(),
                ev.error_type.clone().unwrap_or_default(),
                ev.message.clone(),
                ev.source.clone(),
                ev.line_no.to_string(),
                ev.format.as_str().to_string(),
                ev.is_context.to_string(),
            ]);
        }
        let _ = w.flush();
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Escape HTML-special characters (report generation safety).
pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Standalone, script-free HTML incident report. All dynamic content is
/// escaped; there are no external references.
pub fn bundle_html(report: &ScanReport) -> String {
    let mut s = String::new();
    s.push_str("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">");
    s.push_str("<title>Sift incident report</title><style>");
    s.push_str("body{font-family:system-ui,sans-serif;margin:2rem;color:#111}");
    s.push_str("table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:.3rem .6rem;text-align:left}");
    s.push_str("</style></head><body>\n<h1>Sift incident report</h1>\n");
    s.push_str(&format!(
        "<p>Records: {} (parsed {}, malformed {}, invalid-utf8 {}, over-long {}). \
         Time range: {} .. {}.</p>\n",
        report.total_records,
        report.parsed_records,
        report.malformed_records,
        report.invalid_utf8_records,
        report.too_long_records,
        html_escape(&fmt_ts(report.time_min)),
        html_escape(&fmt_ts(report.time_max)),
    ));
    s.push_str(
        "<p><em>Candidate incident windows are statistical groupings of error bursts, \
               not proof of a single root cause. Redacted content is pattern-redacted; \
               it is not guaranteed anonymous.</em></p>\n",
    );
    if !report.top_errors.is_empty() {
        s.push_str(
            "<h2>Top errors</h2><table><tr><th>Count</th><th>Message</th><th>Services</th></tr>\n",
        );
        for e in &report.top_errors {
            s.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                e.count,
                html_escape(&e.message),
                html_escape(&e.services.join(", ")),
            ));
        }
        s.push_str("</table>\n");
    }
    if !report.incidents.is_empty() {
        s.push_str("<h2>Candidate incident windows</h2><table><tr><th>Start</th><th>End</th><th>Errors</th><th>Services</th></tr>\n");
        for w in &report.incidents {
            let svcs: Vec<String> = w.services.iter().map(|(k, v)| format!("{k}={v}")).collect();
            s.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                html_escape(&fmt_ts(Some(w.start))),
                html_escape(&fmt_ts(Some(w.end))),
                w.error_count,
                html_escape(&svcs.join(", ")),
            ));
        }
        s.push_str("</table>\n");
    }
    s.push_str("</body></html>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregate::{Aggregator, Diagnostic, ErrorStat, FileStats, IncidentWindow};
    use crate::event::{LogEvent, Severity, SourceFormat};
    use crate::pipeline::QueryReport;
    use std::collections::BTreeMap;

    fn sample_report() -> ScanReport {
        let mut agg = Aggregator::new(1000, 300, 1);
        let mut e1 = LogEvent::new("a.jsonl", 1, SourceFormat::Jsonl);
        e1.severity = Severity::Error;
        e1.message = "<script>alert(1)</script> boom".to_string();
        e1.service = Some("pay".to_string());
        e1.timestamp = jiff::Timestamp::from_second(1768479000).ok();
        agg.add_event(&e1);
        let mut e2 = LogEvent::new("a.jsonl", 2, SourceFormat::Jsonl);
        e2.severity = Severity::Info;
        e2.message = "ok".to_string();
        e2.service = Some("pay".to_string());
        agg.add_event(&e2);
        agg.add_malformed("parse", "a.jsonl", 3, "invalid JSON");
        agg.add_file(FileStats {
            name: "a.jsonl".to_string(),
            bytes: 100,
            total_records: 3,
            parsed_records: 2,
            malformed_records: 1,
            invalid_utf8_records: 0,
            too_long_records: 0,
        });
        agg.finalize(10)
    }

    #[test]
    fn scan_csv_shape() {
        let csv = scan_csv(&sample_report());
        assert!(csv.starts_with("dimension,key,count"), "{csv}");
        assert!(csv.contains("severity,error,1"), "{csv}");
        assert!(csv.contains("service,pay,2"), "{csv}");
        assert!(csv.contains("top_error,"), "{csv}");
    }

    #[test]
    fn human_and_html_cover_all_sections() {
        let mut report = sample_report();
        report.cardinality_overflow = true;
        report.incidents.push(IncidentWindow {
            start: jiff::Timestamp::from_second(1768479000).unwrap(),
            end: jiff::Timestamp::from_second(1768479300).unwrap(),
            error_count: 7,
            services: BTreeMap::from([("pay".to_string(), 7)]),
            top_errors: vec![ErrorStat {
                message: "boom".to_string(),
                count: 7,
                first_seen: None,
                last_seen: None,
                services: vec!["pay".to_string()],
            }],
        });
        report.diagnostics.push(Diagnostic {
            file: "a.jsonl".to_string(),
            line_no: 3,
            reason: "invalid JSON".to_string(),
        });
        let human = scan_human(&report);
        assert!(human.contains("WARNING"), "{human}");
        assert!(human.contains("Candidate incident windows"), "{human}");
        assert!(human.contains("Parser diagnostics"), "{human}");
        assert!(human.contains("Files:"), "{human}");
        assert!(!human.contains('\u{1b}'));

        let html = bundle_html(&report);
        assert!(html.contains("&lt;script&gt;"), "{html}");
        assert!(!html.contains("<script>alert"), "{html}");
        assert!(html.contains("Candidate incident windows"), "{html}");
        assert!(!html.contains('\u{1b}'));
    }

    #[test]
    fn empty_report_and_query_formats() {
        let empty = Aggregator::new(100, 300, 5).finalize(10);
        let human = scan_human(&empty);
        assert!(human.contains("records        : 0"), "{human}");
        assert!(!human.contains("Top errors"), "{human}");

        let mut ev = LogEvent::new("a.log", 1, SourceFormat::Plain);
        ev.severity = Severity::Warn;
        ev.message = "has,comma \"quote\"".to_string();
        let q = QueryReport {
            events: vec![ev],
            matched_total: 1,
            truncated: false,
            total_records: 1,
            parsed_records: 1,
            malformed_records: 0,
            invalid_utf8_records: 0,
            too_long_records: 0,
            files: Vec::new(),
            replacements: 0,
        };
        let csv = query_csv(&q);
        assert!(csv.starts_with("timestamp,severity,service"), "{csv}");
        assert!(csv.contains("\"has,comma \"\"quote\"\"\""), "{csv}");
        let jsonl = query_jsonl(&q);
        let parsed: serde_json::Value = serde_json::from_str(jsonl.trim()).unwrap();
        assert_eq!(parsed["severity"], "warn");
        let json = query_json(&q);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["matched_total"], 1);
        assert!(
            query_human(&q).contains("matched: 1"),
            "{}",
            query_human(&q)
        );
    }
}
