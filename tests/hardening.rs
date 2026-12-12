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
fn corrupt_gzip_crc_and_truncation_are_controlled_errors() {
    use flate2::Compression;
    use flate2::write::GzEncoder;
    let dir = tempfile::tempdir().unwrap();
    // Valid gzip, then flip bytes in the CRC32/ISIZE trailer.
    let good = dir.path().join("good.log.gz");
    {
        let mut enc = GzEncoder::new(std::fs::File::create(&good).unwrap(), Compression::fast());
        enc.write_all(b"{\"level\":\"error\",\"message\":\"x\"}\n")
            .unwrap();
        enc.finish().unwrap();
    }
    let mut bytes = std::fs::read(&good).unwrap();
    let n = bytes.len();
    bytes[n - 8] ^= 0xFF; // CRC32 field
    let bad_crc = dir.path().join("badcrc.log.gz");
    std::fs::write(&bad_crc, &bytes).unwrap();
    let (inputs, _) = discover_inputs(&[bad_crc.display().to_string()], false).unwrap();
    let r = scan_inputs(
        &inputs,
        &ScanOptions {
            jobs: 1,
            ..Default::default()
        },
    );
    assert!(r.is_err(), "corrupt CRC must error, got {r:?}");

    // Truncated mid-stream.
    let trunc = dir.path().join("trunc.log.gz");
    let full = std::fs::read(&good).unwrap();
    std::fs::write(&trunc, &full[..full.len() / 2]).unwrap();
    let (inputs, _) = discover_inputs(&[trunc.display().to_string()], false).unwrap();
    let r = scan_inputs(
        &inputs,
        &ScanOptions {
            jobs: 1,
            ..Default::default()
        },
    );
    assert!(r.is_err(), "truncated gzip must error, got {r:?}");
}

#[test]
fn unicode_filenames_are_scanned() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "日本語ログ.log",
        "{\"level\":\"info\",\"message\":\"unicode name\"}\n",
    );
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    assert_eq!(inputs.len(), 1);
    let report = scan_inputs(
        &inputs,
        &ScanOptions {
            jobs: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.parsed_records, 1);
}

#[test]
fn human_outputs_contain_no_ansi_escapes() {
    let dir = tempfile::tempdir().unwrap();
    sample_dir(dir.path());
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    let report = scan_inputs(&inputs, &ScanOptions::default()).unwrap();
    let human = sift::output::scan_human(&report);
    assert!(
        !human.contains('\u{1b}'),
        "human scan output must never contain ANSI escapes"
    );
    let ev = sift::parsers::parse_plain_line("2026-01-15T10:00:00Z ERROR boom", "a.log", 1);
    let html = sift::output::bundle_html(&report);
    assert!(!html.contains('\u{1b}'));
    assert!(ev.message.contains("boom"));
}

#[test]
fn bundle_bytes_are_reproducible() {
    use sha2::{Digest, Sha256};
    use std::sync::Arc;
    let dir = tempfile::tempdir().unwrap();
    sample_dir(dir.path());
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    let redactor = Arc::new(sift::Redactor::builtin().unwrap());
    let hash_tree = |root: &Path| -> Vec<(String, String)> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(root).unwrap() {
            let p = entry.unwrap().path();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let data = std::fs::read(&p).unwrap();
            out.push((
                name,
                Sha256::digest(&data)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect(),
            ));
        }
        out.sort();
        out
    };
    let mut trees = Vec::new();
    for _ in 0..2 {
        // Output must live outside the input tree: sibling tempdir.
        let holder = tempfile::tempdir().unwrap();
        let outdir = holder.path().join("bundle");
        let report = sift::export::create_bundle(
            &[dir.path().display().to_string()],
            &inputs,
            &sift::export::BundleOptions {
                scan: ScanOptions::default(),
                output: outdir.clone(),
                force: false,
                event_limit: 100,
            },
            &redactor,
        )
        .unwrap();
        assert_eq!(report.events_included, 2);
        trees.push(hash_tree(&outdir));
        drop(holder);
    }
    assert_eq!(
        trees[0], trees[1],
        "bundles from identical inputs must be byte-identical"
    );
}

#[test]
fn crafted_manifest_traversal_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("manifest.json"),
        "{\"format_version\":1,\"files\":[{\"path\":\"../evil.txt\",\"sha256\":\"00\",\"bytes\":1}]}",
    )
    .unwrap();
    let problems = sift::export::verify_bundle(dir.path()).unwrap();
    assert!(
        problems.iter().any(|p| p.contains("unsafe")),
        "expected unsafe-entry problem, got {problems:?}"
    );
}

#[test]
fn pathological_custom_regex_stays_linear() {
    // (a+)+$ is catastrophic for backtracking engines; the regex crate
    // is linear-time automata, so this must simply complete.
    let yaml = "patterns:\n  - name: nested\n    regex: \"(a+)+$\"\n    replacement: \"[X]\"\n";
    let r = sift::Redactor::from_yaml_str(yaml).unwrap();
    let input = format!("{}b", "a".repeat(200_000));
    let (out, _) = r.redact_text(&input);
    assert_eq!(out.len(), input.len()); // no match at the trailing b; unchanged
    let (out2, c) = r.redact_text(&"a".repeat(200_000));
    assert!(c >= 1 && out2.len() < 200_000);
}

#[test]
fn duplicate_json_keys_last_wins_documented() {
    let ev = sift::parsers::parse_json_line(
        "{\"level\":\"info\",\"level\":\"error\",\"message\":\"x\"}",
        "f.jsonl",
        1,
    )
    .unwrap();
    assert_eq!(ev.severity, sift::Severity::Error);
}

#[test]
fn high_cardinality_aggregation_stays_bounded() {
    // 200k records, every service/host/trace/request distinct,
    // cap = 1000: distributions and id sets must stay <= cap(+other),
    // counts fold into __other__, overflow is flagged, nothing lost.
    let mut agg = Aggregator::new(1000, 300, 5);
    let n = 1_000_000u64;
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
