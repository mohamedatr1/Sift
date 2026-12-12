//! Hardening tests: determinism under buffer-size / input-order / job
//! variation, parser abuse cases (deep nesting, huge field counts,
//! giant values), and adversarial high-cardinality boundedness.

use sift::aggregate::Aggregator;
use sift::event::{LogEvent, Severity, SourceFormat};
use sift::pipeline::{PipelineOptions, ScanOptions, discover_inputs, scan_inputs};
use std::io::Write;
use std::path::Path;

fn write(dir: &Path, name: &str, content: &str) {
    let mut f = std::fs::File::create(dir.join(name)).unwrap();
    f.write_all(content.as_bytes()).unwrap();
}

fn sample_dir(dir: &Path) {
    write(
        dir,
        "a.jsonl",
        "{\"level\":\"error\",\"message\":\"boom 1\",\"service\":\"pay\",\"trace_id\":\"t1\"}\n\
{\"level\":\"info\",\"message\":\"ok\",\"service\":\"api\",\"trace_id\":\"t2\"}\n\
{broken\n",
    );
    write(
        dir,
        "b.log",
        "level=warn msg=slow service=api trace_id=t1\n2026-01-15T10:00:00Z ERROR [pay] failed\n",
    );
}

fn canonical(report: &sift::aggregate::ScanReport) -> serde_json::Value {
    serde_json::to_value(report).unwrap()
}

