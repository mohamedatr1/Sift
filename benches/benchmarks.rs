//! Criterion benchmarks: parsers, filtering, redaction, and end-to-end
//! scans (sequential vs parallel) over a generated deterministic dataset.
//!
//! Run: cargo bench
//! The scan dataset is generated once per benchmark process under the
//! system temp dir (200k JSONL records across 4 files) and removed after.

use criterion::{BatchSize, Criterion, Throughput};
use sift::event::{LogEvent, Severity, SourceFormat};
use sift::filter::Filter;
use sift::parsers::{parse_json_line, parse_logfmt_line, parse_plain_line};
use sift::pipeline::{ScanOptions, discover_inputs, scan_inputs};
use sift::redaction::Redactor;
use std::hint::black_box;
use std::io::Write;
use std::path::{Path, PathBuf};

const JSON_LINE: &str = "{\"timestamp\":\"2026-01-15T10:00:00Z\",\"level\":\"error\",\"message\":\"connection timeout after 3000 ms\",\"service\":\"payments\",\"host\":\"api-01\",\"trace_id\":\"9f3ab1c2d4e5f607\",\"request_id\":\"req-1a2b3c\",\"error_type\":\"TimeoutError\",\"attempt\":2,\"region\":\"eu-west-1\"}";
const LOGFMT_LINE: &str = "ts=2026-01-15T10:00:00Z level=error msg=\"connection timeout after 3000 ms\" service=payments host=api-01 trace_id=9f3ab1c2d4e5f607 request_id=req-1a2b3c error_type=TimeoutError";
const PLAIN_LINE: &str = "2026-01-15T10:00:00Z ERROR [payments] connection timeout after 3000 ms";
const SECRET_LINE: &str = "login user=bob password=hunter2-test Authorization: Bearer abcdefgh12345678 host=db1 trace=9f3ab1";

fn sample_event(sev: Severity) -> LogEvent {
    let mut ev = LogEvent::new("bench.log", 1, SourceFormat::Jsonl);
    ev.severity = sev;
    ev.message = "connection timeout after 3000 ms".to_string();
    ev.service = Some("payments".to_string());
    ev.host = Some("api-01".to_string());
    ev.trace_id = Some("9f3ab1c2d4e5f607".to_string());
    ev
}

fn bench_parsers(c: &mut Criterion) {
    let mut g = c.benchmark_group("parse");
    g.sample_size(100);
    g.bench_function("jsonl", |b| {
        b.iter(|| black_box(parse_json_line(black_box(JSON_LINE), "b.log", 1).unwrap()))
    });
    g.bench_function("logfmt", |b| {
        b.iter(|| black_box(parse_logfmt_line(black_box(LOGFMT_LINE), "b.log", 1).unwrap()))
    });
    g.bench_function("plain", |b| {
        b.iter(|| black_box(parse_plain_line(black_box(PLAIN_LINE), "b.log", 1)))
    });
    g.finish();
}

fn bench_filter(c: &mut Criterion) {
    let events: Vec<LogEvent> = (0..1024)
        .map(|i| {
            sample_event(if i % 5 == 0 {
                Severity::Error
            } else {
                Severity::Info
            })
        })
        .collect();
    let mut f = Filter {
        min_level: Some(Severity::Error),
        ..Default::default()
    };
    f.services.insert("payments".to_string());
    c.bench_function("filter_matches_1024", |b| {
        b.iter_batched(
            || events.clone(),
            |evs| {
                let n = evs.iter().filter(|e| f.matches(e)).count();
                black_box(n)
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_redact(c: &mut Criterion) {
    let r = Redactor::builtin().unwrap();
    c.bench_function("redact_text_with_secret", |b| {
        b.iter(|| black_box(r.redact_text(black_box(SECRET_LINE))))
    });
}

fn generate_dataset(dir: &Path) -> u64 {
    std::fs::create_dir_all(dir).unwrap();
    let mut total_bytes = 0u64;
    for f in 0..4u32 {
        let p = dir.join(format!("file-{f}.jsonl"));
        let mut w = std::io::BufWriter::new(std::fs::File::create(&p).unwrap());
        for i in 0..50_000u64 {
            let line = if i % 5 == 0 {
                format!(
                    "{{\"timestamp\":\"2026-01-15T10:{:02}:{:02}Z\",\"level\":\"error\",\"message\":\"connection timeout after {} ms\",\"service\":\"payments\",\"host\":\"api-01\",\"trace_id\":\"{:016x}\",\"request_id\":\"req-{:08x}\"}}",
                    (i / 60) % 60,
                    i % 60,
                    1000 + (i % 7) * 500,
                    i.wrapping_mul(0x9e3779b97f4a7c15),
                    i as u32
                )
            } else {
                format!(
                    "{{\"timestamp\":\"2026-01-15T10:{:02}:{:02}Z\",\"level\":\"info\",\"message\":\"request completed\",\"service\":\"api\",\"host\":\"api-01\",\"trace_id\":\"{:016x}\",\"request_id\":\"req-{:08x}\"}}",
                    (i / 60) % 60,
                    i % 60,
                    i.wrapping_mul(0x2545f4914f6cdd1d),
                    i as u32
                )
            };
            total_bytes += (line.len() + 1) as u64;
            writeln!(w, "{line}").unwrap();
        }
        w.flush().unwrap();
    }
    total_bytes
}

fn bench_scan(c: &mut Criterion) {
    let dir: PathBuf = std::env::temp_dir().join(format!("sift-bench-{}", std::process::id()));
    let bytes = generate_dataset(&dir);
    let (inputs, _) = discover_inputs(&[dir.display().to_string()], false).unwrap();
    let mut g = c.benchmark_group("scan_200k_jsonl");
    g.throughput(Throughput::Bytes(bytes));
    g.sample_size(10);
    g.bench_function("sequential", |b| {
        b.iter(|| {
            black_box(
                scan_inputs(
                    &inputs,
                    &ScanOptions {
                        jobs: 1,
                        ..Default::default()
                    },
                )
                .unwrap(),
            )
        })
    });
    g.bench_function("parallel_default", |b| {
        b.iter(|| black_box(scan_inputs(&inputs, &ScanOptions::default()).unwrap()))
    });
    g.finish();
    let _ = std::fs::remove_dir_all(&dir);
}

fn bench_all(c: &mut Criterion) {
    bench_parsers(c);
    bench_filter(c);
    bench_redact(c);
    bench_scan(c);
}

criterion::criterion_group!(benches, bench_all);
criterion::criterion_main!(benches);