#[test]
fn scan_invariant_under_buffer_sizes() {
    let dir = tempfile::tempdir().unwrap();
    sample_dir(dir.path());
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    let small = scan_inputs(
        &inputs,
        &ScanOptions {
            pipeline: PipelineOptions {
                buffer_size: 1024,
                ..Default::default()
            },
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    let large = scan_inputs(
        &inputs,
        &ScanOptions {
            pipeline: PipelineOptions {
                buffer_size: 4 * 1024 * 1024,
                ..Default::default()
            },
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(canonical(&small), canonical(&large));
}

#[test]
fn scan_invariant_under_input_order_and_jobs() {
    let dir = tempfile::tempdir().unwrap();
    sample_dir(dir.path());
    let a = dir.path().join("a.jsonl");
    let b = dir.path().join("b.log");
    let (forward, _) =
        discover_inputs(&[a.display().to_string(), b.display().to_string()], false).unwrap();
    let (reverse, _) =
        discover_inputs(&[b.display().to_string(), a.display().to_string()], false).unwrap();
    let f1 = scan_inputs(
        &forward,
        &ScanOptions {
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    let r1 = scan_inputs(
        &reverse,
        &ScanOptions {
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    let f4 = scan_inputs(
        &forward,
        &ScanOptions {
            jobs: 4,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        canonical(&f1),
        canonical(&r1),
        "input order changed the report"
    );
    assert_eq!(
        canonical(&f1),
        canonical(&f4),
        "job count changed the report"
    );
}

#[test]
fn deeply_nested_json_is_malformed_not_a_crash() {
    let dir = tempfile::tempdir().unwrap();
    let deep = format!("{{\"a\":{}}}", "[".repeat(600) + &"]".repeat(600));
    write(
        dir.path(),
        "deep.jsonl",
        &format!("{deep}\n{{\"level\":\"info\",\"message\":\"ok\"}}\n"),
    );
    let p = dir.path().join("deep.jsonl");
    let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
    let report = scan_inputs(
        &inputs,
        &ScanOptions {
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.parsed_records, 1);
    assert_eq!(report.malformed_records, 1);
}

#[test]
fn excessive_fields_and_huge_values_are_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let mut fields = String::new();
    for i in 0..5000 {
        if i > 0 {
            fields.push(',');
        }
        fields.push_str(&format!("\"f{i}\":\"v{i}\""));
    }
    let huge_val = "x".repeat(100_000);
    let line =
        format!("{{\"level\":\"info\",\"message\":\"m\",{fields},\"big\":\"{huge_val}\"}}\n");
    write(dir.path(), "wide.jsonl", &line);
    let p = dir.path().join("wide.jsonl");
    let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
    let report = scan_inputs(
        &inputs,
        &ScanOptions {
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        report.parsed_records, 1,
        "wide record should parse: {report:?}"
    );

    // Direct parser check for the value cap + truncation marker.
    let ev = sift::parsers::parse_json_line(line.trim(), "wide.jsonl", 1).unwrap();
    assert_eq!(ev.fields.len(), 5001 + 1); // 5000 f-fields + big + _sift_truncated marker... minus none
    assert!(ev.fields.get("big").unwrap().chars().count() <= 4096);
    assert_eq!(
        ev.fields.get("_sift_truncated").map(String::as_str),
        Some("true")
    );
}

#[test]
fn invalid_utf8_expansion_is_classified_not_parsed() {
    // Regression (framing fuzz target, CI run 49015113336): a short
    // invalid-UTF-8 line whose lossy conversion expands past the raw
    // record cap must be counted invalid_utf8 — never parsed, never
    // too_long, and memory stays within ~3x the raw cap.
    use std::io::Cursor;
    let crash: &[u8] = &[
        0x00, 0x00, 0x00, 0x00, 0x01, 0x79, 0x1A, 0x00, 0x22, 0x00, 0x00, 0x3F, 0x00, 0x00, 0x00,
        0x00, 0x01, 0x79, 0x1A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x22, 0xC2, 0xC2, 0xC2,
        0xC2, 0xC2, 0x01, 0x85, 0xC2, 0xC2, 0xC2, 0xC2, 0xC2, 0xC2, 0xC2, 0xC2, 0xC2, 0xC2, 0xC2,
        0x70, 0x22, 0x79, 0x7D, 0x0A,
    ];
    let mut rr = sift::pipeline::RecordReader::new(Cursor::new(crash), 4096, 64, false);
    let rec = rr.next_logical().unwrap().expect("one record");
    assert!(rec.invalid_utf8);
    assert!(!rec.too_long);
    assert!(rec.text.len() <= 3 * 64);

    // End-to-end: the pipeline counts it invalid_utf8, parses nothing.
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("crash.log"), crash).unwrap();
    let p = dir.path().join("crash.log");
    let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
    let report = scan_inputs(
        &inputs,
        &ScanOptions {
            pipeline: PipelineOptions {
                max_record_bytes: 64,
                ..Default::default()
            },
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.invalid_utf8_records, 1);
    assert_eq!(report.parsed_records, 0);
}

#[test]
fn high_cardinality_aggregation_stays_bounded() {
    // 200k records, every service/host/trace/request distinct,
    // cap = 1000: distributions and id sets must stay <= cap(+other),
    // counts fold into __other__, overflow is flagged, nothing lost.
    let mut agg = Aggregator::new(1000, 300, 5);
    let n = 200_000u64;
    for i in 0..n {
        let mut ev = LogEvent::new("hc.log", i + 1, SourceFormat::Jsonl);
        ev.severity = if i % 10 == 0 {
            Severity::Error
        } else {
            Severity::Info
        };
        ev.message = format!("event {i}");
        ev.service = Some(format!("svc-{i}"));
        ev.host = Some(format!("host-{i}"));
        ev.trace_id = Some(format!("trace-{i:016x}"));
        ev.request_id = Some(format!("req-{i}"));
        agg.add_event(&ev);
    }
    let report = agg.finalize(20);
    assert!(report.cardinality_overflow);
    assert!(
        report.service_distribution.len() <= 1001,
        "services: {}",
        report.service_distribution.len()
    );
    assert!(report.host_distribution.len() <= 1001);
    assert!(report.distinct_trace_ids <= 1000);
    assert!(report.distinct_request_ids <= 1000);
    let svc_total: u64 = report.service_distribution.values().sum();
    assert_eq!(svc_total, n, "folded counts must preserve the total");
    assert!(report.service_distribution.contains_key("__other__"));
}
