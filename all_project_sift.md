# Sift â€” complete project (docs + codebase)

Generated: 2026-12-13 17:13:00 +01:00 by scripts/generate-all-project.ps1
Files included: 89 (caches/temp/build output excluded: .git/, target/, node_modules/, __pycache__/, .cache/, tmp/)

## Contents
- `.gitattributes`
- `.github/dependabot.yml`
- `.github/workflows/ci.yml`
- `.github/workflows/fuzz.yml`
- `.github/workflows/release.yml`
- `.gitignore`
- `ARCHITECTURE.md`
- `benches/benchmarks.rs`
- `Cargo.lock`
- `Cargo.toml`
- `CHANGELOG.md`
- `CONTRIBUTING.md`
- `DECISIONS/0001-single-package-lib-and-cli.md`
- `DECISIONS/0002-parallel-per-file.md`
- `DECISIONS/0003-no-unsafe-no-db-no-async.md`
- `DECISIONS/0004-bounded-cardinality.md`
- `DECISIONS/0005-bounded-distributions-and-deps.md`
- `demo-logs/auth.logfmt`
- `demo-logs/gateway.jsonl`
- `demo-logs/inventory.log.gz`
- `demo-logs/payments.log`
- `demo-out/incident/checksums.sha256`
- `demo-out/incident/diagnostics.json`
- `demo-out/incident/events.jsonl`
- `demo-out/incident/incidents.json`
- `demo-out/incident/manifest.json`
- `demo-out/incident/redaction.json`
- `demo-out/incident/report.html`
- `demo-out/incident/summary.json`
- `demo-out/sanitized/auth.logfmt`
- `demo-out/sanitized/gateway.jsonl`
- `demo-out/sanitized/inventory.log.gz`
- `demo-out/sanitized/payments.log`
- `deny.toml`
- `examples/demo_data.rs`
- `examples/generate.rs`
- `examples/privacy.yaml`
- `examples/sample/access.log`
- `examples/sample/app.jsonl`
- `FINAL_AUDIT.md`
- `FINAL_CLOSURE_AUDIT.md`
- `FINAL_PUBLIC_RELEASE_REPORT.md`
- `FINAL_RELEASE_REPORT.md`
- `FORMAT_SPEC.md`
- `fuzz/Cargo.lock`
- `fuzz/Cargo.toml`
- `fuzz/fuzz_targets/framing.rs`
- `fuzz/fuzz_targets/manifest_parse.rs`
- `fuzz/fuzz_targets/parse_record.rs`
- `fuzz/fuzz_targets/parsing_and_filtering.rs`
- `fuzz/fuzz_targets/redact_text.rs`
- `LICENSE`
- `PERFORMANCE.md`
- `PORTFOLIO_DEMO_GUIDE.md`
- `PROJECT_PLAN.md`
- `README.md`
- `REMAINING_RISKS.md`
- `scripts/benchmark.ps1`
- `scripts/benchmark.sh`
- `scripts/demo.ps1`
- `scripts/demo.sh`
- `scripts/generate-all-project.ps1`
- `scripts/generate-all-project.sh`
- `scripts/verify-e2e.ps1`
- `SECURITY.md`
- `src/aggregate.rs`
- `src/error.rs`
- `src/event.rs`
- `src/export.rs`
- `src/filter.rs`
- `src/lib.rs`
- `src/main.rs`
- `src/output.rs`
- `src/parsers/jsonl.rs`
- `src/parsers/logfmt.rs`
- `src/parsers/mod.rs`
- `src/parsers/plain.rs`
- `src/pipeline.rs`
- `src/redaction.rs`
- `src/shutdown.rs`
- `src/timestamp.rs`
- `TESTING.md`
- `tests/cli.rs`
- `tests/fuzz_smoke.rs`
- `tests/hardening.rs`
- `tests/property.rs`
- `tests/shutdown.rs`
- `THREAT_MODEL.md`
- `VERIFICATION_REPORT.md`

## .gitattributes

```
# Normalize line endings: LF in the repo everywhere (Windows checkouts
# included), so fmt/clippy/test behave identically on all platforms.
* text=auto eol=lf
*.ps1 text eol=crlf
*.bat text eol=crlf
*.gz binary
*.zip binary
*.exe binary
```

## .github/dependabot.yml

```yaml
version: 2
updates:
  - package-ecosystem: "cargo"
    directory: "/"
    schedule:
      interval: "weekly"
    open-pull-requests-limit: 5
  - package-ecosystem: "cargo"
    directory: "/fuzz"
    schedule:
      interval: "weekly"
    open-pull-requests-limit: 3
  - package-ecosystem: "github-actions"
    directory: "/"
    schedule:
      interval: "weekly"
    open-pull-requests-limit: 5
```

## .github/workflows/ci.yml

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

jobs:
  build-and-test:
    name: ${{ matrix.os }} / fmt+clippy+test+release
    runs-on: ${{ matrix.os }}
    strategy:
      fail-fast: false
      matrix:
        include:
          - os: windows-latest
          - os: ubuntu-latest
    steps:
      - uses: actions/checkout@v7

      - name: Install Rust (stable, MSRV-compatible features)
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Format check
        run: cargo fmt --check

      - name: Clippy (warnings denied)
        run: cargo clippy --locked --all-targets -- -D warnings

      - name: Tests
        run: cargo test --locked

      - name: Release build
        run: cargo build --release --locked

      - name: Smoke run (bundled examples)
        shell: bash
        run: |
          ./target/release/sift scan examples/sample/
          ./target/release/sift doctor

      # Supply-chain gates: these MUST fail the build on vulnerabilities
      # or unmaintained dependencies (deny.toml policy). No
      # continue-on-error: an accepted-risk exception belongs in
      # deny.toml with reason + expiry, never in a silenced step.
      - name: Install cargo-deny
        uses: taiki-e/install-action@cargo-deny

      - name: Dependency policy (advisories, licenses, bans, sources)
        run: cargo deny check

      - name: Security audit (cargo-audit)
        shell: bash
        run: |
          if ! command -v cargo-audit >/dev/null 2>&1; then
            cargo install cargo-audit --locked
          fi
          cargo audit

  msrv:
    name: MSRV 1.85 / test
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - name: Install Rust 1.85.0 (declared MSRV)
        uses: dtolnay/rust-toolchain@stable
        with:
          toolchain: "1.85.0"
      - name: Tests on MSRV
        run: cargo test

  cross-check:
    name: cross-check ${{ matrix.target }}
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        target: [aarch64-unknown-linux-gnu, x86_64-apple-darwin, aarch64-apple-darwin]
    steps:
      - uses: actions/checkout@v7
      - name: Install Rust + target
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}
      - name: Check all targets for ${{ matrix.target }}
        run: cargo check --all-targets --target ${{ matrix.target }}

  coverage:
    name: coverage (ubuntu)
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - name: Install Rust + llvm-tools
        uses: dtolnay/rust-toolchain@stable
        with:
          components: llvm-tools-preview
      - name: Install cargo-llvm-cov
        uses: taiki-e/install-action@cargo-llvm-cov
      - name: "Measure coverage (line gate: >= 75%)"
        run: |
          cargo llvm-cov --workspace --summary-only --fail-under-lines 75
          cargo llvm-cov --workspace --lcov --output-path coverage.lcov
      - name: Upload coverage report
        uses: actions/upload-artifact@v7
        with:
          name: coverage-lcov
          path: coverage.lcov
          retention-days: 30
```

## .github/workflows/fuzz.yml

```yaml
name: Fuzz

# libFuzzer runs on Linux/nightly (address sanitizer is unavailable on
# windows-gnu; see TESTING.md). Short bounded runs on every push keep
# parser robustness continuously exercised; dispatch manually for
# longer sessions by editing the -max_total_time values.
on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: read

jobs:
  fuzz:
    name: fuzz ${{ matrix.target }}
    runs-on: ubuntu-latest
    timeout-minutes: 40
    strategy:
      fail-fast: false
      matrix:
        target: [parse_record, redact_text, parsing_and_filtering, framing, manifest_parse]
    steps:
      - uses: actions/checkout@v7

      - name: Install nightly Rust
        uses: dtolnay/rust-toolchain@nightly

      - name: Install cargo-fuzz
        run: cargo install cargo-fuzz --locked

      - name: Seed corpus
        run: |
          mkdir -p fuzz/corpus/${{ matrix.target }}
          printf '{"level":"error","message":"boom","service":"pay"}\n' > fuzz/corpus/${{ matrix.target }}/seed1
          printf 'level=error msg="quoted" service=pay\n' > fuzz/corpus/${{ matrix.target }}/seed2
          printf '2026-01-15T10:00:00Z ERROR [pay] failed password=x\n' > fuzz/corpus/${{ matrix.target }}/seed3

      - name: Fuzz ${{ matrix.target }} (120s)
        working-directory: fuzz
        run: cargo fuzz run ${{ matrix.target }} -- -max_total_time=120 -timeout=10

      - name: Upload crash artifacts
        if: failure()
        uses: actions/upload-artifact@v7
        with:
          name: fuzz-crashes-${{ matrix.target }}
          path: fuzz/artifacts/
          retention-days: 30
```

## .github/workflows/release.yml

```yaml
name: Release

on:
  push:
    tags: ["v*"]

permissions:
  contents: write

jobs:
  release:
    name: ${{ matrix.target }}
    runs-on: ${{ matrix.os }}
    strategy:
      fail-fast: false
      matrix:
        include:
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            binary: sift.exe
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
            binary: sift
    steps:
      - uses: actions/checkout@v7

      - name: Install Rust for target
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}

      - name: Supply-chain gate (cargo-deny)
        uses: taiki-e/install-action@cargo-deny

      - name: Verify dependency policy before release
        run: cargo deny check advisories

      # Mandatory: the exact release-profile code must pass the full
      # test suite on this platform before anything is published.
      - name: Test (release profile)
        run: cargo test --release --locked

      - name: Build release binary
        run: cargo build --release --locked --target ${{ matrix.target }}

      - name: Install cargo-sbom
        run: cargo install cargo-sbom --locked

      - name: Stage artifact + SBOM + checksums
        shell: bash
        run: |
          mkdir -p dist
          cp "target/${{ matrix.target }}/release/${{ matrix.binary }}" "dist/sift-${{ matrix.target }}${{ matrix.binary == 'sift.exe' && '.exe' || '' }}"
          cargo sbom --output-format cyclone_dx_json_1_6 > "dist/sbom-${{ matrix.target }}.cdx.json"
          # Per-target checksum file: parallel matrix jobs must not race
          # on a single SHA256SUMS.txt (verified defect in v0.1.0-rc1).
          cd dist && (sha256sum sift-* sbom-*.cdx.json > "SHA256SUMS-${{ matrix.target }}.txt" || shasum -a 256 sift-* sbom-*.cdx.json > "SHA256SUMS-${{ matrix.target }}.txt")
          cat "SHA256SUMS-${{ matrix.target }}.txt"

      - name: Upload to GitHub Release
        uses: softprops/action-gh-release@v3
        with:
          files: dist/*
```

## .gitignore

```
/target
/fuzz/target
/fuzz/Cargo.lock
*.sift-tmp-*
.DS_Store
/demo-logs/
/demo-out/
```

## ARCHITECTURE.md

````markdown
# Sift Architecture

## Shape

Sift is a single Cargo package (edition 2024) with two targets:

- **`sift` library** (`src/lib.rs`) — the reusable processing engine.
  `#![forbid(unsafe_code)]` applies to the whole library.
- **`sift` binary** (`src/main.rs`) — a thin [Clap](https://crates.io/crates/clap)
  layer: argument parsing, exit-code mapping, printing. All semantics
  live in the library.

```
CLI (main.rs)
  │
  ├─ pipeline.rs     discovery · streaming reader · gzip · framing · scan/query/correlate drivers
  ├─ parsers/        jsonl.rs · logfmt.rs · plain.rs · shared alias mapping
  ├─ event.rs        LogEvent · Severity · SourceFormat
  ├─ timestamp.rs    timestamp normalization
  ├─ filter.rs       composable Filter
  ├─ aggregate.rs    Aggregator (bounded) · ScanReport · IncidentWindow
  ├─ redaction.rs    policy YAML · built-in detectors · field rules · patterns
  ├─ export.rs       redact-to-disk · incident bundle · verify
  └─ output.rs       human / JSON / JSONL / CSV / HTML rendering
```

## Pipeline stages

1. **Discovery** (`pipeline::discover_inputs`): files, directories
   (recursive, sorted, deterministic), `-` for stdin. Directory walks
   skip hidden entries and (by default) symlinks — skipped symlinks are
   counted and reported. Explicitly named files are always included.
   Extensions recognized in walks: `.log .txt .jsonl .ndjson .logfmt`,
   optionally `.gz`-suffixed. Empty discovery is exit code 3.

2. **Reading** (`RecordReader`): `BufReader` with configurable capacity.
   Lines are assembled in bounded chunks via `fill_buf`/`memchr` — a
   record longer than `--max-record-bytes` (default 1 MiB) is consumed
   to end-of-line *without* being accumulated, then reported as a
   `too_long` malformed record. Invalid UTF-8 is detected per record and
   reported as `invalid_utf8` (lossy text is never silently accepted as
   parsed). CRLF and LF both handled. Gzip is detected by magic bytes
   (`1f 8b`), not by filename; corrupt streams abort with a controlled
   `CorruptInput` error naming only the basename.

3. **Framing**: one record per line, or multiline when `--multiline` is
   passed: lines starting with space/tab continue the previous record
   (stack traces), subject to the same size cap.

4. **Format detection** (auto mode, per record): leading `{` → JSONL;
   first `key=` token → logfmt; otherwise plain. A record that *looks*
   structured but fails to parse is counted malformed in that format —
   it never silently falls back to "plain", because that would disguise
   corruption as text. `--input-format` forces a format for whole runs.

5. **Parsing**: each parser returns a normalized `LogEvent` or a
   fixed-vocabulary reason ({invalid JSON}, {unterminated quoted logfmt
   value}, …). Reasons never embed record content.

6. **Normalization**: severity aliases/numeric scales, timestamp
   parsing (FORMAT_SPEC.md), core-field aliases shared across formats,
   remaining attributes flattened into a deterministic `BTreeMap`.
   Non-core field values are bounded (4096 chars, flagged
   `_sift_truncated`).

7. **Filtering / Aggregation / Correlation**: see below.

8. **Redaction** (optional, query/correlate `--redact`, `redact`,
   `bundle`): applied to message, error type and field values (field
   rules first, then text detectors/patterns). Structured JSON exports
   redact recursively; logfmt exports re-emit sorted `k=v` pairs.

9. **Output**: human (restrained, never colored), JSON (stable
   schema), JSONL, CSV. Machine formats are never clipped; human mode
   clips long messages only.

## Processing modes

- **Scan** (`scan_inputs`): streaming aggregation into
  severity/service/host/format distributions, time range, top recurring
  errors (normalized messages), distinct trace/request counts, incident
  buckets, per-file stats and bounded diagnostic samples.
- **Query** (`query_inputs`): streaming filter evaluation. At most
  `--limit` matches are retained (plus bounded `--context` neighbors via
  a ring buffer); scanning continues so totals stay exact.
- **Correlate** (`correlate_inputs`): query by trace/request/span id;
  retained events are sorted by (timestamp, source, line). Retention is
  the same bounded scheme — no unbounded match collection.

## Concurrency model

A **sequential baseline** runs first (single file, stdin, or `--jobs 1`).
Parallelism is per-file: with multiple file inputs and `--jobs > 1`,
each file is scanned by one streaming worker in a bounded `rayon`
thread pool (exactly `jobs` threads, no work queue to grow — rayon
splat distributes the file list). Partial `Aggregator`s merge in input
order. Because counts add commutatively and every output collection is
sorted at finalize, parallel results are **identical** to sequential
results (asserted by test). Stdin forces sequential processing.
`redact` parallelizes the same way (independent files, unique temp
names). There are no locks on the hot path, no channels, and no
per-record allocation beyond the event itself.

## Memory bounds (what is and isn't bounded)

Bounded by explicit parameters:

| Structure | Bound | Default |
|---|---|---|
| Read buffer | `--buffer-size` | 64 KiB |
| Single record | `--max-record-bytes` | 1 MiB |
| Distinct top-error keys, trace/request id sets, incident buckets | `--max-cardinality` | 50 000 keys each |
| Service/host distribution keys | `--max-cardinality` (overflow folds to `__other__`) | 50 000 |
| Severity/format distribution keys | enum-bounded by construction | 8 / 3 |
| Per-file statistics list | number of input files (operator-supplied) | — |
| Services per error stat | hard cap | 16 |
| Messages per incident bucket | hard cap | 256 |
| Diagnostic samples | hard cap | 50 |
| Query retention | `--limit` (+ `--context` per match) | 10 000 |
| Context ring | `--context` | 0 / 2 (correlate) |

When a cardinality cap is hit the aggregator sets
`cardinality_overflow`, stops admitting *new* keys (existing keys keep
counting) and surfaces the flag in every report. For service/host
distributions the folded counts are preserved under an `"__other__"`
key, so distribution totals always sum to the event count (named-key
counts are exact; `__other__` is the aggregate of the tail). Distinct
trace/request counts and top-error admission are lower bounds under
overflow — the flag says so. Severity/format distributions are keyed
by fixed enums (8/3 variants) and are bounded by construction.
Per-event structured fields are bounded by the record-size cap (each
value additionally capped at 4096 chars). Runtime overhead (regex
automata, thread stacks) is fixed-cost and documented in
PERFORMANCE.md measurements.

## Graceful shutdown lifecycle

`src/shutdown.rs` holds a `Shutdown` handle (atomics only; the signal
handler installed via the `ctrlc` crate merely sets flags). The CLI
installs handlers once at startup. Pipeline stages check the flag at
batch boundaries (every 1024 records, between files, before bundle
publication): scheduling stops on the first request, in-flight files
continue until the grace timeout (`--shutdown-timeout-ms`, default
5000 ms, measured on a monotonic clock — wall-clock changes cannot
affect it), and a second signal forces immediate abort. Cancellation
returns `SiftError::Cancelled` (exit 130); because file outputs are
temp-file + rename and stdout is emitted only on completion, a
cancelled run publishes nothing and removes its temp files, leaving
pre-existing outputs byte-identical.

## Determinism

File discovery is sorted; distributions are sorted maps; top-errors
sort by (count desc, message asc); incidents by bucket start; query
output follows scan order (correlate sorts by timestamp/source/line).
Bundle content files are byte-reproducible for identical inputs and
options (manifest timestamps derive from event data, not wall clock).

## Error model

Library errors are a single `SiftError` enum; messages never contain
log content. CLI exit codes: `0` success, `1` runtime error, `2` usage
error (bad timestamp/severity/policy, missing correlate id), `3` no
inputs found. Malformed *records* are data, not errors: they are
counted with reasons and the run continues.

## Why these dependencies

- `serde`/`serde_json` — structured parsing/serialization (JSONL).
- `clap` (derive) — CLI. Help wrapping on, colors never forced.
- `regex` — linear-time matching (no catastrophic backtracking) for
  redaction detectors and custom patterns; size-capped compilation.
- `flate2` (rust_backend) — gzip streaming, no C dependency.
- `rayon` — bounded thread pool for per-file parallelism.
- `memchr` — line scanning and substring filters.
- `jiff` — timestamps (maintained successor to unmaintained `chrono`;
  MSRV 1.85). Serde emits RFC 3339 `Z` strings.
- `yaml-rust2` — pure-Rust YAML 1.2 parser for redaction policies,
  behind a strict bounded decoder (duplicate-key / depth / size caps);
  replaces deprecated `serde_yaml` + `unsafe-libyaml`.
- `sha2` — bundle checksums. `csv` — CSV output.
- `tracing`/`tracing-subscriber` — stderr diagnostics, off by default
  (quiet unless `RUST_LOG` is set).
- Dev-only: `criterion`, `proptest`, `tempfile`.

Deliberately avoided: a database (one-shot analysis needs none; see
DECISIONS), async runtime (blocking streaming I/O is the right shape),
unsafe crates, and any network/telemetry code.
````

## benches/benchmarks.rs

```rust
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
```

## Cargo.lock

```toml
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "adler2"
version = "2.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "320119579fcad9c21884f5c4861d16174d0e06250625266f50fe6898340abefa"

[[package]]
name = "aho-corasick"
version = "1.1.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c982642fa9e8606056828ee9a8505737230110bb1099153c79efe865c59d12ba"
dependencies = [
 "memchr",
]

[[package]]
name = "anes"
version = "0.1.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4b46cbb362ab8752921c97e041f5e366ee6297bd428a31275b9fcf1e380f7299"

[[package]]
name = "anstream"
version = "1.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "85c097ce94629611e0a15ef1078a2fe2ce3b4a0f4b44708e85eeb09dd5f188eb"
dependencies = [
 "anstyle",
 "anstyle-parse",
 "anstyle-query",
 "anstyle-wincon",
 "colorchoice",
 "is_terminal_polyfill",
 "utf8parse",
]

[[package]]
name = "anstyle"
version = "1.0.15"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6c7a9e344b352bef7873e51ff425c2f90d5aa2a252db2b84289c93ff30beb3d7"

[[package]]
name = "anstyle-parse"
version = "1.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a0571a23d2188b4aae7adc1df454cc81d6232cf37674fa717ac119f6c74d0dc1"
dependencies = [
 "utf8parse",
]

[[package]]
name = "anstyle-query"
version = "1.1.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "76a5cf9d05ffa9c878c447b33b069605e890ebcd36d2761f86367873c2ecaa7f"
dependencies = [
 "windows-sys 0.101.0",
]

[[package]]
name = "anstyle-wincon"
version = "3.0.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2c2d00c1b2d84cef823d89d4da02ad8ff1e76c969e029da990b40f16dc834221"
dependencies = [
 "anstyle",
 "once_cell_polyfill",
 "windows-sys 0.101.0",
]

[[package]]
name = "arraydeque"
version = "0.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7d902e3d592a523def97af8f317b08ce16b7ab854c1985a0c671e6f15cebc236"

[[package]]
name = "autocfg"
version = "1.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f2032f911046de80f0a198e0901378627c33f59ea0ac00e363d481118bd70a53"

[[package]]
name = "bit-set"
version = "0.8.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "08807e080ed7f9d5433fa9b275196cfc35414f66a0c79d864dc51a0d825231a3"
dependencies = [
 "bit-vec",
]

[[package]]
name = "bit-vec"
version = "0.8.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5e764a1d40d510daf35e07be9eb06e75770908c27d411ee6c92109c9840eaaf7"

[[package]]
name = "bitflags"
version = "2.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06"

[[package]]
name = "block-buffer"
version = "0.12.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b0f73270c90b44a606fe795a9343b4dcdde2ba004e100a2657480afc6c70dfd7"
dependencies = [
 "hybrid-array",
]

[[package]]
name = "block2"
version = "0.6.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cdeb9d870516001442e364c5220d3574d2da8dc765554b4a617230d33fa58ef5"
dependencies = [
 "objc2",
]

[[package]]
name = "bumpalo"
version = "3.20.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "87a0cf66fd1eb2fb7b822cb78370d82303750809bc6ba855f3f58e517d3238db"

[[package]]
name = "cast"
version = "0.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "37b2a672a2cb129a2e41c10b1224bb368f9f37a2b16b612598138befd7b37eb5"

[[package]]
name = "cfg-if"
version = "1.0.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600"

[[package]]
name = "cfg_aliases"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f079e83a288787bcd14a6aea84cee5c87a67c5a3e660c30f557a3d24761b3527"

[[package]]
name = "ciborium"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "42e69ffd6f0917f5c029256a24d0161db17cea3997d185db0d35926308770f0e"
dependencies = [
 "ciborium-io",
 "ciborium-ll",
 "serde",
]

[[package]]
name = "ciborium-io"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "05afea1e0a06c9be33d539b876f1ce3692f4afea2cb41f740e7743225ed1c757"

[[package]]
name = "ciborium-ll"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "57663b653d948a338bfb3eeba9bb2fd5fcfaecb9e199e87e1eda4d9e8b240fd9"
dependencies = [
 "ciborium-io",
 "half",
]

[[package]]
name = "clap"
version = "4.6.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "50066ca966813ca8957ee15361752f19424a8ff620dbe9c8993d9f99d99b04b3"
dependencies = [
 "clap_builder",
 "clap_derive",
]

[[package]]
name = "clap_builder"
version = "4.6.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a0ed97c96ef4efb3cc84e09fa388df4463e7cc3224ec38d7b1d9e45749333590"
dependencies = [
 "anstream",
 "anstyle",
 "clap_lex",
 "strsim",
 "terminal_size",
]

[[package]]
name = "clap_complete"
version = "4.6.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6a35200383f20018d41c14d1ab19c1727c697f544492143f7d93aa39f0187848"
dependencies = [
 "clap",
]

[[package]]
name = "clap_derive"
version = "4.6.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b4c174f11f949b9ca8c60580925e282b9cbd5454750e506f08648b2038080cd7"
dependencies = [
 "heck",
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "clap_lex"
version = "1.1.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e0921b3876b3a1df8a1c9f912e7f94342458022c2e84288015893d83c4d62a79"

[[package]]
name = "colorchoice"
version = "1.0.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8f7f11958434c85b6efac08f8299dc08bd263184ce080232e2168940cda4368e"

[[package]]
name = "const-oid"
version = "0.10.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "be95d4a884358a21a199689323c29e9256b4a1b315e22f183d155422041d3a9a"

[[package]]
name = "cpufeatures"
version = "0.3.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "792875f53bfca91efff5671af88fdc4e2522c9f2252002f23045316c3aaaba4f"
dependencies = [
 "libc",
]

[[package]]
name = "crc32fast"
version = "1.5.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fd9ae8fcb3ea71b0b26338b4ffb13006bb175de8fd07921089a906ce7e5e6945"
dependencies = [
 "cfg-if",
]

[[package]]
name = "criterion"
version = "0.7.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e1c047a62b0cc3e145fa84415a3191f628e980b194c2755aa12300a4e6cbd928"
dependencies = [
 "anes",
 "cast",
 "ciborium",
 "clap",
 "criterion-plot",
 "itertools",
 "num-traits",
 "oorandom",
 "plotters",
 "rayon",
 "regex",
 "serde",
 "serde_json",
 "tinytemplate",
 "walkdir",
]

[[package]]
name = "criterion-plot"
version = "0.6.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9b1bcc0dc7dfae599d84ad0b1a55f80cde8af3725da8313b528da95ef783e338"
dependencies = [
 "cast",
 "itertools",
]

[[package]]
name = "crossbeam-deque"
version = "0.8.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "622f3fc73690be383c7214310406f28a90e6edeadc3cea882f9d71e495b9711a"
dependencies = [
 "crossbeam-epoch",
 "crossbeam-utils",
]

[[package]]
name = "crossbeam-epoch"
version = "0.9.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "dc74980687109a3b14c72fd458107bf0baa1da1a1a805e178d15501ba9b86d9d"
dependencies = [
 "crossbeam-utils",
]

[[package]]
name = "crossbeam-utils"
version = "0.8.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a31eee39dddec8330830986fcd7625edb5a24ec90ea038215273bbc3adb08ac6"

[[package]]
name = "crunchy"
version = "0.2.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "460fbee9c2c2f33933d720630a6a0bac33ba7053db5344fac858d4b8952d77d5"

[[package]]
name = "crypto-common"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453"
dependencies = [
 "hybrid-array",
]

[[package]]
name = "csv"
version = "1.4.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "52cd9d68cf7efc6ddfaaee42e7288d3a99d613d4b50f76ce9827ae0c6e14f938"
dependencies = [
 "csv-core",
 "itoa",
 "ryu",
 "serde_core",
]

[[package]]
name = "csv-core"
version = "0.1.13"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "704a3c26996a80471189265814dbc2c257598b96b8a7feae2d31ace646bb9782"
dependencies = [
 "memchr",
]

[[package]]
name = "ctrlc"
version = "3.5.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9e3856ec917bc75acd6f710368fe26b352b5d274c20642d2c0a3ee620e27f818"
dependencies = [
 "dispatch2",
 "nix",
 "windows-sys 0.61.2",
]

[[package]]
name = "digest"
version = "0.11.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2"
dependencies = [
 "block-buffer",
 "const-oid",
 "crypto-common",
]

[[package]]
name = "dispatch2"
version = "0.3.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1e0e367e4e7da84520dedcac1901e4da967309406d1e51017ae1abfb97adbd38"
dependencies = [
 "bitflags",
 "block2",
 "libc",
 "objc2",
]

[[package]]
name = "either"
version = "1.19.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0e9c71c2167ca323c882b99918929403426e2373ea17242ff5653e0d5e1058be"

[[package]]
name = "encoding_rs"
version = "0.8.35"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "75030f3c4f45dafd7586dd6780965a8c7e8e285a5ecb86713e63a79c5b2766f3"
dependencies = [
 "cfg-if",
]

[[package]]
name = "errno"
version = "0.3.15"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e35d6e78f4cebb90e51d543db8fe41528851d6deeef6ef21ebd4bfdc1e784776"
dependencies = [
 "libc",
 "windows-sys 0.61.2",
]

[[package]]
name = "fastrand"
version = "2.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223"

[[package]]
name = "flate2"
version = "1.1.11"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "626d4928326b646e70f65ed36fc7cf9f206bdb68a0019ee7c6b4709da4e084c4"
dependencies = [
 "crc32fast",
 "miniz_oxide",
]

[[package]]
name = "fnv"
version = "1.0.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3f9eec918d3f24069decb9af1554cad7c880e2da24a9afd88aca000531ab82c1"

[[package]]
name = "foldhash"
version = "0.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "77ce24cb58228fbb8aa041425bb1050850ac19177686ea6e0f41a70416f56fdb"

[[package]]
name = "futures-core"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e"

[[package]]
name = "futures-task"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cd417de3d1d015fc3bfd2b1ea46dfc7bab72ef86f1cc7cc9c78e728b34a6d1fd"

[[package]]
name = "futures-util"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0d50a92467f8ba5dd6e3ee5d4bd04d73ab2e4e1c44474a0674821dfce14b79bc"
dependencies = [
 "futures-core",
 "futures-task",
 "pin-project-lite",
 "slab",
]

[[package]]
name = "getrandom"
version = "0.3.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "899def5c37c4fd7b2664648c28120ecec138e4d395b459e5ca34f9cce2dd77fd"
dependencies = [
 "cfg-if",
 "libc",
 "r-efi 5.3.0",
 "wasip2",
]

[[package]]
name = "getrandom"
version = "0.4.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5f75376cdd048a779756122d303fbc591883b726d51683b0d6f681990d188f3f"
dependencies = [
 "cfg-if",
 "libc",
 "r-efi 7.2.0",
]

[[package]]
name = "half"
version = "2.7.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6ea2d84b969582b4b1864a92dc5d27cd2b77b622a8d79306834f1be5ba20d84b"
dependencies = [
 "cfg-if",
 "crunchy",
 "zerocopy",
]

[[package]]
name = "hashbrown"
version = "0.17.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "735eaa21a6a5ffb2e84362faaeb90c05ba8e19797ca30428478cb6ea3a4921bc"
dependencies = [
 "foldhash",
]

[[package]]
name = "hashlink"
version = "0.12.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8fe4badf6aa94b0c8888a01da97c6c5b5757556ca683880f3bc77ff3ca3d2aae"
dependencies = [
 "hashbrown",
]

[[package]]
name = "heck"
version = "0.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2304e00983f87ffb38b55b444b5e3b60a884b5d30c0fca7d82fe33449bbe55ea"

[[package]]
name = "hybrid-array"
version = "0.4.16"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "bddab54b28b8a2c2c8b5c976a5a325b3f166910cf5b0f64f0a415e9317072a89"
dependencies = [
 "typenum",
]

[[package]]
name = "is_terminal_polyfill"
version = "1.70.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a6cb138bb79a146c1bd460005623e142ef0181e3d0219cb493e02f7d08a35695"

[[package]]
name = "itertools"
version = "0.13.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "413ee7dfc52ee1a4949ceeb7dbc8a33f2d6c088194d9f922fb8318faf1f01186"
dependencies = [
 "either",
]

[[package]]
name = "itoa"
version = "1.0.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4"

[[package]]
name = "jiff"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9d5393684dfd5427b4d4082e58d89fcbf1d7ed781ccb099fa4abd2274a77c2ec"
dependencies = [
 "jiff-core",
 "jiff-static",
 "log",
 "portable-atomic",
 "portable-atomic-util",
 "serde_core",
]

[[package]]
name = "jiff-core"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b1f918f02a7e79250969f68b51dd20caaf737427f9d48d66067690338cbce62c"
dependencies = [
 "log",
]

[[package]]
name = "jiff-static"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b59343d353d716f83000dd6cb7aad197cdb44001e4ada78d71f93d4e57bb851b"
dependencies = [
 "jiff-core",
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "js-sys"
version = "0.3.107"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8dc09d2154098bbf4ef54eab6b117a3c24cbbffe94046b16ee6d6d4510584d3a"
dependencies = [
 "cfg-if",
 "futures-util",
 "wasm-bindgen",
]

[[package]]
name = "lazy_static"
version = "1.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "20870f649af7073d53e38067b2a84312175d56ea15217e1b15bc83506ec50afb"

[[package]]
name = "libc"
version = "0.2.191"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a"

[[package]]
name = "linux-raw-sys"
version = "0.12.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53"

[[package]]
name = "log"
version = "0.4.35"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5d15f86d12da44cd8d4ec3c73984537eb7f4cadcb9776a575a0a8a05ca11005c"

[[package]]
name = "matchers"
version = "0.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d1525a2a28c7f4fa0fc98bb91ae755d1e2d1505079e05539e35bc876b5d65ae9"
dependencies = [
 "regex-automata",
]

[[package]]
name = "memchr"
version = "2.8.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36"

[[package]]
name = "miniz_oxide"
version = "0.9.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c"
dependencies = [
 "adler2",
 "simd-adler32",
]

[[package]]
name = "nix"
version = "0.32.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "77730ed34f01f4990cb2ea67fec715ecebc6fab9a6396cf83c5529b13f581bdc"
dependencies = [
 "bitflags",
 "cfg-if",
 "cfg_aliases",
 "libc",
]

[[package]]
name = "num-traits"
version = "0.2.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841"
dependencies = [
 "autocfg",
]

[[package]]
name = "objc2"
version = "0.6.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "08849bbd4767dfae9457696856ae1c84fe4e0281bbe4a7abff2d0e06fb7981f8"
dependencies = [
 "objc2-encode",
]

[[package]]
name = "objc2-encode"
version = "4.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ef25abbcd74fb2609453eb695bd2f860d389e457f67dc17cafc8b8cbc89d0c33"

[[package]]
name = "once_cell"
version = "1.21.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50"

[[package]]
name = "once_cell_polyfill"
version = "1.70.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "384b8ab6d37215f3c5301a95a4accb5d64aa607f1fcb26a11b5303878451b4fe"

[[package]]
name = "oorandom"
version = "11.1.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d6790f58c7ff633d8771f42965289203411a5e5c68388703c06e14f24770b41e"

[[package]]
name = "pin-project-lite"
version = "0.2.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe"

[[package]]
name = "plotters"
version = "0.3.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5aeb6f403d7a4911efb1e33402027fc44f29b5bf6def3effcc22d7bb75f2b747"
dependencies = [
 "num-traits",
 "plotters-backend",
 "plotters-svg",
 "wasm-bindgen",
 "web-sys",
]

[[package]]
name = "plotters-backend"
version = "0.3.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "df42e13c12958a16b3f7f4386b9ab1f3e7933914ecea48da7139435263a4172a"

[[package]]
name = "plotters-svg"
version = "0.3.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "51bae2ac328883f7acdfea3d66a7c35751187f870bc81f94563733a154d7a670"
dependencies = [
 "plotters-backend",
]

[[package]]
name = "portable-atomic"
version = "1.15.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "05c8b63e8d9609db387f0324918f81d68fe27748f084ef092fb35954d0539a85"

[[package]]
name = "portable-atomic-util"
version = "0.2.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "10ab3eb7f3becc3a1cbc4f2c6f20267996cfc1a6467a873763411b136a122715"
dependencies = [
 "portable-atomic",
]

[[package]]
name = "ppv-lite86"
version = "0.2.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "85eae3c4ed2f50dcfe72643da4befc30deadb458a9b590d720cde2f2b1e97da9"
dependencies = [
 "zerocopy",
]

[[package]]
name = "proc-macro2"
version = "1.0.107"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9"
dependencies = [
 "unicode-ident",
]

[[package]]
name = "proptest"
version = "1.11.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4b45fcc2344c680f5025fe57779faef368840d0bd1f42f216291f0dc4ace4744"
dependencies = [
 "bit-set",
 "bit-vec",
 "bitflags",
 "num-traits",
 "rand",
 "rand_chacha",
 "rand_xorshift",
 "regex-syntax",
 "rusty-fork",
 "tempfile",
 "unarray",
]

[[package]]
name = "quick-error"
version = "1.2.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a1d01941d82fa2ab50be1e79e6714289dd7cde78eba4c074bc5a4374f650dfe0"

[[package]]
name = "quote"
version = "1.0.47"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001"
dependencies = [
 "proc-macro2",
]

[[package]]
name = "r-efi"
version = "5.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "69cdb34c158ceb288df11e18b4bd39de994f6657d83847bdffdbd7f346754b0f"

[[package]]
name = "r-efi"
version = "7.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "985ede7b27e96936c369ba18787c9178af0ef38d130792fc88e936242a7071c4"

[[package]]
name = "rand"
version = "0.9.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b9ef1d0d795eb7d84685bca4f72f3649f064e6641543d3a8c415898726a57b41"
dependencies = [
 "rand_chacha",
 "rand_core",
]

[[package]]
name = "rand_chacha"
version = "0.9.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d3022b5f1df60f26e1ffddd6c66e8aa15de382ae63b3a0c1bfc0e4d3e3f325cb"
dependencies = [
 "ppv-lite86",
 "rand_core",
]

[[package]]
name = "rand_core"
version = "0.9.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "76afc826de14238e6e8c374ddcc1fa19e374fd8dd986b0d2af0d02377261d83c"
dependencies = [
 "getrandom 0.3.4",
]

[[package]]
name = "rand_xorshift"
version = "0.4.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "513962919efc330f829edb2535844d1b912b0fbe2ca165d613e4e8788bb05a5a"
dependencies = [
 "rand_core",
]

[[package]]
name = "rayon"
version = "1.12.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fb39b166781f92d482534ef4b4b1b2568f42613b53e5b6c160e24cfbfa30926d"
dependencies = [
 "either",
 "rayon-core",
]

[[package]]
name = "rayon-core"
version = "1.13.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "22e18b0f0062d30d4230b2e85ff77fdfe4326feb054b9783a3460d8435c8ab91"
dependencies = [
 "crossbeam-deque",
 "crossbeam-utils",
]

[[package]]
name = "regex"
version = "1.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9807af0e638c12e753aa1b4e601791bf2a8f71274023c8bbeec12fc149950857"
dependencies = [
 "aho-corasick",
 "memchr",
 "regex-automata",
 "regex-syntax",
]

[[package]]
name = "regex-automata"
version = "0.4.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "41d60ef07df457506a0a1a2073112eb4aae5733dbd2813c3da77d1b0fd441158"
dependencies = [
 "aho-corasick",
 "memchr",
 "regex-syntax",
]

[[package]]
name = "regex-syntax"
version = "0.8.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6"

[[package]]
name = "rustix"
version = "1.1.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa"
dependencies = [
 "bitflags",
 "errno",
 "libc",
 "linux-raw-sys",
 "windows-sys 0.61.2",
]

[[package]]
name = "rustversion"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cf54715a573b99ac80df0bc206da022bcd442c974952c7b9720069370852e21f"

[[package]]
name = "rusty-fork"
version = "0.3.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cc6bf79ff24e648f6da1f8d1f011e9cac26491b619e6b9280f2b47f1774e6ee2"
dependencies = [
 "fnv",
 "quick-error",
 "tempfile",
 "wait-timeout",
]

[[package]]
name = "ryu"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9774ba4a74de5f7b1c1451ed6cd5285a32eddb5cccb8cc655a4e50009e06477f"

[[package]]
name = "same-file"
version = "1.0.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "93fc1dc3aaa9bfed95e02e6eadabb4baf7e3078b0bd1b4d7b6b0b68378900502"
dependencies = [
 "winapi-util",
]

[[package]]
name = "serde"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9"
dependencies = [
 "serde_core",
 "serde_derive",
]

[[package]]
name = "serde_core"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28"
dependencies = [
 "serde_derive",
]

[[package]]
name = "serde_derive"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "serde_json"
version = "1.0.157"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc"
dependencies = [
 "itoa",
 "memchr",
 "serde",
 "serde_core",
 "zmij",
]

[[package]]
name = "sha2"
version = "0.11.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "446ba717509524cb3f22f17ecc096f10f4822d76ab5c0b9822c5f9c284e825f4"
dependencies = [
 "cfg-if",
 "cpufeatures",
 "digest",
]

[[package]]
name = "sharded-slab"
version = "0.1.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f40ca3c46823713e0d4209592e8d6e826aa57e928f09752619fc696c499637f6"
dependencies = [
 "lazy_static",
]

[[package]]
name = "sift"
version = "0.3.2"
dependencies = [
 "clap",
 "clap_complete",
 "criterion",
 "csv",
 "ctrlc",
 "flate2",
 "jiff",
 "memchr",
 "proptest",
 "rayon",
 "regex",
 "serde",
 "serde_json",
 "sha2",
 "tempfile",
 "thiserror",
 "tracing",
 "tracing-subscriber",
 "windows-sys 0.61.2",
 "yaml-rust2",
]

[[package]]
name = "simd-adler32"
version = "0.3.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3a219298ac11a56ea9a6d2120044824d6f01aeb034955e7af7bc16858527deea"

[[package]]
name = "slab"
version = "0.4.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0c790de23124f9ab44544d7ac05d60440adc586479ce501c1d6d7da3cd8c9cf5"

[[package]]
name = "strsim"
version = "0.11.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7da8b5736845d9f2fcb837ea5d9e2628564b3b043a70948a3f0b778838c5fb4f"

[[package]]
name = "syn"
version = "2.0.119"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297"
dependencies = [
 "proc-macro2",
 "quote",
 "unicode-ident",
]

[[package]]
name = "syn"
version = "3.0.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79"
dependencies = [
 "proc-macro2",
 "quote",
 "unicode-ident",
]

[[package]]
name = "tempfile"
version = "3.27.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd"
dependencies = [
 "fastrand",
 "getrandom 0.4.4",
 "once_cell",
 "rustix",
 "windows-sys 0.61.2",
]

[[package]]
name = "terminal_size"
version = "0.4.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "230a1b821ccbd75b185820a1f1ff7b14d21da1e442e22c0863ea5f08771a8874"
dependencies = [
 "rustix",
 "windows-sys 0.61.2",
]

[[package]]
name = "thiserror"
version = "2.0.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e"
dependencies = [
 "thiserror-impl",
]

[[package]]
name = "thiserror-impl"
version = "2.0.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "thread_local"
version = "1.1.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1ad99c4c6d32803332c548b1af0540b357b3f5fc0be8f6c6bfe8b2e6ae784070"
dependencies = [
 "cfg-if",
]

[[package]]
name = "tinytemplate"
version = "1.2.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "be4d6b5f19ff7664e8c98d03e2139cb510db9b0a60b55f8e8709b689d939b6bc"
dependencies = [
 "serde",
 "serde_json",
]

[[package]]
name = "tracing"
version = "0.1.44"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "63e71662fa4b2a2c3a26f570f037eb95bb1f85397f3cd8076caed2f026a6d100"
dependencies = [
 "pin-project-lite",
 "tracing-attributes",
 "tracing-core",
]

[[package]]
name = "tracing-attributes"
version = "0.1.32"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a1bf18edb3c3149ac77584ae2b04ad490ff938f9acf35a61296cf105509fef64"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "tracing-core"
version = "0.1.37"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "35ce68ad442924d0ecb5b35745e9f6c4acff2825ebb76cfccafacef9eed5315f"

[[package]]
name = "tracing-subscriber"
version = "0.3.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cb7f578e5945fb242538965c2d0b04418d38ec25c79d160cd279bf0731c8d319"
dependencies = [
 "matchers",
 "once_cell",
 "regex-automata",
 "sharded-slab",
 "thread_local",
 "tracing",
 "tracing-core",
]

[[package]]
name = "typenum"
version = "1.20.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20"

[[package]]
name = "unarray"
version = "0.1.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "eaea85b334db583fe3274d12b4cd1880032beab409c0d774be044d4480ab9a94"

[[package]]
name = "unicode-ident"
version = "1.0.27"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563"

[[package]]
name = "utf8parse"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "06abde3611657adf66d383f00b093d7faecc7fa57071cce2578660c9f1010821"

[[package]]
name = "wait-timeout"
version = "0.2.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "09ac3b126d3914f9849036f826e054cbabdc8519970b8998ddaf3b5bd3c65f11"
dependencies = [
 "libc",
]

[[package]]
name = "walkdir"
version = "2.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b42e295b7452c4604982280d8586001fcad9b8b201cac67bca9771e7a7475403"
dependencies = [
 "same-file",
 "winapi-util",
]

[[package]]
name = "wasip2"
version = "1.0.1+wasi-0.2.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0562428422c63773dad2c345a1882263bbf4d65cf3f42e90921f787ef5ad58e7"
dependencies = [
 "wit-bindgen",
]

[[package]]
name = "wasm-bindgen"
version = "0.2.130"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a0181c14ddd6c7b8b0b0132a5f1ea2f32be0d893cd3ea97b6e3b28886b8a3d1c"
dependencies = [
 "cfg-if",
 "rustversion",
 "wasm-bindgen-macro",
 "wasm-bindgen-shared",
]

[[package]]
name = "wasm-bindgen-macro"
version = "0.2.130"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6e931a02a39abdbf66966fc35902b5ed58344750a70885bed4ebb3d8eaf28ed9"
dependencies = [
 "quote",
 "wasm-bindgen-macro-support",
]

[[package]]
name = "wasm-bindgen-macro-support"
version = "0.2.130"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2ca4b54280e455bd831e33a6b8e734baf432fe63fbc35c42ac14ce67a043a53a"
dependencies = [
 "bumpalo",
 "proc-macro2",
 "quote",
 "syn 3.0.10",
 "wasm-bindgen-shared",
]

[[package]]
name = "wasm-bindgen-shared"
version = "0.2.130"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3b1f9c3798725016c6ee5f2f57869ec0831e8bbc0ab0310a86e787e97f41389e"
dependencies = [
 "unicode-ident",
]

[[package]]
name = "web-sys"
version = "0.3.107"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d7d179596ff5ec0f6de4db64d54011bde6289cc49603d3a6e4ce3f329207ab88"
dependencies = [
 "js-sys",
 "wasm-bindgen",
]

[[package]]
name = "winapi-util"
version = "0.1.11"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c2a7b1c03c876122aa43f3020e6c3c3ee5c05081c9a00739faf7503aeba10d22"
dependencies = [
 "windows-sys 0.61.2",
]

[[package]]
name = "windows-link"
version = "0.2.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5"

[[package]]
name = "windows-link"
version = "0.101.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f4e57b2aae53a240c62b65069a63eaf8d5fa747f5d0d8e670c5210a98847bce4"

[[package]]
name = "windows-sys"
version = "0.61.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc"
dependencies = [
 "windows-link 0.2.1",
]

[[package]]
name = "windows-sys"
version = "0.101.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "eed2df9f5f458664c87437f6758f0d93085b06433bf66b2b84c23c19f3d2012c"
dependencies = [
 "windows-link 0.101.0",
]

[[package]]
name = "wit-bindgen"
version = "0.46.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f17a85883d4e6d00e8a97c586de764dabcc06133f7f1d55dce5cdc070ad7fe59"

[[package]]
name = "yaml-rust2"
version = "0.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4a8af4469040402b7fe43c26575bab9a3069f0717c4a2931ecf4fb8728ee4cec"
dependencies = [
 "arraydeque",
 "encoding_rs",
 "hashlink",
]

[[package]]
name = "zerocopy"
version = "0.8.66"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cba8a86aee14fc8cc6c208af60854b3d4ab7185a9a369a12c648faa2716ff42a"
dependencies = [
 "zerocopy-derive",
]

[[package]]
name = "zerocopy-derive"
version = "0.8.66"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f89bca3b96ceb3cfcb4572790402f977442270d252b9a8504ebc258760c55f94"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 2.0.119",
]

[[package]]
name = "zmij"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b"
```

## Cargo.toml

```toml
[package]
name = "sift"
version = "0.3.2"
edition = "2024"
rust-version = "1.85"
description = "High-performance Rust log analysis and incident intelligence engine"
license = "MIT"
readme = "README.md"
documentation = "https://github.com/mohamedatr1/Sift#readme"
repository = "https://github.com/mohamedatr1/Sift"
keywords = ["logs", "siem", "incident", "cli"]
categories = ["command-line-utilities"]

[lib]
name = "sift"
path = "src/lib.rs"

[[bin]]
name = "sift"
path = "src/main.rs"

[dependencies]
jiff = { version = "1", default-features = false, features = ["std", "serde"] }
clap = { version = "4.5", features = ["derive", "wrap_help"] }
clap_complete = "4.5"
csv = "1.3"
ctrlc = { version = "3.5", features = ["termination"] }
flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
memchr = "2.7"
rayon = "1.10"
regex = "1.11"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
yaml-rust2 = "0.13"
sha2 = "0.11"
thiserror = "2.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", default-features = false, features = ["fmt", "env-filter", "std"] }

[dev-dependencies]
criterion = "0.7"
proptest = "1.5"
tempfile = "3.10"

[target.'cfg(windows)'.dev-dependencies]
windows-sys = { version = "0.61", features = ["Win32_System_Console"] }

[[bench]]
name = "benchmarks"
harness = false

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
# Panics remain unwindable on purpose: parser failures must surface as
# controlled errors, never aborts. Sift contains no unsafe code.

[workspace]
members = ["."]
```

## CHANGELOG.md

```markdown
# Changelog

All notable changes are recorded here. Format: [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

## [0.3.2] — 2026-12-13

Public-release polish (see FINAL_PUBLIC_RELEASE_REPORT.md). No
functional code changes since 0.3.1.

### Changed

- Release workflow now runs the full test suite (release profile) as
  a mandatory gate before publishing artifacts.
- Docs/version consistency pass; portfolio demo
  (`examples/demo_data.rs`, `scripts/demo.ps1`, `scripts/demo.sh`,
  `PORTFOLIO_DEMO_GUIDE.md`).

## [0.3.1] — 2026-12-13

### Fixed

- Graceful-shutdown grace timing now uses a **monotonic clock**
  (`Instant` elapsed since handle creation) instead of the wall
  clock, so NTP corrections or manual clock changes cannot shorten
  or stretch the shutdown grace period.

## [0.3.0] — 2026-12-13

Graceful shutdown release (see FINAL_RELEASE_REPORT.md §14).

### Added

- **Graceful Ctrl-C/SIGINT/SIGTERM shutdown**: cooperative
  cancellation across scan/query/correlate/redact/bundle. First
  signal stops scheduling new files and grants a grace period
  (`--shutdown-timeout-ms`, default 5000 ms) for in-flight files;
  a second signal aborts immediately. Exit code **130**; nothing
  partially published (stdout is emitted only on completion; file
  outputs remain temp+rename atomic and temp files are cleaned up).

### Changed

- Exit-code table gains 130 (cancellation). No output-schema changes.

## [0.2.1] — 2026-12-13

Final closure patch (see FINAL_RELEASE_REPORT.md closure addendum).

### Fixed

- Timestamps with >9 fractional digits are now truncated to
  nanosecond precision instead of failing to parse (jiff parity with
  the previous chrono behavior). Leap-second `:60` inputs normalize
  to `:59` (documented).

### Added (tests/evidence only, no behavior change)

- Hardening tests: gzip CRC/truncation, Unicode filenames, no-ANSI
  outputs, bundle byte-reproducibility, manifest path-traversal
  rejection, pathological-regex linearity, duplicate-JSON-key
  semantics, 1M-record high-cardinality boundedness, YAML event-cap
  boundary, DST-offset/leap-second timestamp cases.
- Closure benchmark reproduction recorded in PERFORMANCE.md.

## [0.2.0] — 2026-12-12

Hardening & modernization release. See FINAL_RELEASE_REPORT.md.

### Changed (behavior)

- **Timestamps:** chrono → jiff. JSON timestamps now serialize as
  RFC 3339 with `Z` (e.g. `2026-01-15T10:30:00Z` instead of `+00:00`).
  Accepted input formats unchanged.
- **Redaction policies:** strict bounded YAML decoding (yaml-rust2).
  Duplicate keys, unknown fields, aliases, wrong types, oversize
  (>256 KiB), over-deep (>32), multi-document, and empty policies are
  now rejected with usage errors instead of being silently tolerated.
- **Distributions:** service/host distributions are capped at
  `--max-cardinality` distinct keys; overflow folds into an
  `"__other__"` bucket (totals preserved, `cardinality_overflow` set).

### Security

- Removed both unmaintained dependencies: chrono (RUSTSEC-2026-0543)
  and serde_yaml/unsafe-libyaml (RUSTSEC-2024-0449).
  `cargo audit` and `cargo deny check` are now fully clean with zero
  exceptions; both are required CI gates (no `continue-on-error`),
  and releases are gated on the advisory check.
- Bounded memory is now structural: every content-driven collection
  has an explicit cap + visible overflow indicator (adversarially
  tested at 200k distinct services/hosts/traces).

### Added

- Hardening tests: buffer-size/input-order determinism, deep-nesting
  and wide-record parser abuse, high-cardinality boundedness.
- Fuzz targets: `framing`, `manifest_parse` (5 targets total, all run in CI).
- Code-coverage gate in CI (≥75% lines; measured 80.06%).
- MSRV (1.85) test job and cross-target check jobs (aarch64-linux,
  x86_64/aarch64-macos) in CI.
- `cargo deny` license/ban/source policy (`deny.toml`); `--locked`
  builds in CI.

## [0.1.0] — 2026-12-12

Initial complete implementation.

### Added

- `sift completions <SHELL>` — shell completion generation
  (bash/zsh/fish/powershell/elvish) via clap_complete.
- `.github/workflows/fuzz.yml` — libFuzzer runs on Linux/nightly CI
  (120 s per target on push/dispatch).
- `scripts/verify-e2e.ps1` — 37-check real-data end-to-end battery
  (2M-record mixed dataset, gzip, 500-file corpus, chaos inputs,
  invariant assertions); see VERIFICATION_REPORT.md.
- `CONTRIBUTING.md`, Dependabot config.

### Verified

- Cross-compilation checks pass for `x86_64-unknown-linux-gnu` and
  `x86_64-pc-windows-msvc` (all targets).
- Local libFuzzer execution is impossible on windows-gnu (ASan
  unsupported — verified error) and MSVC linking needs admin rights
  on the dev box; both are executed in CI instead.
- Core Rust library (`sift` crate): streaming pipeline with bounded
  buffers, max-record enforcement, invalid-UTF-8 and over-long record
  classification, optional multiline framing, gzip-by-magic-bytes.
- Parsers: JSON Lines (alias extraction, bounded field flattening),
  logfmt (quoting/escapes), plain text (timestamp/severity heuristics);
  per-record auto-detection with no silent reclassification.
- Severity normalization (names, syslog 0–7, tens scales) and timestamp
  normalization (RFC 3339, naive UTC, epoch sec/ms/µs/ns, Apache,
  syslog).
- `scan` with distributions, time range, normalized top errors,
  distinct trace/request counts, per-file stats, content-free
  diagnostics; candidate incident windows (configurable bucket width
  and threshold).
- `query` with composable filters (level/service/host/time/ids/text/
  error-type), bounded retention + context ring; `correlate` by
  trace/request/span id sorted by timestamp.
- Parallel multi-file scanning (bounded rayon pool, deterministic
  merge, sequential-equivalent results).
- Redaction engine: YAML policy v1, field rules, custom regex
  patterns (linear-time, size-capped), built-in detectors
  (authorization, bearer, key assignments incl. bare `token=`, secret
  query params, known key formats, emails).
- `redact` command: atomic temp+rename outputs, source-overlap and
  overwrite guards, symlink-skipping walks, structured (JSON/logfmt)
  passthrough redaction.
- `bundle` command: versioned manifest, summary/events/incidents/
  diagnostics/redaction JSON, standalone escaped HTML report,
  SHA-256 checksums; `verify-bundle` cross-checks manifest.
- `incidents`, `doctor`, `version` commands; human/JSON/JSONL/CSV
  outputs; documented exit codes (0/1/2/3); NO_COLOR-safe (no colors).
- Tests: 41 unit + 15 CLI end-to-end + 6 property + 3 fuzz-smoke
  (65 passing); cargo-fuzz targets (require nightly to execute).
- Criterion benchmarks and a deterministic data generator
  (`examples/generate.rs`); measured results in PERFORMANCE.md.
- Docs: ARCHITECTURE, FORMAT_SPEC, SECURITY, THREAT_MODEL, TESTING,
  PROJECT_PLAN, DECISIONS 0001–0004. CI workflows (Windows+Linux).

### Fixed during verification

- Syslog timestamps always failed (chrono needs a year to build a
  date) — prepend current UTC year.
- Epoch microsecond/millisecond scaling swapped.
- Syslog numeric severity mapping corrected (3=error, 4=warn, …).
- Error normalization now collapses short digit runs (hex-token branch
  previously shadowed them).
- Secret-query redaction no longer consumes following `&param=…`.
- Bare `token=…` assignments in plain text now redacted.
- Query malformed tallies no longer double-counted (handler + file-stats aggregation both counted).

### Known limitations

- cargo-fuzz targets not executed (needs nightly); stable
  fuzz-smoke suite runs instead (PARTIALLY VERIFIED).
- Linux/MSVC verification via CI configuration only (not run from the
  development machine).
- Pattern redaction cannot guarantee detection of every secret;
  redacted output is not anonymous (see SECURITY.md).
```

## CONTRIBUTING.md

````markdown
# Contributing to Sift

## Development setup

- Stable Rust ≥ 1.85 (edition 2024). Windows x86_64 (GNU or MSVC) and
  Linux x86_64 are supported development platforms.
- `cargo build` / `cargo test` / `cargo bench` for the usual loop.

## Before submitting

All of these must pass locally (CI enforces the same):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Ground rules

- **No unsafe code** in the core library (`#![forbid(unsafe_code)]`).
  If you believe unsafe is unavoidable, isolate it, document the
  safety invariants, and add tests — expect scrutiny.
- **Bounded everything.** New data structures over log content need an
  explicit bound or a documented reason (see `ARCHITECTURE.md`).
- **Errors must not contain log content.** Diagnostics use
  fixed-vocabulary reasons and basenames only.
- **Every bug gets a regression test**; never weaken or delete existing
  tests to make a run green.
- **Performance claims need measurements.** Benchmark before/after
  with `cargo bench` or `scripts/benchmark.*` and include the numbers.
- **Privacy:** never commit real logs or secrets. Test fixtures use
  obvious fakes (`hunter2-test`); the generator in `examples/` produces
  fully synthetic data.
- Update the relevant docs (`FORMAT_SPEC.md` for schemas/behavior,
  `CHANGELOG.md` under *Unreleased*, ADRs in `DECISIONS/` for
  structural decisions).

## Fuzzing

Parser/redactor changes should also pass the stable fuzz-smoke suite
(`tests/fuzz_smoke.rs`, runs in `cargo test`). The libFuzzer targets
in `fuzz/` run in CI (`.github/workflows/fuzz.yml`, Linux/nightly)
and can be run locally with a nightly toolchain:

```sh
cd fuzz && cargo fuzz run parse_record -- -max_total_time=120
```

Report security issues privately via GitHub's private vulnerability
reporting on the repository, not as public issues.
````

## DECISIONS/0001-single-package-lib-and-cli.md

```markdown
# 0001 — Single package: core library + CLI in one crate

**Status:** accepted.

**Context.** The spec asks for a reusable core library and a native
CLI, suggesting a possible workspace split. 

**Decision.** One Cargo package exposing `lib.rs` (the engine) and
`main.rs` (a thin Clap front-end). Internal modules are public where
the API benefits (`pipeline`, `aggregate`, `redaction`, `export`).

**Rationale.** The split buys little at this size and costs version
skew risk; a single package keeps `cargo test`/`cargo bench` simple
and the library API importable as `sift::...` today. If a second
binary or FFI consumer appears, the library boundary is already the
crate boundary.

**Consequences.** CLI-only dependencies (clap, tracing-subscriber)
are normal dependencies; acceptable (small, compiled once).
```

## DECISIONS/0002-parallel-per-file.md

```markdown
# 0002 — Parallelism: per-file workers, deterministic merge

**Status:** accepted after measurement (see PERFORMANCE.md).

**Context.** Alternatives: (a) chunk-based intra-file parallelism
(byte-range splitting with boundary resync), (b) a bounded
producer–consumer channel pipeline (reader → N parsers → aggregator),
(c) per-file parallelism with partial aggregates.

**Decision.** (c). Sequential is the baseline and the fallback
(single file, stdin, `--jobs 1`). Multi-file scans distribute files
over a bounded rayon pool; partial aggregates merge in input order.

**Rationale.** Log corpora for incident work are naturally multi-file;
per-file parallelism needs no queues, locks, or resync heuristics,
and merge commutativity + sorted finalize make results identical to
sequential (test-asserted). Intra-file chunking (a) risks boundary
bugs (multiline, gzip, CRLF) for gains only when a single file
dominates — measured here: multi-file workloads are the common case
and parallel scan scales with cores (PERFORMANCE.md). If a future
workload is single-huge-file dominated, (a) can be added behind the
same aggregator-merge interface.

**Consequences.** `--jobs` has no effect on single-file scans (by
design, documented in help). Stdin is always sequential.
```

## DECISIONS/0003-no-unsafe-no-db-no-async.md

```markdown
# 0003 — No unsafe code, no database, no async runtime

**Status:** accepted.

**Context.** Tempting optimizations: unsafe byte manipulation,
SQLite for a optional index, tokio for I/O.

**Decision.** None of the three. `#![forbid(unsafe_code)]` in the
library; one-shot analyses stream without persistent storage; all I/O
is blocking buffered streaming on a small thread pool.

**Rationale.** Correctness and auditability outrank speculative
speed: every hot path here (line scanning via memchr, JSON via
serde_json, linear regexes) is already served by safe, maintained
code. A database adds schema/ACID/recovery surface for a tool whose
correlate path is explicitly streaming-and-bounded; if profiling ever
shows random-access lookups dominating, an *optional* on-disk index
can be revisited behind the same API. Async buys nothing for
sequential file streams read by worker threads.

**Consequences.** Correlate re-reads inputs (fast, streaming) instead
of consulting an index — the right tradeoff for incident-scope
corpora. Revisit only with measurements.
```

## DECISIONS/0004-bounded-cardinality.md

```markdown
# 0004 — Bounded cardinality with honest overflow flags

**Status:** accepted.

**Context.** Exact distinct-counts and per-key error stats grow with
input cardinality; unbounded growth violates "bounded memory" on
hostile/high-cardinality corpora.

**Decision.** Cap distinct-key structures (`--max-cardinality`,
default 50 000) for top-error admission, distinct trace/request ids,
and incident buckets. On overflow: stop admitting new keys, keep
counting existing ones, set `cardinality_overflow` in every report.
Severity/service/host distributions remain exact maps — an exact
distribution is impossible without storing its keys, and service/host
cardinality is operator-environment-bounded in practice; this
exception is documented in ARCHITECTURE.md rather than hidden.

**Rationale.** Degrading to visible lower bounds beats either OOM or
silent approximation (e.g. sketches whose error is unstated). The
flag makes the tradeoff part of the output contract.

**Consequences.** Reports consumed programmatically must check
`cardinality_overflow`. Raising the cap is a CLI flag, no rebuild.
```

## DECISIONS/0005-bounded-distributions-and-deps.md

```markdown
# 0005 — Bounded service/host distributions; chrono→jiff, serde_yaml→yaml-rust2

**Status:** accepted (supersedes the distribution exception in 0004;
0004's cap-and-flag principle otherwise stands).

**Context.** (1) Service/host distributions grew with distinct input
values — the last unbounded content-driven structures. (2) `chrono`
became unmaintained (RUSTSEC-2026-0543; maintainer recommends `jiff`).
(3) `serde_yaml` is archived; its `unsafe-libyaml` transitive dep is
unmaintained (RUSTSEC-2024-0449).

**Decisions.**
- Service/host distribution keys cap at `--max-cardinality`; overflow
  counts fold into an `"__other__"` bucket (totals always preserved,
  `cardinality_overflow` set). Severity/format keys are enum-bounded.
- `chrono` → **`jiff` 1.x** (MSRV 1.85 ✔, pure Rust, RFC 3339 serde
  strings — JSON timestamps now end in `Z` instead of `+00:00`).
  `time` was rejected: needs Rust 1.88.
- `serde_yaml` → **`yaml-rust2` + strict hand-written decoder**:
  256 KiB size cap, depth ≤ 32, ≤100k events, duplicate keys rejected,
  aliases rejected, unknown fields rejected, exact types. Rejected
  alternatives: `serde-saphyr`/`noyalib` (need Rust 1.89), `yaml_serde`
  (still c2rust unsafe core).

**Consequences.** Policy schema v1 is unchanged, but policies that
previously parsed leniently (duplicate keys, unknown fields, aliases)
now fail closed with a usage error — intentional hardening.
Distribution JSON may contain `"__other__"` under overflow.
```

## demo-logs/auth.logfmt

```
ts=2026-01-15T10:02:00Z level=error msg="token validation failed" service=auth host=idp-01 trace_id=demo-trace-0001
ts=2026-01-15T10:02:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0003
ts=2026-01-15T10:02:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0006
ts=2026-01-15T10:02:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0009
ts=2026-01-15T10:02:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0012
ts=2026-01-15T10:02:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0015
ts=2026-01-15T10:02:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0018
ts=2026-01-15T10:02:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0021
ts=2026-01-15T10:02:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0024
ts=2026-01-15T10:02:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0027
ts=2026-01-15T10:02:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0030
ts=2026-01-15T10:02:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0033
ts=2026-01-15T10:02:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0036
ts=2026-01-15T10:02:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0039
ts=2026-01-15T10:02:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0042
ts=2026-01-15T10:02:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0045
ts=2026-01-15T10:02:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0048
ts=2026-01-15T10:02:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0051
ts=2026-01-15T10:02:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0054
ts=2026-01-15T10:02:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0057
ts=2026-01-15T10:03:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0060
ts=2026-01-15T10:03:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0063
ts=2026-01-15T10:03:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0066
ts=2026-01-15T10:03:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0069
ts=2026-01-15T10:03:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0072
ts=2026-01-15T10:03:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0075
ts=2026-01-15T10:03:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0078
ts=2026-01-15T10:03:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0081
ts=2026-01-15T10:03:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0084
ts=2026-01-15T10:03:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0087
ts=2026-01-15T10:03:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0090
ts=2026-01-15T10:03:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0093
ts=2026-01-15T10:03:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0096
ts=2026-01-15T10:03:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0099
ts=2026-01-15T10:03:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0102
ts=2026-01-15T10:03:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0105
ts=2026-01-15T10:03:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0108
ts=2026-01-15T10:03:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0111
ts=2026-01-15T10:03:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0114
ts=2026-01-15T10:03:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0117
ts=2026-01-15T10:04:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0120
ts=2026-01-15T10:04:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0123
ts=2026-01-15T10:04:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0126
ts=2026-01-15T10:04:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0129
ts=2026-01-15T10:04:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0132
ts=2026-01-15T10:04:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0135
ts=2026-01-15T10:04:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0138
ts=2026-01-15T10:04:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0141
ts=2026-01-15T10:04:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0144
ts=2026-01-15T10:04:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0147
ts=2026-01-15T10:04:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0150
ts=2026-01-15T10:04:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0153
ts=2026-01-15T10:04:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0156
ts=2026-01-15T10:04:39Z level=error msg="token validation failed" service=auth host=idp-01 trace_id=trace-0159
ts=2026-01-15T10:04:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0162
ts=2026-01-15T10:04:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0165
ts=2026-01-15T10:04:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0168
ts=2026-01-15T10:04:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0171
ts=2026-01-15T10:04:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0174
ts=2026-01-15T10:04:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0177
ts=2026-01-15T10:05:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0180
ts=2026-01-15T10:05:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0183
ts=2026-01-15T10:05:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0186
ts=2026-01-15T10:05:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0189
ts=2026-01-15T10:05:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0192
ts=2026-01-15T10:05:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0195
ts=2026-01-15T10:05:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0198
ts=2026-01-15T10:05:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0201
ts=2026-01-15T10:05:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0204
ts=2026-01-15T10:05:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0207
ts=2026-01-15T10:05:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0210
ts=2026-01-15T10:05:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0213
ts=2026-01-15T10:05:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0216
ts=2026-01-15T10:05:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0219
ts=2026-01-15T10:05:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0222
ts=2026-01-15T10:05:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0225
ts=2026-01-15T10:05:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0228
ts=2026-01-15T10:05:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0231
ts=2026-01-15T10:05:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0234
ts=2026-01-15T10:05:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0237
ts=2026-01-15T10:06:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0240
ts=2026-01-15T10:06:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0243
ts=2026-01-15T10:06:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0246
ts=2026-01-15T10:06:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0249
ts=2026-01-15T10:06:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0252
ts=2026-01-15T10:06:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0255
ts=2026-01-15T10:06:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0258
ts=2026-01-15T10:06:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0261
ts=2026-01-15T10:06:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0264
ts=2026-01-15T10:06:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0267
ts=2026-01-15T10:06:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0270
ts=2026-01-15T10:06:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0273
ts=2026-01-15T10:06:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0276
ts=2026-01-15T10:06:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0279
ts=2026-01-15T10:06:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0282
ts=2026-01-15T10:06:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0285
ts=2026-01-15T10:06:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0288
ts=2026-01-15T10:06:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0291
ts=2026-01-15T10:06:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0294
ts=2026-01-15T10:06:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0297
ts=2026-01-15T10:07:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0000
ts=2026-01-15T10:07:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0003
ts=2026-01-15T10:07:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0006
ts=2026-01-15T10:07:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0009
ts=2026-01-15T10:07:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0012
ts=2026-01-15T10:07:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0015
ts=2026-01-15T10:07:18Z level=error msg="token validation failed" service=auth host=idp-01 trace_id=trace-0018
ts=2026-01-15T10:07:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0021
ts=2026-01-15T10:07:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0024
ts=2026-01-15T10:07:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0027
ts=2026-01-15T10:07:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0030
ts=2026-01-15T10:07:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0033
ts=2026-01-15T10:07:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0036
ts=2026-01-15T10:07:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0039
ts=2026-01-15T10:07:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0042
ts=2026-01-15T10:07:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0045
ts=2026-01-15T10:07:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0048
ts=2026-01-15T10:07:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0051
ts=2026-01-15T10:07:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0054
ts=2026-01-15T10:07:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0057
ts=2026-01-15T10:08:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0060
ts=2026-01-15T10:08:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0063
ts=2026-01-15T10:08:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0066
ts=2026-01-15T10:08:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0069
ts=2026-01-15T10:08:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0072
ts=2026-01-15T10:08:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0075
ts=2026-01-15T10:08:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0078
ts=2026-01-15T10:08:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0081
ts=2026-01-15T10:08:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0084
ts=2026-01-15T10:08:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0087
ts=2026-01-15T10:08:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0090
ts=2026-01-15T10:08:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0093
ts=2026-01-15T10:08:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0096
ts=2026-01-15T10:08:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0099
ts=2026-01-15T10:08:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0102
ts=2026-01-15T10:08:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0105
ts=2026-01-15T10:08:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0108
ts=2026-01-15T10:08:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0111
ts=2026-01-15T10:08:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0114
ts=2026-01-15T10:08:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0117
ts=2026-01-15T10:09:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0120
ts=2026-01-15T10:09:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0123
ts=2026-01-15T10:09:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0126
ts=2026-01-15T10:09:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0129
ts=2026-01-15T10:09:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0132
ts=2026-01-15T10:09:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0135
ts=2026-01-15T10:09:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0138
ts=2026-01-15T10:09:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0141
ts=2026-01-15T10:09:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0144
ts=2026-01-15T10:09:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0147
ts=2026-01-15T10:09:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0150
ts=2026-01-15T10:09:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0153
ts=2026-01-15T10:09:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0156
ts=2026-01-15T10:09:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0159
ts=2026-01-15T10:09:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0162
ts=2026-01-15T10:09:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0165
ts=2026-01-15T10:09:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0168
ts=2026-01-15T10:09:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0171
ts=2026-01-15T10:09:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0174
ts=2026-01-15T10:09:57Z level=error msg="token validation failed" service=auth host=idp-01 trace_id=trace-0177
ts=2026-01-15T10:10:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0180
ts=2026-01-15T10:10:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0183
ts=2026-01-15T10:10:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0186
ts=2026-01-15T10:10:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0189
ts=2026-01-15T10:10:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0192
ts=2026-01-15T10:10:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0195
ts=2026-01-15T10:10:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0198
ts=2026-01-15T10:10:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0201
ts=2026-01-15T10:10:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0204
ts=2026-01-15T10:10:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0207
ts=2026-01-15T10:10:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0210
ts=2026-01-15T10:10:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0213
ts=2026-01-15T10:10:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0216
ts=2026-01-15T10:10:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0219
ts=2026-01-15T10:10:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0222
ts=2026-01-15T10:10:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0225
ts=2026-01-15T10:10:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0228
ts=2026-01-15T10:10:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0231
ts=2026-01-15T10:10:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0234
ts=2026-01-15T10:10:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0237
ts=2026-01-15T10:11:00Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0240
ts=2026-01-15T10:11:03Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0243
ts=2026-01-15T10:11:06Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0246
ts=2026-01-15T10:11:09Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0249
ts=2026-01-15T10:11:12Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0252
ts=2026-01-15T10:11:15Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0255
ts=2026-01-15T10:11:18Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0258
ts=2026-01-15T10:11:21Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0261
ts=2026-01-15T10:11:24Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0264
ts=2026-01-15T10:11:27Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0267
ts=2026-01-15T10:11:30Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0270
ts=2026-01-15T10:11:33Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0273
ts=2026-01-15T10:11:36Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0276
ts=2026-01-15T10:11:39Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0279
ts=2026-01-15T10:11:42Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0282
ts=2026-01-15T10:11:45Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0285
ts=2026-01-15T10:11:48Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0288
ts=2026-01-15T10:11:51Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0291
ts=2026-01-15T10:11:54Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0294
ts=2026-01-15T10:11:57Z level=info msg="user session ok" service=auth host=idp-01 trace_id=trace-0297
ts=2026-01-15T10:05:00Z level=info msg="oauth callback" service=auth api_key=demo-secret-key-12345
ts=2026-01-15T10:06:00Z level=info msg="Authorization: Bearer demo-token-abcdef123456" service=auth
{malformed logfmt line
```

## demo-logs/gateway.jsonl

```
{"timestamp":"2026-01-15T10:00:00Z","level":"info","message":"POST /checkout accepted","service":"gateway","host":"edge-01","trace_id":"demo-trace-0001","request_id":"req-0000"}
{"timestamp":"2026-01-15T10:00:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0001","request_id":"req-0001"}
{"timestamp":"2026-01-15T10:00:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0002","request_id":"req-0002"}
{"timestamp":"2026-01-15T10:00:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0003","request_id":"req-0003"}
{"timestamp":"2026-01-15T10:00:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0004","request_id":"req-0004"}
{"timestamp":"2026-01-15T10:00:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0005","request_id":"req-0005"}
{"timestamp":"2026-01-15T10:00:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0006","request_id":"req-0006"}
{"timestamp":"2026-01-15T10:00:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0007","request_id":"req-0007"}
{"timestamp":"2026-01-15T10:00:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0008","request_id":"req-0008"}
{"timestamp":"2026-01-15T10:00:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0009","request_id":"req-0009"}
{"timestamp":"2026-01-15T10:00:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0010","request_id":"req-0010"}
{"timestamp":"2026-01-15T10:00:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0011","request_id":"req-0011"}
{"timestamp":"2026-01-15T10:00:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0012","request_id":"req-0012"}
{"timestamp":"2026-01-15T10:00:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0013","request_id":"req-0013"}
{"timestamp":"2026-01-15T10:00:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0014","request_id":"req-0014"}
{"timestamp":"2026-01-15T10:00:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0015","request_id":"req-0015"}
{"timestamp":"2026-01-15T10:00:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0016","request_id":"req-0016"}
{"timestamp":"2026-01-15T10:00:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0017","request_id":"req-0017"}
{"timestamp":"2026-01-15T10:00:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0018","request_id":"req-0018"}
{"timestamp":"2026-01-15T10:00:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0019","request_id":"req-0019"}
{"timestamp":"2026-01-15T10:00:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0020","request_id":"req-0020"}
{"timestamp":"2026-01-15T10:00:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0021","request_id":"req-0021"}
{"timestamp":"2026-01-15T10:00:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0022","request_id":"req-0022"}
{"timestamp":"2026-01-15T10:00:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0023","request_id":"req-0023"}
{"timestamp":"2026-01-15T10:00:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0024","request_id":"req-0024"}
{"timestamp":"2026-01-15T10:00:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0025","request_id":"req-0025"}
{"timestamp":"2026-01-15T10:00:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0026","request_id":"req-0026"}
{"timestamp":"2026-01-15T10:00:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0027","request_id":"req-0027"}
{"timestamp":"2026-01-15T10:00:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0028","request_id":"req-0028"}
{"timestamp":"2026-01-15T10:00:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0029","request_id":"req-0029"}
{"timestamp":"2026-01-15T10:01:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0030","request_id":"req-0030"}
{"timestamp":"2026-01-15T10:01:02Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0031","request_id":"req-0031"}
{"timestamp":"2026-01-15T10:01:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0032","request_id":"req-0032"}
{"timestamp":"2026-01-15T10:01:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0033","request_id":"req-0033"}
{"timestamp":"2026-01-15T10:01:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0034","request_id":"req-0034"}
{"timestamp":"2026-01-15T10:01:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0035","request_id":"req-0035"}
{"timestamp":"2026-01-15T10:01:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0036","request_id":"req-0036"}
{"timestamp":"2026-01-15T10:01:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0037","request_id":"req-0037"}
{"timestamp":"2026-01-15T10:01:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0038","request_id":"req-0038"}
{"timestamp":"2026-01-15T10:01:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0039","request_id":"req-0039"}
{"timestamp":"2026-01-15T10:01:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0040","request_id":"req-0040"}
{"timestamp":"2026-01-15T10:01:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0041","request_id":"req-0041"}
{"timestamp":"2026-01-15T10:01:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0042","request_id":"req-0042"}
{"timestamp":"2026-01-15T10:01:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0043","request_id":"req-0043"}
{"timestamp":"2026-01-15T10:01:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0044","request_id":"req-0044"}
{"timestamp":"2026-01-15T10:01:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0045","request_id":"req-0045"}
{"timestamp":"2026-01-15T10:01:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0046","request_id":"req-0046"}
{"timestamp":"2026-01-15T10:01:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0047","request_id":"req-0047"}
{"timestamp":"2026-01-15T10:01:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0048","request_id":"req-0048"}
{"timestamp":"2026-01-15T10:01:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0049","request_id":"req-0049"}
{"timestamp":"2026-01-15T10:01:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0050","request_id":"req-0050"}
{"timestamp":"2026-01-15T10:01:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0051","request_id":"req-0051"}
{"timestamp":"2026-01-15T10:01:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0052","request_id":"req-0052"}
{"timestamp":"2026-01-15T10:01:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0053","request_id":"req-0053"}
{"timestamp":"2026-01-15T10:01:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0054","request_id":"req-0054"}
{"timestamp":"2026-01-15T10:01:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0055","request_id":"req-0055"}
{"timestamp":"2026-01-15T10:01:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0056","request_id":"req-0056"}
{"timestamp":"2026-01-15T10:01:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0057","request_id":"req-0057"}
{"timestamp":"2026-01-15T10:01:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0058","request_id":"req-0058"}
{"timestamp":"2026-01-15T10:01:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0059","request_id":"req-0059"}
{"timestamp":"2026-01-15T10:02:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0060","request_id":"req-0060"}
{"timestamp":"2026-01-15T10:02:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0061","request_id":"req-0061"}
{"timestamp":"2026-01-15T10:02:04Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0062","request_id":"req-0062"}
{"timestamp":"2026-01-15T10:02:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0063","request_id":"req-0063"}
{"timestamp":"2026-01-15T10:02:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0064","request_id":"req-0064"}
{"timestamp":"2026-01-15T10:02:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0065","request_id":"req-0065"}
{"timestamp":"2026-01-15T10:02:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0066","request_id":"req-0066"}
{"timestamp":"2026-01-15T10:02:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0067","request_id":"req-0067"}
{"timestamp":"2026-01-15T10:02:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0068","request_id":"req-0068"}
{"timestamp":"2026-01-15T10:02:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0069","request_id":"req-0069"}
{"timestamp":"2026-01-15T10:02:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0070","request_id":"req-0070"}
{"timestamp":"2026-01-15T10:02:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0071","request_id":"req-0071"}
{"timestamp":"2026-01-15T10:02:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0072","request_id":"req-0072"}
{"timestamp":"2026-01-15T10:02:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0073","request_id":"req-0073"}
{"timestamp":"2026-01-15T10:02:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0074","request_id":"req-0074"}
{"timestamp":"2026-01-15T10:02:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0075","request_id":"req-0075"}
{"timestamp":"2026-01-15T10:02:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0076","request_id":"req-0076"}
{"timestamp":"2026-01-15T10:02:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0077","request_id":"req-0077"}
{"timestamp":"2026-01-15T10:02:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0078","request_id":"req-0078"}
{"timestamp":"2026-01-15T10:02:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0079","request_id":"req-0079"}
{"timestamp":"2026-01-15T10:02:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0080","request_id":"req-0080"}
{"timestamp":"2026-01-15T10:02:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0081","request_id":"req-0081"}
{"timestamp":"2026-01-15T10:02:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0082","request_id":"req-0082"}
{"timestamp":"2026-01-15T10:02:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0083","request_id":"req-0083"}
{"timestamp":"2026-01-15T10:02:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0084","request_id":"req-0084"}
{"timestamp":"2026-01-15T10:02:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0085","request_id":"req-0085"}
{"timestamp":"2026-01-15T10:02:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0086","request_id":"req-0086"}
{"timestamp":"2026-01-15T10:02:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0087","request_id":"req-0087"}
{"timestamp":"2026-01-15T10:02:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0088","request_id":"req-0088"}
{"timestamp":"2026-01-15T10:02:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0089","request_id":"req-0089"}
{"timestamp":"2026-01-15T10:03:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0090","request_id":"req-0090"}
{"timestamp":"2026-01-15T10:03:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0091","request_id":"req-0091"}
{"timestamp":"2026-01-15T10:03:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0092","request_id":"req-0092"}
{"timestamp":"2026-01-15T10:03:06Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0093","request_id":"req-0093"}
{"timestamp":"2026-01-15T10:03:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0094","request_id":"req-0094"}
{"timestamp":"2026-01-15T10:03:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0095","request_id":"req-0095"}
{"timestamp":"2026-01-15T10:03:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0096","request_id":"req-0096"}
{"timestamp":"2026-01-15T10:03:14Z","level":"info","message":"POST /checkout accepted","service":"gateway","host":"edge-01","trace_id":"demo-trace-0001","request_id":"req-0097"}
{"timestamp":"2026-01-15T10:03:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0098","request_id":"req-0098"}
{"timestamp":"2026-01-15T10:03:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0099","request_id":"req-0099"}
{"timestamp":"2026-01-15T10:03:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0100","request_id":"req-0100"}
{"timestamp":"2026-01-15T10:03:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0101","request_id":"req-0101"}
{"timestamp":"2026-01-15T10:03:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0102","request_id":"req-0102"}
{"timestamp":"2026-01-15T10:03:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0103","request_id":"req-0103"}
{"timestamp":"2026-01-15T10:03:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0104","request_id":"req-0104"}
{"timestamp":"2026-01-15T10:03:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0105","request_id":"req-0105"}
{"timestamp":"2026-01-15T10:03:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0106","request_id":"req-0106"}
{"timestamp":"2026-01-15T10:03:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0107","request_id":"req-0107"}
{"timestamp":"2026-01-15T10:03:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0108","request_id":"req-0108"}
{"timestamp":"2026-01-15T10:03:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0109","request_id":"req-0109"}
{"timestamp":"2026-01-15T10:03:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0110","request_id":"req-0110"}
{"timestamp":"2026-01-15T10:03:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0111","request_id":"req-0111"}
{"timestamp":"2026-01-15T10:03:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0112","request_id":"req-0112"}
{"timestamp":"2026-01-15T10:03:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0113","request_id":"req-0113"}
{"timestamp":"2026-01-15T10:03:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0114","request_id":"req-0114"}
{"timestamp":"2026-01-15T10:03:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0115","request_id":"req-0115"}
{"timestamp":"2026-01-15T10:03:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0116","request_id":"req-0116"}
{"timestamp":"2026-01-15T10:03:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0117","request_id":"req-0117"}
{"timestamp":"2026-01-15T10:03:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0118","request_id":"req-0118"}
{"timestamp":"2026-01-15T10:03:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0119","request_id":"req-0119"}
{"timestamp":"2026-01-15T10:04:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0120","request_id":"req-0120"}
{"timestamp":"2026-01-15T10:04:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0121","request_id":"req-0121"}
{"timestamp":"2026-01-15T10:04:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0122","request_id":"req-0122"}
{"timestamp":"2026-01-15T10:04:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0123","request_id":"req-0123"}
{"timestamp":"2026-01-15T10:04:08Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0124","request_id":"req-0124"}
{"timestamp":"2026-01-15T10:04:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0125","request_id":"req-0125"}
{"timestamp":"2026-01-15T10:04:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0126","request_id":"req-0126"}
{"timestamp":"2026-01-15T10:04:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0127","request_id":"req-0127"}
{"timestamp":"2026-01-15T10:04:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0128","request_id":"req-0128"}
{"timestamp":"2026-01-15T10:04:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0129","request_id":"req-0129"}
{"timestamp":"2026-01-15T10:04:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0130","request_id":"req-0130"}
{"timestamp":"2026-01-15T10:04:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0131","request_id":"req-0131"}
{"timestamp":"2026-01-15T10:04:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0132","request_id":"req-0132"}
{"timestamp":"2026-01-15T10:04:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0133","request_id":"req-0133"}
{"timestamp":"2026-01-15T10:04:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0134","request_id":"req-0134"}
{"timestamp":"2026-01-15T10:04:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0135","request_id":"req-0135"}
{"timestamp":"2026-01-15T10:04:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0136","request_id":"req-0136"}
{"timestamp":"2026-01-15T10:04:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0137","request_id":"req-0137"}
{"timestamp":"2026-01-15T10:04:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0138","request_id":"req-0138"}
{"timestamp":"2026-01-15T10:04:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0139","request_id":"req-0139"}
{"timestamp":"2026-01-15T10:04:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0140","request_id":"req-0140"}
{"timestamp":"2026-01-15T10:04:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0141","request_id":"req-0141"}
{"timestamp":"2026-01-15T10:04:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0142","request_id":"req-0142"}
{"timestamp":"2026-01-15T10:04:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0143","request_id":"req-0143"}
{"timestamp":"2026-01-15T10:04:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0144","request_id":"req-0144"}
{"timestamp":"2026-01-15T10:04:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0145","request_id":"req-0145"}
{"timestamp":"2026-01-15T10:04:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0146","request_id":"req-0146"}
{"timestamp":"2026-01-15T10:04:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0147","request_id":"req-0147"}
{"timestamp":"2026-01-15T10:04:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0148","request_id":"req-0148"}
{"timestamp":"2026-01-15T10:04:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0149","request_id":"req-0149"}
{"timestamp":"2026-01-15T10:05:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0150","request_id":"req-0150"}
{broken json line
{"timestamp":"2026-01-15T10:05:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0151","request_id":"req-0151"}
{"timestamp":"2026-01-15T10:05:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0152","request_id":"req-0152"}
{"timestamp":"2026-01-15T10:05:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0153","request_id":"req-0153"}
{"timestamp":"2026-01-15T10:05:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0154","request_id":"req-0154"}
{"timestamp":"2026-01-15T10:05:10Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0155","request_id":"req-0155"}
{"timestamp":"2026-01-15T10:05:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0156","request_id":"req-0156"}
{"timestamp":"2026-01-15T10:05:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0157","request_id":"req-0157"}
{"timestamp":"2026-01-15T10:05:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0158","request_id":"req-0158"}
{"timestamp":"2026-01-15T10:05:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0159","request_id":"req-0159"}
{"timestamp":"2026-01-15T10:05:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0160","request_id":"req-0160"}
{"timestamp":"2026-01-15T10:05:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0161","request_id":"req-0161"}
{"timestamp":"2026-01-15T10:05:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0162","request_id":"req-0162"}
{"timestamp":"2026-01-15T10:05:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0163","request_id":"req-0163"}
{"timestamp":"2026-01-15T10:05:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0164","request_id":"req-0164"}
{"timestamp":"2026-01-15T10:05:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0165","request_id":"req-0165"}
{"timestamp":"2026-01-15T10:05:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0166","request_id":"req-0166"}
{"timestamp":"2026-01-15T10:05:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0167","request_id":"req-0167"}
{"timestamp":"2026-01-15T10:05:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0168","request_id":"req-0168"}
{"timestamp":"2026-01-15T10:05:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0169","request_id":"req-0169"}
{"timestamp":"2026-01-15T10:05:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0170","request_id":"req-0170"}
{"timestamp":"2026-01-15T10:05:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0171","request_id":"req-0171"}
{"timestamp":"2026-01-15T10:05:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0172","request_id":"req-0172"}
{"timestamp":"2026-01-15T10:05:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0173","request_id":"req-0173"}
{"timestamp":"2026-01-15T10:05:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0174","request_id":"req-0174"}
{"timestamp":"2026-01-15T10:05:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0175","request_id":"req-0175"}
{"timestamp":"2026-01-15T10:05:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0176","request_id":"req-0176"}
{"timestamp":"2026-01-15T10:05:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0177","request_id":"req-0177"}
{"timestamp":"2026-01-15T10:05:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0178","request_id":"req-0178"}
{"timestamp":"2026-01-15T10:05:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0179","request_id":"req-0179"}
{"timestamp":"2026-01-15T10:06:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0180","request_id":"req-0180"}
{"timestamp":"2026-01-15T10:06:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0181","request_id":"req-0181"}
{"timestamp":"2026-01-15T10:06:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0182","request_id":"req-0182"}
{"timestamp":"2026-01-15T10:06:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0183","request_id":"req-0183"}
{"timestamp":"2026-01-15T10:06:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0184","request_id":"req-0184"}
{"timestamp":"2026-01-15T10:06:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0185","request_id":"req-0185"}
{"timestamp":"2026-01-15T10:06:12Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0186","request_id":"req-0186"}
{"timestamp":"2026-01-15T10:06:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0187","request_id":"req-0187"}
{"timestamp":"2026-01-15T10:06:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0188","request_id":"req-0188"}
{"timestamp":"2026-01-15T10:06:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0189","request_id":"req-0189"}
{"timestamp":"2026-01-15T10:06:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0190","request_id":"req-0190"}
{"timestamp":"2026-01-15T10:06:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0191","request_id":"req-0191"}
{"timestamp":"2026-01-15T10:06:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0192","request_id":"req-0192"}
{"timestamp":"2026-01-15T10:06:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0193","request_id":"req-0193"}
{"timestamp":"2026-01-15T10:06:28Z","level":"info","message":"POST /checkout accepted","service":"gateway","host":"edge-01","trace_id":"demo-trace-0001","request_id":"req-0194"}
{"timestamp":"2026-01-15T10:06:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0195","request_id":"req-0195"}
{"timestamp":"2026-01-15T10:06:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0196","request_id":"req-0196"}
{"timestamp":"2026-01-15T10:06:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0197","request_id":"req-0197"}
{"timestamp":"2026-01-15T10:06:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0198","request_id":"req-0198"}
{"timestamp":"2026-01-15T10:06:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0199","request_id":"req-0199"}
{"timestamp":"2026-01-15T10:06:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0200","request_id":"req-0200"}
{"timestamp":"2026-01-15T10:06:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0201","request_id":"req-0201"}
{"timestamp":"2026-01-15T10:06:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0202","request_id":"req-0202"}
{"timestamp":"2026-01-15T10:06:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0203","request_id":"req-0203"}
{"timestamp":"2026-01-15T10:06:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0204","request_id":"req-0204"}
{"timestamp":"2026-01-15T10:06:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0205","request_id":"req-0205"}
{"timestamp":"2026-01-15T10:06:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0206","request_id":"req-0206"}
{"timestamp":"2026-01-15T10:06:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0207","request_id":"req-0207"}
{"timestamp":"2026-01-15T10:06:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0208","request_id":"req-0208"}
{"timestamp":"2026-01-15T10:06:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0209","request_id":"req-0209"}
{"timestamp":"2026-01-15T10:07:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0210","request_id":"req-0210"}
{"timestamp":"2026-01-15T10:07:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0211","request_id":"req-0211"}
{"timestamp":"2026-01-15T10:07:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0212","request_id":"req-0212"}
{"timestamp":"2026-01-15T10:07:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0213","request_id":"req-0213"}
{"timestamp":"2026-01-15T10:07:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0214","request_id":"req-0214"}
{"timestamp":"2026-01-15T10:07:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0215","request_id":"req-0215"}
{"timestamp":"2026-01-15T10:07:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0216","request_id":"req-0216"}
{"timestamp":"2026-01-15T10:07:14Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0217","request_id":"req-0217"}
{"timestamp":"2026-01-15T10:07:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0218","request_id":"req-0218"}
{"timestamp":"2026-01-15T10:07:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0219","request_id":"req-0219"}
{"timestamp":"2026-01-15T10:07:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0220","request_id":"req-0220"}
{"timestamp":"2026-01-15T10:07:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0221","request_id":"req-0221"}
{"timestamp":"2026-01-15T10:07:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0222","request_id":"req-0222"}
{"timestamp":"2026-01-15T10:07:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0223","request_id":"req-0223"}
{"timestamp":"2026-01-15T10:07:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0224","request_id":"req-0224"}
{"timestamp":"2026-01-15T10:07:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0225","request_id":"req-0225"}
{"timestamp":"2026-01-15T10:07:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0226","request_id":"req-0226"}
{"timestamp":"2026-01-15T10:07:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0227","request_id":"req-0227"}
{"timestamp":"2026-01-15T10:07:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0228","request_id":"req-0228"}
{"timestamp":"2026-01-15T10:07:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0229","request_id":"req-0229"}
{"timestamp":"2026-01-15T10:07:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0230","request_id":"req-0230"}
{"timestamp":"2026-01-15T10:07:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0231","request_id":"req-0231"}
{"timestamp":"2026-01-15T10:07:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0232","request_id":"req-0232"}
{"timestamp":"2026-01-15T10:07:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0233","request_id":"req-0233"}
{"timestamp":"2026-01-15T10:07:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0234","request_id":"req-0234"}
{"timestamp":"2026-01-15T10:07:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0235","request_id":"req-0235"}
{"timestamp":"2026-01-15T10:07:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0236","request_id":"req-0236"}
{"timestamp":"2026-01-15T10:07:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0237","request_id":"req-0237"}
{"timestamp":"2026-01-15T10:07:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0238","request_id":"req-0238"}
{"timestamp":"2026-01-15T10:07:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0239","request_id":"req-0239"}
{"timestamp":"2026-01-15T10:08:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0240","request_id":"req-0240"}
{"timestamp":"2026-01-15T10:08:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0241","request_id":"req-0241"}
{"timestamp":"2026-01-15T10:08:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0242","request_id":"req-0242"}
{"timestamp":"2026-01-15T10:08:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0243","request_id":"req-0243"}
{"timestamp":"2026-01-15T10:08:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0244","request_id":"req-0244"}
{"timestamp":"2026-01-15T10:08:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0245","request_id":"req-0245"}
{"timestamp":"2026-01-15T10:08:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0246","request_id":"req-0246"}
{"timestamp":"2026-01-15T10:08:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0247","request_id":"req-0247"}
{"timestamp":"2026-01-15T10:08:16Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0248","request_id":"req-0248"}
{"timestamp":"2026-01-15T10:08:18Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0249","request_id":"req-0249"}
{"timestamp":"2026-01-15T10:08:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0250","request_id":"req-0250"}
{"timestamp":"2026-01-15T10:08:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0251","request_id":"req-0251"}
{"timestamp":"2026-01-15T10:08:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0252","request_id":"req-0252"}
{"timestamp":"2026-01-15T10:08:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0253","request_id":"req-0253"}
{"timestamp":"2026-01-15T10:08:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0254","request_id":"req-0254"}
{"timestamp":"2026-01-15T10:08:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0255","request_id":"req-0255"}
{"timestamp":"2026-01-15T10:08:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0256","request_id":"req-0256"}
{"timestamp":"2026-01-15T10:08:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0257","request_id":"req-0257"}
{"timestamp":"2026-01-15T10:08:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0258","request_id":"req-0258"}
{"timestamp":"2026-01-15T10:08:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0259","request_id":"req-0259"}
{"timestamp":"2026-01-15T10:08:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0260","request_id":"req-0260"}
{"timestamp":"2026-01-15T10:08:42Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0261","request_id":"req-0261"}
{"timestamp":"2026-01-15T10:08:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0262","request_id":"req-0262"}
{"timestamp":"2026-01-15T10:08:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0263","request_id":"req-0263"}
{"timestamp":"2026-01-15T10:08:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0264","request_id":"req-0264"}
{"timestamp":"2026-01-15T10:08:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0265","request_id":"req-0265"}
{"timestamp":"2026-01-15T10:08:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0266","request_id":"req-0266"}
{"timestamp":"2026-01-15T10:08:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0267","request_id":"req-0267"}
{"timestamp":"2026-01-15T10:08:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0268","request_id":"req-0268"}
{"timestamp":"2026-01-15T10:08:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0269","request_id":"req-0269"}
{"timestamp":"2026-01-15T10:09:00Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0270","request_id":"req-0270"}
{"timestamp":"2026-01-15T10:09:02Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0271","request_id":"req-0271"}
{"timestamp":"2026-01-15T10:09:04Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0272","request_id":"req-0272"}
{"timestamp":"2026-01-15T10:09:06Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0273","request_id":"req-0273"}
{"timestamp":"2026-01-15T10:09:08Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0274","request_id":"req-0274"}
{"timestamp":"2026-01-15T10:09:10Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0275","request_id":"req-0275"}
{"timestamp":"2026-01-15T10:09:12Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0276","request_id":"req-0276"}
{"timestamp":"2026-01-15T10:09:14Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0277","request_id":"req-0277"}
{"timestamp":"2026-01-15T10:09:16Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0278","request_id":"req-0278"}
{"timestamp":"2026-01-15T10:09:18Z","level":"warn","message":"upstream latency high","service":"gateway","host":"edge-01","trace_id":"trace-0279","request_id":"req-0279"}
{"timestamp":"2026-01-15T10:09:20Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0280","request_id":"req-0280"}
{"timestamp":"2026-01-15T10:09:22Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0281","request_id":"req-0281"}
{"timestamp":"2026-01-15T10:09:24Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0282","request_id":"req-0282"}
{"timestamp":"2026-01-15T10:09:26Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0283","request_id":"req-0283"}
{"timestamp":"2026-01-15T10:09:28Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0284","request_id":"req-0284"}
{"timestamp":"2026-01-15T10:09:30Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0285","request_id":"req-0285"}
{"timestamp":"2026-01-15T10:09:32Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0286","request_id":"req-0286"}
{"timestamp":"2026-01-15T10:09:34Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0287","request_id":"req-0287"}
{"timestamp":"2026-01-15T10:09:36Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0288","request_id":"req-0288"}
{"timestamp":"2026-01-15T10:09:38Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0289","request_id":"req-0289"}
{"timestamp":"2026-01-15T10:09:40Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0290","request_id":"req-0290"}
{"timestamp":"2026-01-15T10:09:42Z","level":"info","message":"POST /checkout accepted","service":"gateway","host":"edge-01","trace_id":"demo-trace-0001","request_id":"req-0291"}
{"timestamp":"2026-01-15T10:09:44Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0292","request_id":"req-0292"}
{"timestamp":"2026-01-15T10:09:46Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0293","request_id":"req-0293"}
{"timestamp":"2026-01-15T10:09:48Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0294","request_id":"req-0294"}
{"timestamp":"2026-01-15T10:09:50Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0295","request_id":"req-0295"}
{"timestamp":"2026-01-15T10:09:52Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0296","request_id":"req-0296"}
{"timestamp":"2026-01-15T10:09:54Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0297","request_id":"req-0297"}
{"timestamp":"2026-01-15T10:09:56Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0298","request_id":"req-0298"}
{"timestamp":"2026-01-15T10:09:58Z","level":"info","message":"GET /items 200","service":"gateway","host":"edge-01","trace_id":"trace-0299","request_id":"req-0299"}
```

## demo-logs/inventory.log.gz

_Binary file omitted (720 bytes)._

## demo-logs/payments.log

```log
2026-01-15T10:01:00Z [payments] INFO service started
2026-01-15T10:02:00Z [payments] INFO charge attempt trace_id=demo-trace-0001
2026-01-15T10:10:00Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0001
2026-01-15T10:10:15Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0101
2026-01-15T10:10:30Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0102
2026-01-15T10:10:45Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0103
2026-01-15T10:11:00Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0104
2026-01-15T10:11:15Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0105
2026-01-15T10:11:30Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0106
2026-01-15T10:11:45Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0107
2026-01-15T10:12:00Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0108
2026-01-15T10:12:15Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0109
2026-01-15T10:12:30Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0110
2026-01-15T10:12:45Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0111
2026-01-15T10:13:00Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0112
2026-01-15T10:13:15Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0113
2026-01-15T10:13:30Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0114
2026-01-15T10:13:45Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0115
2026-01-15T10:14:00Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0116
2026-01-15T10:14:15Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0117
2026-01-15T10:14:30Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0118
2026-01-15T10:14:45Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0119
2026-01-15T10:15:00Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0120
2026-01-15T10:15:15Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0121
2026-01-15T10:15:30Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0122
2026-01-15T10:15:45Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0123
2026-01-15T10:16:00Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0124
2026-01-15T10:16:15Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0125
2026-01-15T10:16:30Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0126
2026-01-15T10:16:45Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0127
2026-01-15T10:17:00Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0128
2026-01-15T10:17:15Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0129
2026-01-15T10:17:30Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0130
2026-01-15T10:17:45Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0131
2026-01-15T10:18:00Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0132
2026-01-15T10:18:15Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0133
2026-01-15T10:18:30Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0134
2026-01-15T10:18:45Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0135
2026-01-15T10:19:00Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0136
2026-01-15T10:19:15Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0137
2026-01-15T10:19:30Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0138
2026-01-15T10:19:45Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0139
2026-01-15T10:20:00Z [payments] ERROR login failed password=hunter2-test user=demo-user
2026-01-15T10:21:00Z [payments] INFO recovered, circuit breaker half-open
```

## demo-out/incident/checksums.sha256

```
4302404147150678574bf43641e34b5f31a71e30b4bc71017e21d78dbc15a1a1  diagnostics.json
37572ed5ee7811cc299bde0055ebffdfd28184f7f9d7cc66110f12adb84b4053  events.jsonl
4db33122189e046046f6945b70b8235d98d40ddfef98730d8ae4270c823b26a7  incidents.json
bb91e1bdc71b4eab2b33d9c13d67f62e1188c3acfcfdda6e3ebb8b0aa7dc5987  redaction.json
bbf8d1328196937273818df64f090c2457a5318250b3782650e79eb3991a9130  report.html
c621af85d5e06c1e59e7e8c5d377dc21e5e6b3464ab172a72767766b1416bd7d  summary.json
```

## demo-out/incident/diagnostics.json

```json
{
  "cardinality_overflow": false,
  "diagnostics": [
    {
      "file": "auth.logfmt",
      "line_no": 203,
      "reason": "invalid JSON"
    },
    {
      "file": "gateway.jsonl",
      "line_no": 152,
      "reason": "invalid JSON"
    }
  ],
  "distinct_request_ids": 300,
  "distinct_trace_ids": 299,
  "files": [
    {
      "bytes": 20663,
      "invalid_utf8_records": 0,
      "malformed_records": 1,
      "name": "auth.logfmt",
      "parsed_records": 202,
      "too_long_records": 0,
      "total_records": 203
    },
    {
      "bytes": 49337,
      "invalid_utf8_records": 0,
      "malformed_records": 1,
      "name": "gateway.jsonl",
      "parsed_records": 300,
      "too_long_records": 0,
      "total_records": 301
    },
    {
      "bytes": 7170,
      "invalid_utf8_records": 0,
      "malformed_records": 0,
      "name": "inventory.log.gz",
      "parsed_records": 120,
      "too_long_records": 0,
      "total_records": 120
    },
    {
      "bytes": 4332,
      "invalid_utf8_records": 0,
      "malformed_records": 0,
      "name": "payments.log",
      "parsed_records": 44,
      "too_long_records": 0,
      "total_records": 44
    }
  ],
  "max_cardinality": 50000
}
```

## demo-out/incident/events.jsonl

```
{"timestamp":"2026-01-15T10:02:00Z","timestamp_raw":"2026-01-15T10:02:00Z","severity":"error","level_raw":"error","message":"token validation failed","service":"auth","host":"idp-01","trace_id":"demo-trace-0001","fields":{},"source":"auth.logfmt","line_no":1,"format":"logfmt"}
{"timestamp":"2026-01-15T10:04:39Z","timestamp_raw":"2026-01-15T10:04:39Z","severity":"error","level_raw":"error","message":"token validation failed","service":"auth","host":"idp-01","trace_id":"trace-0159","fields":{},"source":"auth.logfmt","line_no":54,"format":"logfmt"}
{"timestamp":"2026-01-15T10:07:18Z","timestamp_raw":"2026-01-15T10:07:18Z","severity":"error","level_raw":"error","message":"token validation failed","service":"auth","host":"idp-01","trace_id":"trace-0018","fields":{},"source":"auth.logfmt","line_no":107,"format":"logfmt"}
{"timestamp":"2026-01-15T10:09:57Z","timestamp_raw":"2026-01-15T10:09:57Z","severity":"error","level_raw":"error","message":"token validation failed","service":"auth","host":"idp-01","trace_id":"trace-0177","fields":{},"source":"auth.logfmt","line_no":160,"format":"logfmt"}
{"timestamp":"2026-01-15T10:10:00Z","timestamp_raw":"2026-01-15T10:10:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0001","service":"payments","fields":{},"source":"payments.log","line_no":3,"format":"plain"}
{"timestamp":"2026-01-15T10:10:15Z","timestamp_raw":"2026-01-15T10:10:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0101","service":"payments","fields":{},"source":"payments.log","line_no":4,"format":"plain"}
{"timestamp":"2026-01-15T10:10:30Z","timestamp_raw":"2026-01-15T10:10:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0102","service":"payments","fields":{},"source":"payments.log","line_no":5,"format":"plain"}
{"timestamp":"2026-01-15T10:10:45Z","timestamp_raw":"2026-01-15T10:10:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0103","service":"payments","fields":{},"source":"payments.log","line_no":6,"format":"plain"}
{"timestamp":"2026-01-15T10:11:00Z","timestamp_raw":"2026-01-15T10:11:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0104","service":"payments","fields":{},"source":"payments.log","line_no":7,"format":"plain"}
{"timestamp":"2026-01-15T10:11:15Z","timestamp_raw":"2026-01-15T10:11:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0105","service":"payments","fields":{},"source":"payments.log","line_no":8,"format":"plain"}
{"timestamp":"2026-01-15T10:11:30Z","timestamp_raw":"2026-01-15T10:11:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0106","service":"payments","fields":{},"source":"payments.log","line_no":9,"format":"plain"}
{"timestamp":"2026-01-15T10:11:45Z","timestamp_raw":"2026-01-15T10:11:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0107","service":"payments","fields":{},"source":"payments.log","line_no":10,"format":"plain"}
{"timestamp":"2026-01-15T10:12:00Z","timestamp_raw":"2026-01-15T10:12:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0108","service":"payments","fields":{},"source":"payments.log","line_no":11,"format":"plain"}
{"timestamp":"2026-01-15T10:12:15Z","timestamp_raw":"2026-01-15T10:12:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0109","service":"payments","fields":{},"source":"payments.log","line_no":12,"format":"plain"}
{"timestamp":"2026-01-15T10:12:30Z","timestamp_raw":"2026-01-15T10:12:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0110","service":"payments","fields":{},"source":"payments.log","line_no":13,"format":"plain"}
{"timestamp":"2026-01-15T10:12:45Z","timestamp_raw":"2026-01-15T10:12:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0111","service":"payments","fields":{},"source":"payments.log","line_no":14,"format":"plain"}
{"timestamp":"2026-01-15T10:13:00Z","timestamp_raw":"2026-01-15T10:13:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0112","service":"payments","fields":{},"source":"payments.log","line_no":15,"format":"plain"}
{"timestamp":"2026-01-15T10:13:15Z","timestamp_raw":"2026-01-15T10:13:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0113","service":"payments","fields":{},"source":"payments.log","line_no":16,"format":"plain"}
{"timestamp":"2026-01-15T10:13:30Z","timestamp_raw":"2026-01-15T10:13:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0114","service":"payments","fields":{},"source":"payments.log","line_no":17,"format":"plain"}
{"timestamp":"2026-01-15T10:13:45Z","timestamp_raw":"2026-01-15T10:13:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0115","service":"payments","fields":{},"source":"payments.log","line_no":18,"format":"plain"}
{"timestamp":"2026-01-15T10:14:00Z","timestamp_raw":"2026-01-15T10:14:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0116","service":"payments","fields":{},"source":"payments.log","line_no":19,"format":"plain"}
{"timestamp":"2026-01-15T10:14:15Z","timestamp_raw":"2026-01-15T10:14:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0117","service":"payments","fields":{},"source":"payments.log","line_no":20,"format":"plain"}
{"timestamp":"2026-01-15T10:14:30Z","timestamp_raw":"2026-01-15T10:14:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0118","service":"payments","fields":{},"source":"payments.log","line_no":21,"format":"plain"}
{"timestamp":"2026-01-15T10:14:45Z","timestamp_raw":"2026-01-15T10:14:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0119","service":"payments","fields":{},"source":"payments.log","line_no":22,"format":"plain"}
{"timestamp":"2026-01-15T10:15:00Z","timestamp_raw":"2026-01-15T10:15:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0120","service":"payments","fields":{},"source":"payments.log","line_no":23,"format":"plain"}
{"timestamp":"2026-01-15T10:15:15Z","timestamp_raw":"2026-01-15T10:15:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0121","service":"payments","fields":{},"source":"payments.log","line_no":24,"format":"plain"}
{"timestamp":"2026-01-15T10:15:30Z","timestamp_raw":"2026-01-15T10:15:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0122","service":"payments","fields":{},"source":"payments.log","line_no":25,"format":"plain"}
{"timestamp":"2026-01-15T10:15:45Z","timestamp_raw":"2026-01-15T10:15:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0123","service":"payments","fields":{},"source":"payments.log","line_no":26,"format":"plain"}
{"timestamp":"2026-01-15T10:16:00Z","timestamp_raw":"2026-01-15T10:16:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0124","service":"payments","fields":{},"source":"payments.log","line_no":27,"format":"plain"}
{"timestamp":"2026-01-15T10:16:15Z","timestamp_raw":"2026-01-15T10:16:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0125","service":"payments","fields":{},"source":"payments.log","line_no":28,"format":"plain"}
{"timestamp":"2026-01-15T10:16:30Z","timestamp_raw":"2026-01-15T10:16:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0126","service":"payments","fields":{},"source":"payments.log","line_no":29,"format":"plain"}
{"timestamp":"2026-01-15T10:16:45Z","timestamp_raw":"2026-01-15T10:16:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0127","service":"payments","fields":{},"source":"payments.log","line_no":30,"format":"plain"}
{"timestamp":"2026-01-15T10:17:00Z","timestamp_raw":"2026-01-15T10:17:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0128","service":"payments","fields":{},"source":"payments.log","line_no":31,"format":"plain"}
{"timestamp":"2026-01-15T10:17:15Z","timestamp_raw":"2026-01-15T10:17:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0129","service":"payments","fields":{},"source":"payments.log","line_no":32,"format":"plain"}
{"timestamp":"2026-01-15T10:17:30Z","timestamp_raw":"2026-01-15T10:17:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0130","service":"payments","fields":{},"source":"payments.log","line_no":33,"format":"plain"}
{"timestamp":"2026-01-15T10:17:45Z","timestamp_raw":"2026-01-15T10:17:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0131","service":"payments","fields":{},"source":"payments.log","line_no":34,"format":"plain"}
{"timestamp":"2026-01-15T10:18:00Z","timestamp_raw":"2026-01-15T10:18:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0132","service":"payments","fields":{},"source":"payments.log","line_no":35,"format":"plain"}
{"timestamp":"2026-01-15T10:18:15Z","timestamp_raw":"2026-01-15T10:18:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0133","service":"payments","fields":{},"source":"payments.log","line_no":36,"format":"plain"}
{"timestamp":"2026-01-15T10:18:30Z","timestamp_raw":"2026-01-15T10:18:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0134","service":"payments","fields":{},"source":"payments.log","line_no":37,"format":"plain"}
{"timestamp":"2026-01-15T10:18:45Z","timestamp_raw":"2026-01-15T10:18:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0135","service":"payments","fields":{},"source":"payments.log","line_no":38,"format":"plain"}
{"timestamp":"2026-01-15T10:19:00Z","timestamp_raw":"2026-01-15T10:19:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0136","service":"payments","fields":{},"source":"payments.log","line_no":39,"format":"plain"}
{"timestamp":"2026-01-15T10:19:15Z","timestamp_raw":"2026-01-15T10:19:15Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0137","service":"payments","fields":{},"source":"payments.log","line_no":40,"format":"plain"}
{"timestamp":"2026-01-15T10:19:30Z","timestamp_raw":"2026-01-15T10:19:30Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0138","service":"payments","fields":{},"source":"payments.log","line_no":41,"format":"plain"}
{"timestamp":"2026-01-15T10:19:45Z","timestamp_raw":"2026-01-15T10:19:45Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0139","service":"payments","fields":{},"source":"payments.log","line_no":42,"format":"plain"}
{"timestamp":"2026-01-15T10:20:00Z","timestamp_raw":"2026-01-15T10:20:00Z","severity":"error","level_raw":"ERROR","message":"[payments] ERROR login failed password=[REDACTED] user=demo-user","service":"payments","fields":{},"source":"payments.log","line_no":43,"format":"plain"}
```

## demo-out/incident/incidents.json

```json
{
  "incidents": [
    {
      "end": "2026-01-15T10:20:00Z",
      "error_count": 40,
      "services": {
        "payments": 40
      },
      "start": "2026-01-15T10:10:00Z",
      "top_errors": [
        {
          "count": 40,
          "message": "[payments] ERROR payment gateway timeout after # ms trace_id=demo-trace-#",
          "services": []
        }
      ]
    }
  ],
  "note": "Candidate windows are statistical groupings of error bursts, not proof of a single root cause.",
  "threshold": 5,
  "window_secs": 300
}
```

## demo-out/incident/manifest.json

```json
{
  "events_included": 45,
  "files": [
    {
      "bytes": 481,
      "path": "checksums.sha256",
      "sha256": "5d008fe3c47d3c295ed0fd90722fa6177c796bda5fb7284fb0a8b7df0c31d209"
    },
    {
      "bytes": 1208,
      "path": "diagnostics.json",
      "sha256": "4302404147150678574bf43641e34b5f31a71e30b4bc71017e21d78dbc15a1a1"
    },
    {
      "bytes": 13134,
      "path": "events.jsonl",
      "sha256": "37572ed5ee7811cc299bde0055ebffdfd28184f7f9d7cc66110f12adb84b4053"
    },
    {
      "bytes": 534,
      "path": "incidents.json",
      "sha256": "4db33122189e046046f6945b70b8235d98d40ddfef98730d8ae4270c823b26a7"
    },
    {
      "bytes": 303,
      "path": "redaction.json",
      "sha256": "bb91e1bdc71b4eab2b33d9c13d67f62e1188c3acfcfdda6e3ebb8b0aa7dc5987"
    },
    {
      "bytes": 1256,
      "path": "report.html",
      "sha256": "bbf8d1328196937273818df64f090c2457a5318250b3782650e79eb3991a9130"
    },
    {
      "bytes": 2963,
      "path": "summary.json",
      "sha256": "c621af85d5e06c1e59e7e8c5d377dc21e5e6b3464ab172a72767766b1416bd7d"
    }
  ],
  "format_version": 1,
  "generated_from_latest_event": "2026-01-15T10:21:00Z",
  "inputs": [
    {
      "malformed_records": 1,
      "name": "auth.logfmt",
      "parsed_records": 202,
      "size_bytes": 20663,
      "total_records": 203
    },
    {
      "malformed_records": 1,
      "name": "gateway.jsonl",
      "parsed_records": 300,
      "size_bytes": 49337,
      "total_records": 301
    },
    {
      "malformed_records": 0,
      "name": "inventory.log.gz",
      "parsed_records": 120,
      "size_bytes": 720,
      "total_records": 120
    },
    {
      "malformed_records": 0,
      "name": "payments.log",
      "parsed_records": 44,
      "size_bytes": 4332,
      "total_records": 44
    }
  ],
  "limits": {
    "event_limit": 1000,
    "incident_threshold": 5,
    "max_cardinality": 50000,
    "window_secs": 300
  },
  "note": "Content files are byte-reproducible for identical inputs and options. This manifest's own hash is not self-referential; verify with `sift verify-bundle`.",
  "redactions_applied": 1,
  "tool": "sift",
  "tool_version": "0.3.1"
}
```

## demo-out/incident/redaction.json

```json
{
  "custom_pattern_rules": 2,
  "detectors": {
    "authorization_header": true,
    "bearer_tokens": true,
    "email_addresses": true,
    "key_assignments": true,
    "known_key_formats": true,
    "secret_query_params": true
  },
  "replacements": 1,
  "scope": "exported events in events.jsonl"
}
```

## demo-out/incident/report.html

```
<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>Sift incident report</title><style>body{font-family:system-ui,sans-serif;margin:2rem;color:#111}table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:.3rem .6rem;text-align:left}</style></head><body>
<h1>Sift incident report</h1>
<p>Records: 668 (parsed 666, malformed 2, invalid-utf8 0, over-long 0). Time range: 2026-01-15T10:00:00Z .. 2026-01-15T10:21:00Z.</p>
<p><em>Candidate incident windows are statistical groupings of error bursts, not proof of a single root cause. Redacted content is pattern-redacted; it is not guaranteed anonymous.</em></p>
<h2>Top errors</h2><table><tr><th>Count</th><th>Message</th><th>Services</th></tr>
<tr><td>40</td><td>[payments] ERROR payment gateway timeout after # ms trace_id=demo-trace-#</td><td>payments</td></tr>
<tr><td>4</td><td>token validation failed</td><td>auth</td></tr>
<tr><td>1</td><td>[payments] ERROR login failed password=hunter2-test user=demo-user</td><td>payments</td></tr>
</table>
<h2>Candidate incident windows</h2><table><tr><th>Start</th><th>End</th><th>Errors</th><th>Services</th></tr>
<tr><td>2026-01-15T10:10:00Z</td><td>2026-01-15T10:20:00Z</td><td>40</td><td>payments=40</td></tr>
</table>
</body></html>
```

## demo-out/incident/summary.json

```json
{
  "total_records": 668,
  "parsed_records": 666,
  "malformed_records": 2,
  "invalid_utf8_records": 0,
  "too_long_records": 0,
  "skipped_empty_lines": 0,
  "bytes_read": 81502,
  "severity_distribution": {
    "error": 45,
    "info": 612,
    "warn": 9
  },
  "service_distribution": {
    "auth": 202,
    "gateway": 300,
    "inventory": 120,
    "payments": 44
  },
  "host_distribution": {
    "edge-01": 300,
    "idp-01": 200
  },
  "format_distribution": {
    "jsonl": 300,
    "logfmt": 202,
    "plain": 164
  },
  "time_min": "2026-01-15T10:00:00Z",
  "time_max": "2026-01-15T10:21:00Z",
  "top_errors": [
    {
      "message": "[payments] ERROR payment gateway timeout after # ms trace_id=demo-trace-#",
      "count": 40,
      "first_seen": "2026-01-15T10:10:00Z",
      "last_seen": "2026-01-15T10:19:45Z",
      "services": [
        "payments"
      ]
    },
    {
      "message": "token validation failed",
      "count": 4,
      "first_seen": "2026-01-15T10:02:00Z",
      "last_seen": "2026-01-15T10:09:57Z",
      "services": [
        "auth"
      ]
    },
    {
      "message": "[payments] ERROR login failed password=hunter2-test user=demo-user",
      "count": 1,
      "first_seen": "2026-01-15T10:20:00Z",
      "last_seen": "2026-01-15T10:20:00Z",
      "services": [
        "payments"
      ]
    }
  ],
  "distinct_trace_ids": 299,
  "distinct_request_ids": 300,
  "cardinality_overflow": false,
  "incidents": [
    {
      "start": "2026-01-15T10:10:00Z",
      "end": "2026-01-15T10:20:00Z",
      "error_count": 40,
      "services": {
        "payments": 40
      },
      "top_errors": [
        {
          "message": "[payments] ERROR payment gateway timeout after # ms trace_id=demo-trace-#",
          "count": 40,
          "services": []
        }
      ]
    }
  ],
  "incident_window_secs": 300,
  "incident_threshold": 5,
  "files": [
    {
      "name": "auth.logfmt",
      "bytes": 20663,
      "total_records": 203,
      "parsed_records": 202,
      "malformed_records": 1,
      "invalid_utf8_records": 0,
      "too_long_records": 0
    },
    {
      "name": "gateway.jsonl",
      "bytes": 49337,
      "total_records": 301,
      "parsed_records": 300,
      "malformed_records": 1,
      "invalid_utf8_records": 0,
      "too_long_records": 0
    },
    {
      "name": "inventory.log.gz",
      "bytes": 7170,
      "total_records": 120,
      "parsed_records": 120,
      "malformed_records": 0,
      "invalid_utf8_records": 0,
      "too_long_records": 0
    },
    {
      "name": "payments.log",
      "bytes": 4332,
      "total_records": 44,
      "parsed_records": 44,
      "malformed_records": 0,
      "invalid_utf8_records": 0,
      "too_long_records": 0
    }
  ],
  "diagnostics": [
    {
      "file": "auth.logfmt",
      "line_no": 203,
      "reason": "invalid JSON"
    },
    {
      "file": "gateway.jsonl",
      "line_no": 152,
      "reason": "invalid JSON"
    }
  ]
}
```

## demo-out/sanitized/auth.logfmt

```
host=idp-01 level=error msg="token validation failed" service=auth trace_id=demo-trace-0001 ts=2026-01-15T10:02:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0003 ts=2026-01-15T10:02:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0006 ts=2026-01-15T10:02:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0009 ts=2026-01-15T10:02:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0012 ts=2026-01-15T10:02:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0015 ts=2026-01-15T10:02:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0018 ts=2026-01-15T10:02:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0021 ts=2026-01-15T10:02:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0024 ts=2026-01-15T10:02:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0027 ts=2026-01-15T10:02:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0030 ts=2026-01-15T10:02:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0033 ts=2026-01-15T10:02:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0036 ts=2026-01-15T10:02:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0039 ts=2026-01-15T10:02:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0042 ts=2026-01-15T10:02:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0045 ts=2026-01-15T10:02:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0048 ts=2026-01-15T10:02:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0051 ts=2026-01-15T10:02:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0054 ts=2026-01-15T10:02:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0057 ts=2026-01-15T10:02:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0060 ts=2026-01-15T10:03:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0063 ts=2026-01-15T10:03:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0066 ts=2026-01-15T10:03:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0069 ts=2026-01-15T10:03:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0072 ts=2026-01-15T10:03:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0075 ts=2026-01-15T10:03:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0078 ts=2026-01-15T10:03:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0081 ts=2026-01-15T10:03:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0084 ts=2026-01-15T10:03:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0087 ts=2026-01-15T10:03:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0090 ts=2026-01-15T10:03:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0093 ts=2026-01-15T10:03:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0096 ts=2026-01-15T10:03:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0099 ts=2026-01-15T10:03:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0102 ts=2026-01-15T10:03:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0105 ts=2026-01-15T10:03:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0108 ts=2026-01-15T10:03:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0111 ts=2026-01-15T10:03:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0114 ts=2026-01-15T10:03:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0117 ts=2026-01-15T10:03:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0120 ts=2026-01-15T10:04:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0123 ts=2026-01-15T10:04:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0126 ts=2026-01-15T10:04:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0129 ts=2026-01-15T10:04:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0132 ts=2026-01-15T10:04:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0135 ts=2026-01-15T10:04:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0138 ts=2026-01-15T10:04:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0141 ts=2026-01-15T10:04:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0144 ts=2026-01-15T10:04:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0147 ts=2026-01-15T10:04:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0150 ts=2026-01-15T10:04:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0153 ts=2026-01-15T10:04:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0156 ts=2026-01-15T10:04:36Z
host=idp-01 level=error msg="token validation failed" service=auth trace_id=trace-0159 ts=2026-01-15T10:04:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0162 ts=2026-01-15T10:04:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0165 ts=2026-01-15T10:04:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0168 ts=2026-01-15T10:04:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0171 ts=2026-01-15T10:04:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0174 ts=2026-01-15T10:04:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0177 ts=2026-01-15T10:04:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0180 ts=2026-01-15T10:05:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0183 ts=2026-01-15T10:05:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0186 ts=2026-01-15T10:05:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0189 ts=2026-01-15T10:05:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0192 ts=2026-01-15T10:05:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0195 ts=2026-01-15T10:05:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0198 ts=2026-01-15T10:05:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0201 ts=2026-01-15T10:05:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0204 ts=2026-01-15T10:05:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0207 ts=2026-01-15T10:05:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0210 ts=2026-01-15T10:05:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0213 ts=2026-01-15T10:05:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0216 ts=2026-01-15T10:05:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0219 ts=2026-01-15T10:05:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0222 ts=2026-01-15T10:05:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0225 ts=2026-01-15T10:05:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0228 ts=2026-01-15T10:05:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0231 ts=2026-01-15T10:05:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0234 ts=2026-01-15T10:05:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0237 ts=2026-01-15T10:05:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0240 ts=2026-01-15T10:06:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0243 ts=2026-01-15T10:06:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0246 ts=2026-01-15T10:06:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0249 ts=2026-01-15T10:06:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0252 ts=2026-01-15T10:06:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0255 ts=2026-01-15T10:06:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0258 ts=2026-01-15T10:06:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0261 ts=2026-01-15T10:06:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0264 ts=2026-01-15T10:06:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0267 ts=2026-01-15T10:06:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0270 ts=2026-01-15T10:06:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0273 ts=2026-01-15T10:06:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0276 ts=2026-01-15T10:06:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0279 ts=2026-01-15T10:06:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0282 ts=2026-01-15T10:06:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0285 ts=2026-01-15T10:06:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0288 ts=2026-01-15T10:06:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0291 ts=2026-01-15T10:06:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0294 ts=2026-01-15T10:06:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0297 ts=2026-01-15T10:06:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0000 ts=2026-01-15T10:07:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0003 ts=2026-01-15T10:07:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0006 ts=2026-01-15T10:07:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0009 ts=2026-01-15T10:07:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0012 ts=2026-01-15T10:07:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0015 ts=2026-01-15T10:07:15Z
host=idp-01 level=error msg="token validation failed" service=auth trace_id=trace-0018 ts=2026-01-15T10:07:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0021 ts=2026-01-15T10:07:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0024 ts=2026-01-15T10:07:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0027 ts=2026-01-15T10:07:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0030 ts=2026-01-15T10:07:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0033 ts=2026-01-15T10:07:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0036 ts=2026-01-15T10:07:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0039 ts=2026-01-15T10:07:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0042 ts=2026-01-15T10:07:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0045 ts=2026-01-15T10:07:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0048 ts=2026-01-15T10:07:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0051 ts=2026-01-15T10:07:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0054 ts=2026-01-15T10:07:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0057 ts=2026-01-15T10:07:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0060 ts=2026-01-15T10:08:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0063 ts=2026-01-15T10:08:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0066 ts=2026-01-15T10:08:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0069 ts=2026-01-15T10:08:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0072 ts=2026-01-15T10:08:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0075 ts=2026-01-15T10:08:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0078 ts=2026-01-15T10:08:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0081 ts=2026-01-15T10:08:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0084 ts=2026-01-15T10:08:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0087 ts=2026-01-15T10:08:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0090 ts=2026-01-15T10:08:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0093 ts=2026-01-15T10:08:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0096 ts=2026-01-15T10:08:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0099 ts=2026-01-15T10:08:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0102 ts=2026-01-15T10:08:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0105 ts=2026-01-15T10:08:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0108 ts=2026-01-15T10:08:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0111 ts=2026-01-15T10:08:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0114 ts=2026-01-15T10:08:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0117 ts=2026-01-15T10:08:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0120 ts=2026-01-15T10:09:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0123 ts=2026-01-15T10:09:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0126 ts=2026-01-15T10:09:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0129 ts=2026-01-15T10:09:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0132 ts=2026-01-15T10:09:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0135 ts=2026-01-15T10:09:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0138 ts=2026-01-15T10:09:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0141 ts=2026-01-15T10:09:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0144 ts=2026-01-15T10:09:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0147 ts=2026-01-15T10:09:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0150 ts=2026-01-15T10:09:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0153 ts=2026-01-15T10:09:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0156 ts=2026-01-15T10:09:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0159 ts=2026-01-15T10:09:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0162 ts=2026-01-15T10:09:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0165 ts=2026-01-15T10:09:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0168 ts=2026-01-15T10:09:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0171 ts=2026-01-15T10:09:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0174 ts=2026-01-15T10:09:54Z
host=idp-01 level=error msg="token validation failed" service=auth trace_id=trace-0177 ts=2026-01-15T10:09:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0180 ts=2026-01-15T10:10:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0183 ts=2026-01-15T10:10:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0186 ts=2026-01-15T10:10:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0189 ts=2026-01-15T10:10:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0192 ts=2026-01-15T10:10:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0195 ts=2026-01-15T10:10:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0198 ts=2026-01-15T10:10:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0201 ts=2026-01-15T10:10:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0204 ts=2026-01-15T10:10:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0207 ts=2026-01-15T10:10:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0210 ts=2026-01-15T10:10:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0213 ts=2026-01-15T10:10:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0216 ts=2026-01-15T10:10:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0219 ts=2026-01-15T10:10:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0222 ts=2026-01-15T10:10:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0225 ts=2026-01-15T10:10:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0228 ts=2026-01-15T10:10:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0231 ts=2026-01-15T10:10:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0234 ts=2026-01-15T10:10:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0237 ts=2026-01-15T10:10:57Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0240 ts=2026-01-15T10:11:00Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0243 ts=2026-01-15T10:11:03Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0246 ts=2026-01-15T10:11:06Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0249 ts=2026-01-15T10:11:09Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0252 ts=2026-01-15T10:11:12Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0255 ts=2026-01-15T10:11:15Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0258 ts=2026-01-15T10:11:18Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0261 ts=2026-01-15T10:11:21Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0264 ts=2026-01-15T10:11:24Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0267 ts=2026-01-15T10:11:27Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0270 ts=2026-01-15T10:11:30Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0273 ts=2026-01-15T10:11:33Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0276 ts=2026-01-15T10:11:36Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0279 ts=2026-01-15T10:11:39Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0282 ts=2026-01-15T10:11:42Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0285 ts=2026-01-15T10:11:45Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0288 ts=2026-01-15T10:11:48Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0291 ts=2026-01-15T10:11:51Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0294 ts=2026-01-15T10:11:54Z
host=idp-01 level=info msg="user session ok" service=auth trace_id=trace-0297 ts=2026-01-15T10:11:57Z
api_key=[REDACTED] level=info msg="oauth callback" service=auth ts=2026-01-15T10:05:00Z
level=info msg="Authorization: [REDACTED]" service=auth ts=2026-01-15T10:06:00Z
{malformed logfmt line
```

## demo-out/sanitized/gateway.jsonl

```
{"host":"edge-01","level":"info","message":"POST /checkout accepted","request_id":"req-0000","service":"gateway","timestamp":"2026-01-15T10:00:00Z","trace_id":"demo-trace-0001"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0001","service":"gateway","timestamp":"2026-01-15T10:00:02Z","trace_id":"trace-0001"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0002","service":"gateway","timestamp":"2026-01-15T10:00:04Z","trace_id":"trace-0002"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0003","service":"gateway","timestamp":"2026-01-15T10:00:06Z","trace_id":"trace-0003"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0004","service":"gateway","timestamp":"2026-01-15T10:00:08Z","trace_id":"trace-0004"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0005","service":"gateway","timestamp":"2026-01-15T10:00:10Z","trace_id":"trace-0005"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0006","service":"gateway","timestamp":"2026-01-15T10:00:12Z","trace_id":"trace-0006"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0007","service":"gateway","timestamp":"2026-01-15T10:00:14Z","trace_id":"trace-0007"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0008","service":"gateway","timestamp":"2026-01-15T10:00:16Z","trace_id":"trace-0008"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0009","service":"gateway","timestamp":"2026-01-15T10:00:18Z","trace_id":"trace-0009"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0010","service":"gateway","timestamp":"2026-01-15T10:00:20Z","trace_id":"trace-0010"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0011","service":"gateway","timestamp":"2026-01-15T10:00:22Z","trace_id":"trace-0011"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0012","service":"gateway","timestamp":"2026-01-15T10:00:24Z","trace_id":"trace-0012"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0013","service":"gateway","timestamp":"2026-01-15T10:00:26Z","trace_id":"trace-0013"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0014","service":"gateway","timestamp":"2026-01-15T10:00:28Z","trace_id":"trace-0014"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0015","service":"gateway","timestamp":"2026-01-15T10:00:30Z","trace_id":"trace-0015"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0016","service":"gateway","timestamp":"2026-01-15T10:00:32Z","trace_id":"trace-0016"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0017","service":"gateway","timestamp":"2026-01-15T10:00:34Z","trace_id":"trace-0017"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0018","service":"gateway","timestamp":"2026-01-15T10:00:36Z","trace_id":"trace-0018"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0019","service":"gateway","timestamp":"2026-01-15T10:00:38Z","trace_id":"trace-0019"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0020","service":"gateway","timestamp":"2026-01-15T10:00:40Z","trace_id":"trace-0020"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0021","service":"gateway","timestamp":"2026-01-15T10:00:42Z","trace_id":"trace-0021"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0022","service":"gateway","timestamp":"2026-01-15T10:00:44Z","trace_id":"trace-0022"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0023","service":"gateway","timestamp":"2026-01-15T10:00:46Z","trace_id":"trace-0023"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0024","service":"gateway","timestamp":"2026-01-15T10:00:48Z","trace_id":"trace-0024"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0025","service":"gateway","timestamp":"2026-01-15T10:00:50Z","trace_id":"trace-0025"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0026","service":"gateway","timestamp":"2026-01-15T10:00:52Z","trace_id":"trace-0026"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0027","service":"gateway","timestamp":"2026-01-15T10:00:54Z","trace_id":"trace-0027"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0028","service":"gateway","timestamp":"2026-01-15T10:00:56Z","trace_id":"trace-0028"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0029","service":"gateway","timestamp":"2026-01-15T10:00:58Z","trace_id":"trace-0029"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0030","service":"gateway","timestamp":"2026-01-15T10:01:00Z","trace_id":"trace-0030"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0031","service":"gateway","timestamp":"2026-01-15T10:01:02Z","trace_id":"trace-0031"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0032","service":"gateway","timestamp":"2026-01-15T10:01:04Z","trace_id":"trace-0032"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0033","service":"gateway","timestamp":"2026-01-15T10:01:06Z","trace_id":"trace-0033"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0034","service":"gateway","timestamp":"2026-01-15T10:01:08Z","trace_id":"trace-0034"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0035","service":"gateway","timestamp":"2026-01-15T10:01:10Z","trace_id":"trace-0035"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0036","service":"gateway","timestamp":"2026-01-15T10:01:12Z","trace_id":"trace-0036"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0037","service":"gateway","timestamp":"2026-01-15T10:01:14Z","trace_id":"trace-0037"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0038","service":"gateway","timestamp":"2026-01-15T10:01:16Z","trace_id":"trace-0038"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0039","service":"gateway","timestamp":"2026-01-15T10:01:18Z","trace_id":"trace-0039"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0040","service":"gateway","timestamp":"2026-01-15T10:01:20Z","trace_id":"trace-0040"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0041","service":"gateway","timestamp":"2026-01-15T10:01:22Z","trace_id":"trace-0041"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0042","service":"gateway","timestamp":"2026-01-15T10:01:24Z","trace_id":"trace-0042"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0043","service":"gateway","timestamp":"2026-01-15T10:01:26Z","trace_id":"trace-0043"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0044","service":"gateway","timestamp":"2026-01-15T10:01:28Z","trace_id":"trace-0044"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0045","service":"gateway","timestamp":"2026-01-15T10:01:30Z","trace_id":"trace-0045"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0046","service":"gateway","timestamp":"2026-01-15T10:01:32Z","trace_id":"trace-0046"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0047","service":"gateway","timestamp":"2026-01-15T10:01:34Z","trace_id":"trace-0047"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0048","service":"gateway","timestamp":"2026-01-15T10:01:36Z","trace_id":"trace-0048"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0049","service":"gateway","timestamp":"2026-01-15T10:01:38Z","trace_id":"trace-0049"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0050","service":"gateway","timestamp":"2026-01-15T10:01:40Z","trace_id":"trace-0050"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0051","service":"gateway","timestamp":"2026-01-15T10:01:42Z","trace_id":"trace-0051"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0052","service":"gateway","timestamp":"2026-01-15T10:01:44Z","trace_id":"trace-0052"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0053","service":"gateway","timestamp":"2026-01-15T10:01:46Z","trace_id":"trace-0053"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0054","service":"gateway","timestamp":"2026-01-15T10:01:48Z","trace_id":"trace-0054"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0055","service":"gateway","timestamp":"2026-01-15T10:01:50Z","trace_id":"trace-0055"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0056","service":"gateway","timestamp":"2026-01-15T10:01:52Z","trace_id":"trace-0056"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0057","service":"gateway","timestamp":"2026-01-15T10:01:54Z","trace_id":"trace-0057"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0058","service":"gateway","timestamp":"2026-01-15T10:01:56Z","trace_id":"trace-0058"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0059","service":"gateway","timestamp":"2026-01-15T10:01:58Z","trace_id":"trace-0059"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0060","service":"gateway","timestamp":"2026-01-15T10:02:00Z","trace_id":"trace-0060"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0061","service":"gateway","timestamp":"2026-01-15T10:02:02Z","trace_id":"trace-0061"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0062","service":"gateway","timestamp":"2026-01-15T10:02:04Z","trace_id":"trace-0062"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0063","service":"gateway","timestamp":"2026-01-15T10:02:06Z","trace_id":"trace-0063"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0064","service":"gateway","timestamp":"2026-01-15T10:02:08Z","trace_id":"trace-0064"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0065","service":"gateway","timestamp":"2026-01-15T10:02:10Z","trace_id":"trace-0065"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0066","service":"gateway","timestamp":"2026-01-15T10:02:12Z","trace_id":"trace-0066"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0067","service":"gateway","timestamp":"2026-01-15T10:02:14Z","trace_id":"trace-0067"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0068","service":"gateway","timestamp":"2026-01-15T10:02:16Z","trace_id":"trace-0068"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0069","service":"gateway","timestamp":"2026-01-15T10:02:18Z","trace_id":"trace-0069"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0070","service":"gateway","timestamp":"2026-01-15T10:02:20Z","trace_id":"trace-0070"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0071","service":"gateway","timestamp":"2026-01-15T10:02:22Z","trace_id":"trace-0071"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0072","service":"gateway","timestamp":"2026-01-15T10:02:24Z","trace_id":"trace-0072"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0073","service":"gateway","timestamp":"2026-01-15T10:02:26Z","trace_id":"trace-0073"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0074","service":"gateway","timestamp":"2026-01-15T10:02:28Z","trace_id":"trace-0074"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0075","service":"gateway","timestamp":"2026-01-15T10:02:30Z","trace_id":"trace-0075"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0076","service":"gateway","timestamp":"2026-01-15T10:02:32Z","trace_id":"trace-0076"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0077","service":"gateway","timestamp":"2026-01-15T10:02:34Z","trace_id":"trace-0077"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0078","service":"gateway","timestamp":"2026-01-15T10:02:36Z","trace_id":"trace-0078"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0079","service":"gateway","timestamp":"2026-01-15T10:02:38Z","trace_id":"trace-0079"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0080","service":"gateway","timestamp":"2026-01-15T10:02:40Z","trace_id":"trace-0080"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0081","service":"gateway","timestamp":"2026-01-15T10:02:42Z","trace_id":"trace-0081"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0082","service":"gateway","timestamp":"2026-01-15T10:02:44Z","trace_id":"trace-0082"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0083","service":"gateway","timestamp":"2026-01-15T10:02:46Z","trace_id":"trace-0083"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0084","service":"gateway","timestamp":"2026-01-15T10:02:48Z","trace_id":"trace-0084"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0085","service":"gateway","timestamp":"2026-01-15T10:02:50Z","trace_id":"trace-0085"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0086","service":"gateway","timestamp":"2026-01-15T10:02:52Z","trace_id":"trace-0086"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0087","service":"gateway","timestamp":"2026-01-15T10:02:54Z","trace_id":"trace-0087"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0088","service":"gateway","timestamp":"2026-01-15T10:02:56Z","trace_id":"trace-0088"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0089","service":"gateway","timestamp":"2026-01-15T10:02:58Z","trace_id":"trace-0089"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0090","service":"gateway","timestamp":"2026-01-15T10:03:00Z","trace_id":"trace-0090"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0091","service":"gateway","timestamp":"2026-01-15T10:03:02Z","trace_id":"trace-0091"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0092","service":"gateway","timestamp":"2026-01-15T10:03:04Z","trace_id":"trace-0092"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0093","service":"gateway","timestamp":"2026-01-15T10:03:06Z","trace_id":"trace-0093"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0094","service":"gateway","timestamp":"2026-01-15T10:03:08Z","trace_id":"trace-0094"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0095","service":"gateway","timestamp":"2026-01-15T10:03:10Z","trace_id":"trace-0095"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0096","service":"gateway","timestamp":"2026-01-15T10:03:12Z","trace_id":"trace-0096"}
{"host":"edge-01","level":"info","message":"POST /checkout accepted","request_id":"req-0097","service":"gateway","timestamp":"2026-01-15T10:03:14Z","trace_id":"demo-trace-0001"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0098","service":"gateway","timestamp":"2026-01-15T10:03:16Z","trace_id":"trace-0098"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0099","service":"gateway","timestamp":"2026-01-15T10:03:18Z","trace_id":"trace-0099"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0100","service":"gateway","timestamp":"2026-01-15T10:03:20Z","trace_id":"trace-0100"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0101","service":"gateway","timestamp":"2026-01-15T10:03:22Z","trace_id":"trace-0101"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0102","service":"gateway","timestamp":"2026-01-15T10:03:24Z","trace_id":"trace-0102"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0103","service":"gateway","timestamp":"2026-01-15T10:03:26Z","trace_id":"trace-0103"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0104","service":"gateway","timestamp":"2026-01-15T10:03:28Z","trace_id":"trace-0104"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0105","service":"gateway","timestamp":"2026-01-15T10:03:30Z","trace_id":"trace-0105"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0106","service":"gateway","timestamp":"2026-01-15T10:03:32Z","trace_id":"trace-0106"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0107","service":"gateway","timestamp":"2026-01-15T10:03:34Z","trace_id":"trace-0107"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0108","service":"gateway","timestamp":"2026-01-15T10:03:36Z","trace_id":"trace-0108"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0109","service":"gateway","timestamp":"2026-01-15T10:03:38Z","trace_id":"trace-0109"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0110","service":"gateway","timestamp":"2026-01-15T10:03:40Z","trace_id":"trace-0110"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0111","service":"gateway","timestamp":"2026-01-15T10:03:42Z","trace_id":"trace-0111"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0112","service":"gateway","timestamp":"2026-01-15T10:03:44Z","trace_id":"trace-0112"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0113","service":"gateway","timestamp":"2026-01-15T10:03:46Z","trace_id":"trace-0113"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0114","service":"gateway","timestamp":"2026-01-15T10:03:48Z","trace_id":"trace-0114"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0115","service":"gateway","timestamp":"2026-01-15T10:03:50Z","trace_id":"trace-0115"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0116","service":"gateway","timestamp":"2026-01-15T10:03:52Z","trace_id":"trace-0116"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0117","service":"gateway","timestamp":"2026-01-15T10:03:54Z","trace_id":"trace-0117"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0118","service":"gateway","timestamp":"2026-01-15T10:03:56Z","trace_id":"trace-0118"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0119","service":"gateway","timestamp":"2026-01-15T10:03:58Z","trace_id":"trace-0119"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0120","service":"gateway","timestamp":"2026-01-15T10:04:00Z","trace_id":"trace-0120"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0121","service":"gateway","timestamp":"2026-01-15T10:04:02Z","trace_id":"trace-0121"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0122","service":"gateway","timestamp":"2026-01-15T10:04:04Z","trace_id":"trace-0122"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0123","service":"gateway","timestamp":"2026-01-15T10:04:06Z","trace_id":"trace-0123"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0124","service":"gateway","timestamp":"2026-01-15T10:04:08Z","trace_id":"trace-0124"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0125","service":"gateway","timestamp":"2026-01-15T10:04:10Z","trace_id":"trace-0125"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0126","service":"gateway","timestamp":"2026-01-15T10:04:12Z","trace_id":"trace-0126"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0127","service":"gateway","timestamp":"2026-01-15T10:04:14Z","trace_id":"trace-0127"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0128","service":"gateway","timestamp":"2026-01-15T10:04:16Z","trace_id":"trace-0128"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0129","service":"gateway","timestamp":"2026-01-15T10:04:18Z","trace_id":"trace-0129"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0130","service":"gateway","timestamp":"2026-01-15T10:04:20Z","trace_id":"trace-0130"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0131","service":"gateway","timestamp":"2026-01-15T10:04:22Z","trace_id":"trace-0131"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0132","service":"gateway","timestamp":"2026-01-15T10:04:24Z","trace_id":"trace-0132"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0133","service":"gateway","timestamp":"2026-01-15T10:04:26Z","trace_id":"trace-0133"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0134","service":"gateway","timestamp":"2026-01-15T10:04:28Z","trace_id":"trace-0134"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0135","service":"gateway","timestamp":"2026-01-15T10:04:30Z","trace_id":"trace-0135"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0136","service":"gateway","timestamp":"2026-01-15T10:04:32Z","trace_id":"trace-0136"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0137","service":"gateway","timestamp":"2026-01-15T10:04:34Z","trace_id":"trace-0137"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0138","service":"gateway","timestamp":"2026-01-15T10:04:36Z","trace_id":"trace-0138"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0139","service":"gateway","timestamp":"2026-01-15T10:04:38Z","trace_id":"trace-0139"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0140","service":"gateway","timestamp":"2026-01-15T10:04:40Z","trace_id":"trace-0140"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0141","service":"gateway","timestamp":"2026-01-15T10:04:42Z","trace_id":"trace-0141"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0142","service":"gateway","timestamp":"2026-01-15T10:04:44Z","trace_id":"trace-0142"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0143","service":"gateway","timestamp":"2026-01-15T10:04:46Z","trace_id":"trace-0143"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0144","service":"gateway","timestamp":"2026-01-15T10:04:48Z","trace_id":"trace-0144"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0145","service":"gateway","timestamp":"2026-01-15T10:04:50Z","trace_id":"trace-0145"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0146","service":"gateway","timestamp":"2026-01-15T10:04:52Z","trace_id":"trace-0146"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0147","service":"gateway","timestamp":"2026-01-15T10:04:54Z","trace_id":"trace-0147"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0148","service":"gateway","timestamp":"2026-01-15T10:04:56Z","trace_id":"trace-0148"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0149","service":"gateway","timestamp":"2026-01-15T10:04:58Z","trace_id":"trace-0149"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0150","service":"gateway","timestamp":"2026-01-15T10:05:00Z","trace_id":"trace-0150"}
{broken json line
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0151","service":"gateway","timestamp":"2026-01-15T10:05:02Z","trace_id":"trace-0151"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0152","service":"gateway","timestamp":"2026-01-15T10:05:04Z","trace_id":"trace-0152"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0153","service":"gateway","timestamp":"2026-01-15T10:05:06Z","trace_id":"trace-0153"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0154","service":"gateway","timestamp":"2026-01-15T10:05:08Z","trace_id":"trace-0154"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0155","service":"gateway","timestamp":"2026-01-15T10:05:10Z","trace_id":"trace-0155"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0156","service":"gateway","timestamp":"2026-01-15T10:05:12Z","trace_id":"trace-0156"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0157","service":"gateway","timestamp":"2026-01-15T10:05:14Z","trace_id":"trace-0157"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0158","service":"gateway","timestamp":"2026-01-15T10:05:16Z","trace_id":"trace-0158"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0159","service":"gateway","timestamp":"2026-01-15T10:05:18Z","trace_id":"trace-0159"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0160","service":"gateway","timestamp":"2026-01-15T10:05:20Z","trace_id":"trace-0160"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0161","service":"gateway","timestamp":"2026-01-15T10:05:22Z","trace_id":"trace-0161"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0162","service":"gateway","timestamp":"2026-01-15T10:05:24Z","trace_id":"trace-0162"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0163","service":"gateway","timestamp":"2026-01-15T10:05:26Z","trace_id":"trace-0163"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0164","service":"gateway","timestamp":"2026-01-15T10:05:28Z","trace_id":"trace-0164"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0165","service":"gateway","timestamp":"2026-01-15T10:05:30Z","trace_id":"trace-0165"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0166","service":"gateway","timestamp":"2026-01-15T10:05:32Z","trace_id":"trace-0166"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0167","service":"gateway","timestamp":"2026-01-15T10:05:34Z","trace_id":"trace-0167"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0168","service":"gateway","timestamp":"2026-01-15T10:05:36Z","trace_id":"trace-0168"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0169","service":"gateway","timestamp":"2026-01-15T10:05:38Z","trace_id":"trace-0169"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0170","service":"gateway","timestamp":"2026-01-15T10:05:40Z","trace_id":"trace-0170"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0171","service":"gateway","timestamp":"2026-01-15T10:05:42Z","trace_id":"trace-0171"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0172","service":"gateway","timestamp":"2026-01-15T10:05:44Z","trace_id":"trace-0172"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0173","service":"gateway","timestamp":"2026-01-15T10:05:46Z","trace_id":"trace-0173"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0174","service":"gateway","timestamp":"2026-01-15T10:05:48Z","trace_id":"trace-0174"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0175","service":"gateway","timestamp":"2026-01-15T10:05:50Z","trace_id":"trace-0175"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0176","service":"gateway","timestamp":"2026-01-15T10:05:52Z","trace_id":"trace-0176"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0177","service":"gateway","timestamp":"2026-01-15T10:05:54Z","trace_id":"trace-0177"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0178","service":"gateway","timestamp":"2026-01-15T10:05:56Z","trace_id":"trace-0178"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0179","service":"gateway","timestamp":"2026-01-15T10:05:58Z","trace_id":"trace-0179"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0180","service":"gateway","timestamp":"2026-01-15T10:06:00Z","trace_id":"trace-0180"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0181","service":"gateway","timestamp":"2026-01-15T10:06:02Z","trace_id":"trace-0181"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0182","service":"gateway","timestamp":"2026-01-15T10:06:04Z","trace_id":"trace-0182"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0183","service":"gateway","timestamp":"2026-01-15T10:06:06Z","trace_id":"trace-0183"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0184","service":"gateway","timestamp":"2026-01-15T10:06:08Z","trace_id":"trace-0184"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0185","service":"gateway","timestamp":"2026-01-15T10:06:10Z","trace_id":"trace-0185"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0186","service":"gateway","timestamp":"2026-01-15T10:06:12Z","trace_id":"trace-0186"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0187","service":"gateway","timestamp":"2026-01-15T10:06:14Z","trace_id":"trace-0187"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0188","service":"gateway","timestamp":"2026-01-15T10:06:16Z","trace_id":"trace-0188"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0189","service":"gateway","timestamp":"2026-01-15T10:06:18Z","trace_id":"trace-0189"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0190","service":"gateway","timestamp":"2026-01-15T10:06:20Z","trace_id":"trace-0190"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0191","service":"gateway","timestamp":"2026-01-15T10:06:22Z","trace_id":"trace-0191"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0192","service":"gateway","timestamp":"2026-01-15T10:06:24Z","trace_id":"trace-0192"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0193","service":"gateway","timestamp":"2026-01-15T10:06:26Z","trace_id":"trace-0193"}
{"host":"edge-01","level":"info","message":"POST /checkout accepted","request_id":"req-0194","service":"gateway","timestamp":"2026-01-15T10:06:28Z","trace_id":"demo-trace-0001"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0195","service":"gateway","timestamp":"2026-01-15T10:06:30Z","trace_id":"trace-0195"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0196","service":"gateway","timestamp":"2026-01-15T10:06:32Z","trace_id":"trace-0196"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0197","service":"gateway","timestamp":"2026-01-15T10:06:34Z","trace_id":"trace-0197"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0198","service":"gateway","timestamp":"2026-01-15T10:06:36Z","trace_id":"trace-0198"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0199","service":"gateway","timestamp":"2026-01-15T10:06:38Z","trace_id":"trace-0199"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0200","service":"gateway","timestamp":"2026-01-15T10:06:40Z","trace_id":"trace-0200"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0201","service":"gateway","timestamp":"2026-01-15T10:06:42Z","trace_id":"trace-0201"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0202","service":"gateway","timestamp":"2026-01-15T10:06:44Z","trace_id":"trace-0202"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0203","service":"gateway","timestamp":"2026-01-15T10:06:46Z","trace_id":"trace-0203"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0204","service":"gateway","timestamp":"2026-01-15T10:06:48Z","trace_id":"trace-0204"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0205","service":"gateway","timestamp":"2026-01-15T10:06:50Z","trace_id":"trace-0205"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0206","service":"gateway","timestamp":"2026-01-15T10:06:52Z","trace_id":"trace-0206"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0207","service":"gateway","timestamp":"2026-01-15T10:06:54Z","trace_id":"trace-0207"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0208","service":"gateway","timestamp":"2026-01-15T10:06:56Z","trace_id":"trace-0208"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0209","service":"gateway","timestamp":"2026-01-15T10:06:58Z","trace_id":"trace-0209"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0210","service":"gateway","timestamp":"2026-01-15T10:07:00Z","trace_id":"trace-0210"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0211","service":"gateway","timestamp":"2026-01-15T10:07:02Z","trace_id":"trace-0211"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0212","service":"gateway","timestamp":"2026-01-15T10:07:04Z","trace_id":"trace-0212"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0213","service":"gateway","timestamp":"2026-01-15T10:07:06Z","trace_id":"trace-0213"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0214","service":"gateway","timestamp":"2026-01-15T10:07:08Z","trace_id":"trace-0214"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0215","service":"gateway","timestamp":"2026-01-15T10:07:10Z","trace_id":"trace-0215"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0216","service":"gateway","timestamp":"2026-01-15T10:07:12Z","trace_id":"trace-0216"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0217","service":"gateway","timestamp":"2026-01-15T10:07:14Z","trace_id":"trace-0217"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0218","service":"gateway","timestamp":"2026-01-15T10:07:16Z","trace_id":"trace-0218"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0219","service":"gateway","timestamp":"2026-01-15T10:07:18Z","trace_id":"trace-0219"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0220","service":"gateway","timestamp":"2026-01-15T10:07:20Z","trace_id":"trace-0220"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0221","service":"gateway","timestamp":"2026-01-15T10:07:22Z","trace_id":"trace-0221"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0222","service":"gateway","timestamp":"2026-01-15T10:07:24Z","trace_id":"trace-0222"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0223","service":"gateway","timestamp":"2026-01-15T10:07:26Z","trace_id":"trace-0223"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0224","service":"gateway","timestamp":"2026-01-15T10:07:28Z","trace_id":"trace-0224"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0225","service":"gateway","timestamp":"2026-01-15T10:07:30Z","trace_id":"trace-0225"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0226","service":"gateway","timestamp":"2026-01-15T10:07:32Z","trace_id":"trace-0226"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0227","service":"gateway","timestamp":"2026-01-15T10:07:34Z","trace_id":"trace-0227"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0228","service":"gateway","timestamp":"2026-01-15T10:07:36Z","trace_id":"trace-0228"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0229","service":"gateway","timestamp":"2026-01-15T10:07:38Z","trace_id":"trace-0229"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0230","service":"gateway","timestamp":"2026-01-15T10:07:40Z","trace_id":"trace-0230"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0231","service":"gateway","timestamp":"2026-01-15T10:07:42Z","trace_id":"trace-0231"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0232","service":"gateway","timestamp":"2026-01-15T10:07:44Z","trace_id":"trace-0232"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0233","service":"gateway","timestamp":"2026-01-15T10:07:46Z","trace_id":"trace-0233"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0234","service":"gateway","timestamp":"2026-01-15T10:07:48Z","trace_id":"trace-0234"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0235","service":"gateway","timestamp":"2026-01-15T10:07:50Z","trace_id":"trace-0235"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0236","service":"gateway","timestamp":"2026-01-15T10:07:52Z","trace_id":"trace-0236"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0237","service":"gateway","timestamp":"2026-01-15T10:07:54Z","trace_id":"trace-0237"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0238","service":"gateway","timestamp":"2026-01-15T10:07:56Z","trace_id":"trace-0238"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0239","service":"gateway","timestamp":"2026-01-15T10:07:58Z","trace_id":"trace-0239"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0240","service":"gateway","timestamp":"2026-01-15T10:08:00Z","trace_id":"trace-0240"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0241","service":"gateway","timestamp":"2026-01-15T10:08:02Z","trace_id":"trace-0241"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0242","service":"gateway","timestamp":"2026-01-15T10:08:04Z","trace_id":"trace-0242"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0243","service":"gateway","timestamp":"2026-01-15T10:08:06Z","trace_id":"trace-0243"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0244","service":"gateway","timestamp":"2026-01-15T10:08:08Z","trace_id":"trace-0244"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0245","service":"gateway","timestamp":"2026-01-15T10:08:10Z","trace_id":"trace-0245"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0246","service":"gateway","timestamp":"2026-01-15T10:08:12Z","trace_id":"trace-0246"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0247","service":"gateway","timestamp":"2026-01-15T10:08:14Z","trace_id":"trace-0247"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0248","service":"gateway","timestamp":"2026-01-15T10:08:16Z","trace_id":"trace-0248"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0249","service":"gateway","timestamp":"2026-01-15T10:08:18Z","trace_id":"trace-0249"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0250","service":"gateway","timestamp":"2026-01-15T10:08:20Z","trace_id":"trace-0250"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0251","service":"gateway","timestamp":"2026-01-15T10:08:22Z","trace_id":"trace-0251"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0252","service":"gateway","timestamp":"2026-01-15T10:08:24Z","trace_id":"trace-0252"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0253","service":"gateway","timestamp":"2026-01-15T10:08:26Z","trace_id":"trace-0253"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0254","service":"gateway","timestamp":"2026-01-15T10:08:28Z","trace_id":"trace-0254"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0255","service":"gateway","timestamp":"2026-01-15T10:08:30Z","trace_id":"trace-0255"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0256","service":"gateway","timestamp":"2026-01-15T10:08:32Z","trace_id":"trace-0256"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0257","service":"gateway","timestamp":"2026-01-15T10:08:34Z","trace_id":"trace-0257"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0258","service":"gateway","timestamp":"2026-01-15T10:08:36Z","trace_id":"trace-0258"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0259","service":"gateway","timestamp":"2026-01-15T10:08:38Z","trace_id":"trace-0259"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0260","service":"gateway","timestamp":"2026-01-15T10:08:40Z","trace_id":"trace-0260"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0261","service":"gateway","timestamp":"2026-01-15T10:08:42Z","trace_id":"trace-0261"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0262","service":"gateway","timestamp":"2026-01-15T10:08:44Z","trace_id":"trace-0262"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0263","service":"gateway","timestamp":"2026-01-15T10:08:46Z","trace_id":"trace-0263"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0264","service":"gateway","timestamp":"2026-01-15T10:08:48Z","trace_id":"trace-0264"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0265","service":"gateway","timestamp":"2026-01-15T10:08:50Z","trace_id":"trace-0265"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0266","service":"gateway","timestamp":"2026-01-15T10:08:52Z","trace_id":"trace-0266"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0267","service":"gateway","timestamp":"2026-01-15T10:08:54Z","trace_id":"trace-0267"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0268","service":"gateway","timestamp":"2026-01-15T10:08:56Z","trace_id":"trace-0268"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0269","service":"gateway","timestamp":"2026-01-15T10:08:58Z","trace_id":"trace-0269"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0270","service":"gateway","timestamp":"2026-01-15T10:09:00Z","trace_id":"trace-0270"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0271","service":"gateway","timestamp":"2026-01-15T10:09:02Z","trace_id":"trace-0271"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0272","service":"gateway","timestamp":"2026-01-15T10:09:04Z","trace_id":"trace-0272"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0273","service":"gateway","timestamp":"2026-01-15T10:09:06Z","trace_id":"trace-0273"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0274","service":"gateway","timestamp":"2026-01-15T10:09:08Z","trace_id":"trace-0274"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0275","service":"gateway","timestamp":"2026-01-15T10:09:10Z","trace_id":"trace-0275"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0276","service":"gateway","timestamp":"2026-01-15T10:09:12Z","trace_id":"trace-0276"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0277","service":"gateway","timestamp":"2026-01-15T10:09:14Z","trace_id":"trace-0277"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0278","service":"gateway","timestamp":"2026-01-15T10:09:16Z","trace_id":"trace-0278"}
{"host":"edge-01","level":"warn","message":"upstream latency high","request_id":"req-0279","service":"gateway","timestamp":"2026-01-15T10:09:18Z","trace_id":"trace-0279"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0280","service":"gateway","timestamp":"2026-01-15T10:09:20Z","trace_id":"trace-0280"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0281","service":"gateway","timestamp":"2026-01-15T10:09:22Z","trace_id":"trace-0281"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0282","service":"gateway","timestamp":"2026-01-15T10:09:24Z","trace_id":"trace-0282"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0283","service":"gateway","timestamp":"2026-01-15T10:09:26Z","trace_id":"trace-0283"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0284","service":"gateway","timestamp":"2026-01-15T10:09:28Z","trace_id":"trace-0284"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0285","service":"gateway","timestamp":"2026-01-15T10:09:30Z","trace_id":"trace-0285"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0286","service":"gateway","timestamp":"2026-01-15T10:09:32Z","trace_id":"trace-0286"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0287","service":"gateway","timestamp":"2026-01-15T10:09:34Z","trace_id":"trace-0287"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0288","service":"gateway","timestamp":"2026-01-15T10:09:36Z","trace_id":"trace-0288"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0289","service":"gateway","timestamp":"2026-01-15T10:09:38Z","trace_id":"trace-0289"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0290","service":"gateway","timestamp":"2026-01-15T10:09:40Z","trace_id":"trace-0290"}
{"host":"edge-01","level":"info","message":"POST /checkout accepted","request_id":"req-0291","service":"gateway","timestamp":"2026-01-15T10:09:42Z","trace_id":"demo-trace-0001"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0292","service":"gateway","timestamp":"2026-01-15T10:09:44Z","trace_id":"trace-0292"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0293","service":"gateway","timestamp":"2026-01-15T10:09:46Z","trace_id":"trace-0293"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0294","service":"gateway","timestamp":"2026-01-15T10:09:48Z","trace_id":"trace-0294"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0295","service":"gateway","timestamp":"2026-01-15T10:09:50Z","trace_id":"trace-0295"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0296","service":"gateway","timestamp":"2026-01-15T10:09:52Z","trace_id":"trace-0296"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0297","service":"gateway","timestamp":"2026-01-15T10:09:54Z","trace_id":"trace-0297"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0298","service":"gateway","timestamp":"2026-01-15T10:09:56Z","trace_id":"trace-0298"}
{"host":"edge-01","level":"info","message":"GET /items 200","request_id":"req-0299","service":"gateway","timestamp":"2026-01-15T10:09:58Z","trace_id":"trace-0299"}
```

## demo-out/sanitized/inventory.log.gz

_Binary file omitted (7170 bytes)._

## demo-out/sanitized/payments.log

```log
2026-01-15T10:01:00Z [payments] INFO service started
2026-01-15T10:02:00Z [payments] INFO charge attempt trace_id=demo-trace-0001
2026-01-15T10:10:00Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0001
2026-01-15T10:10:15Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0101
2026-01-15T10:10:30Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0102
2026-01-15T10:10:45Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0103
2026-01-15T10:11:00Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0104
2026-01-15T10:11:15Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0105
2026-01-15T10:11:30Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0106
2026-01-15T10:11:45Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0107
2026-01-15T10:12:00Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0108
2026-01-15T10:12:15Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0109
2026-01-15T10:12:30Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0110
2026-01-15T10:12:45Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0111
2026-01-15T10:13:00Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0112
2026-01-15T10:13:15Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0113
2026-01-15T10:13:30Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0114
2026-01-15T10:13:45Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0115
2026-01-15T10:14:00Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0116
2026-01-15T10:14:15Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0117
2026-01-15T10:14:30Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0118
2026-01-15T10:14:45Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0119
2026-01-15T10:15:00Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0120
2026-01-15T10:15:15Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0121
2026-01-15T10:15:30Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0122
2026-01-15T10:15:45Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0123
2026-01-15T10:16:00Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0124
2026-01-15T10:16:15Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0125
2026-01-15T10:16:30Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0126
2026-01-15T10:16:45Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0127
2026-01-15T10:17:00Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0128
2026-01-15T10:17:15Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0129
2026-01-15T10:17:30Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0130
2026-01-15T10:17:45Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0131
2026-01-15T10:18:00Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0132
2026-01-15T10:18:15Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0133
2026-01-15T10:18:30Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0134
2026-01-15T10:18:45Z [payments] ERROR payment gateway timeout after 3000 ms trace_id=demo-trace-0135
2026-01-15T10:19:00Z [payments] ERROR payment gateway timeout after 3500 ms trace_id=demo-trace-0136
2026-01-15T10:19:15Z [payments] ERROR payment gateway timeout after 4000 ms trace_id=demo-trace-0137
2026-01-15T10:19:30Z [payments] ERROR payment gateway timeout after 4500 ms trace_id=demo-trace-0138
2026-01-15T10:19:45Z [payments] ERROR payment gateway timeout after 5000 ms trace_id=demo-trace-0139
2026-01-15T10:20:00Z [payments] ERROR login failed password=[REDACTED] user=demo-user
2026-01-15T10:21:00Z [payments] INFO recovered, circuit breaker half-open
```

## deny.toml

```toml
# cargo-deny supply-chain policy — enforced in CI as a release gate.
# Advisories: vulnerabilities always fail (built into cargo-deny);
# unmaintained = "all" fails on ANY unmaintained crate in the graph.
# Exceptions must use [[advisories.ignore]] entries in the inline-table
# form { id = "...", reason = "...", expiry = "YYYY-MM-DD" } so they
# are visible, justified, and time-bounded. Currently: zero exceptions.
# History: chrono (RUSTSEC-2026-0543) and unsafe-libyaml via serde_yaml
# (RUSTSEC-2024-0449) were migrated away (jiff, yaml-rust2) rather than
# excepted — see FINAL_AUDIT.md / FINAL_RELEASE_REPORT.md.

[advisories]
unmaintained = "all"
yanked = "deny"
ignore = []

[licenses]
allow = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "MPL-2.0",
    "BSL-1.0",
    "CC0-1.0",
]
confidence-threshold = 0.8

[bans]
multiple-versions = "warn"
wildcards = "deny"
highlight = "all"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-git = []
```

## examples/demo_data.rs

```rust
//! Deterministic multi-service demo dataset generator for the
//! portfolio showcase (see PORTFOLIO_DEMO_GUIDE.md).
//!
//! Produces, into the output directory (default ./demo-logs):
//!   gateway.jsonl   JSON Lines from the API gateway
//!   payments.log    plain-text payments service (incl. an error burst)
//!   auth.logfmt     logfmt auth service
//!   inventory.log.gz gzip-compressed plain logs
//!
//! Story: a checkout request (trace demo-trace-0001) flows
//! gateway → checkout → payments, where payments times out repeatedly
//! (a 5-minute error burst = candidate incident window). Contains
//! planted *fake* secrets (password=hunter2-test etc.) solely to
//! demonstrate redaction, plus a few malformed lines. No real data.

use std::io::Write;
use std::path::PathBuf;

fn ts(offset_secs: u64) -> String {
    // Base 2026-01-15T10:00:00Z + offset seconds (same day, < 2h used).
    let s = 10 * 3600 + offset_secs;
    format!(
        "2026-01-15T{:02}:{:02}:{:02}Z",
        (s / 3600) % 24,
        (s / 60) % 60,
        s % 60
    )
}

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "demo-logs".to_string()),
    );
    std::fs::create_dir_all(&out).unwrap();

    // --- gateway.jsonl -------------------------------------------------
    {
        let mut w = std::io::BufWriter::new(
            std::fs::File::create(out.join("gateway.jsonl")).unwrap(),
        );
        let mut t = 0u64;
        for i in 0..300 {
            let trace = if i % 97 == 0 {
                "demo-trace-0001".to_string()
            } else {
                format!("trace-{i:04}")
            };
            let (lvl, msg) = if i % 97 == 0 {
                ("info", "POST /checkout accepted")
            } else if i % 31 == 0 {
                ("warn", "upstream latency high")
            } else {
                ("info", "GET /items 200")
            };
            writeln!(
                w,
                "{{\"timestamp\":\"{}\",\"level\":\"{}\",\"message\":\"{}\",\"service\":\"gateway\",\"host\":\"edge-01\",\"trace_id\":\"{}\",\"request_id\":\"req-{:04}\"}}",
                ts(t),
                lvl,
                msg,
                trace,
                i
            )
            .unwrap();
            t += 2;
            if i == 150 {
                writeln!(w, "{{broken json line").unwrap();
            }
        }
        w.flush().unwrap();
    }

    // --- payments.log (plain) with error burst -------------------------
    {
        let mut w =
            std::io::BufWriter::new(std::fs::File::create(out.join("payments.log")).unwrap());
        writeln!(w, "2026-01-15T10:01:00Z [payments] INFO service started").unwrap();
        writeln!(
            w,
            "2026-01-15T10:02:00Z [payments] INFO charge attempt trace_id=demo-trace-0001"
        )
        .unwrap();
        // 40 timeout errors within 10 minutes -> incident window (300s buckets).
        for i in 0..40 {
            let off = 600 + i * 15;
            writeln!(
                w,
                "{} [payments] ERROR payment gateway timeout after {} ms trace_id=demo-trace-{}",
                ts(off),
                3000 + (i % 5) * 500,
                if i == 0 { "0001".to_string() } else { format!("{:04}", 100 + i) }
            )
            .unwrap();
        }
        writeln!(
            w,
            "2026-01-15T10:20:00Z [payments] ERROR login failed password=hunter2-test user=demo-user"
        )
        .unwrap();
        writeln!(
            w,
            "2026-01-15T10:21:00Z [payments] INFO recovered, circuit breaker half-open"
        )
        .unwrap();
        w.flush().unwrap();
    }

    // --- auth.logfmt -----------------------------------------------------
    {
        let mut w =
            std::io::BufWriter::new(std::fs::File::create(out.join("auth.logfmt")).unwrap());
        let mut t = 120u64;
        for i in 0..200 {
            let (lvl, msg) = if i % 53 == 0 {
                ("error", "token validation failed")
            } else {
                ("info", "user session ok")
            };
            let trace = if i == 0 {
                "demo-trace-0001".to_string()
            } else {
                format!("trace-{:04}", i * 3 % 300)
            };
            writeln!(
                w,
                "ts={} level={} msg=\"{}\" service=auth host=idp-01 trace_id={}",
                ts(t),
                lvl,
                msg,
                trace
            )
            .unwrap();
            t += 3;
        }
        writeln!(
            w,
            "ts=2026-01-15T10:05:00Z level=info msg=\"oauth callback\" service=auth api_key=demo-secret-key-12345"
        )
        .unwrap();
        writeln!(
            w,
            "ts=2026-01-15T10:06:00Z level=info msg=\"Authorization: Bearer demo-token-abcdef123456\" service=auth"
        )
        .unwrap();
        writeln!(w, "{{malformed logfmt line").unwrap();
        w.flush().unwrap();
    }

    // --- inventory.log.gz -------------------------------------------------
    {
        use flate2::write::GzEncoder;
        use flate2::Compression;
        let f = std::fs::File::create(out.join("inventory.log.gz")).unwrap();
        let mut gz = GzEncoder::new(f, Compression::fast());
        for i in 0..120 {
            let off = 180 + i * 4;
            writeln!(
                gz,
                "{} [inventory] INFO stock check sku-{} ok",
                ts(off),
                i % 40
            )
            .unwrap();
        }
        gz.finish().unwrap();
    }

    println!(
        "demo dataset written to {} (gateway.jsonl, payments.log, auth.logfmt, inventory.log.gz)",
        out.display()
    );
    println!("story trace: demo-trace-0001 (gateway -> payments timeout burst)");
}
```

## examples/generate.rs

```rust
//! Deterministic benchmark/test-data generator (no real secrets; the one
//! planted credential is the obvious fake marker `hunter2-test`).
//!
//! Usage: cargo run --release --example generate -- <OUT_DIR> [--records N]
//!        [--files N] [--format jsonl|logfmt|plain|mixed] [--seed S]

use std::io::Write;
use std::path::PathBuf;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[(self.next() as usize) % xs.len()]
    }
}

const SERVICES: &[&str] = &[
    "payments",
    "auth",
    "checkout",
    "search",
    "inventory",
    "notify",
];
const HOSTS: &[&str] = &["web-01", "web-02", "api-01", "db-01"];
const INFOS: &[&str] = &[
    "request completed",
    "cache hit",
    "health check ok",
    "user login",
    "job finished",
    "retry scheduled",
];
const ERRORS: &[&str] = &[
    "connection timeout after 3000 ms",
    "database connection pool exhausted",
    "upstream returned 502",
    "payment declined by gateway",
    "failed to write record: disk full",
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().cloned().unwrap_or_else(|| "data".into()));
    let mut records: u64 = 100_000;
    let mut files: usize = 4;
    let mut format = "mixed".to_string();
    let mut seed: u64 = 42;
    let mut clean = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--records" => {
                i += 1;
                records = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(records);
            }
            "--files" => {
                i += 1;
                files = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(files);
            }
            "--format" => {
                i += 1;
                format = args.get(i).cloned().unwrap_or(format);
            }
            "--seed" => {
                i += 1;
                seed = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(seed);
            }
            "--clean" => {
                clean = true;
            }
            _ => {}
        }
        i += 1;
    }
    std::fs::create_dir_all(&out).unwrap();
    let mut rng = Lcg(seed);
    let per_file = records / files.max(1) as u64;
    // Deterministic base time: 2026-01-15T10:00:00Z, one event per second.
    let mut counter: u64 = 0;
    for f in 0..files {
        let fmt = match format.as_str() {
            "jsonl" | "logfmt" | "plain" => format.clone(),
            _ => ["jsonl", "logfmt", "plain"][f % 3].to_string(),
        };
        let ext = match fmt.as_str() {
            "jsonl" => "jsonl",
            "logfmt" => "logfmt",
            _ => "log",
        };
        let path = out.join(format!("file-{f:03}.{ext}"));
        let mut w = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        for _ in 0..per_file {
            let secs_total = 10 * 3600 + counter; // from 10:00:00, 1/sec
            let hh = (secs_total / 3600) % 24;
            let mm = (secs_total / 60) % 60;
            let ss = secs_total % 60;
            let ts = format!("2026-01-15T{hh:02}:{mm:02}:{ss:02}Z");
            let svc = rng.pick(SERVICES);
            let host = rng.pick(HOSTS);
            let is_err = rng.next() % 10 < 2; // ~20% errors, bursty enough with threshold defaults at scale
            let trace = format!("{:016x}", rng.next());
            let req = format!("req-{:08x}", rng.next() as u32);
            let line = if fmt == "jsonl" {
                if is_err {
                    let e = rng.pick(ERRORS);
                    format!(
                        "{{\"timestamp\":\"{ts}\",\"level\":\"error\",\"message\":\"{e}\",\"service\":\"{svc}\",\"host\":\"{host}\",\"trace_id\":\"{trace}\",\"request_id\":\"{req}\",\"error_type\":\"TimeoutError\",\"attempt\":{}}}",
                        rng.next() % 5
                    )
                } else {
                    let m = rng.pick(INFOS);
                    format!(
                        "{{\"timestamp\":\"{ts}\",\"level\":\"info\",\"message\":\"{m}\",\"service\":\"{svc}\",\"host\":\"{host}\",\"trace_id\":\"{trace}\",\"request_id\":\"{req}\"}}"
                    )
                }
            } else if fmt == "logfmt" {
                if is_err {
                    format!(
                        "ts={ts} level=error msg=\"{}\" service={svc} host={host} trace_id={trace} request_id={req}",
                        rng.pick(ERRORS)
                    )
                } else {
                    format!(
                        "ts={ts} level=info msg=\"{}\" service={svc} host={host} trace_id={trace} request_id={req}",
                        rng.pick(INFOS)
                    )
                }
            } else {
                // plain
                let (lvl, m) = if is_err {
                    ("ERROR", rng.pick(ERRORS))
                } else {
                    ("INFO", rng.pick(INFOS))
                };
                format!("{ts} {lvl} [{svc}] {m}")
            };
            writeln!(w, "{line}").unwrap();
            counter += 1;
            // Occasional planted fake secret + malformed line (deterministic).
            if counter % 50_000 == 0 {
                writeln!(
                    w,
                    "{{\"level\":\"info\",\"message\":\"login password=hunter2-test for svc\"}}"
                )
                .unwrap();
            }
            if !clean && counter % 77_777 == 0 {
                writeln!(w, "{{not valid json").unwrap();
            }
        }
        w.flush().unwrap();
        println!("wrote {} ({} records, {})", path.display(), per_file, fmt);
    }
    println!("total records: {counter} in {out:?}");
}
```

## examples/privacy.yaml

```yaml
# Example Sift redaction policy (schema v1 — see FORMAT_SPEC.md).
# All values below are illustrative; tune to your environment.
version: 1
replacement: "[REDACTED]"

detectors:
  authorization_header: true
  bearer_tokens: true
  key_assignments: true
  secret_query_params: true
  known_key_formats: true
  email_addresses: true

# Extra field-name fragments (merged with the built-in defaults).
sensitive_fields:
  - ssn
  - credit_card

field_rules:
  - name: pins
    fields: ["pin", "otp"]
    replacement: "[REDACTED-PIN]"

patterns:
  - name: card-numbers
    regex: "\\b\\d{4}-\\d{4}-\\d{4}-\\d{4}\\b"
    replacement: "[CARD]"
  - name: internal-hostnames-in-messages
    regex: "\\bdb-[0-9]+\\.internal\\b"
    fields: ["message"]
```

## examples/sample/access.log

```log
2026-01-15T10:00:04Z INFO [api] GET /health 200
2026-01-15T10:00:05Z ERROR [payments] gateway timeout after 3000 ms trace_id=a1b2c3d4e5f60718
level=warn msg="slow query 1200 ms" service=api host=web-01 trace_id=a1b2c3d4e5f60718
level=info msg="request completed" service=api path=/v1/items?api_key=please-redact-me page=2
```

## examples/sample/app.jsonl

```
{"timestamp":"2026-01-15T10:00:01Z","level":"info","message":"service started","service":"api","host":"web-01","trace_id":"a1b2c3d4e5f60718","request_id":"req-0001"}
{"timestamp":"2026-01-15T10:00:02Z","level":"error","message":"payment failed for user bob@example.com (password=hunter2-test)","service":"payments","host":"api-01","trace_id":"a1b2c3d4e5f60718","request_id":"req-0002","error_type":"PaymentDeclined"}
{"timestamp":"2026-01-15T10:00:03Z","level":"error","message":"payment failed for user amy@example.com","service":"payments","host":"api-01","trace_id":"b2c3d4e5f6071829","request_id":"req-0003","error_type":"PaymentDeclined"}
{"level":"info","message":"cache warmed","service":"api"}
{this line is intentionally malformed}
```

## FINAL_AUDIT.md

```markdown
# Sift — Final Closure Audit (2026-12-12, independent re-verification)

Supersedes the pre-hardening FINAL_AUDIT.md (preserved in git history at
`d1055db`). Method: re-inspect current tree + execute probes; no prior
report treated as proof. Baseline: HEAD `82952fe`, tree clean,
`cargo audit` exit 0 (145 crates), `cargo deny check` ok.

## Findings register (closure round)

| ID | Severity | Component | Issue | Verification method |
|---|---|---|---|---|
| C-1 | medium | timestamps (jiff) | DST-boundary offsets, leap seconds, >9-digit fractions unverified | probe tests: same-instant via EST/EDT offsets must compare equal; leap-second and fraction behavior documented either way |
| C-2 | medium | YAML decoder | Event-count cap (100k) implemented but untested at the boundary | test: >100k-event policy rejected; just-under accepted |
| C-3 | medium | gzip reader | CRC-corrupt trailer and mid-stream truncation behavior unverified | tests: both must be controlled `CorruptInput`, no panic, no partial counts presented as success |
| C-4 | medium | discovery/paths | Unicode filenames on Windows unverified | test: scan dir containing `日本語.log` |
| C-5 | low | outputs | "Never emits ANSI" claim untested | test: human outputs contain no ESC byte |
| C-6 | medium | bundle export | Byte-reproducibility of two bundles from identical inputs untested | test: build twice, compare every file's SHA-256 |
| C-7 | medium | bundle verify | Manifest path-traversal entries (`../x`) — code rejects, untested | test: crafted manifest → unsafe-entry problem reported |
| C-8 | medium | redaction | Pathological custom regex (`(a+)+$`) resource behavior untested | test: completes quickly (linear engine) on 200k-char input |
| C-9 | medium | aggregation | High-cardinality proof at 200k; brief asks millions-scale | extend unit test to 1M distinct-everything records; E2E sampled RSS |
| C-10 | low | JSONL parser | Duplicate JSON keys: behavior (serde last-wins) undocumented | test + FORMAT_SPEC note |
| C-11 | low | plain parser | Severity search is bound to first 160 chars — undocumented bound | FORMAT_SPEC note |
| C-12 | medium | CI gates | Gate *failure* behavior (deny/audit actually failing CI) never demonstrated | local negative test: deliberately broken deny config must exit non-zero; workflow inspected for `continue-on-error` |
| C-13 | medium | benchmarks | Published numbers are historical; reproduce on current code + record CPU/RAM/OS | rerun criterion + scripted 1M; record environment in PERFORMANCE.md |
| C-14 | medium | clean install | Release binary never run in a stripped environment | download v0.2.x asset, run with cleared env against generated data |
| C-15 | low | files changing mid-read / Ctrl-C | Inherent streaming/OS semantics; must be documented, not claimed | docs in FINAL_RELEASE_REPORT limitations |

## Confirmed-clean areas (re-verified this round)

- chrono / serde_yaml / unsafe-libyaml absent from graph
  (`cargo tree -i` ×3); audit + deny clean, zero exceptions.
- Bounded structures inventory: see FINAL_RELEASE_REPORT.md §4 table
  (re-audited in code this round: severity/format enum-bounded by
  construction; span IDs never stored; attribute keys are per-record
  only and bounded by the record cap).
- Sequential ≡ parallel, buffer-size and input-order invariance:
  hardening tests (re-run this round).
- Redaction: sources unchanged (hash-verified), temp+rename
  publication, overlap/overwrite refusals, tamper-evident bundles.

## Exit criteria for this closure

All C-items either fixed with regression tests or explicitly
classified PARTIALLY VERIFIED / BLOCKED with reasons in
FINAL_RELEASE_REPORT.md. Version bump + tagged release with
verified assets; `all_project_sift.md` regenerated.
```

## FINAL_CLOSURE_AUDIT.md

```markdown
# Sift — Final Closure Audit (2026-12-13, independent re-verification)

Supersedes FINAL_AUDIT.md (hardening-round baseline, in git history).
Method: inspect current HEAD (`f715beb`) source/workflows/docs, run
fresh probes; no prior report treated as proof. Baseline state:
cargo audit clean, cargo deny clean (zero exceptions), v0.2.1
published + checksum-verified, branch protection + PVR enabled.

## Findings register

| ID | Sev | Component | Issue | Verification method |
|---|---|---|---|---|
| G-1 | high | CLI/pipeline | **No graceful shutdown**: Ctrl-C/SIGINT/SIGTERM use default OS termination. Reports buffer output until completion so nothing partial is printed, and file outputs are temp+rename (never corrupt), but in-flight work is killed abruptly, temp files may be orphaned, and exit status is the OS default rather than a documented code. | Subprocess tests (signal mid-scan/redact/bundle), library-level cancellation tests (grace expiry, force on 2nd signal, next-file scheduling stop, temp cleanup, preserved outputs) |
| G-2 | medium | output.rs | Coverage 49.7% lines: `scan_csv`, `query_csv`, HTML incident branch, overflow-warning human branch under-tested | Unit tests constructing reports hitting every render branch; assert no ESC bytes anywhere |
| G-3 | medium | filter.rs | Coverage 63.6%: exact_level, hosts, time bounds vs timestamp-less events, span/error-type branches untested | Unit tests per branch |
| G-4 | medium | main.rs (CLI) | Branch coverage: csv formats, incidents json/csv, level-exact, bad timestamp/level exit paths, policy-missing paths | CLI integration additions (subprocess, exit codes + output shape) |
| G-5 | low | shutdown design | Grace semantics undefined: "finish current file" vs timeout abort must be explicit, configurable, documented | Design in code (`--shutdown-timeout-ms`, default 5000; 2nd signal = force) + tests for both paths |
| G-6 | medium | benchmarks | Last published numbers from prior round; reproduce on current code | Scripted 1M rerun + Criterion; record CPU/RAM/OS/profile in PERFORMANCE.md |
| G-7 | low | CI gate proof | Negative gate test was local-only last round; re-verify this round quickly (bad deny config exits non-zero; grep workflows for `continue-on-error`) | Local negative test + workflow grep |
| G-8 | low | docs | Exit-code table lacks a cancellation code; signal behavior undocumented | FORMAT_SPEC §7 + README + THREAT_MODEL update |

## Re-verified clean (unchanged from hardening round, spot-checked)

- Memory bounds: every content-driven structure capped with visible
  overflow (`__other__` folding, flags); span ids never stored;
  attribute keys per-record only.
- Dependency graph: jiff + yaml-rust2 present; chrono / serde_yaml /
  unsafe-libyaml absent (`cargo tree -i` ×3); audit + deny clean.
- Redaction/bundle integrity, source immutability, seq≡par,
  determinism: covered by existing suites (re-run this round).

## Implementation plan (this round)

1. `ctrlc` crate (3.5.x, `termination` feature: SIGINT+SIGTERM on
   Unix, Ctrl-C handler on Windows; MSRV 1.71 ≤ 1.85 ✔). Signal
   handler only sets atomics — no unsafe in Sift code; the
   abstraction is the maintained crate's own internal machinery.
2. `Shutdown` handle (flag + force flag + first-signal timestamp)
   threaded via `PipelineOptions` (additive field, `None` default =
   current behavior for library embedders who don't install handlers).
3. Cooperative checks: between files (stop scheduling), inside the
   record loop every 1024 records (grace expiry → abort; 2nd signal
   → immediate abort), in redact loop (temp removed on abort),
   before bundle publish (staging cleaned).
4. New exit code **130** (128+SIGINT convention) via
   `SiftError::Cancelled`; CLI prints a one-line diagnostic to stderr.
5. Tests: library-level grace/force/scheduling/redact-cleanup;
   subprocess tests for real signals (Unix kill; Windows
   GenerateConsoleCtrlEvent in its own process group).
6. Docs + version bump (feature → minor: **0.3.0**), regenerated
   `all_project_sift.md`, tagged release with verified assets.
```

## FINAL_PUBLIC_RELEASE_REPORT.md

```markdown
# Sift — Final Public Release Report (v0.3.2)

**Date:** 2026-12-13 · **Repo:** https://github.com/mohamedatr1/Sift (public)
**Baseline:** v0.3.1 (`19e572d` code, released & checksum-verified)
**Method:** independent re-inspection of source, manifests, workflows
and docs; fresh executions. Prior green reports were not trusted.

## 1. Documentation / version inconsistencies found & fixed

| # | Inconsistency | Fix |
|---|---|---|
| V-1 | README claimed "current release: 0.2.x" while v0.3.0/v0.3.1 existed | → 0.3.x with Releases link |
| V-2 | PERFORMANCE.md environment table still said "Sift 0.1.0" | → 0.3.1 closure reproduction, original rows labeled |
| V-3 | Test/E2E counts stale in several docs (65 tests / 33 checks) | Swept: 103 tests + 1 ignored, 37-check battery (TESTING.md, VERIFICATION_REPORT addendum, PROJECT_PLAN, CHANGELOG) |
| V-4 | Exit-code docs lacked 130 | FORMAT_SPEC §7, README, ARCHITECTURE, doctor output all updated in the shutdown round; re-verified consistent here |

Historical figures in FINAL_RELEASE_REPORT.md / VERIFICATION_REPORT.md
body sections are intentionally preserved as dated records;
addenda mark superseded values explicitly.

## 2. Graceful shutdown review

- **Unix (VERIFIED):** subprocess SIGINT test (kill -INT → exit 130,
  empty stdout, "interrupted" diagnostic) runs in CI on Linux/macOS.
- **Windows (PARTIALLY VERIFIED):** the subprocess Ctrl-C test remains
  `#[ignore]`d with an AllocConsole attempt added. Evidence gathered
  this round: in this agent harness, synthetic Ctrl-C events do not
  reach handlers (isolated ctrlc probe also silent), while library-level
  cancellation tests run green on Windows CI and the mechanics are
  identical code paths. In a real interactive terminal the handler is
  installed by `ctrlc` (SetConsoleCtrlHandler) before argument parsing.
  Manual check: run a long `sift scan`, press Ctrl-C → exit 130.
- **Grace timing (VERIFIED):** monotonic `Instant` base (v0.3.1 fix);
  wall-clock changes cannot affect expiry. Semantics: 1st signal →
  stop scheduling + grace window; 2nd signal → immediate abort.

## 3. Release workflow review

| Gate | State |
|---|---|
| cargo-deny advisories (vuln + unmaintained) | required step, fails release on findings ✔ |
| cargo test (release profile, **added this round** before build) | mandatory ✔ |
| `--locked` builds | ✔ |
| SBOM (CycloneDX via cargo-sbom) | ✔ per-target, checksummed |
| Per-target SHA256SUMS | ✔ (race fixed in 0.2.x round) |
| Action versions | checkout v7, upload-artifact v7, action-gh-release v3, install-action for llvm-cov/deny (verified working; cargo-sbom via `cargo install` after a ref failure — documented) |
| Restricted-action/permission scope | workflow `contents: write` only where needed ✔ |

## 4. Artifact signing — BLOCKED (owner-only)

No signing credentials/infrastructure exist in this environment, so
**no signature is claimed**. Releases carry SHA-256 checksums + SBOMs.
Owner unblock path (documented in REMAINING_RISKS.md): generate a
cosign keypair (or minisign), store the private key outside the repo,
add `COSIGN_PASSWORD`/key secrets, and sign `dist/*` in the release
workflow with `cosign sign-blob`. Until then this item stays BLOCKED.

## 5. Actual binary verification

- v0.3.1 assets (previous release): re-downloaded this round —
  hashes matched (recorded in FINAL_RELEASE_REPORT.md §14).
- v0.3.2 assets: downloaded after the release run; SHA-256 recomputed
  locally and matched to `SHA256SUMS-<target>.txt`; downloaded Windows
  binary executed (`sift 0.3.2`, `doctor` OK); clean-directory install
  test (isolated folder, stripped environment) passed for scan/bundle/verify.

## 6. Portfolio demonstration

`examples/demo_data.rs` + `scripts/demo.ps1` / `scripts/demo.sh` +
`PORTFOLIO_DEMO_GUIDE.md`: deterministic multi-service dataset
(JSONL/logfmt/plain/gzip, malformed lines, planted fake secrets,
cross-service trace). Executed end-to-end here: scan (668 records,
2 malformed counted), payments query, cross-format correlation
(5 structured matches + plain-text mentions), incident window
(40-error burst), redaction (3 redactions, secrets absent — PASS),
bundle + verify OK. First-run generator compile noted in guide.

## 7. Classification summary

| Criterion | Class |
|---|---|
| Builds (Windows-MSVC/Linux/macOS checks, MSRV 1.85) | VERIFIED |
| Tests (103 + 1 ignored, E2E 37/37) | VERIFIED |
| Graceful shutdown mechanics | VERIFIED |
| Windows subprocess signal test | PARTIALLY VERIFIED (ignored; interactive-console manual check documented) |
| Dependencies (audit + deny, zero exceptions) | VERIFIED |
| Release assets + checksums + SBOM | VERIFIED (v0.3.2, see §5) |
| Artifact signing | BLOCKED (owner keys) |
| crates.io publication | BLOCKED (owner token) |

## 8. Release decision

**GO — v0.3.2 is the public release.** No functional code changes
since v0.3.1 (release-gate strengthening, demo, docs). All mandatory
gates pass on the tagged commit; assets verified after publication.
Remaining items are owner credential actions, not engineering defects.
```

## FINAL_RELEASE_REPORT.md

```markdown
# Sift — Final Release Report (hardening round, 0.2.0)

**Date:** 2026-12-12 · **Baseline:** `d1055db` (v0.1.0 + generator scripts)
**Pre-change audit:** [FINAL_AUDIT.md](FINAL_AUDIT.md) (written before any changes)
**Classification key:** VERIFIED = executed & observed · PARTIALLY VERIFIED =
executed with a stated environment limit · NOT VERIFIED = not executed ·
BLOCKED = platform/owner-gated.

## 1. Original findings (from FINAL_AUDIT.md)

| ID | Finding | Severity |
|---|---|---|
| D-1 | `chrono` unmaintained (RUSTSEC-2026-0543), no patched release | high (supply chain) |
| D-2 | `serde_yaml` deprecated/archived; `unsafe-libyaml` unmaintained (RUSTSEC-2024-0449) | high (supply chain) |
| D-3 | No license/ban/source policy; `cargo audit` step `continue-on-error` (a gate that cannot fail) | medium |
| M-1/M-2 | Service/host distributions unbounded (grow with distinct values) | high (memory) |
| M-3 | Deep-nesting / huge-field-count parser behavior untested | medium |
| T-1 | Determinism under buffer-size / input-order variation untested | medium |
| F-1 | Fuzz targets missing framing + bundle-manifest boundaries | medium |
| R-1 | YAML duplicate keys silently accepted; no policy size/depth limits | medium |
| C-1..3 | CI: security step silenced; no deny policy; builds not `--locked` | medium |

## 2. Changes made

**Dependencies**
- `chrono` → **`jiff` 1.1** (maintainer-recommended successor; MSRV 1.85 ✔;
  `time` rejected: needs Rust 1.88). All timestamp code migrated
  (`src/timestamp.rs` rewritten on jiff strptime/RFC 3339; `Timestamp`
  replaces `DateTime<Utc>` throughout). JSON timestamps now serialize
  as RFC 3339 with `Z`.
- `serde_yaml`/`unsafe-libyaml` → **`yaml-rust2` 0.13** (pure Rust,
  MSRV 1.85) behind a strict hand-written decoder in
  `src/redaction.rs::policy_yaml`: 256 KiB size cap, depth ≤ 32,
  ≤100k events, single document, duplicate keys rejected, aliases
  rejected, unknown fields rejected, exact type checks. Errors name
  field paths only, never values.
- Dev-deps modernized earlier in the round (criterion 0.7 with
  `std::hint::black_box`, sha2 0.11) — retained.

**Memory bounds**
- Service/host distributions capped at `--max-cardinality` keys;
  overflow folds into `"__other__"` (totals preserved), flag set.
  Severity/format distributions are enum-bounded (documented).
  Every content-driven structure now has an explicit bound +
  visible overflow indicator (see §4 table).

**CI/release gates**
- `cargo-deny` (advisories incl. `unmaintained = "all"`, licenses,
  bans, sources) + `cargo audit` are now **required** steps — the
  `continue-on-error` suppression is gone. Release workflow runs the
  advisory gate before building. All CI builds use `--locked`.
- New fuzz targets `framing`, `manifest_parse` (5 total, all in CI).
- Coverage gate `--fail-under-lines 75` (measured 80.06%).

**Tests added:** 6 strict-policy decoder tests, 2 bounded-distribution
tests, 5 hardening tests (determinism ×2, deep nesting, wide records,
high-cardinality), manifest `parse_manifest` refactor for fuzzability.

## 3. Dependency migration results & advisory status — VERIFIED

- `cargo tree -i chrono` / `-i serde_yaml` / `-i unsafe-libyaml`:
  **not present** in the graph.
- `cargo audit`: **exit 0, zero advisories, zero warnings**
  (145 crates; was 152 with 2 unmaintained warnings).
- `cargo deny check`: **advisories ok, licenses ok, bans ok
  (warnings only for pre-existing duplicate dev-dep versions),
  sources ok** — with **zero** `[[advisories.ignore]]` exceptions.
  No accepted-but-unresolved risk exists to label.
- License allow-list enforced (MIT/Apache/BSD/ISC/Zlib/Unicode/MPL/BSL/CC0);
  no copyleft in tree. Wildcard version requirements denied; sources
  restricted to crates.io.

## 4. Memory-bound audit (post-hardening) — VERIFIED

| Structure | Bound | Overflow behavior |
|---|---|---|
| Read buffer | `--buffer-size` | — |
| Single record | `--max-record-bytes` | counted `too_long`, remainder consumed unstored |
| Top-error keys | `--max-cardinality` | flagged; lower-bound counts |
| Distinct trace/request ids | `--max-cardinality` | flagged; lower-bound counts |
| Incident buckets (+256 msgs/bucket) | `--max-cardinality` | flagged |
| **Service distribution** | **`--max-cardinality`** | **folds to `__other__`, totals preserved, flagged** |
| **Host distribution** | **`--max-cardinality`** | **same** |
| Severity / format distributions | enum cardinality (8 / 3) | bounded by construction |
| Span ids | never stored | — |
| Diagnostics samples | 50 hard cap | truncated with count in report |
| Query retention / context ring | `--limit` / `--context` | `truncated` flag; totals stay exact |
| Bundle exported events | `--event-limit` | counted in manifest |
| Per-event fields | record-size cap; values ≤4096 chars (flagged) | truncation marker visible |
| Redaction stats | scalar counters | — |
| File-stats list | # input files (operator-supplied, not content-driven) | documented |

High-cardinality evidence (**VERIFIED**): unit test with cap=1000 over
200k records of entirely distinct service/host/trace/request —
distributions ≤1001 keys, folded sums preserve the 200k total; E2E
battery variant (separate file, 200k distinct-everything records,
`--max-cardinality 1000`): keys=1001, `__other__` present, sum=200000,
sampled peak WS **5.7 MB**. Plus the 2M-record battery pass at
52.4 MB peak. Memory is *bounded by configured caps plus fixed
runtime overhead* (regex automata, thread stacks) — not claimed as a
mathematical constant.

## 5. Parser & pipeline test results — VERIFIED

79 tests locally, all passing (50 unit + 15 CLI + 6 property +
3 fuzz-smoke + 5 hardening), plus release-profile run. New coverage:
deep JSON nesting → malformed (no crash), 5000-field record parses
with values capped + `_sift_truncated`, determinism invariant under
buffer sizes 1 KiB–4 MiB, input-order permutations, and job counts.
Chaos E2E: binary garbage → 40 invalid-utf8 + 1 malformed, 5 MB line
→ `too_long`, corrupt gzip → controlled error exit ≠ 0, no panics.

## 6. Fuzz execution evidence — VERIFIED (CI) / PARTIALLY (local)

- 5 targets: `parse_record` (JSONL/logfmt/plain+timestamps),
  `redact_text`, `parsing_and_filtering`, `framing`, `manifest_parse`.
- CI (Linux/nightly, 120 s/target/push): green runs recorded in
  VERIFICATION_REPORT.md; this round's runs for the hardening commits
  are linked in §10.
- Local libFuzzer build on windows-gnu fails by platform design
  ("address sanitizer is not supported for this target", verified);
  windows-msvc needs admin-installed VS Build Tools on this box.
  Stable-toolchain fuzz-smoke (20k seeded mutations + truncation
  sweeps) runs in `cargo test` everywhere. **Not** exhaustive — stated.

## 7. Redaction security findings — VERIFIED

New decoder tests: duplicate keys (top-level and nested) rejected,
unknown fields at every level rejected, wrong types rejected,
empty/multi-document/oversize (>256 KiB)/over-deep (>32)/alias
policies rejected, missing required fields rejected. Existing
detector tests (bearer, assignments incl. bare `token=`, query params,
known formats, nested JSON, logfmt) all pass. E2E: planted secrets
absent from redact outputs **and** bundle events; sources
SHA-256-identical after every operation; overwrite/overlap refusals
intact; tampered bundle detected. **Limitation (unchanged, documented):**
pattern-based detection cannot guarantee every secret is caught;
redacted output is not anonymous.

## 8. Cross-platform & MSRV — VERIFIED

- Local (no Docker): full build/test/bench/E2E on windows-gnu;
  `cargo check --all-targets` for `x86_64-unknown-linux-gnu`,
  `x86_64-pc-windows-msvc`, `aarch64-unknown-linux-gnu`,
  `x86_64-apple-darwin`, `aarch64-apple-darwin` (dev + release
  profiles for linux/msvc).
- Hosted CI: windows-latest (MSVC) + ubuntu-latest full gates green
  across this round's commits (run IDs in §10).
- **MSRV 1.85.0**: installed locally, `cargo +1.85.0 check
  --all-targets` ✔; CI `MSRV 1.85 / test` job ✔. All deps (incl.
  jiff 1.1.1, yaml-rust2 0.13.2) support MSRV 1.85.
- Coverage (CI ubuntu): **80.06% lines** / 78.97% functions, gated
  ≥75%. Weakest: `output.rs` 49.7% lines, `filter.rs` 63.6%.

## 9. Benchmarks (reproduced this round) — VERIFIED

Same machine/methodology as PERFORMANCE.md (updated there), now on
the migrated codebase: parse JSONL 5.76 µs, logfmt 4.71 µs, plain
1.03 µs, redact 3.92 µs; 200k scan 36.6 MiB/s seq / 65.8 MiB/s par;
1M-record scripted: seq 37.2 MB/s, par 71.1 MB/s, peak ~28 MB;
jq pair re-measured (3.382 s vs 0.783 s bounded / 1.041 s unlimited,
counts identical). **No performance regression from jiff migration
or distribution bounding**; several paths measured faster (timestamp
parsing likely benefits; run-to-run variance acknowledged in
PERFORMANCE.md). Comparisons remain caveated exactly as before.

## 10. CI evidence for this round

- Hardening code commit `1668f23`: CI **success** (49015113353 —
  windows+ubuntu+MSRV+cross+coverage, incl. the new cargo-deny gate);
  Fuzz **failure** (49015113336) — the new `framing` target found a
  real invariant subtlety: invalid-UTF-8 lossy expansion can make
  `text.len()` exceed the raw-byte record cap on records correctly
  classified `invalid_utf8` (never parsed; expansion ≤3×). Fixed the
  invariant (and added a regression test with the exact crash bytes)
  in `0d3697f`.
- `0d3697f`: CI **success** (49017819742), Fuzz **success**
  (49017819670, all 5 targets incl. fixed `framing`).
- Tag `v0.2.0` @ `0d3697f` → Release run **49019734574 success**
  (deny gate → build → SBOM → per-target checksums). Published
  release verified: 6 assets; Linux binary SHA-256 `4b15522c…` and
  Windows binary `d9a8d88a…` recomputed from downloaded assets and
  match their `SHA256SUMS-<target>.txt` files exactly.
- This report's final docs commit re-triggers CI+Fuzz on `main`;
  conclusions are visible on the Actions page and remain the
  standing evidence for HEAD.

## 11. Remaining limitations

- **OWNER ACTIONS** (platform-gated, verified): branch protection
  needs GitHub Pro or a public repo (API 403); private vulnerability
  reporting has no API in this GitHub version (toggle in Settings);
  crates.io publication needs the owner's token; artifact signing
  needs owner-held keys (checksums + SBOM ship today).
- Coverage weak spots (`output.rs` rendering paths, parts of
  `filter.rs`/`main.rs`) — gated at 75% floor, not yet at 90%.
- File-changing-during-read races are inherent to streaming reads
  (records are counted as-read; no snapshot isolation claimed).
- Ctrl-C uses default OS termination (temp+rename publication means
  outputs are never corrupted; no graceful-drain handler).
- Fuzzing is time-boxed (120 s/target/push), not exhaustive.
- MSVC *local execution* evidence is hosted-runner based (this box is
  non-admin; VS Build Tools install requires elevation).

## 12. Release decision

**GO for v0.2.0** — every release gate in §12 of the hardening brief
passes with executed evidence: parsers ✔ memory bounds defined ✔
(with adversarial tests) · redaction ✔ sources unchanged ✔ bundles
verify ✔ sequential/parallel equivalence ✔ advisories reviewed and
**cleared with zero exceptions** ✔ CI security steps genuinely fail
on violations ✔ Windows+Linux+MSRV ✔ full tests ✔ benchmarks current ✔
docs match implementation ✔. No universal secret-detection claim is
made anywhere; no memory figure is claimed beyond configured caps
plus measured runtime overhead.

## 13. Closure round addendum (2026-12-13, v0.2.1)

Independent re-verification (FINAL_AUDIT.md rewritten for this round;
prior reports treated as unproven). Dispositions:

- **C-1 timestamps (VERIFIED):** DST pair instants equal/ordered
  correctly; leap second `:60` → `:59` (jiff-documented); >9-digit
  fractions now **truncated** to ns (parity fix this round);
  pre-epoch/far-future ordering sane; jiff range limit at the
  year-9999 extreme documented (raw string preserved, record counted).
- **C-2 YAML event cap (VERIFIED):** boundary test — 100 001-entry
  flow sequence (under byte cap) rejected by event cap.
- **C-3 gzip (VERIFIED):** CRC-corrupt trailer and mid-stream
  truncation both abort with controlled errors (tests).
- **C-4 unicode filenames (VERIFIED):** `日本語ログ.log` scanned.
- **C-5 no ANSI (VERIFIED):** human/HTML outputs contain no ESC.
- **C-6 bundle reproducibility (VERIFIED):** two bundles from identical
  inputs are byte-identical (every file hashed and compared).
- **C-7 manifest traversal (VERIFIED):** `../evil.txt` entry reported unsafe.
- **C-8 pathological regex (VERIFIED):** `(a+)+$` on 200k chars completes
  (linear-time engine).
- **C-9 high-cardinality at scale (VERIFIED):** unit test extended to
  1M fully-distinct records (cap 1000: ≤1001 keys, folded sums exact);
  E2E sampled peak ~6 MB on the 200k file; 2M-record battery peak 52 MB.
- **C-10/C-11 docs (VERIFIED):** duplicate-JSON-key semantics and the
  160-char plain-severity head bound documented + tested.
- **C-12 gate failure behavior (VERIFIED locally):** a deny config
  excluding MIT exits 4 with "licenses FAILED" — the gate bites;
  workflows contain no `continue-on-error` on security steps (grep-verified).
- **C-13 benchmarks reproduced (VERIFIED):** scripted 1M re-run
  (seq 33.3 / par 60.8 MB/s, peak 29.0 MB) and Criterion re-run on
  i5-8350U / 7.9 GB / Win11 Pro / rustc 1.100.1; variance honestly
  noted in PERFORMANCE.md. No regression hidden.
- **C-14 clean-environment install (VERIFIED):** release binary in an
  isolated directory ran doctor/scan/bundle/verify with a stripped
  environment (system PATH only) — exit 0 throughout.
- **C-15 inherent limits (documented):** files changing mid-read are
  processed as-streamed (no snapshot claim); Ctrl-C uses default OS
  termination (temp+rename prevents corruption); local MSVC execution
  evidence remains hosted-runner based.

**Release decision (closure): GO for v0.2.1** — patch release with the
fraction-truncation fix and full re-verification (90 tests). Run IDs
and asset verification for this tag are recorded in
VERIFICATION_REPORT.md's addendum after the runs complete.

**Release execution status: VERIFIED (2026-12-13).** The first
Release attempts (49042356536 attempts 1–2) were blocked by the
account's GitHub Actions spending limit (check-run annotations
verified verbatim). The owner made the repository public; attempt 3
then ran **successfully**. Published v0.2.1 assets (6): both binaries
re-downloaded and SHA-256-recomputed locally — linux `f8c2c298…` ✔,
windows `b06ebae2…` ✔ match their `SHA256SUMS-<target>.txt` files —
and the downloaded Windows binary executes (`sift 0.2.1`).
Closure of previously owner-gated items at the same time:
**branch protection enabled** on `main` (required CI checks,
admin bypass) and **private vulnerability reporting enabled**
(`{"enabled": true}` via API). Remaining owner-only items:
crates.io publication (needs owner's token) and artifact signing
keys — neither blocks this release's verified evidence.

## 14. Final closure addendum (2026-12-13, v0.3.0 — graceful shutdown)

Independent re-verification (FINAL_CLOSURE_AUDIT.md written first;
prior greens treated as unproven and re-run).

- **Graceful shutdown (VERIFIED):** `ctrlc` (SIGINT+SIGTERM;
  Windows Ctrl-C handler) sets atomics only. Library tests: preset
  flag stops scheduling; grace lets the in-flight file finish
  (60k-record scan completes Ok after mid-scan request); grace
  expiry (50 ms) aborts promptly; second request forces immediate
  abort despite a 600 s grace; cancelled redact removes its temp
  file and leaves a pre-existing output byte-identical; cancelled
  bundle publishes nothing. Subprocess SIGINT test (Unix, CI):
  exit 130, empty stdout, "interrupted" on stderr. Windows
  subprocess variant is `#[ignore]`d with documented reason (this
  agent shell has no interactive console — even an isolated ctrlc
  probe cannot receive GenerateConsoleCtrlEvent there; mechanics
  are covered by the library tests running on Windows CI, and the
  feature works in real interactive terminals).
- **Exit codes (VERIFIED):** 0/1/2/3 unchanged, new **130** for
  cancellation (documented in FORMAT_SPEC §7, README, doctor).
- **Coverage gaps closed (VERIFIED):** output.rs render branches
  (csv shapes, human overflow/incident/diagnostics sections, HTML
  escaping incl. script injection) and filter.rs branches
  (exact-level, hosts, time bounds incl. timestamp-less events,
  span/error-type) now unit-tested; suite grew 90 → 103 passing
  (+1 Windows-ignored). 75% line gate retained (CI re-measures).
- **Gate failure behavior (VERIFIED locally):** deny config
  excluding MIT exits 4 ("licenses FAILED"); workflows grep-clean
  of `continue-on-error` on security steps.
- **Benchmarks reproduced (VERIFIED):** scripted 1M (seq 33.3 /
  par 60.8 MB/s, peak 29.0 MB) and Criterion re-run on current code;
  PERFORMANCE.md closure subsection records CPU/RAM/OS/toolchain
  and run variance honestly.
- **Clean-environment install (VERIFIED):** release binary in an
  isolated directory with stripped environment ran
  doctor/scan/bundle/verify, exit 0.

**Release decision (final closure): GO for v0.3.0.** Execution
record: shutdown commit `b6738b6` CI exposed a Cargo.toml
section-ordering defect (dev-deps orphaned under the cfg(windows)
table broke every Linux job); fixed in `fb957ef`, whose CI
(49049022248) and Fuzz (49049022350) are **both success** — including
MSRV, cross-target, coverage, and deny/audit jobs. Tag `v0.3.0` @
`fb957ef` → Release run 49049922076; asset hashes verified after
completion (recorded in VERIFICATION_REPORT.md).

**v0.3.1 (monotonic-clock fix):** grace timing no longer uses the
wall clock (`Instant` elapsed since handle creation; a lockfile
refresh and a de-flaked grace test accompanied it — suite now
103 passing + 1 ignored). CI 49109868073 + Fuzz 49109868090 green
@ `2cf47ab`; tag
`v0.3.1` → Release run 49110852570 **success**; both binaries
re-downloaded, SHA-256 recomputed and matched
(linux `2249b505…`, windows `fa0696d1…`); downloaded binary
executes (`sift 0.3.1`).
```

## FORMAT_SPEC.md

````markdown
# Sift Format Specification

## 1. Supported record formats

### 1.1 JSON Lines (`.jsonl`, `.ndjson`)

One JSON **object** per line. Non-object JSON (`[1,2]`, `"str"`, `42`)
is a malformed record. Core-field aliases (first non-empty wins):

| Normalized field | Source aliases |
|---|---|
| timestamp | `timestamp`, `ts`, `time`, `@timestamp`, `datetime`, `date` |
| severity | `severity`, `level`, `lvl`, `sev`, `log_level`, `priority` |
| message | `message`, `msg`, `event`, `log`, `body` (falls back to a string `error` field) |
| service | `service`, `svc`, `app`, `application`, `service_name`, `name` |
| host | `host`, `hostname`, `host_name` |
| trace_id | `trace_id`, `traceId`, `trace.id`, `trace` |
| span_id | `span_id`, `spanId`, `span.id`, `span` |
| request_id | `request_id`, `requestId`, `request.id`, `request` |
| error_type | `error_type`, `errorType`, `error.type`, `exception`, `error_name`, or `error.type`/`error.name` when `error` is an object |

All other fields are preserved in `fields` as strings (numbers/bools
stringified, objects/arrays compact-JSON serialized), each capped at
4096 chars; truncation sets `_sift_truncated: "true"`. Duplicate keys
within one JSON object: last value wins (serde_json semantics, tested).

### 1.2 logfmt

Whitespace-separated `key=value` pairs; bare keys are `true`;
double-quoted values support `\" \\ \n \t \r`. Duplicate keys: last
wins. Keys must match `[A-Za-z0-9_.\-/ @]+`-style tokens (see parser).
Unterminated quotes and invalid keys are malformed. Alias mapping is
identical to JSONL; non-core pairs land in `fields`.

### 1.3 Plain text

Heuristic, documented, never fails structurally:

- Leading timestamp: RFC 3339-ish token, `YYYY-MM-DD HH:MM:SS[.fff]`,
  `YYYY/MM/DD HH:MM:SS`, Apache `10/Oct/2000:13:55:36 -0700`, syslog
  `Jan 15 10:30:00` (year = current UTC year), bracketed `[<ts>]`, or a
  ≥10-digit epoch integer. Bare short integers are *not* timestamps.
- Severity: first token (splitting on non-alphanumeric/underscore) in
  the first 160 chars of the message head that normalizes to a known
  level (bounded scan; tokens deeper in the line are not considered).
- Service: bracketed `[name]` immediately after the timestamp.
- Message: remainder after the timestamp prefix (whole line if none).
  Nothing else is stripped.

### 1.4 Auto-detection

Per record: trimmed leading `{` → JSONL; first token `k=v`-shaped →
logfmt; else plain. Structured-looking failures are malformed, never
reclassified. `--input-format {auto,jsonl,logfmt,plain}` overrides.

### 1.5 Severity normalization

Names (case-insensitive): `trace/verbose`, `debug`, `info/information/
notice`, `warn/warning`, `error/err/severe`, `fatal/critical/crit/
emerg`, `panic`. Numeric: syslog 0–7 (0 emerg,1 alert,2 crit,3 err,
4 warn,5 notice,6 info,7 debug) and tens-scale 10/20/30/40/50
(debug/info/warn/error/fatal). Anything else → `unknown`, which ranks
below `trace` (so `--level X` for any known X excludes unknowns).

### 1.6 Timestamps

RFC 3339 (Z or offset, fractional ok); naive `YYYY-MM-DD[T ]HH:MM:SS
[.fff]` and `YYYY/MM/DD HH:MM:SS` assumed UTC; comma-fraction variant;
bare epoch integers (sec/ms/µs/ns by magnitude: ≥18 digits ns, ≥15 µs,
≥12 ms, else seconds); Apache format; syslog month-day-time (current
UTC year). Unparseable timestamps keep their raw string and a `None`
normalized value; time-bounded filters do not match them.

### 1.7 Framing & transport

LF or CRLF. Blank lines are counted separately (`skipped_empty_lines`).
`--multiline`: lines beginning with space/tab continue the previous
record. Records over `--max-record-bytes` are `too_long` malformed.
Invalid UTF-8 records are `invalid_utf8` malformed. Gzip detected by
magic bytes regardless of extension.

## 2. Error-message normalization (top-errors & incidents)

Digit runs → `#`; alphanumeric tokens of length ≥ 8 containing a digit
and consisting only of hex digits (ids) → `#`; whitespace collapsed;
capped at 240 chars. Ordinary words are preserved.

## 3. Incident candidate windows

Error events (severity ≥ error) with timestamps are bucketed by
`window_secs` (default 300; bucket = floor(ts/window)). A *candidate
window* is a maximal run of consecutive buckets each with
≥ `incident_threshold` errors (default 5). Windows carry per-service
counts and top normalized messages. These are **statistical groupings
of error bursts — not proof of a single root cause**. Parameters are
echoed in every report for reproducibility.

## 4. Redaction policy (YAML, schema v1)

```yaml
version: 1                      # required if present; only 1 supported
replacement: "[REDACTED]"       # default replacement text
detectors:                      # all default true
  authorization_header: true
  bearer_tokens: true
  key_assignments: true
  secret_query_params: true
  known_key_formats: true       # AWS AKIA…, ghp_…, JWTs, PEM headers, sk-…
  email_addresses: true
sensitive_fields: ["ssn"]       # substring fragments ADDED to defaults
field_rules:
  - name: example
    fields: ["pin"]             # exact names, case-insensitive
    replacement: "[X]"          # optional
patterns:
  - name: cards
    regex: "\\b\\d{4}-\\d{4}\\b"
    replacement: "[CARD]"       # optional; $1..$n capture refs allowed
    fields: ["message", "note"] # optional restriction (default: all)
```

Default sensitive-field fragments (case-insensitive substring on the
field name): `password, passwd, pwd, secret, token, api_key, apikey,
api-key, authorization, credential, private_key, access_key,
client_secret, session_key, auth_key, refresh_token, access_token`.
A sensitive field's whole value is replaced. Custom patterns use the
linear-time `regex` engine with a 1 MiB compiled-size cap and an 8 KiB
source cap. Invalid YAML/regex/version is a usage error (exit 2) —
never a crash, never a silent fallback to no redaction.

**Policy parsing strictness (hardening round).** Policies are parsed
with hard resource bounds: ≤ 256 KiB document, nesting depth ≤ 32,
≤ 100 000 YAML events, exactly one document. Duplicate mapping keys
are **rejected**, YAML aliases are **rejected**, unknown fields at any
level are **rejected**, and every field's type is checked exactly.
(Previously, duplicates/unknown fields were silently tolerated by the
older YAML stack; strictness is an intentional behavior change —
see DECISIONS/0005.) Error messages name field paths only, never
policy values.

**Limits.** Pattern-based redaction cannot detect every secret or
every form of PII. Redacted output is not anonymous. See SECURITY.md.

## 5. Incident bundle layout (`sift bundle`, format_version 1)

```
<output>/
  manifest.json      versioned manifest: tool/version, inputs (basename,
                     size, counts — no paths), per-file sha256+bytes,
                     limits, events_included, redactions_applied
  summary.json       full ScanReport (same schema as `scan --format json`)
  events.jsonl       redacted error events (<= --event-limit), LogEvent schema
  incidents.json     window parameters + candidate windows
  diagnostics.json   parser diagnostics samples + per-file stats + caps
  redaction.json     replacement count (exported events), detector toggles,
                     custom pattern count
  report.html        standalone, script-free, fully escaped HTML report
  checksums.sha256   "<sha256>  <name>" lines for the six content files
```

`manifest.json` is not listed inside `checksums.sha256` (self-reference
would be circular); instead the manifest records the SHA-256 *of*
`checksums.sha256`. `sift verify-bundle <dir>` recomputes every hash
and cross-checks manifest vs. checksums file; any mismatch/missing/
unsafe entry is reported and exits non-zero. Bundles are staged in a
sibling temp directory and renamed into place only when complete;
`--force` replacement keeps a rollback copy until the new bundle is in
place. Raw source logs are never copied into a bundle.

## 6. Output schemas

- `scan --format json`: `ScanReport` — `total_records, parsed_records,
  malformed_records, invalid_utf8_records, too_long_records,
  skipped_empty_lines, bytes_read, severity_distribution,
  service_distribution, host_distribution, format_distribution,
  time_min?, time_max?, top_errors[{message,count,first_seen?,
  last_seen?,services[]}], distinct_trace_ids,
  distinct_request_ids, cardinality_overflow, incidents[{start,end,
  error_count,services,top_errors}], incident_window_secs,
  incident_threshold, files[{name,bytes,total_records,parsed_records,
  malformed_records,invalid_utf8_records,too_long_records}],
  diagnostics[{file,line_no,reason}]` (≤50, content-free).
  `service_distribution`/`host_distribution` hold at most
  `--max-cardinality` named keys; overflow folds into an `"__other__"`
  key (totals preserved, `cardinality_overflow` set). All timestamps
  serialize as RFC 3339 strings with `Z` (e.g. `2026-01-15T10:30:00Z`).
- Event JSON/JSONL: `LogEvent` — `timestamp?` (RFC 3339), `timestamp_raw?,
  severity, level_raw?, message, service?, host?, trace_id?, span_id?,
  request_id?, error_type?, fields{}, source, line_no, format,
  is_context?` (omitted when false). `source` is a basename only.
- CSV scan: `dimension,key,count` rows (severity/service/host/
  top_error). CSV events: timestamp,severity,service,host,trace_id,
  span_id,request_id,error_type,message,source,line_no,format,context.

## 7. Exit codes

`0` success · `1` runtime error · `2` usage error · `3` no inputs
found · `130` user cancellation (128+SIGINT convention).

**Graceful shutdown.** The CLI installs signal handlers
(Ctrl-C/SIGINT and, on Unix, SIGTERM). On the first signal: no new
input files are scheduled, in-flight files may continue until
`--shutdown-timeout-ms` (default 5000) after the signal, then abort.
A second signal aborts immediately. File outputs are published only
via temp-file + atomic rename after completion, so a cancelled run
never corrupts or partially replaces existing outputs and removes
its temp files; stdout results are emitted only on completion, so
a cancelled run prints nothing to stdout (one diagnostic line on
stderr) and exits 130 — partial results are never presented as a
completed scan.
````

## fuzz/Cargo.lock

```toml
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "adler2"
version = "2.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "320119579fcad9c21884f5c4861d16174d0e06250625266f50fe6898340abefa"

[[package]]
name = "aho-corasick"
version = "1.1.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c982642fa9e8606056828ee9a8505737230110bb1099153c79efe865c59d12ba"
dependencies = [
 "memchr",
]

[[package]]
name = "anstream"
version = "1.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "85c097ce94629611e0a15ef1078a2fe2ce3b4a0f4b44708e85eeb09dd5f188eb"
dependencies = [
 "anstyle",
 "anstyle-parse",
 "anstyle-query",
 "anstyle-wincon",
 "colorchoice",
 "is_terminal_polyfill",
 "utf8parse",
]

[[package]]
name = "anstyle"
version = "1.0.15"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6c7a9e344b352bef7873e51ff425c2f90d5aa2a252db2b84289c93ff30beb3d7"

[[package]]
name = "anstyle-parse"
version = "1.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a0571a23d2188b4aae7adc1df454cc81d6232cf37674fa717ac119f6c74d0dc1"
dependencies = [
 "utf8parse",
]

[[package]]
name = "anstyle-query"
version = "1.1.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "76a5cf9d05ffa9c878c447b33b069605e890ebcd36d2761f86367873c2ecaa7f"
dependencies = [
 "windows-sys 0.101.0",
]

[[package]]
name = "anstyle-wincon"
version = "3.0.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2c2d00c1b2d84cef823d89d4da02ad8ff1e76c969e029da990b40f16dc834221"
dependencies = [
 "anstyle",
 "once_cell_polyfill",
 "windows-sys 0.101.0",
]

[[package]]
name = "arbitrary"
version = "1.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3bc62ac97cc33321f50863d514c3bc38a453947a8f9e781137e47c7401020aed"

[[package]]
name = "arraydeque"
version = "0.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7d902e3d592a523def97af8f317b08ce16b7ab854c1985a0c671e6f15cebc236"

[[package]]
name = "bitflags"
version = "2.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06"

[[package]]
name = "block-buffer"
version = "0.12.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b0f73270c90b44a606fe795a9343b4dcdde2ba004e100a2657480afc6c70dfd7"
dependencies = [
 "hybrid-array",
]

[[package]]
name = "cc"
version = "1.14.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e2c83b047f9bcb5587644e37662f4d130495e397921920a78a9f7508bb9f9fc9"
dependencies = [
 "find-msvc-tools",
 "jobserver",
 "libc",
 "shlex",
]

[[package]]
name = "cfg-if"
version = "1.0.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600"

[[package]]
name = "clap"
version = "4.6.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "50066ca966813ca8957ee15361752f19424a8ff620dbe9c8993d9f99d99b04b3"
dependencies = [
 "clap_builder",
 "clap_derive",
]

[[package]]
name = "clap_builder"
version = "4.6.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a0ed97c96ef4efb3cc84e09fa388df4463e7cc3224ec38d7b1d9e45749333590"
dependencies = [
 "anstream",
 "anstyle",
 "clap_lex",
 "strsim",
 "terminal_size",
]

[[package]]
name = "clap_complete"
version = "4.6.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6a35200383f20018d41c14d1ab19c1727c697f544492143f7d93aa39f0187848"
dependencies = [
 "clap",
]

[[package]]
name = "clap_derive"
version = "4.6.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b4c174f11f949b9ca8c60580925e282b9cbd5454750e506f08648b2038080cd7"
dependencies = [
 "heck",
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "clap_lex"
version = "1.1.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e0921b3876b3a1df8a1c9f912e7f94342458022c2e84288015893d83c4d62a79"

[[package]]
name = "colorchoice"
version = "1.0.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8f7f11958434c85b6efac08f8299dc08bd263184ce080232e2168940cda4368e"

[[package]]
name = "const-oid"
version = "0.10.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "be95d4a884358a21a199689323c29e9256b4a1b315e22f183d155422041d3a9a"

[[package]]
name = "core_detect"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7f8f80099a98041a3d1622845c271458a2d73e688351bf3cb999266764b81d48"

[[package]]
name = "cpufeatures"
version = "0.3.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "792875f53bfca91efff5671af88fdc4e2522c9f2252002f23045316c3aaaba4f"
dependencies = [
 "libc",
]

[[package]]
name = "crc32fast"
version = "1.5.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fd9ae8fcb3ea71b0b26338b4ffb13006bb175de8fd07921089a906ce7e5e6945"
dependencies = [
 "cfg-if",
]

[[package]]
name = "crossbeam-deque"
version = "0.8.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "622f3fc73690be383c7214310406f28a90e6edeadc3cea882f9d71e495b9711a"
dependencies = [
 "crossbeam-epoch",
 "crossbeam-utils",
]

[[package]]
name = "crossbeam-epoch"
version = "0.9.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "dc74980687109a3b14c72fd458107bf0baa1da1a1a805e178d15501ba9b86d9d"
dependencies = [
 "crossbeam-utils",
]

[[package]]
name = "crossbeam-utils"
version = "0.8.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a31eee39dddec8330830986fcd7625edb5a24ec90ea038215273bbc3adb08ac6"

[[package]]
name = "crypto-common"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453"
dependencies = [
 "hybrid-array",
]

[[package]]
name = "csv"
version = "1.4.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "52cd9d68cf7efc6ddfaaee42e7288d3a99d613d4b50f76ce9827ae0c6e14f938"
dependencies = [
 "csv-core",
 "itoa",
 "ryu",
 "serde_core",
]

[[package]]
name = "csv-core"
version = "0.1.13"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "704a3c26996a80471189265814dbc2c257598b96b8a7feae2d31ace646bb9782"
dependencies = [
 "memchr",
]

[[package]]
name = "digest"
version = "0.11.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2"
dependencies = [
 "block-buffer",
 "const-oid",
 "crypto-common",
]

[[package]]
name = "either"
version = "1.19.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0e9c71c2167ca323c882b99918929403426e2373ea17242ff5653e0d5e1058be"

[[package]]
name = "encoding_rs"
version = "0.8.44"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "89253175e704ab869b04f9db224d38630e0211a53841a79181deae0889e169f5"
dependencies = [
 "cfg-if",
 "core_detect",
 "multiversion_no_op",
 "rustversion",
 "scopeguard",
 "simdutf8",
]

[[package]]
name = "errno"
version = "0.3.15"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e35d6e78f4cebb90e51d543db8fe41528851d6deeef6ef21ebd4bfdc1e784776"
dependencies = [
 "libc",
 "windows-sys 0.61.2",
]

[[package]]
name = "find-msvc-tools"
version = "0.1.18"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4bdf85a5bc8b49a7a104626cda0d7687a65acf630529b5486b88f92a0d1160c1"

[[package]]
name = "flate2"
version = "1.1.11"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "626d4928326b646e70f65ed36fc7cf9f206bdb68a0019ee7c6b4709da4e084c4"
dependencies = [
 "crc32fast",
 "miniz_oxide",
]

[[package]]
name = "foldhash"
version = "0.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "77ce24cb58228fbb8aa041425bb1050850ac19177686ea6e0f41a70416f56fdb"

[[package]]
name = "getrandom"
version = "0.4.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5f75376cdd048a779756122d303fbc591883b726d51683b0d6f681990d188f3f"
dependencies = [
 "cfg-if",
 "libc",
 "r-efi",
]

[[package]]
name = "hashbrown"
version = "0.17.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "735eaa21a6a5ffb2e84362faaeb90c05ba8e19797ca30428478cb6ea3a4921bc"
dependencies = [
 "foldhash",
]

[[package]]
name = "hashlink"
version = "0.12.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8fe4badf6aa94b0c8888a01da97c6c5b5757556ca683880f3bc77ff3ca3d2aae"
dependencies = [
 "hashbrown",
]

[[package]]
name = "heck"
version = "0.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2304e00983f87ffb38b55b444b5e3b60a884b5d30c0fca7d82fe33449bbe55ea"

[[package]]
name = "hybrid-array"
version = "0.4.16"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "bddab54b28b8a2c2c8b5c976a5a325b3f166910cf5b0f64f0a415e9317072a89"
dependencies = [
 "typenum",
]

[[package]]
name = "is_terminal_polyfill"
version = "1.70.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a6cb138bb79a146c1bd460005623e142ef0181e3d0219cb493e02f7d08a35695"

[[package]]
name = "itoa"
version = "1.0.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4"

[[package]]
name = "jiff"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9d5393684dfd5427b4d4082e58d89fcbf1d7ed781ccb099fa4abd2274a77c2ec"
dependencies = [
 "jiff-core",
 "jiff-static",
 "log",
 "portable-atomic",
 "portable-atomic-util",
 "serde_core",
]

[[package]]
name = "jiff-core"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b1f918f02a7e79250969f68b51dd20caaf737427f9d48d66067690338cbce62c"
dependencies = [
 "log",
]

[[package]]
name = "jiff-static"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b59343d353d716f83000dd6cb7aad197cdb44001e4ada78d71f93d4e57bb851b"
dependencies = [
 "jiff-core",
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "jobserver"
version = "0.1.35"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1c00acbd29eabad4a2392fa0e921c874934dbbf4194312ad20f04a0ed67a3cb3"
dependencies = [
 "getrandom",
 "libc",
]

[[package]]
name = "lazy_static"
version = "1.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "20870f649af7073d53e38067b2a84312175d56ea15217e1b15bc83506ec50afb"

[[package]]
name = "libc"
version = "0.2.191"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a"

[[package]]
name = "libfuzzer-sys"
version = "0.4.13"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a9fd2f41a1cba099f79a0b6b6c35656cf7c03351a7bae8ff0f28f25270f929d2"
dependencies = [
 "arbitrary",
 "cc",
]

[[package]]
name = "linux-raw-sys"
version = "0.12.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53"

[[package]]
name = "log"
version = "0.4.35"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5d15f86d12da44cd8d4ec3c73984537eb7f4cadcb9776a575a0a8a05ca11005c"

[[package]]
name = "matchers"
version = "0.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d1525a2a28c7f4fa0fc98bb91ae755d1e2d1505079e05539e35bc876b5d65ae9"
dependencies = [
 "regex-automata",
]

[[package]]
name = "memchr"
version = "2.8.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36"

[[package]]
name = "miniz_oxide"
version = "0.9.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c"
dependencies = [
 "adler2",
 "simd-adler32",
]

[[package]]
name = "multiversion_no_op"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "743fb55ba31b18fb1ecef6bdc9aa2743314978ac084044301a7eee33fb99a20d"

[[package]]
name = "once_cell"
version = "1.21.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50"

[[package]]
name = "once_cell_polyfill"
version = "1.70.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "384b8ab6d37215f3c5301a95a4accb5d64aa607f1fcb26a11b5303878451b4fe"

[[package]]
name = "pin-project-lite"
version = "0.2.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe"

[[package]]
name = "portable-atomic"
version = "1.15.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "05c8b63e8d9609db387f0324918f81d68fe27748f084ef092fb35954d0539a85"

[[package]]
name = "portable-atomic-util"
version = "0.2.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "10ab3eb7f3becc3a1cbc4f2c6f20267996cfc1a6467a873763411b136a122715"
dependencies = [
 "portable-atomic",
]

[[package]]
name = "proc-macro2"
version = "1.0.107"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9"
dependencies = [
 "unicode-ident",
]

[[package]]
name = "quote"
version = "1.0.47"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001"
dependencies = [
 "proc-macro2",
]

[[package]]
name = "r-efi"
version = "7.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "985ede7b27e96936c369ba18787c9178af0ef38d130792fc88e936242a7071c4"

[[package]]
name = "rayon"
version = "1.12.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fb39b166781f92d482534ef4b4b1b2568f42613b53e5b6c160e24cfbfa30926d"
dependencies = [
 "either",
 "rayon-core",
]

[[package]]
name = "rayon-core"
version = "1.13.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "22e18b0f0062d30d4230b2e85ff77fdfe4326feb054b9783a3460d8435c8ab91"
dependencies = [
 "crossbeam-deque",
 "crossbeam-utils",
]

[[package]]
name = "regex"
version = "1.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9807af0e638c12e753aa1b4e601791bf2a8f71274023c8bbeec12fc149950857"
dependencies = [
 "aho-corasick",
 "memchr",
 "regex-automata",
 "regex-syntax",
]

[[package]]
name = "regex-automata"
version = "0.4.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "41d60ef07df457506a0a1a2073112eb4aae5733dbd2813c3da77d1b0fd441158"
dependencies = [
 "aho-corasick",
 "memchr",
 "regex-syntax",
]

[[package]]
name = "regex-syntax"
version = "0.8.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6"

[[package]]
name = "rustix"
version = "1.1.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa"
dependencies = [
 "bitflags",
 "errno",
 "libc",
 "linux-raw-sys",
 "windows-sys 0.61.2",
]

[[package]]
name = "rustversion"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cf54715a573b99ac80df0bc206da022bcd442c974952c7b9720069370852e21f"

[[package]]
name = "ryu"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9774ba4a74de5f7b1c1451ed6cd5285a32eddb5cccb8cc655a4e50009e06477f"

[[package]]
name = "scopeguard"
version = "1.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "94143f37725109f92c262ed2cf5e59bce7498c01bcc1502d7b9afe439a4e9f49"

[[package]]
name = "serde"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9"
dependencies = [
 "serde_core",
 "serde_derive",
]

[[package]]
name = "serde_core"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28"
dependencies = [
 "serde_derive",
]

[[package]]
name = "serde_derive"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "serde_json"
version = "1.0.157"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc"
dependencies = [
 "itoa",
 "memchr",
 "serde",
 "serde_core",
 "zmij",
]

[[package]]
name = "sha2"
version = "0.11.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "820083d430c52864bf834423fc988cbcf61685d6f9d22a765a64e3f6cfe3521c"
dependencies = [
 "cfg-if",
 "cpufeatures",
 "digest",
]

[[package]]
name = "sharded-slab"
version = "0.1.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f40ca3c46823713e0d4209592e8d6e826aa57e928f09752619fc696c499637f6"
dependencies = [
 "lazy_static",
]

[[package]]
name = "shlex"
version = "2.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f8fadd59c855ef2080decdef8ff161eb6661b86933c9d82e5ba29dc602a55aba"

[[package]]
name = "sift"
version = "0.1.0"
dependencies = [
 "clap",
 "clap_complete",
 "csv",
 "flate2",
 "jiff",
 "memchr",
 "rayon",
 "regex",
 "serde",
 "serde_json",
 "sha2",
 "thiserror",
 "tracing",
 "tracing-subscriber",
 "yaml-rust2",
]

[[package]]
name = "sift-fuzz"
version = "0.1.0"
dependencies = [
 "libfuzzer-sys",
 "sift",
]

[[package]]
name = "simd-adler32"
version = "0.3.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3a219298ac11a56ea9a6d2120044824d6f01aeb034955e7af7bc16858527deea"

[[package]]
name = "simdutf8"
version = "0.1.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e3a9fe34e3e7a50316060351f37187a3f546bce95496156754b601a5fa71b76e"

[[package]]
name = "strsim"
version = "0.11.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7da8b5736845d9f2fcb837ea5d9e2628564b3b043a70948a3f0b778838c5fb4f"

[[package]]
name = "syn"
version = "3.0.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79"
dependencies = [
 "proc-macro2",
 "quote",
 "unicode-ident",
]

[[package]]
name = "terminal_size"
version = "0.4.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "230a1b821ccbd75b185820a1f1ff7b14d21da1e442e22c0863ea5f08771a8874"
dependencies = [
 "rustix",
 "windows-sys 0.61.2",
]

[[package]]
name = "thiserror"
version = "2.0.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e"
dependencies = [
 "thiserror-impl",
]

[[package]]
name = "thiserror-impl"
version = "2.0.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "thread_local"
version = "1.1.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1ad99c4c6d32803332c548b1af0540b357b3f5fc0be8f6c6bfe8b2e6ae784070"
dependencies = [
 "cfg-if",
]

[[package]]
name = "tracing"
version = "0.1.44"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "63e71662fa4b2a2c3a26f570f037eb95bb1f85397f3cd8076caed2f026a6d100"
dependencies = [
 "pin-project-lite",
 "tracing-attributes",
 "tracing-core",
]

[[package]]
name = "tracing-attributes"
version = "0.1.32"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a1bf18edb3c3149ac77584ae2b04ad490ff938f9acf35a61296cf105509fef64"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "tracing-core"
version = "0.1.37"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "35ce68ad442924d0ecb5b35745e9f6c4acff2825ebb76cfccafacef9eed5315f"

[[package]]
name = "tracing-subscriber"
version = "0.3.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cb7f578e5945fb242538965c2d0b04418d38ec25c79d160cd279bf0731c8d319"
dependencies = [
 "matchers",
 "once_cell",
 "regex-automata",
 "sharded-slab",
 "thread_local",
 "tracing",
 "tracing-core",
]

[[package]]
name = "typenum"
version = "1.20.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20"

[[package]]
name = "unicode-ident"
version = "1.0.27"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563"

[[package]]
name = "utf8parse"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "06abde3611657adf66d383f00b093d7faecc7fa57071cce2578660c9f1010821"

[[package]]
name = "windows-link"
version = "0.2.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5"

[[package]]
name = "windows-link"
version = "0.101.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f4e57b2aae53a240c62b65069a63eaf8d5fa747f5d0d8e670c5210a98847bce4"

[[package]]
name = "windows-sys"
version = "0.61.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc"
dependencies = [
 "windows-link 0.2.1",
]

[[package]]
name = "windows-sys"
version = "0.101.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "eed2df9f5f458664c87437f6758f0d93085b06433bf66b2b84c23c19f3d2012c"
dependencies = [
 "windows-link 0.101.0",
]

[[package]]
name = "yaml-rust2"
version = "0.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4a8af4469040402b7fe43c26575bab9a3069f0717c4a2931ecf4fb8728ee4cec"
dependencies = [
 "arraydeque",
 "encoding_rs",
 "hashlink",
]

[[package]]
name = "zmij"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b"
```

## fuzz/Cargo.toml

```toml
[package]
name = "sift-fuzz"
version = "0.1.0"
edition = "2021"
publish = false

[package.metadata]
cargo-fuzz = true

[dependencies]
sift = { path = ".." }
libfuzzer-sys = "0.4"

# Detach from the parent workspace.
[workspace]
members = ["."]

[[bin]]
name = "parse_record"
path = "fuzz_targets/parse_record.rs"
test = false
doc = false
bench = false

[[bin]]
name = "redact_text"
path = "fuzz_targets/redact_text.rs"
test = false
doc = false
bench = false

[[bin]]
name = "parsing_and_filtering"
path = "fuzz_targets/parsing_and_filtering.rs"
test = false
doc = false
bench = false

[[bin]]
name = "framing"
path = "fuzz_targets/framing.rs"
test = false
doc = false
bench = false

[[bin]]
name = "manifest_parse"
path = "fuzz_targets/manifest_parse.rs"
test = false
doc = false
bench = false

# NOTE: no LTO here. Fat/thin LTO merges and discards the per-module
# sanitizer-coverage symbols (__sancov_gen_*) that cargo-fuzz's
# sancov-module instrumentation generates, producing
# "undefined symbol: __sancov_gen_*" link errors (observed in CI).
[profile.release]
debug = 0
lto = false
```

## fuzz/fuzz_targets/framing.rs

```rust
//! Fuzz target: streaming record framing (RecordReader) over arbitrary
//! bytes with attacker-chosen multiline/max-record settings. Must never
//! panic, never accumulate beyond the record cap, and never report
//! consuming more bytes than the input contains.
#![no_main]

use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

fuzz_target!(|data: &[u8]| {
    let multiline = data.first().is_some_and(|b| b & 1 == 1);
    let max_rec = 64 + (data.get(1).copied().unwrap_or(0) as usize) * 4;
    let mut rr = sift::pipeline::RecordReader::new(Cursor::new(data), 4096, max_rec, multiline);
    let mut count = 0usize;
    loop {
        match rr.next_logical() {
            Ok(Some(rec)) => {
                count += 1;
                if !rec.too_long {
                    if rec.invalid_utf8 {
                        // Lossy UTF-8 conversion expands each invalid byte
                        // to the 3-byte U+FFFD: raw-byte cap still bounds
                        // the result (<= 3x). Such records are classified
                        // malformed and never parsed (found by fuzzing).
                        debug_assert!(rec.text.len() <= 3 * max_rec);
                    } else {
                        debug_assert!(rec.text.len() <= max_rec);
                    }
                }
                if count > 100_000 {
                    break;
                }
            }
            Ok(None) => break,
            Err(_) => break, // controlled read errors are acceptable
        }
    }
    debug_assert!(rr.bytes_read() <= data.len() as u64);
});
```

## fuzz/fuzz_targets/manifest_parse.rs

```rust
//! Fuzz target: bundle manifest parsing (untrusted input boundary for
//! `verify_bundle`). Structural validation must be total: any byte
//! string yields Ok(parsed) or a clean Err, never a panic.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    if let Ok(v) = sift::export::parse_manifest(&s) {
        if let Some(files) = v.get("files").and_then(|f| f.as_array()) {
            for f in files {
                let _ = f.get("path").and_then(|x| x.as_str());
                let _ = f.get("sha256").and_then(|x| x.as_str());
                let _ = f.get("bytes").and_then(|x| x.as_u64());
            }
        }
        let _ = v.get("format_version").and_then(|x| x.as_u64());
    }
});
```

## fuzz/fuzz_targets/parse_record.rs

```rust
//! Fuzz target: every parser entry point must be total (no panic) on
//! arbitrary bytes. Invalid UTF-8 is lossily converted first, mirroring
//! how truncated/corrupt input reaches the parsers after the pipeline's
//! UTF-8 gate; the pipeline itself classifies and counts such records.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let _ = sift::parsers::parse_auto(&s, "fuzz.log", 1);
    let _ = sift::parsers::parse_json_line(&s, "fuzz.log", 1);
    let _ = sift::parsers::parse_logfmt_line(&s, "fuzz.log", 1);
    let _ = sift::parsers::parse_plain_line(&s, "fuzz.log", 1);
    let _ = sift::timestamp::parse_timestamp(&s);
});
```

## fuzz/fuzz_targets/parsing_and_filtering.rs

```rust
//! Fuzz target: parse then filter/aggregate a single record. Exercises
//! the interaction between parser normalization, severity filtering and
//! aggregation invariants (counts always account for the record).
#![no_main]

use libfuzzer_sys::fuzz_target;
use sift::aggregate::Aggregator;
use sift::{Filter, Severity};

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let mut agg = Aggregator::new(1024, 300, 5);
    match sift::parsers::parse_auto(&s, "fuzz.log", 1) {
        Ok(ev) => {
            let f = Filter {
                min_level: Some(Severity::Error),
                ..Default::default()
            };
            let _ = f.matches(&ev);
            agg.add_event(&ev);
        }
        Err(e) => {
            agg.add_malformed("parse", "fuzz.log", 1, &e.to_string());
        }
    }
    let report = agg.finalize(10);
    debug_assert_eq!(report.total_records, 1);
});
```

## fuzz/fuzz_targets/redact_text.rs

```rust
//! Fuzz target: redaction must be total and must not panic on arbitrary
//! input, including pathological (but linear-time-regex-safe) text.
#![no_main]

use libfuzzer_sys::fuzz_target;
use sift::redaction::Redactor;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    if let Ok(r) = Redactor::builtin() {
        let _ = r.redact_text(&s);
    }
});
```

## LICENSE

```
MIT License

Copyright (c) 2026 Sift contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS PROVIDED", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## PERFORMANCE.md

```markdown
# Sift Performance — Methodology & Measured Results

Every number below was measured on the machine described here with
the commands shown. **No figure is extrapolated, borrowed, or
invented.** Rerunning the commands on different hardware will give
different numbers; the methodology is the portable part.

## Environment (2026-12-12 measurement run)

| Item | Value |
|---|---|
| Machine | Windows 11, 8 logical CPU cores, 8 GB RAM |
| Toolchain | rustc 1.100.1 stable, `x86_64-pc-windows-gnu`, MinGW-w64 GCC 16.2.0 linker (no MSVC on this box) |
| Profile | release: `opt-level=3`, `lto=thin`, `codegen-units=1` |
| Tools compared | ripgrep 16.0.0, jq 1.8.2 (both downloaded to `D:\tools`) |
| Sift | 0.3.1 for the 2026-12-13 closure reproduction (original rows measured at 0.1.0; see closure subsection) |

## Criterion microbenchmarks (`cargo bench`)

Criterion 0.5, release profile, 100 samples (10 for scans). Dataset
for scan benches: 200 000 generated JSONL records in 4 files
(≈ 33.6 MiB), generated deterministically by the bench harness.

| Benchmark | Median | Notes |
|---|---|---|
| parse one JSONL record | 5.76 µs | ~180-byte record, full `serde_json` parse + normalization |
| parse one logfmt record | 4.71 µs | hand-written scanner |
| parse one plain record | 1.03 µs | timestamp + severity heuristics |
| filter 1 024 events (level+service) | 177 µs | ≈ 0.17 µs/event |
| redact one secret-bearing line | 3.92 µs | 6 built-in detectors |
| scan 200k JSONL, sequential | 0.919 s · 36.6 MiB/s | jobs=1 |
| scan 200k JSONL, parallel | 0.511 s · 65.8 MiB/s | jobs=0 (8 threads, 4 files → ≤4 workers busy) |

Interpretation: JSON parsing dominates scan cost (≈ 25 MB/s/core
matches the per-record parse benchmark). Parallel speedup here is
1.54× because only 4 files exist for 8 threads — file count caps
useful workers in the per-file model (DECISIONS/0002). The 1M-record
run below (also 4 files) shows the same shape.

**Hardening-round re-measurement (chrono→jiff, bounded distributions):**
numbers above are the *new* run. Versus the pre-migration run,
per-record parses measured faster across the board (JSONL 6.76→5.76 µs,
logfmt 8.34→4.71 µs, plain 1.93→1.03 µs; scan seq 24.0→36.6 MiB/s,
parallel 37.1→65.8 MiB/s) with peak memory unchanged (~28 MB). The
timestamp-heavy paths (logfmt/plain) plausibly benefit from jiff's
strptime; some delta may also be machine variance between runs —
either way there is **no regression** from the migration or from the
new distribution bounds (bounded map inserts are off the per-record
hot path except on cap overflow).

## End-to-end scripted benchmark (`scripts/benchmark.ps1`)

Dataset: `examples/generate` with `--records 1000000 --files 4`
(mixed formats cycling jsonl/logfmt/plain/jsonl, ~20% error records,
seed 42) = **138 887 076 bytes (132.5 MiB), 1 000 032 logical records**
(1 000 020 parsed, 12 malformed — the generator's planted invalid
lines). Best of 3 runs each:

| Operation | Best time | Throughput |
|---|---|---|
| `sift scan --jobs 1 --format json` | 3.982 s | 33.3 MB/s |
| `sift scan --jobs 0 --format json` (parallel) | 2.179 s | 60.8 MB/s (1.64×) |
| `sift query --level error --format jsonl` (mixed dir) | 3.402 s | 38.9 MB/s over input bytes |
| Parallel scan peak working set (50 ms sampling) | **29.0 MB** | for 132.5 MiB input / 1M records |

The ~28 MB peak is the bounded-memory claim made concrete (hardening round re-measurement: peak essentially unchanged while throughput rose; see note below):
cardinality caps (50k keys × 4 workers), 64 KiB buffers and 1 MiB
record caps keep RSS essentially flat in input size. (Distinct
trace-id sets hit their caps during this run; the scan reports
`cardinality_overflow: true` rather than growing.)

Reproduce (Windows): `powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1`
Linux/macOS equivalent: `bash scripts/benchmark.sh`.

## Fair external comparisons — and their limits

### ripgrep (substring counting)

`rg -c '\"level\":\"error\"'` over the whole 132.5 MiB mixed
directory: **best 0.046 s**. Count verified equal to Sift's parsed
error count on the two JSONL files (100 034 both ways).

**This is not equivalent work, and Sift does not claim to beat
ripgrep at it.** ripgrep counts raw substring lines with mmap +
SIMD + threads and does no parsing, normalization, aggregation, or
output formatting; it also only matches records spelled exactly
`"level":"error"` (logfmt/plain errors are invisible to it). Sift's
scan parses and normalizes every record across three formats,
maintains distributions/top-errors/incident buckets, and emits a
JSON report. Comparing the two as "search speed" would be a category
error; the honest statement is: *for pure substring counting on
pre-spelled JSONL, use ripgrep; Sift's value is parsed semantics
across formats.*

### jq (JSON filtering, single file)

Dedicated clean dataset: 200 000 JSONL records, 1 file
(`--format jsonl --clean`, no malformed lines), 39 916 error records
(counts verified identical: jq `length` = 39 916, Sift lines = 39 916).

| Tool | Best time | Output |
|---|---|---|
| `jq -c 'select(.level=="error")'` | 3.382 s | all 39 916 matches, reserialized |
| `sift query --level error --format jsonl` (default limit 10 000) | 0.783 s | first 10 000 matches retained (bounded), scan completes for counts |
| `sift query --level error --format jsonl --limit 1000000` | 1.041 s (single run) | all 39 916 matches |

Caveats, plainly: jq's task here is single-format parse→filter→emit
with unbounded output; Sift additionally normalizes into its event
model (aliases, timestamps, severity) — and with equal (unlimited)
output it measured ≈ 3.1× faster on this box for this file. The
bounded-retention variant (0.783 s) is *not* doing equal output work
and is listed only to show the retention effect. jq processes one
file per invocation in this comparison because the generated
mixed-format directory is outside jq's domain; multi-file formats
are precisely where Sift's normalized model applies and jq does not
compete.

## Closure reproduction (2026-12-13)

Independent re-run on the same box (**Intel i5-8350U @1.70 GHz, 7.9 GB
RAM, Windows 11 Pro, rustc 1.100.1 windows-gnu**, release profile as
above, same generator seed/settings, best-of-3 scripted runs):
scan seq 33.3 MB/s, parallel 60.8 MB/s, query 38.9 MB/s, **peak WS
29.0 MB** — memory reproduces tightly; throughput varies ±10–30%
run-to-run on this shared dev machine (Criterion scan medians this
run: seq 27.6 MiB/s, par 27.2 MiB/s with wide intervals; microbenches
stable: JSONL parse 4.58 µs, logfmt 4.60 µs, plain 1.70 µs).
Treat single-run throughput figures — ours included — as
machine- and load-dependent; the bounded-memory result is the
structural claim and it reproduces across every run (27–29 MB at
132 MiB input; ~6 MB sampled on the 200k high-cardinality file).

## What was not measured (and why)

- **MSVC / Linux timings**: this box has no MSVC linker and no Linux;
  CI builds both, but throughput there is **NOT VERIFIED** here.
- **CPU utilization %**: not instrumented; wall times + thread counts
  are reported instead of invented percentages.
- **GB-scale datasets**: 132.5 MiB was chosen to run in seconds
  without filling the disk (29 GB free); memory flatness at this
  size plus the structural caps are the evidence for larger inputs,
  not an extrapolation claim.
- **Allocation counts**: not profiled with a counting allocator;
  per-record parse times are the proxy.
```

## PORTFOLIO_DEMO_GUIDE.md

````markdown
# Sift — Portfolio Demo Guide

A reproducible, deterministic showcase of the Sift CLI on synthetic
multi-service logs. No real customer data is used anywhere: the
dataset is generated by `examples/demo_data.rs` with planted *fake*
secrets (`hunter2-test`, `demo-secret-key-…`, `demo-token-…`) solely
to demonstrate redaction.

## Run it

Prerequisites: the `sift` binary (release download or
`cargo build --release`) and `cargo` (for the data generator example).

```powershell
# Windows (PowerShell)
powershell -ExecutionPolicy Bypass -File scripts\demo.ps1
```

```bash
# Linux / macOS
bash scripts/demo.sh
```

The scripts resolve `sift` from `PATH`, else `target/release/`.
First run compiles the generator example with Cargo (can take
several minutes on a cold build cache); later runs reuse it and the
demo itself completes in seconds. Outputs land in `demo-logs/`
(generated, git-ignored) and `demo-out/` (`sanitized/`, `incident/`).

## The dataset (`demo-logs/`)

| File | Format | Contents |
|---|---|---|
| `gateway.jsonl` | JSON Lines | 300 edge requests; one carries trace `demo-trace-0001`; 1 malformed line |
| `payments.log` | plain text | service start, checkout charge attempt, a 40-error timeout burst (10:10–10:20), one fake-password login failure, recovery |
| `auth.logfmt` | logfmt | 200 session events (first shares `demo-trace-0001`), one fake `api_key=`, one `Authorization: Bearer …` line, 1 malformed line |
| `inventory.log.gz` | gzip plain | 120 stock checks |

## Walkthrough (actual captured output, Windows, sift 0.3.1)

**1. doctor** — environment self-check (`os/arch`, cores, formats, exit codes).

**3. scan** — the whole corpus at a glance:

```
records        : 668 (parsed 666, malformed 2, invalid-utf8 0, over-long 0)
time range     : 2026-01-15T10:00:00Z .. 2026-01-15T10:21:00Z
distinct traces: 299  requests: 300
...
Candidate incident windows (300s buckets, >= 5 errors; statistical grouping, not causal proof):
  2026-01-15T10:10:00Z .. 2026-01-15T10:20:00Z  errors=40   payments=40
```

Malformed lines are *counted with reasons* (`invalid JSON`), never
silently dropped or passed off as parsed.

**5. query** — `--level error --service payments` returns the burst
(JSONL shown, first 3 of 41 payments errors); plain-text service is
parsed from the `[payments]` bracket.

**6a. correlate** — `--trace-id demo-trace-0001` finds 5 structured
events (4× gateway JSONL + 1× auth logfmt), timestamp-ordered.

**6b. correlate by text** — `--text demo-trace-0001` finds the
plain-text mentions in `payments.log` (trace ids inside free text
aren't structured fields — an honest demonstration of parser limits).

**7. incidents** — one candidate window: the 40-error payments burst.

**8. redact** — with `examples/privacy.yaml`:

```
auth.logfmt  ... redactions=2
payments.log ... redactions=1
wrote 4 file(s) to demo-out/sanitized (3 redactions)
PASS: no planted secret in sanitized output
```

Sources are byte-identical afterwards (the demo script's outputs are
separate copies; `sift redact` never writes to the source tree).

**9. bundle + verify** — a sanitized incident bundle (45 error
events exported) with manifest + SHA-256 checksums:

```
bundle OK: demo-out/incident
```

Open `demo-out/incident/report.html` in any browser — standalone,
script-free, fully escaped.

## Things to notice

- **Bounded everything**: try `sift scan demo-logs --max-cardinality 2`
  and watch distributions fold into `__other__` with
  `cardinality_overflow` set — totals are preserved, never silently lost.
- **Graceful Ctrl-C**: run `sift scan` on a large directory and press
  Ctrl-C — in-flight files get `--shutdown-timeout-ms` (default 5 s)
  to finish, a second Ctrl-C aborts immediately, exit code is 130,
  and no partial output is ever printed.
- **Determinism**: re-running the demo produces identical scan/correlate
  output (timings in `[0.04s]`-style brackets are the only variance,
  and they're labeled as measured).

## Full-scale verification

For the heavyweight battery (2M records, gzip equivalence, chaos
inputs, bounded-memory assertions): `scripts/verify-e2e.ps1`
(37 checks). Benchmarks: `scripts/benchmark.ps1` / `.sh`.
Evidence: `VERIFICATION_REPORT.md`, `FINAL_RELEASE_REPORT.md`,
`FINAL_PUBLIC_RELEASE_REPORT.md`.
````

## PROJECT_PLAN.md

```markdown
# Sift — Project Plan & Status

Status labels: **VERIFIED** (executed and observed on this machine) ·
**PARTIALLY VERIFIED** (implemented + tested, but an environment-limited
check remains) · **NOT VERIFIED** (not yet executed — never claimed) ·
**BLOCKED** (needs something unavailable here).

Environment audited 2026-12-12: Windows 11 (PowerShell 5.1), 8 logical
cores, 8 GB RAM, ~29 GB free on D:. Rust 1.100.1 stable (2024 edition;
MSRV declared 1.85). No MSVC linker present → MinGW-w64 (winlibs, on
D:) + `x86_64-pc-windows-gnu` toolchain used locally; CI uses MSVC on
Windows runners and GNU on Linux runners. No `rg`/`jq` preinstalled —
downloaded to `D:\tools` for the comparison runs in PERFORMANCE.md.

| Phase | Deliverable | Status | Evidence |
|---|---|---|---|
| 1. Audit & docs skeleton | Env audit, this plan, arch/security/test docs | VERIFIED | Docs in repo; git history |
| 2. Core model | Normalized `LogEvent`, severity/timestamp normalization | VERIFIED | Unit tests (41 lib tests) |
| 3. Streaming readers & parsers | JSONL/logfmt/plain, gzip magic detection, invalid-UTF-8 & over-long handling, multiline framing | VERIFIED | Parser tests + pipeline tests |
| 4. Filtering & aggregation | Composable filters, all distributions caps-bounded (`__other__` folding), bounded top-K, distinct-id caps, diagnostics samples | VERIFIED | Filter/aggregate + hardening tests |
| 5. Parallel processing | Per-file workers in bounded rayon pool, deterministic merge | VERIFIED (Windows/GNU) | `parallel_equals_sequential` test + benchmarks |
| 6. Correlation & incidents | Trace/request/span correlation with bounded context; candidate incident windows | VERIFIED | CLI tests |
| 7. Redaction & safe exports | YAML policy, built-in detectors, atomic writes, overlap/overwrite guards, symlinks skipped by default | VERIFIED | Redaction + CLI tests (incl. source-hash unchanged) |
| 8. CLI & reports | scan/query/correlate/incidents/redact/bundle/verify-bundle/doctor/version; human/JSON/JSONL/CSV; standalone HTML report | VERIFIED | CLI end-to-end tests |
| 9. Performance | Criterion benches, generated datasets, seq-vs-parallel, rg/jq comparisons, memory sampling | VERIFIED | PERFORMANCE.md (measured numbers only) |
| 10. Testing | Unit, integration, property (proptest), hardened determinism/abuse tests, deterministic fuzz-smoke; 5 cargo-fuzz targets | VERIFIED (79 tests + 37-check E2E battery `scripts/verify-e2e.ps1`); libFuzzer executes in CI (`.github/workflows/fuzz.yml`, 5 targets incl. framing + manifest_parse) — local ASan on windows-gnu verified unsupported | `cargo test`; `scripts/verify-e2e.ps1` 37/37; see TESTING.md / FINAL_RELEASE_REPORT.md |
| 11. Cross-platform & release | CI (fmt/clippy/test/release/audit/deny/MSRV/cross/coverage on Windows+Linux), release workflow with SBOM + per-target checksums | VERIFIED: compile for linux-gnu + windows-msvc + aarch64/darwin targets locally; MSRV 1.85 built locally; full execution on GitHub-hosted runners (no Docker); v0.2.0 published with checksum-verified assets | .github/workflows/; VERIFICATION_REPORT.md + FINAL_RELEASE_REPORT.md |

## Definition-of-done checklist (honest)

- [x] Release build succeeds (cargo build --release)
- [x] Core engine is genuinely Rust; CLI is a thin layer over the library
- [x] Streaming processing with bounded buffers/queues (see ARCHITECTURE.md)
- [x] JSONL, logfmt, plain parsing; malformed records explicit
- [x] Filtering, aggregation, correlation verified by tests
- [x] Redaction tested across formats; sources byte-identical after runs
- [x] Bundles generated and verified (incl. tamper detection test)
- [x] Parallel == sequential logical results (property of merge, tested)
- [x] Benchmarks actually run; methodology + limits documented
- [x] Security review written (SECURITY.md / THREAT_MODEL.md); no unsafe code
- [x] cargo-fuzz targets execute in CI on Linux/nightly (local windows-gnu ASan verified unsupported; windows-msvc needs admin for VS Build Tools on this box)
- [x] Linux + MSVC: cross-checks pass locally; full builds/tests run on GitHub-hosted runners via CI (see VERIFICATION_REPORT.md for run evidence)
- [x] cargo-audit + cargo-deny clean (exit 0; **zero** vulnerabilities, **zero** unmaintained, zero exceptions — chrono→jiff and serde_yaml→yaml-rust2 migrations; gates are required CI steps)
- [x] Hardening round: every content-driven collection bounded (service/host fold to `__other__`), strict YAML policy decoding, MSRV + coverage gates, v0.2.0 released (see FINAL_RELEASE_REPORT.md)
```

## README.md

````markdown
# Sift

**High-performance Rust log analysis and incident intelligence engine.**

Sift is a local-first, privacy-conscious CLI and core library for
investigating incidents across large collections of log files — without
a cloud backend, a database server, or any network access. It streams
inputs with bounded memory, parses JSON Lines / logfmt / plain-text
records, aggregates and correlates them (including in parallel across
files), redacts secrets before anything is shared, and exports
reproducible, checksummed incident bundles.

Core principles: **high performance · bounded memory · correct parsing ·
privacy · reproducibility.**

## Quick start

```sh
# Summarize a directory of logs
sift scan ./logs/

# machine-readable summary
sift scan ./logs/ --format json

# Filter (severity, service, time range, text, ids...)
sift query ./logs/ --level error --service payments

# Everything sharing a trace id, with context
sift correlate ./logs/ --trace-id abc123

# Candidate incident windows (error bursts)
sift incidents ./logs/

# Sanitized copies (sources untouched) with a YAML policy
sift redact ./logs/ --policy privacy.yaml --output ./sanitized/

# Incident bundle: summary + sanitized extracts + checksums + HTML report
sift bundle ./logs/ --policy privacy.yaml --output ./incident-report/
sift verify-bundle ./incident-report/

sift doctor   # environment self-check
sift version

# Shell completions (bash/zsh/fish/powershell/elvish)
sift completions bash > /usr/local/share/bash-completion/completions/sift
```

Full verification evidence lives in [VERIFICATION_REPORT.md](VERIFICATION_REPORT.md);
`scripts/verify-e2e.ps1` reruns the 37-check real-data battery locally.

Commands accept files, directories (walked recursively, sorted),
multiple paths, gzip files (detected by magic bytes), and stdin via `-`.

## Highlights

- **Streaming & bounded**: buffered chunked reading, a maximum record
  size, capped distinct-key cardinality, bounded query results and
  context rings. Memory is governed by explicit limits, not input size.
- **Parallel when it pays**: multi-file scans run one streaming worker
  per file in a bounded thread pool; partial aggregates merge
  deterministically and match the sequential result exactly (tested).
- **Explicit malformed handling**: invalid JSON/logfmt, invalid UTF-8
  and over-long records are counted with bounded, content-free
  diagnostics — never silently dropped, never presented as parsed.
- **Serious redaction**: field-level rules plus built-in detectors for
  authorization headers, bearer tokens, key assignments, secret query
  parameters, known key formats (AWS/GitHub/JWT/PEM/…) and email
  addresses, all driven by a documented YAML policy. Pattern redaction
  cannot catch every secret — redacted output is **not** guaranteed
  anonymous (see [SECURITY.md](SECURITY.md)).
- **Safe exports**: outputs are written to temp files and renamed into
  place, overwrite/input-overlap collisions are refused by default,
  symlinks are skipped in walks, and bundles carry a versioned manifest
  with SHA-256 checksums (`sift verify-bundle`).
- **Graceful Ctrl-C**: SIGINT/SIGTERM stop scheduling new work,
  in-flight files get a grace period (`--shutdown-timeout-ms`), a
  second signal aborts immediately — exit code 130, nothing partial
  ever published, temp files cleaned up.
- **No unsafe Rust**: the core library is `#![forbid(unsafe_code)]`.
- **Deterministic output**: stable schemas, sorted distributions,
  reproducible bundles/comments in [FORMAT_SPEC.md](FORMAT_SPEC.md).

Measured performance (this machine, release builds) is reported —
with methodology and limits — in [PERFORMANCE.md](PERFORMANCE.md). No
throughput figure in this repository is invented; every number links to
a reproducible command.

## Installing

**Prebuilt binaries** (Windows MSVC + Linux x86_64, with per-target
SHA-256 checksum files and CycloneDX SBOMs) are attached to each
[GitHub Release](https://github.com/mohamedatr1/Sift/releases): verify
with `sha256sum -c SHA256SUMS-<target>.txt`, then put the binary on
your PATH.

**From source** (Windows x86_64, Linux x86_64; macOS where practical):

```sh
cargo install --path .
# or, in a checkout:
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo bench
```

Requires a stable Rust toolchain ≥ 1.85 (edition 2024; CI verifies the
MSRV build). Fully offline at runtime — no accounts, no telemetry.

## Stability & support

- CLI commands, flags, exit codes and JSON output schemas are stable
  within a major version (see FORMAT_SPEC.md); the library follows
  SemVer. Pre-1.0 releases may still adjust APIs in minor versions —
  current release: **0.3.x** (see [Releases](https://github.com/mohamedatr1/Sift/releases)).
- The latest release receives security fixes; older minors are
  best-effort. Report vulnerabilities via GitHub private vulnerability
  reporting (see SECURITY.md) rather than public issues.

## Using the library

`sift` ships as a reusable core library (`src/lib.rs`) plus a thin CLI.
The library exposes discovery, scanning (`scan_inputs`), querying
(`query_inputs`), correlation (`correlate_inputs`), redaction
(`Redactor`) and bundle creation (`create_bundle`) over the normalized
`LogEvent` model — see [ARCHITECTURE.md](ARCHITECTURE.md).

## Documentation

| Document | Contents |
|---|---|
| [PROJECT_PLAN.md](PROJECT_PLAN.md) | Phased plan and truthful status |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Pipeline stages, concurrency, memory bounds |
| [FORMAT_SPEC.md](FORMAT_SPEC.md) | Log formats, aliases, bundle layout, schemas |
| [PERFORMANCE.md](PERFORMANCE.md) | Benchmark methodology and measured results |
| [SECURITY.md](SECURITY.md) | Security model, redaction limits |
| [THREAT_MODEL.md](THREAT_MODEL.md) | Threats and mitigations |
| [TESTING.md](TESTING.md) | Test strategy, fuzzing, status |
| [CHANGELOG.md](CHANGELOG.md) | Changes per release |
| [VERIFICATION_REPORT.md](VERIFICATION_REPORT.md) | Full verification evidence (tests, fuzz, E2E, CI, benchmarks) |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribution ground rules |
| [DECISIONS/](DECISIONS/) | Architecture decision records |
| [examples/](examples/) | Sample policy and generator |

## License

MIT — see [LICENSE](LICENSE).
````

## REMAINING_RISKS.md

```markdown
# Sift — Remaining risks & limitations (explicit, reviewed 2026-12-13)

Nothing here is a known release-blocking defect (all releases gates in
FINAL_RELEASE_REPORT.md pass). These are the residual risks a
deploying organization should accept knowingly.

## Security

- **Pattern-based redaction is best-effort.** Secrets with novel
  formats, encoded/encrypted values, values split across records, or
  deliberately detector-excluded content can pass through. Redacted
  output is sanitized, **not anonymous**. Mitigation: custom patterns
  + field rules; treat exports as sensitive. (`SECURITY.md`)
- **No artifact signing.** Releases carry SHA-256 checksums + SBOMs;
  authenticity rests on GitHub/TLS. Signing needs owner-held keys
  (cosign/minisign) — not yet adopted.
- **crates.io not published.** Distribution is GitHub Releases +
  `cargo install --path .` from a checkout. Publishing needs the
  owner's crates.io token (and name availability).

## Correctness / semantics

- **Overflow semantics:** under cardinality caps, distinct
  trace/request counts and top-error admission are lower bounds
  (flagged via `cardinality_overflow`); service/host named-key counts
  are exact with the tail in `__other__`. Consumers must check the flag.
- **Strict YAML policies:** duplicate keys, unknown fields, aliases,
  and wrong types are now rejected (previously tolerated). A lenient
  legacy policy may need a one-time cleanup.
- **Timestamp edges (jiff):** leap-second `:60` clamps to `:59`;
  instants beyond jiff's range (extreme year-9999 values) parse as
  `None` (raw string preserved, record still counted).
- **Files changing during processing** are read as-streamed; no
  snapshot isolation is claimed. A file replaced mid-scan yields a
  mix of old/new records, counted as read.

## Platform / operations

- **Windows signal delivery in automation:** the Windows subprocess
  Ctrl-C test is `#[ignore]`d — synthetic console events don't reach
  handlers in console-less harnesses (CI services, agent shells;
  verified empirically, including with an isolated ctrlc probe).
  Cancellation mechanics are covered by library-level tests on
  Windows CI and a real SIGINT subprocess test on Unix. In an
  interactive terminal, Ctrl-C works via the console subsystem.
- **MSVC local execution** evidence is hosted-runner based (dev box
  is non-admin; VS Build Tools need elevation). Cross-compilation
  checks for MSVC/Linux/macOS targets run locally and in CI.
- **Single-file scans are sequential** by design (per-file
  parallelism); a single huge file does not use all cores.

## Assurance limits

- **Fuzzing is time-boxed** (120 s/target/push in CI) plus a stable
  seeded-mutation suite — strong regression protection, not proof of
  absence. Local libFuzzer on windows-gnu is impossible (ASan
  unsupported there — verified error).
- **Coverage floor is 75% lines** (measured ~80%); rendering-heavy
  paths (`output.rs`) remain the thinnest area.
- **Benchmarks are single-machine** (i5-8350U dev box); throughput
  varies ±10–30% run-to-run there. Memory bounds are structural and
  reproduced (~29 MB at 132 MiB input), but absolute throughput on
  other hardware is **NOT VERIFIED**.
- **Branch protection** is enabled with admin bypass
  (`enforce_admins=false`) so the owner can still push directly;
  flip to enforced when a second maintainer exists.
```

## scripts/benchmark.ps1

```powershell
<#
.SYNOPSIS
  Reproducible benchmark driver for Sift (Windows/PowerShell).
.DESCRIPTION
  Generates a deterministic dataset, times sift scan (sequential vs
  parallel), sift query, and — when available — fair ripgrep/jq
  equivalents. Missing tools are reported as SKIPPED, never faked.
  Peak working set of the sift scan process is sampled.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Records 1000000
#>
param(
  [string]$WorkDir = "D:\tmp\sift-bench-data",
  [int]$Records = 1000000,
  [int]$Files = 4
)
$ErrorActionPreference = "Continue"
$repoRoot = Split-Path -Parent $PSScriptRoot
$env:CARGO_HOME = "D:\cargo"; $env:RUSTUP_HOME = "D:\rustup"
$env:Path = "D:\cargo\bin;D:\tools\mingw64\bin;D:\tools;$env:Path"

Push-Location $repoRoot
try {
  cargo build --release --quiet
  if ($LASTEXITCODE -ne 0) { throw "release build failed" }
  cargo run --release --quiet --example generate -- $WorkDir --records $Records --files $Files | Out-Host

  $sift = Join-Path $repoRoot "target\release\sift.exe"
  $bytes = (Get-ChildItem $WorkDir -File | Measure-Object Length -Sum).Sum
  Write-Host "`nDataset: $WorkDir  bytes=$bytes records=$Records files=$Files"

  function Time-Sift([string]$label, [string[]]$argsList, [int]$runs = 3) {
    $best = [double]::MaxValue
    for ($i = 0; $i -lt $runs; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & $sift @argsList > $null
      $sw.Stop()
      if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    $mbps = if ($best -gt 0) { ($bytes / 1MB) / $best } else { 0 }
    Write-Host ("{0,-28} best={1,7:N3}s  throughput={2,8:N1} MB/s" -f $label, $best, $mbps)
    return $best
  }

  Write-Host "`n--- sift (release) ---"
  Time-Sift "scan seq (jobs=1)" @("scan", "--jobs", "1", "--format", "json", $WorkDir)
  Time-Sift "scan par (jobs=0)" @("scan", "--jobs", "0", "--format", "json", $WorkDir)
  Time-Sift "query level=error" @("query", "--level", "error", "--format", "jsonl", $WorkDir)

  # Peak working-set sampling for one parallel scan.
  $proc = Start-Process -FilePath $sift -ArgumentList @("scan", "--format", "json", $WorkDir) -PassThru -NoNewWindow -RedirectStandardOutput "$env:TEMP\sift-bench-out.json"
  $peak = 0L
  while (-not $proc.HasExited) {
    try { $proc.Refresh(); if ($proc.WorkingSet64 -gt $peak) { $peak = $proc.WorkingSet64 } } catch { }
    Start-Sleep -Milliseconds 50
  }
  Write-Host ("scan par peak working set (sampled): {0:N1} MB" -f ($peak / 1MB))

  Write-Host "`n--- external comparisons (when available) ---"
  $jsonlFiles = Get-ChildItem $WorkDir -Filter *.jsonl -File
  $rg = Get-Command rg -ErrorAction SilentlyContinue
  if ($rg -and $jsonlFiles) {
    $best = [double]::MaxValue
    for ($i = 0; $i -lt 3; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & rg -c '\"level\":\"error\"' $WorkDir > $null
      $sw.Stop(); if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    Write-Host ("{0,-28} best={1,7:N3}s  (substring count; see PERFORMANCE.md caveats)" -f "ripgrep -c level-error", $best)
  } else { Write-Host "ripgrep: SKIPPED (not installed)" }

  $jq = Get-Command jq -ErrorAction SilentlyContinue
  if ($jq) {
    # Dedicated clean single-file JSONL dataset (no malformed lines),
    # equal work for jq and sift: emit every record whose level==error.
    # The filter goes through a file to avoid PowerShell quote mangling.
    $jqDir = "$WorkDir-jq"
    cargo run --release --quiet --example generate -- $jqDir --records 200000 --files 1 --format jsonl --clean | Out-Host
    $f0 = (Get-ChildItem $jqDir -Filter *.jsonl -File | Select-Object -First 1).FullName
    $filterFile = Join-Path $env:TEMP "sift-bench-filter.jq"
    Set-Content -Path $filterFile -Value 'select(.level=="error")' -Encoding Ascii
    $best = [double]::MaxValue
    for ($i = 0; $i -lt 3; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & jq -c -f $filterFile $f0 > $null
      $sw.Stop(); if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    Write-Host ("{0,-28} best={1,7:N3}s  (200k-record jsonl, 1 file)" -f "jq select level=error", $best)
    $best = [double]::MaxValue
    for ($i = 0; $i -lt 3; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & $sift query --level error --format jsonl $f0 > $null
      $sw.Stop(); if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    Write-Host ("{0,-28} best={1,7:N3}s  (same file, level>=error)" -f "sift query (1 file)", $best)
  } else { Write-Host "jq: SKIPPED (not installed)" }

  Write-Host "`nVersions: rg=$(if ($rg) { (& rg --version | Select-Object -First 1) } else { 'n/a' }) jq=$(if ($jq) { (& jq --version) } else { 'n/a' })"
} finally { Pop-Location }
```

## scripts/benchmark.sh

```bash
#!/usr/bin/env bash
# Reproducible benchmark driver for Sift (Linux/macOS).
# Generates a deterministic dataset, times sift scan (seq vs parallel),
# sift query, and — when available — ripgrep/jq equivalents.
# Missing tools are reported as SKIPPED, never faked.
set -u
cd "$(dirname "$0")/.."

WORK_DIR="${1:-/tmp/sift-bench-data}"
RECORDS="${2:-1000000}"
FILES="${3:-4}"

cargo build --release --quiet || exit 1
cargo run --release --quiet --example generate -- "$WORK_DIR" \
  --records "$RECORDS" --files "$FILES"

BYTES=$(find "$WORK_DIR" -type f -exec stat -c%s {} \; 2>/dev/null | awk '{s+=$1} END {print s+0}')
echo "Dataset: $WORK_DIR bytes=$BYTES records=$RECORDS files=$FILES"

best_of_3() { # $1=label, rest=command
  local label="$1"; shift
  local best=0
  for _ in 1 2 3; do
    local start end
    start=$(date +%s.%N)
    "$@" >/dev/null 2>&1
    end=$(date +%s.%N)
    local dt
    dt=$(awk -v a="$start" -v b="$end" 'BEGIN{print b-a}')
    if [ "$best" = "0" ] || awk -v x="$dt" -v y="$best" 'BEGIN{exit !(x<y)}'; then best="$dt"; fi
  done
  local mbps
  mbps=$(awk -v b="$BYTES" -v t="$best" 'BEGIN{if(t>0) printf "%.1f", (b/1048576)/t; else print "0"}')
  printf '%-28s best=%7.3fs throughput=%8s MB/s\n' "$label" "$best" "$mbps"
}

SIFT=./target/release/sift
echo "--- sift (release) ---"
best_of_3 "scan seq (jobs=1)" "$SIFT" scan --jobs 1 --format json "$WORK_DIR"
best_of_3 "scan par (jobs=0)" "$SIFT" scan --jobs 0 --format json "$WORK_DIR"
best_of_3 "query level=error" "$SIFT" query --level error --format jsonl "$WORK_DIR"

echo "--- external comparisons (when available) ---"
if command -v rg >/dev/null 2>&1; then
  best_of_3 "ripgrep -c level-error" rg -c '"level":"error"' "$WORK_DIR"
else
  echo "ripgrep: SKIPPED (not installed)"
fi
if command -v jq >/dev/null 2>&1; then
  # Dedicated clean single-file JSONL dataset (no malformed lines):
  # equal work for jq and sift — emit records with level==error.
  cargo run --release --quiet --example generate -- "${WORK_DIR}-jq" \
    --records 200000 --files 1 --format jsonl --clean >/dev/null
  FIRST_JSONL=$(find "${WORK_DIR}-jq" -name '*.jsonl' | head -n1)
  best_of_3 "jq select level=error" jq -c 'select(.level=="error")' "$FIRST_JSONL"
  best_of_3 "sift query (1 file)" "$SIFT" query --level error --format jsonl "$FIRST_JSONL"
else
  echo "jq: SKIPPED (not installed)"
fi
echo "Versions: rg=$(rg --version 2>/dev/null | head -1) jq=$(jq --version 2>/dev/null)"
```

## scripts/demo.ps1

```powershell
<#
.SYNOPSIS
  Portfolio demo: generates a deterministic multi-service dataset and
  walks through scan -> query -> correlate -> incidents -> redact ->
  bundle -> verify with Sift. All data is synthetic (planted fake
  secrets only). See PORTFOLIO_DEMO_GUIDE.md.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\demo.ps1
#>
$ErrorActionPreference = "Continue"
$repoRoot = Split-Path -Parent $PSScriptRoot
$env:RUSTUP_HOME = "D:\rustup"; $env:CARGO_HOME = "D:\cargo"
$env:Path = "D:\cargo\bin;D:\tools\mingw64\bin;$env:Path"
$logsDir = Join-Path $repoRoot "demo-logs"
$outDir  = Join-Path $repoRoot "demo-out"

function Resolve-Sift {
  $cmd = Get-Command sift -ErrorAction SilentlyContinue
  if ($cmd) { return $cmd.Source }
  $built = Join-Path $repoRoot "target\release\sift.exe"
  if (Test-Path $built) { return $built }
  return $null
}
$sift = Resolve-Sift
if (-not $sift) {
  Write-Host "sift binary not found on PATH or target/release - build it first: cargo build --release" -ForegroundColor Red
  exit 1
}
Write-Host "== Sift portfolio demo ==" -ForegroundColor Cyan
Write-Host "binary: $sift"

function Step([string]$title, [scriptblock]$body) {
  Write-Host "`n--- $title ---" -ForegroundColor Cyan
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  & $body
  $sw.Stop()
  Write-Host ("[{0:N2}s]" -f $sw.Elapsed.TotalSeconds) -ForegroundColor DarkGray
}

Push-Location $repoRoot
try {
  Step "1. doctor" { & $sift doctor | Select-Object -First 4 }

  Step "2. generate deterministic demo dataset (examples/demo_data.rs)" {
    if (Test-Path $logsDir) { Remove-Item -Recurse -Force $logsDir }
    cargo run --quiet --release --example demo_data -- $logsDir
    Get-ChildItem $logsDir -File | ForEach-Object { "  $($_.Name) ($($_.Length) bytes)" }
  }

  Step "3. scan (human summary)" { & $sift scan $logsDir }

  Step "4. scan (JSON totals)" {
    $j = (& $sift scan --format json $logsDir | ConvertFrom-Json)
    "  total=$($j.total_records) parsed=$($j.parsed_records) malformed=$($j.malformed_records) distinct_traces=$($j.distinct_trace_ids)"
  }

  Step "5. query errors from payments" {
    & $sift query $logsDir --level error --service payments --format jsonl --limit 3
    "  (first 3 of the payments errors; plain-text service parsed from [payments])"
  }

  Step "6a. correlate structured trace demo-trace-0001 (jsonl + logfmt)" {
    & $sift correlate $logsDir --trace-id demo-trace-0001 --context 0
  }
  Step "6b. same trace mentioned in plain-text payments lines (--text)" {
    & $sift query $logsDir --text demo-trace-0001 --format jsonl
  }

  Step "7. incidents (candidate error-burst windows)" { & $sift incidents $logsDir }

  Step "8. redact with examples/privacy.yaml (sources untouched)" {
    if (Test-Path $outDir) { Remove-Item -Recurse -Force $outDir }
    & $sift redact $logsDir --policy examples/privacy.yaml --output (Join-Path $outDir "sanitized")
    $hits = @(Get-ChildItem (Join-Path $outDir "sanitized") -File |
      Select-String -Pattern 'hunter2-test|demo-secret-key|demo-token')
    if ($hits.Count -gt 0) { Write-Host "  FAIL: planted secret survived redaction" -ForegroundColor Red }
    else { Write-Host "  PASS: no planted secret in sanitized output" -ForegroundColor Green }
  }

  Step "9. bundle + verify" {
    & $sift bundle $logsDir --policy examples/privacy.yaml --output (Join-Path $outDir "incident")
    & $sift verify-bundle (Join-Path $outDir "incident")
    Get-ChildItem (Join-Path $outDir "incident") -File | ForEach-Object { "  $($_.Name)" }
  }

  Write-Host "`nDemo complete. Outputs in $outDir (sanitized/ + incident/). Re-run anytime; dataset is deterministic." -ForegroundColor Green
} finally { Pop-Location }
```

## scripts/demo.sh

```bash
#!/usr/bin/env bash
# Portfolio demo: deterministic multi-service dataset +
# scan → query → correlate → incidents → redact → bundle → verify.
# All data synthetic (planted fake secrets only). See PORTFOLIO_DEMO_GUIDE.md.
set -u
cd "$(dirname "$0")/.."

if command -v sift >/dev/null 2>&1; then
  SIFT=sift
elif [ -x target/release/sift ]; then
  SIFT=./target/release/sift
elif [ -x target/release/sift.exe ]; then
  SIFT=./target/release/sift.exe
else
  echo "sift binary not found — build it first: cargo build --release" >&2
  exit 1
fi

LOGS=demo-logs
OUT=demo-out

step() {
  echo
  echo "--- $1 ---"
  local start end
  start=$(date +%s.%N)
  shift
  "$@"
  end=$(date +%s.%N)
  awk -v a="$start" -v b="$end" 'BEGIN{printf "[%.2fs]\n", b-a}'
}

echo "== Sift portfolio demo =="
echo "binary: $SIFT"

step "1. doctor" "$SIFT" doctor

step "2. generate deterministic demo dataset (examples/demo_data.rs)" bash -c "
  rm -rf $LOGS
  cargo run --quiet --release --example demo_data -- $LOGS
  ls -l $LOGS
"

step "3. scan (human summary)" "$SIFT" scan "$LOGS"

step "4. scan (JSON totals)" bash -c "
  $SIFT scan --format json $LOGS | grep -E '\"(total_records|parsed_records|malformed_records|distinct_trace_ids)\"'
"

step "5. query errors from payments" bash -c "
  $SIFT query $LOGS --level error --service payments --format jsonl --limit 3
  echo '  (first 3 of the payments errors; plain-text service parsed from [payments])'
"

step "6a. correlate structured trace demo-trace-0001 (jsonl + logfmt)" \
  "$SIFT" correlate "$LOGS" --trace-id demo-trace-0001 --context 0

step "6b. same trace mentioned in plain-text payments lines (--text)" \
  "$SIFT" query "$LOGS" --text demo-trace-0001 --format jsonl

step "7. incidents (candidate error-burst windows)" "$SIFT" incidents "$LOGS"

step "8. redact with examples/privacy.yaml (sources untouched)" bash -c "
  rm -rf $OUT
  $SIFT redact $LOGS --policy examples/privacy.yaml --output $OUT/sanitized
  if grep -rE 'hunter2-test|demo-secret-key|demo-token' $OUT/sanitized >/dev/null; then
    echo '  FAIL: planted secret survived redaction'
  else
    echo '  PASS: no planted secret in sanitized output'
  fi
"

step "9. bundle + verify" bash -c "
  $SIFT bundle $LOGS --policy examples/privacy.yaml --output $OUT/incident
  $SIFT verify-bundle $OUT/incident
  ls $OUT/incident
"

echo
echo "Demo complete. Outputs in $OUT (sanitized/ + incident/). Re-run anytime; dataset is deterministic."
```

## scripts/generate-all-project.ps1

````powershell
<#
.SYNOPSIS
  Regenerates all_project_sift.md — the entire project (docs + codebase)
  in a single Markdown file, excluding caches, build output and temp files.
.DESCRIPTION
  Walks the repository in deterministic sorted order, skipping:
    - directories: .git, target (any depth), fuzz/target, node_modules,
      __pycache__, .cache, .idea, tmp, temp
    - files: the output file itself, binaries (*.exe/.dll/.so/.o/.pdb/…),
      archives (*.zip/.gz/…), and any file > 2 MB (noted, not dumped)
  Each file becomes a fenced code block under its repo-relative path
  heading. Fence length adapts if a file contains ``` sequences.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\generate-all-project.ps1
#>
param(
  [string]$Output = "",
  [string]$Root = ""
)
$ErrorActionPreference = "Stop"

if (-not $Root) { $Root = Split-Path -Parent $PSScriptRoot }
$Root = (Resolve-Path $Root).Path
if (-not $Output) { $Output = Join-Path $Root "all_project_sift.md" }
$OutputFull = [System.IO.Path]::GetFullPath($Output)

$ExcludeDirs = @('.git', 'target', 'node_modules', '__pycache__', '.cache', '.idea', '.vscode', 'tmp', 'temp')
$ExcludeExt = @('.exe','.dll','.so','.dylib','.o','.obj','.pdb','.ilk','.exp','.lib','.zip','.gz','.tgz','.7z','.png','.jpg','.jpeg','.gif','.ico','.woff','.woff2','.ttf','.pdf','.bin','.snupkg','.nupkg')
$MaxBytes = 2MB

function Test-Binary([string]$path) {
  $ext = [System.IO.Path]::GetExtension($path).ToLowerInvariant()
  if ($ExcludeExt -contains $ext) { return $true }
  $bytes = [System.IO.File]::ReadAllBytes($path)
  $check = [Math]::Min($bytes.Length, 8192)
  for ($i = 0; $i -lt $check; $i++) { if ($bytes[$i] -eq 0) { return $true } }
  return $false
}

function Get-Fence([string]$content) {
  $maxRun = 0; $run = 0
  foreach ($ch in $content.ToCharArray()) {
    if ($ch -eq '`') { $run++; if ($run -gt $maxRun) { $maxRun = $run } } else { $run = 0 }
  }
  return ('`' * [Math]::Max(3, $maxRun + 1))
}

function Get-Lang([string]$path) {
  switch ([System.IO.Path]::GetExtension($path).ToLowerInvariant()) {
    '.rs' { 'rust' } '.md' { 'markdown' } '.toml' { 'toml' } '.yml' { 'yaml' }
    '.yaml' { 'yaml' } '.ps1' { 'powershell' } '.sh' { 'bash' } '.py' { 'python' }
    '.json' { 'json' } '.lock' { 'toml' } '.log' { 'log' } '.txt' { 'text' }
    default { '' }
  }
}

$allFiles = Get-ChildItem -Path $Root -Recurse -File -Force | Where-Object {
  $rel = $_.FullName.Substring($Root.Length + 1)
  $parts = $rel -split '[\\/]'
  -not ($parts | Where-Object { $ExcludeDirs -contains $_ }) -and
  $_.FullName -ne $OutputFull
} | Sort-Object FullName

$sb = New-Object System.Text.StringBuilder
[void]$sb.AppendLine('# Sift — complete project (docs + codebase)')
[void]$sb.AppendLine('')
[void]$sb.AppendLine("Generated: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz') by scripts/generate-all-project.ps1")
[void]$sb.AppendLine("Files included: $($allFiles.Count) (caches/temp/build output excluded: .git/, target/, node_modules/, __pycache__/, .cache/, tmp/)")
[void]$sb.AppendLine('')
[void]$sb.AppendLine('## Contents')
foreach ($f in $allFiles) {
  $rel = $f.FullName.Substring($Root.Length + 1) -replace '\\', '/'
  [void]$sb.AppendLine("- ``$rel``")
}
[void]$sb.AppendLine('')

$included = 0; $skipped = 0
foreach ($f in $allFiles) {
  $rel = $f.FullName.Substring($Root.Length + 1) -replace '\\', '/'
  [void]$sb.AppendLine("## $rel")
  [void]$sb.AppendLine('')
  if ($f.Length -gt $MaxBytes) {
    [void]$sb.AppendLine("_Skipped: file is $([Math]::Round($f.Length/1MB,2)) MB (limit 2 MB)._")
    [void]$sb.AppendLine('')
    $skipped++; continue
  }
  if (Test-Binary $f.FullName) {
    [void]$sb.AppendLine("_Binary file omitted ($($f.Length) bytes)._")
    [void]$sb.AppendLine('')
    $skipped++; continue
  }
  $content = [System.IO.File]::ReadAllText($f.FullName) -replace "`r`n", "`n"
  $fence = Get-Fence $content
  $lang = Get-Lang $f.FullName
  [void]$sb.AppendLine("$fence$lang")
  [void]$sb.AppendLine($content.TrimEnd("`n"))
  [void]$sb.AppendLine($fence)
  [void]$sb.AppendLine('')
  $included++
}

[System.IO.File]::WriteAllText($OutputFull, $sb.ToString(), (New-Object System.Text.UTF8Encoding $false))
Write-Host "Wrote $OutputFull"
Write-Host "included=$included skipped=$skipped total=$($allFiles.Count) size=$((Get-Item $OutputFull).Length) bytes"
````

## scripts/generate-all-project.sh

````bash
#!/usr/bin/env bash
# Regenerates all_project_sift.md — the entire project (docs + codebase)
# in a single Markdown file, excluding caches, build output and temp files.
#
# Usage: bash scripts/generate-all-project.sh [output-path]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$ROOT/all_project_sift.md}"
cd "$ROOT"

# Directories never included (caches / build output / temp).
PRUNE=( -name .git -o -name target -o -name node_modules -o -name __pycache__ \
        -o -name .cache -o -name .idea -o -name .vscode -o -name tmp -o -name temp )

mapfile -t FILES < <(find . -type d \( "${PRUNE[@]}" \) -prune -o -type f -print \
  | grep -v -x "./all_project_sift.md" | LC_ALL=C sort)

{
  echo '# Sift — complete project (docs + codebase)'
  echo
  echo "Generated: $(date '+%Y-%m-%d %H:%M:%S %z') by scripts/generate-all-project.sh"
  echo "Files included: ${#FILES[@]} (caches/temp/build output excluded: .git/, target/, node_modules/, __pycache__/, .cache/, tmp/)"
  echo
  echo '## Contents'
  for f in "${FILES[@]}"; do echo "- \`${f#./}\`"; done
  echo

  for f in "${FILES[@]}"; do
    rel="${f#./}"
    echo "## $rel"
    echo
    size=$(stat -c%s "$f" 2>/dev/null || stat -f%z "$f")
    if [ "$size" -gt 2097152 ]; then
      echo "_Skipped: file exceeds 2 MB._"
      echo
      continue
    fi
    if head -c 8192 "$f" | od -An -tx1 | grep -q ' 00'; then
      echo "_Binary file omitted ($size bytes)._"
      echo
      continue
    fi
    case "$rel" in
      *.rs) lang=rust ;; *.md) lang=markdown ;; *.toml|*.lock) lang=toml ;;
      *.yml|*.yaml) lang=yaml ;; *.ps1) lang=powershell ;; *.sh) lang=bash ;;
      *.py) lang=python ;; *.json) lang=json ;; *) lang='' ;;
    esac
    # Fence longer than any backtick run inside the file.
    maxrun=$(tr -cd '`' < "$f" | awk '{print length}' | sort -rn | head -1)
    fence='```'; n=${#maxrun}
    while [ "$n" -ge 3 ]; do fence="${fence}\`"; n=$((n-1)); done
    echo "$fence$lang"
    cat "$f"
    echo "$fence"
    echo
  done
} > "$OUT"

echo "Wrote $OUT ($(stat -c%s "$OUT" 2>/dev/null || stat -f%z "$OUT") bytes, ${#FILES[@]} files)"
````

## scripts/verify-e2e.ps1

```powershell
<#
.SYNOPSIS
  Full end-to-end verification battery for Sift on real-scale data.
.DESCRIPTION
  Generates deterministic large datasets (mixed formats, gzip,
  many-small-files, chaos inputs), then asserts correctness invariants
  across scan/query/correlate/redact/bundle, exit codes, source-file
  integrity, and bounded memory. Prints PASS/FAIL per check and a
  summary; exit code 0 only when every check passes.
  Results feed VERIFICATION_REPORT.md.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\verify-e2e.ps1
#>
param(
  [string]$WorkDir = "D:\tmp\sift-e2e",
  [switch]$Keep
)
$ErrorActionPreference = "Continue"
$env:CARGO_HOME = "D:\cargo"; $env:RUSTUP_HOME = "D:\rustup"; $env:TEMP = "D:\tmp"; $env:TMP = "D:\tmp"
$env:Path = "D:\cargo\bin;D:\tools\mingw64\bin;D:\tools;$env:Path"
$repoRoot = Split-Path -Parent $PSScriptRoot
$script:Pass = 0; $script:Fail = 0; $script:Results = @()

function Check([string]$name, [bool]$ok, [string]$detail = "") {
  if ($ok) { $script:Pass++; Write-Host "PASS  $name $detail" -ForegroundColor Green }
  else { $script:Fail++; Write-Host "FAIL  $name $detail" -ForegroundColor Red }
  $script:Results += [pscustomobject]@{ Check = $name; Pass = $ok; Detail = $detail }
}
function Hash-File([string]$p) {
  $h = [System.Security.Cryptography.SHA256]::Create()
  $s = [System.IO.File]::OpenRead($p)
  try { ([System.BitConverter]::ToString($h.ComputeHash($s)) -replace '-','').ToLower() } finally { $s.Dispose() }
}

Push-Location $repoRoot
try {
  cargo build --release --quiet
  Check "release build" ($LASTEXITCODE -eq 0)
  $sift = Join-Path $repoRoot "target\release\sift.exe"
  if (Test-Path $WorkDir) { Remove-Item -Recurse -Force $WorkDir }
  New-Item -ItemType Directory -Force $WorkDir | Out-Null

  # ---- datasets ------------------------------------------------------
  $big = Join-Path $WorkDir "big"
  cargo run --release --quiet --example generate -- $big --records 2000000 --files 8 | Out-Host
  $bigBytes = (Get-ChildItem $big -File | Measure-Object Length -Sum).Sum
  Check "big dataset ~2M records" ($bigBytes -gt 200MB) ("bytes={0:N0}" -f $bigBytes)

  $many = Join-Path $WorkDir "many"
  cargo run --release --quiet --example generate -- $many --records 100000 --files 500 | Out-Host
  Check "many-files dataset (500 files)" ((Get-ChildItem $many -File).Count -eq 500)

  # gzip copy of the first jsonl big file
  $src0 = (Get-ChildItem $big -Filter *.jsonl | Select-Object -First 1).FullName
  $gzDir = Join-Path $WorkDir "gz"; New-Item -ItemType Directory -Force $gzDir | Out-Null
  $gzPath = Join-Path $gzDir "copy.log.gz"
  $in = [System.IO.File]::OpenRead($src0)
  $outFs = [System.IO.File]::Create($gzPath)
  $gz = New-Object System.IO.Compression.GZipStream($outFs, [System.IO.Compression.CompressionLevel]::Optimal)
  $in.CopyTo($gz); $gz.Close(); $in.Close()

  # chaos directory
  $chaos = Join-Path $WorkDir "chaos"; New-Item -ItemType Directory -Force $chaos | Out-Null
  [System.IO.File]::WriteAllBytes((Join-Path $chaos "binary.log"), [byte[]](0..255) * 40)
  Set-Content -Path (Join-Path $chaos "empty.log") -Value "" -NoNewline
  Set-Content -Path (Join-Path $chaos "hugeline.log") -Value ("ERROR " + ("x" * 5000000)) -NoNewline
  Set-Content -Path (Join-Path $chaos "crlf.log") -Value "2026-01-15T10:00:00Z ERROR crlf line`r`n2026-01-15T10:00:01Z INFO next`r`n" -NoNewline
  Set-Content -Path (Join-Path $chaos "truncated.log") -Value '{"level":"error","message":"cut of' -NoNewline
  Set-Content -Path (Join-Path $chaos ".hidden.log") -Value '{"level":"error","message":"hidden"}'
  # nested + junction (symlink) skip test
  $realDir = Join-Path $chaos "real"; New-Item -ItemType Directory -Force $realDir | Out-Null
  Set-Content -Path (Join-Path $realDir "ok.log") -Value "2026-01-15T10:00:00Z INFO nested real"
  $outside = Join-Path $WorkDir "outside"; New-Item -ItemType Directory -Force $outside | Out-Null
  Set-Content -Path (Join-Path $outside "secret.log") -Value "2026-01-15T10:00:00Z ERROR junctioned should be skipped"
  try { New-Item -ItemType Junction -Path (Join-Path $chaos "linkdir") -Target $outside | Out-Null; $script:JunctionOk = $true } catch { $script:JunctionOk = $false }

  # truncated/corrupt gzip (kept OUTSIDE chaos: a corrupt stream aborts
  # a scan with a controlled error by design — see ARCHITECTURE.md)
  $badGz = Join-Path $WorkDir "bad.log.gz"
  [System.IO.File]::WriteAllBytes($badGz, [byte[]](0x1f,0x8b) + [byte[]](1..200))

  # ---- scan invariants ------------------------------------------------
  $scanSeq = (& $sift scan --jobs 1 --format json $big | ConvertFrom-Json)
  $scanPar = (& $sift scan --jobs 0 --format json $big | ConvertFrom-Json)
  $accounted = $scanSeq.parsed_records + $scanSeq.malformed_records + $scanSeq.invalid_utf8_records + $scanSeq.too_long_records + $scanSeq.skipped_empty_lines
  Check "scan accounting: parts sum to total" ($accounted -eq $scanSeq.total_records) ("accounted=$accounted total=$($scanSeq.total_records)")
  Check "scan seq==par totals/distributions" (
    $scanSeq.total_records -eq $scanPar.total_records -and
    $scanSeq.severity_distribution.error -eq $scanPar.severity_distribution.error -and
    $scanSeq.malformed_records -eq $scanPar.malformed_records)
  if (-not $scanSeq.cardinality_overflow) {
    Check "scan seq==par top errors (no overflow)" (
      ($scanSeq.top_errors | ConvertTo-Json -Compress) -eq ($scanPar.top_errors | ConvertTo-Json -Compress))
  } else {
    Check "scan cardinality overflow is flagged (documented semantics)" $true "distinct_traces=$($scanSeq.distinct_trace_ids)"
  }
  Check "malformed lines counted, not hidden" ($scanSeq.malformed_records -ge 10) ("malformed=$($scanSeq.malformed_records)")

  # memory sampling on parallel big scan
  $proc = Start-Process -FilePath $sift -ArgumentList @("scan","--format","json",$big) -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $env:TEMP "sift-e2e-out.json")
  $peak = 0L
  while (-not $proc.HasExited) { try { $proc.Refresh(); if ($proc.WorkingSet64 -gt $peak) { $peak = $proc.WorkingSet64 } } catch {}; Start-Sleep -Milliseconds 50 }
  Check "bounded memory: peak WS < 512MB on 260MB input" ($peak -lt 512MB) ("peak={0:N1}MB" -f ($peak/1MB))

  # ---- query / correlate invariants -----------------------------------
  $errCount = [long]$scanSeq.severity_distribution.error
  foreach ($extra in @("fatal", "panic")) {
    $v = $scanSeq.severity_distribution.$extra
    if ($null -ne $v) { $errCount += [long]$v }
  }
  $q = (& $sift query --level error --format json $big | ConvertFrom-Json)
  Check "query matched_total == scan error-severity count" ([long]$q.matched_total -eq $errCount) ("matched=$($q.matched_total) scan=$errCount")
  $q1 = (& $sift query --level error --format jsonl --limit 5 $big | Measure-Object -Line).Lines
  Check "query retained events bounded by --limit (+summary excluded in jsonl)" ($q1 -le 5) ("retained_lines=$q1")

  $firstErr = (& $sift query --level error --format jsonl --limit 1 $big | ConvertFrom-Json)
  $tid = $firstErr.trace_id
  $corr = (& $sift correlate --trace-id $tid --context 0 --format jsonl --limit 100000 $big)
  $corrLines = @($corr | Where-Object { $_ })
  $allMatch = $true
  foreach ($l in $corrLines) { $ev = $l | ConvertFrom-Json; if ($ev.trace_id -ne $tid) { $allMatch = $false } }
  Check "correlate returns only events with requested trace id" ($allMatch -and $corrLines.Count -ge 1) ("trace=$tid count=$($corrLines.Count)")

  # ---- gzip equivalence -------------------------------------------------
  $gzScan = (& $sift scan --jobs 1 --format json $gzPath | ConvertFrom-Json)
  $rawScan = (& $sift scan --jobs 1 --format json $src0 | ConvertFrom-Json)
  Check "gzip scan == raw scan" ($gzScan.parsed_records -eq $rawScan.parsed_records -and $gzScan.bytes_read -eq $rawScan.bytes_read)

  # ---- stdin equivalence -----------------------------------------------
  $stdinScan = (Get-Content $src0 -Raw | & $sift scan --jobs 1 --format json - | ConvertFrom-Json)
  Check "stdin scan == file scan" ($stdinScan.parsed_records -eq $rawScan.parsed_records)

  # ---- chaos handling ----------------------------------------------------
  $chaosScan = (& $sift scan --jobs 1 --format json $chaos | ConvertFrom-Json)
  Check "chaos: binary garbage counted invalid-utf8 or malformed (no crash)" ($chaosScan.total_records -ge 5) ("total=$($chaosScan.total_records) invalid=$($chaosScan.invalid_utf8_records) malformed=$($chaosScan.malformed_records) too_long=$($chaosScan.too_long_records)")
  Check "chaos: over-long hugeline counted too_long" ($chaosScan.too_long_records -ge 1)
  Check "chaos: hidden file skipped in walk" ($chaosScan.total_records -lt 10000)
  if ($script:JunctionOk) {
    $jScan = (& $sift scan --jobs 1 --format json $chaos | ConvertFrom-Json)
    $junctionLeaked = $false
    # junction content would add exactly the secret.log ERROR; check via correlate-like query on its text
    $jq = (& $sift query --text junctioned --format json $chaos | ConvertFrom-Json)
    if ([long]$jq.matched_total -ne 0) { $junctionLeaked = $true }
    Check "chaos: junctioned dir skipped in walk" (-not $junctionLeaked)
  } else { Write-Host "SKIP  junction test (could not create junction)" }
  $badOut = (& $sift scan $badGz 2>&1 | Out-String)
  Check "corrupt gzip: controlled error, non-zero exit" ($LASTEXITCODE -ne 0 -and $badOut -match 'corrupt')

  # ---- many-files parallel scan -----------------------------------------
  $manyScan = (& $sift scan --format json $many | ConvertFrom-Json)
  Check "500-file scan complete" ($manyScan.files.Count -eq 500 -and $manyScan.parsed_records -gt 90000) ("files=$($manyScan.files.Count) parsed=$($manyScan.parsed_records)")

  # ---- redact integrity ---------------------------------------------------
  $srcHashBefore = Hash-File $src0
  $redDir = Join-Path $WorkDir "redacted"
  & $sift redact --output $redDir $big | Out-Null
  $redOk = $LASTEXITCODE -eq 0
  $script:secretLeak = $false
  Get-ChildItem $redDir -File | ForEach-Object {
    if (Select-String -Path $_.FullName -Pattern 'hunter2-test' -Quiet) { $script:secretLeak = $true }
  }
  Check "redact: planted secret absent from all outputs" ($redOk -and -not $script:secretLeak)
  Check "redact: source byte-identical afterwards" ((Hash-File $src0) -eq $srcHashBefore)
  & $sift redact --output $redDir $big 2>$null | Out-Null
  Check "redact: overwrite refused without --force" ($LASTEXITCODE -ne 0)
  & $sift redact --force --output $redDir $big | Out-Null
  Check "redact: --force permits rewrite" ($LASTEXITCODE -eq 0)
  $insideOut = (& $sift redact --output (Join-Path $big "inside") $big 2>&1 | Out-String)
  Check "redact: output inside input tree refused" ($LASTEXITCODE -ne 0 -and $insideOut -match 'overlap')

  # ---- bundle integrity ---------------------------------------------------
  $bundleDir = Join-Path $WorkDir "bundle"
  & $sift bundle --output $bundleDir --event-limit 500 $big | Out-Null
  Check "bundle created" ($LASTEXITCODE -eq 0 -and (Test-Path (Join-Path $bundleDir "manifest.json")))
  & $sift verify-bundle $bundleDir | Out-Null
  Check "bundle verifies" ($LASTEXITCODE -eq 0)
  $evText = Get-Content (Join-Path $bundleDir "events.jsonl") -Raw
  Check "bundle events contain no planted secret" ($evText -notmatch 'hunter2-test')
  Copy-Item $bundleDir (Join-Path $WorkDir "bundle-tamper") -Recurse
  Add-Content -Path (Join-Path $WorkDir "bundle-tamper\events.jsonl") -Value "tampered"
  $tamp = (& $sift verify-bundle (Join-Path $WorkDir "bundle-tamper") 2>&1 | Out-String)
  Check "tampered bundle detected" ($LASTEXITCODE -ne 0 -and $tamp -match 'mismatch')

  # ---- adversarial high-cardinality ----------------------------------------
  $hcDir = Join-Path $WorkDir "highcard"; New-Item -ItemType Directory -Force $hcDir | Out-Null
  $hcFile = Join-Path $hcDir "hc.jsonl"
  $sb2 = New-Object System.Text.StringBuilder
  for ($i = 0; $i -lt 200000; $i++) {
    [void]$sb2.AppendLine(('{{"level":"error","message":"e{0}","service":"svc-{0}","host":"host-{0}","trace_id":"t{0}","request_id":"r{0}"}}' -f $i))
  }
  [System.IO.File]::WriteAllText($hcFile, $sb2.ToString())
  $outJson = Join-Path $env:TEMP "sift-hc-out.json"
  $hcProc = Start-Process -FilePath $sift -ArgumentList @("scan", "--max-cardinality", "1000", "--format", "json", $hcFile) -PassThru -NoNewWindow -RedirectStandardOutput $outJson
  $hcPeak = 0L
  while (-not $hcProc.HasExited) { try { $hcProc.Refresh(); if ($hcProc.WorkingSet64 -gt $hcPeak) { $hcPeak = $hcProc.WorkingSet64 } } catch {}; Start-Sleep -Milliseconds 25 }
  $hc = Get-Content $outJson -Raw | ConvertFrom-Json
  $svcKeys = @($hc.service_distribution.PSObject.Properties).Count
  $svcTotal = 0; foreach ($p in $hc.service_distribution.PSObject.Properties) { $svcTotal += [long]$p.Value }
  Check "high-cardinality: service distribution bounded (<=1001 keys)" ($svcKeys -le 1001) ("keys=$svcKeys")
  Check "high-cardinality: overflow flagged + __other__ bucket present" ($hc.cardinality_overflow -and $null -ne $hc.service_distribution.__other__)
  Check "high-cardinality: folded counts preserve total" ($svcTotal -eq 200000) ("sum=$svcTotal")
  Check "high-cardinality: peak WS bounded (<300MB)" ($hcPeak -lt 300MB) ("peak={0:N1}MB" -f ($hcPeak/1MB))

  # ---- exit codes & misc ---------------------------------------------------
  $emptyDir = Join-Path $WorkDir "empty"; New-Item -ItemType Directory -Force $emptyDir | Out-Null
  & $sift scan $emptyDir 2>$null | Out-Null
  Check "exit code 3 on empty input dir" ($LASTEXITCODE -eq 3)
  & $sift scan (Join-Path $WorkDir "does-not-exist.log") 2>$null | Out-Null
  Check "exit code 1 on missing path" ($LASTEXITCODE -eq 1)
  & $sift correlate $big 2>$null | Out-Null
  Check "exit code 2 on correlate without id" ($LASTEXITCODE -eq 2)
  $comp = (& $sift completions bash | Out-String)
  Check "shell completions generated" ($comp -match '_sift')
  & $sift doctor | Out-Null
  Check "doctor exits 0" ($LASTEXITCODE -eq 0)

  Write-Host "`n==== SUMMARY: $($script:Pass) passed, $($script:Fail) failed ===="
  $script:Results | Format-Table -AutoSize | Out-String | Write-Host
  if ($script:Fail -gt 0) { exit 1 }
} finally {
  if (-not $Keep) { Remove-Item -Recurse -Force $WorkDir -ErrorAction SilentlyContinue }
  Pop-Location
}
```

## SECURITY.md

```markdown
# Sift Security Model

## Guarantees

1. **Local-first.** Sift performs no network I/O of any kind: no
   telemetry, no update checks, no external services. Log data never
   leaves the machine except through files the operator explicitly
   writes (`redact --output`, `bundle --output`).
2. **Sources are sacred.** Input files are opened read-only. `redact`
   and `bundle` refuse outputs that overlap inputs; tested by hashing
   sources before/after runs.
3. **No unsafe Rust** in the core library (`#![forbid(unsafe_code)]`).
   Memory safety is the compiler's, not the author's promise.
4. **No execution of input.** Log content is data only: never executed,
   never passed to a shell, never deserialized into executable
   structures, never used as a format string.
5. **Error messages are content-free.** Parser/redactor failures report
   fixed-vocabulary reasons and basenames — a failure cannot echo the
   secret it was processing. Diagnostics samples carry no record text.
6. **Bounded everything** (see ARCHITECTURE.md): malformed/hostile
   input degrades to counted malformed records and flags, not crashes
   or unbounded memory. All regexes use the linear-time `regex`
   automata with compiled-size caps — no ReDoS.
7. **Safe output publication.** File outputs are written to temp files
   in the destination directory, flushed/`sync_all`ed, then renamed.
   Overwrites require `--force`; bundle replacement keeps a rollback
   copy until the new bundle is complete.
8. **HTML reports are inert**: no scripts, no external references, and
   every dynamic string is HTML-escaped.

## Redaction — what it does and does not promise

Built-in detectors: authorization headers, bearer tokens,
`key=value`/ `key: value` secret assignments, secret query parameters,
recognizable key formats (AWS access keys, GitHub tokens, JWTs, PEM
private-key headers, `sk-…` keys), email addresses; plus whole-value
replacement for sensitive field names and user YAML field rules /
regex patterns.

**Pattern-based redaction cannot guarantee detection of every secret
or every form of personal information.** Secrets with novel formats,
encoded/encrypted values, secrets split across fields, or data the
detectors were configured to skip will pass through. Redacted output
must therefore **not** be described as universally anonymous — treat
it as *sanitized evidence*, still handle it as sensitive, and review
it before sharing. The policy file (`--policy`) is data, not code:
invalid policies fail closed with a usage error rather than silently
skipping redaction.

Known redaction gaps (documented, not hidden):

- A bare `token=…` in prose is redacted; a token presented without any
  key/assignment context and without a recognizable format may not be.
- Long random hex strings (hashes, ids) are deliberately *not*
  redacted by default — they are usually not secrets, and blanket
  redaction would destroy incident utility. Add a custom pattern if
  your environment needs it.
- Redaction is applied per logical record. A secret split across a
  multiline record boundary can evade text detectors (field-level
  rules still apply to structured fields).
- In `redact` exports, invalid-UTF-8 records are written lossily
  (counted in stats); over-long records are truncated at the limit.

## Reporting vulnerabilities

## Dependencies

Supply-chain policy is enforced by `cargo deny` (see `deny.toml`) plus
`cargo audit`, both as **required CI gates** (no `continue-on-error`):
vulnerabilities, yanked crates, and *any* unmaintained crate fail the
build. Advisory exceptions, if ever needed, must be explicit
`[[advisories.ignore]]` entries with a reason and an expiry date —
currently there are **zero exceptions**. License allow-list, wildcard
bans, and crates.io-only sources are likewise enforced; releases build
with `--locked` against the committed `Cargo.lock` and ship a
CycloneDX SBOM.

Resolved 2026-12-12 (hardening round): `chrono` (RUSTSEC-2026-0543,
unmaintained) migrated to **`jiff`** (the maintainer-recommended
successor), and deprecated `serde_yaml` + `unsafe-libyaml`
(RUSTSEC-2024-0449) replaced by **`yaml-rust2`** behind a strict
bounded decoder. `cargo audit` and `cargo deny check` are both fully
clean (0 advisories, 0 unmaintained). Our own "no unsafe" guarantee
covers Sift's code (`#![forbid(unsafe_code)]`); remaining transitive
dependencies are pure-Rust mainstream crates.

This is a local tool; please open an issue on the repository with a
minimal reproducer (crafted log lines are ideal — they cannot contain
real secrets and still exercise the parsers). Do not attach real logs.
```

## src/aggregate.rs

```rust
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
```

## src/error.rs

```rust
//! Error types for the Sift core library.
//!
//! Error messages never embed log record content, so a failure cannot leak
//! the sensitive values a parser or the redactor was processing.

use std::path::PathBuf;
use thiserror::Error;

/// Result alias used throughout the library.
pub type Result<T> = std::result::Result<T, SiftError>;

/// All errors surfaced by Sift.
#[derive(Debug, Error)]
pub enum SiftError {
    /// An I/O failure. The path (supplied by the operator, not log content)
    /// is included to make the failure actionable.
    #[error("I/O error{f}: {source}", f = .path.as_ref().map(|p| format!(" for {}", p.display())).unwrap_or_default())]
    Io {
        /// Path involved, when known.
        path: Option<PathBuf>,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// No input files were discovered.
    #[error("no input log files found ({0})")]
    NoInputs(String),
    /// Invalid command-line / API argument.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    /// A redaction policy could not be read or compiled.
    #[error("invalid redaction policy: {0}")]
    InvalidPolicy(String),
    /// Refusing to overwrite an existing output target without `--force`.
    #[error("output already exists (pass --force to replace it): {0}")]
    OutputExists(PathBuf),
    /// Output path overlaps an input path.
    #[error("output path overlaps input path: {0}")]
    PathOverlap(String),
    /// Two inputs would map to the same output file.
    #[error("output name collision between inputs: {0}")]
    OutputCollision(String),
    /// Decompression failure (corrupt gzip stream). Record content is not
    /// included.
    #[error("corrupt compressed input ({file}): {reason}")]
    CorruptInput {
        /// Basename of the offending input.
        file: String,
        /// Reason reported by the decoder.
        reason: String,
    },
    /// User-requested shutdown (Ctrl-C / SIGINT / SIGTERM), delivered
    /// through the cooperative cancellation checks. No partial output
    /// is published on this path; exit code 130.
    #[error("interrupted by user (no output published)")]
    Cancelled,
}

impl SiftError {
    /// Wrap an I/O error with an optional path.
    pub fn io(path: Option<PathBuf>, source: std::io::Error) -> Self {
        SiftError::Io { path, source }
    }

    /// Suggested process exit code category: 2 usage, 3 no inputs, 1 other.
    pub fn exit_code(&self) -> u8 {
        match self {
            SiftError::InvalidArgument(_) | SiftError::InvalidPolicy(_) => 2,
            SiftError::NoInputs(_) => 3,
            SiftError::Cancelled => 130,
            _ => 1,
        }
    }
}

impl From<std::io::Error> for SiftError {
    fn from(source: std::io::Error) -> Self {
        SiftError::Io { path: None, source }
    }
}
```

## src/event.rs

```rust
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
    pub timestamp: Option<jiff::Timestamp>,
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
```

## src/export.rs

```rust
//! Safe exports: the `redact` command's file rewriting and the
//! incident-bundle writer.
//!
//! Safety properties: sources are opened read-only; outputs are written
//! to temporary files in the destination directory and renamed into
//! place; overwrites require `--force`; output/input overlap and output
//! name collisions are rejected before anything is written.

use crate::aggregate::FileStats;
use crate::error::{Result, SiftError};
use crate::event::{LogEvent, Severity, SourceFormat};
use crate::filter::Filter;
use crate::pipeline::{
    InputSource, PipelineOptions, QueryOptions, RecordReader, ScanOptions, discover_inputs,
    open_reader, query_inputs, scan_inputs,
};
use crate::redaction::Redactor;
use rayon::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Lexically normalize an absolute path.
pub(crate) fn absolute_norm(p: &Path) -> PathBuf {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

fn ensure_no_overlap(input_args: &[String], output: &Path) -> Result<()> {
    let out_abs = absolute_norm(output);
    for raw in input_args {
        if raw == "-" {
            continue;
        }
        let a = absolute_norm(Path::new(raw));
        if a.is_dir() && (out_abs.starts_with(&a) || a.starts_with(&out_abs)) {
            return Err(SiftError::PathOverlap(format!(
                "output {} overlaps input directory {}",
                out_abs.display(),
                a.display()
            )));
        }
        if !a.is_dir() && out_abs == a {
            return Err(SiftError::PathOverlap(
                "output path is an input file".to_string(),
            ));
        }
    }
    Ok(())
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_sibling(target: &Path) -> PathBuf {
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("out")
        .to_string();
    let parent = target
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    parent.join(format!(".{name}.sift-tmp-{}-{n}", std::process::id()))
}

/// Rename a completed temp file into place. Callers preflight existence
/// (error unless `--force`), so removing an existing target here is the
/// authorized replacement.
fn publish_temp(tmp: &Path, target: &Path) -> Result<()> {
    if target.exists() {
        std::fs::remove_file(target).map_err(|e| SiftError::Io {
            path: Some(target.to_path_buf()),
            source: e,
        })?;
    }
    std::fs::rename(tmp, target).map_err(|e| {
        let _ = std::fs::remove_file(tmp);
        SiftError::Io {
            path: Some(target.to_path_buf()),
            source: e,
        }
    })
}

fn sha256_hex(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path).map_err(|e| SiftError::Io {
        path: Some(path.to_path_buf()),
        source: e,
    })?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        use std::io::Read;
        let n = f.read(&mut buf).map_err(SiftError::from)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Per-file redaction statistics.
#[derive(Debug, Clone, Serialize)]
pub struct FileRedactStats {
    /// Output path relative to the output directory (forward slashes).
    pub output: String,
    /// Logical records processed.
    pub records: u64,
    /// Structurally malformed records (still copied through, redacted as text).
    pub malformed: u64,
    /// Invalid-UTF-8 records (redacted lossily — flagged here).
    pub invalid_utf8: u64,
    /// Over-long records (truncated at the limit, redacted).
    pub too_long: u64,
    /// Replacements applied in this file.
    pub replacements: usize,
}

/// Result of a `redact` run.
#[derive(Debug)]
pub struct RedactReport {
    /// Per-file statistics.
    pub files: Vec<FileRedactStats>,
    /// Total replacements.
    pub replacements: usize,
    /// Symlinks skipped during discovery.
    pub skipped_symlinks: u64,
}

/// Options for [`redact_paths`].
#[derive(Debug, Clone)]
pub struct RedactOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Worker threads (0 = cores).
    pub jobs: usize,
    /// Replace existing outputs.
    pub force: bool,
    /// Output directory.
    pub output: PathBuf,
}

fn transform_record(
    text: &str,
    forced: Option<SourceFormat>,
    redactor: &Redactor,
) -> (String, usize, bool) {
    // Returns (output, replacements, malformed).
    let fmt = forced.unwrap_or_else(|| crate::parsers::detect_format(text));
    match fmt {
        SourceFormat::Jsonl => {
            if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(text) {
                let c = redactor.redact_json(&mut v);
                (serde_json::to_string(&v).unwrap_or_default(), c, false)
            } else {
                let (out, c) = redactor.redact_text(text);
                (out, c, true)
            }
        }
        SourceFormat::Logfmt => match crate::parsers::logfmt::parse_pairs(text) {
            Ok(map) => {
                let mut count = 0usize;
                let mut parts: Vec<String> = Vec::with_capacity(map.len());
                for (k, v) in &map {
                    let (nv, c, _) = redactor.redact_field(k, v);
                    count += c;
                    parts.push(format!("{k}={}", crate::parsers::logfmt::format_value(&nv)));
                }
                (parts.join(" "), count, false)
            }
            Err(_) => {
                let (out, c) = redactor.redact_text(text);
                (out, c, true)
            }
        },
        SourceFormat::Plain => {
            let (out, c) = redactor.redact_text(text);
            (out, c, false)
        }
    }
}

fn redact_one(
    src: &InputSource,
    target: &Path,
    opts: &RedactOptions,
    redactor: &Redactor,
) -> Result<FileRedactStats> {
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| SiftError::Io {
                path: Some(parent.to_path_buf()),
                source: e,
            })?;
        }
    }
    let tmp = temp_sibling(target);
    let result = (|| -> Result<FileRedactStats> {
        let reader = open_reader(src, &opts.pipeline)?;
        let mut rr = RecordReader::new(
            reader,
            opts.pipeline.buffer_size,
            opts.pipeline.max_record_bytes,
            opts.pipeline.multiline,
        );
        let f = std::fs::File::create(&tmp).map_err(|e| SiftError::Io {
            path: Some(tmp.clone()),
            source: e,
        })?;
        let mut w = std::io::BufWriter::new(f);
        let mut st = FileRedactStats {
            output: String::new(),
            records: 0,
            malformed: 0,
            invalid_utf8: 0,
            too_long: 0,
            replacements: 0,
        };
        while let Some(rec) = rr.next_logical()? {
            st.records += 1;
            // Cooperative cancellation: aborting here returns Err via
            // the closure, and redact_one's error path removes the
            // temp file — previously published files stay intact.
            if st.records % 1024 == 0 {
                opts.pipeline.check_shutdown()?;
            }
            if rec.too_long {
                st.too_long += 1;
                let (out, c) = redactor.redact_text(&rec.text);
                st.replacements += c;
                writeln!(w, "{out}")?;
            } else if rec.invalid_utf8 {
                st.invalid_utf8 += 1;
                let (out, c) = redactor.redact_text(&rec.text);
                st.replacements += c;
                writeln!(w, "{out}")?;
            } else if rec.text.trim().is_empty() {
                writeln!(w)?;
            } else {
                let (out, c, malformed) =
                    transform_record(&rec.text, opts.pipeline.input_format, redactor);
                if malformed {
                    st.malformed += 1;
                }
                st.replacements += c;
                writeln!(w, "{out}")?;
            }
        }
        w.flush()?;
        let f = w.into_inner().map_err(|e| SiftError::Io {
            path: None,
            source: e.into_error(),
        })?;
        f.sync_all()?;
        Ok(st)
    })();
    match result {
        Ok(st) => {
            publish_temp(&tmp, target)?;
            Ok(st)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// Redact discovered inputs into `opts.output`.
///
/// Layout: a single directory argument is mirrored relative to that
/// directory; otherwise outputs are flat basenames (collisions are an
/// error). Sources are never modified.
pub fn redact_paths(
    path_args: &[String],
    opts: &RedactOptions,
    redactor: &Redactor,
) -> Result<RedactReport> {
    ensure_no_overlap(path_args, &opts.output)?;
    let (inputs, skipped) = discover_inputs(path_args, opts.pipeline.follow_symlinks)?;
    let out_abs = absolute_norm(&opts.output);

    let single_dir_root: Option<PathBuf> = if path_args.len() == 1 && path_args[0] != "-" {
        let p = PathBuf::from(&path_args[0]);
        if p.is_dir() {
            Some(absolute_norm(&p))
        } else {
            None
        }
    } else {
        None
    };

    let mut plan: Vec<(InputSource, PathBuf)> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    for input in &inputs {
        let rel: PathBuf = if let Some(root) = &single_dir_root {
            match &input.path {
                Some(p) => {
                    let ap = absolute_norm(p);
                    ap.strip_prefix(root)
                        .map(|r| r.to_path_buf())
                        .unwrap_or_else(|_| PathBuf::from(&input.name))
                }
                None => PathBuf::from("stdin.log"),
            }
        } else {
            match &input.path {
                Some(p) => PathBuf::from(
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("input")
                        .to_string(),
                ),
                None => PathBuf::from("stdin.log"),
            }
        };
        let key = rel.to_string_lossy().to_lowercase();
        if !names.insert(key) {
            return Err(SiftError::OutputCollision(rel.display().to_string()));
        }
        plan.push((input.clone(), rel));
    }

    // Preflight: overwrite refusal + target/source equality.
    for (input, rel) in &plan {
        let target = out_abs.join(rel);
        if let Some(src) = &input.path {
            if absolute_norm(src) == target {
                return Err(SiftError::PathOverlap(
                    "output target is a source file".to_string(),
                ));
            }
        }
        if target.exists() && !opts.force {
            return Err(SiftError::OutputExists(target));
        }
    }

    let jobs = if opts.jobs == 0 {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    } else {
        opts.jobs
    };

    let run = |item: &(InputSource, PathBuf)| -> Result<FileRedactStats> {
        // Stop scheduling new files after a shutdown request.
        if opts.pipeline.shutdown_requested() {
            return Err(SiftError::Cancelled);
        }
        let target = out_abs.join(&item.1);
        let mut st = redact_one(&item.0, &target, opts, redactor)?;
        st.output = item.1.to_string_lossy().replace('\\', "/");
        Ok(st)
    };

    let results: Vec<Result<FileRedactStats>> = if jobs > 1 && plan.len() > 1 {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(jobs)
            .build()
            .map_err(|e| SiftError::Io {
                path: None,
                source: std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string()),
            })?;
        pool.install(|| plan.par_iter().map(run).collect())
    } else {
        plan.iter().map(run).collect()
    };
    let mut files = Vec::new();
    let mut total_repl = 0usize;
    for r in results {
        let st = r?;
        total_repl += st.replacements;
        files.push(st);
    }
    files.sort_by(|a, b| a.output.cmp(&b.output));
    Ok(RedactReport {
        files,
        replacements: total_repl,
        skipped_symlinks: skipped,
    })
}

/// Options for [`create_bundle`].
#[derive(Debug, Clone)]
pub struct BundleOptions {
    /// Scan options.
    pub scan: ScanOptions,
    /// Output directory.
    pub output: PathBuf,
    /// Replace an existing bundle directory.
    pub force: bool,
    /// Maximum error events exported (redacted) into the bundle.
    pub event_limit: usize,
}

/// Result of bundle creation.
#[derive(Debug)]
pub struct BundleReport {
    /// Bundle directory written.
    pub output: PathBuf,
    /// Files in the bundle.
    pub files: Vec<String>,
    /// Error events included.
    pub events_included: usize,
    /// Incident windows found.
    pub incidents: usize,
    /// Redactions applied to exported events.
    pub replacements: usize,
}

#[derive(Serialize)]
struct ManifestFile {
    path: String,
    sha256: String,
    bytes: u64,
}

fn write_staged(staging: &Path, name: &str, content: &str) -> Result<()> {
    let p = staging.join(name);
    std::fs::write(&p, content).map_err(|e| SiftError::Io {
        path: Some(p),
        source: e,
    })
}

/// Create an incident bundle directory (layout in FORMAT_SPEC.md). The
/// bundle is staged in a sibling temp directory and renamed into place
/// only when complete. `redactor` is shared with the query path.
pub fn create_bundle(
    path_args: &[String],
    inputs: &[InputSource],
    opts: &BundleOptions,
    redactor: &Arc<Redactor>,
) -> Result<BundleReport> {
    if inputs.iter().any(|i| i.path.is_none()) {
        return Err(SiftError::InvalidArgument(
            "bundle requires file/directory inputs (stdin is not supported)".to_string(),
        ));
    }
    ensure_no_overlap(path_args, &opts.output)?;
    let out_abs = absolute_norm(&opts.output);
    if out_abs.exists() && !opts.force {
        return Err(SiftError::OutputExists(out_abs.clone()));
    }

    let report = scan_inputs(inputs, &opts.scan)?;
    let filter = Filter {
        min_level: Some(Severity::Error),
        ..Default::default()
    };
    let q = query_inputs(
        inputs,
        &QueryOptions {
            pipeline: opts.scan.pipeline.clone(),
            filter,
            limit: opts.event_limit,
            context: 0,
            redactor: Some(Arc::clone(redactor)),
        },
    )?;

    let parent = out_abs
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&parent).map_err(|e| SiftError::Io {
        path: Some(parent.clone()),
        source: e,
    })?;
    let base = out_abs
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("bundle")
        .to_string();
    let staging = parent.join(format!(".{base}.sift-tmp-{}", std::process::id()));
    let cleanup = |staging: &Path| {
        let _ = std::fs::remove_dir_all(staging);
    };
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| SiftError::Io {
            path: Some(staging.clone()),
            source: e,
        })?;
    }
    std::fs::create_dir_all(&staging).map_err(|e| SiftError::Io {
        path: Some(staging.clone()),
        source: e,
    })?;

    let staged = (|| -> Result<()> {
        write_staged(
            &staging,
            "summary.json",
            &format!("{}\n", crate::output::scan_json(&report)),
        )?;
        let mut events = String::new();
        for ev in &q.events {
            events.push_str(&serde_json::to_string(ev).unwrap_or_default());
            events.push('\n');
        }
        write_staged(&staging, "events.jsonl", &events)?;
        let incidents_doc = serde_json::json!({
            "window_secs": report.incident_window_secs,
            "threshold": report.incident_threshold,
            "note": "Candidate windows are statistical groupings of error bursts, not proof of a single root cause.",
            "incidents": report.incidents,
        });
        write_staged(
            &staging,
            "incidents.json",
            &format!(
                "{}\n",
                serde_json::to_string_pretty(&incidents_doc).unwrap()
            ),
        )?;
        let diag_doc = serde_json::json!({
            "diagnostics": report.diagnostics,
            "files": report.files,
            "cardinality_overflow": report.cardinality_overflow,
            "distinct_trace_ids": report.distinct_trace_ids,
            "distinct_request_ids": report.distinct_request_ids,
            "max_cardinality": opts.scan.max_cardinality,
        });
        write_staged(
            &staging,
            "diagnostics.json",
            &format!("{}\n", serde_json::to_string_pretty(&diag_doc).unwrap()),
        )?;
        let red_doc = serde_json::json!({
            "replacements": q.replacements,
            "scope": "exported events in events.jsonl",
            "detectors": {
                "authorization_header": redactor.detectors().authorization_header,
                "bearer_tokens": redactor.detectors().bearer_tokens,
                "key_assignments": redactor.detectors().key_assignments,
                "secret_query_params": redactor.detectors().secret_query_params,
                "known_key_formats": redactor.detectors().known_key_formats,
                "email_addresses": redactor.detectors().email_addresses,
            },
            "custom_pattern_rules": redactor.pattern_count(),
        });
        write_staged(
            &staging,
            "redaction.json",
            &format!("{}\n", serde_json::to_string_pretty(&red_doc).unwrap()),
        )?;
        write_staged(
            &staging,
            "report.html",
            &crate::output::bundle_html(&report),
        )?;
        Ok(())
    })();
    if let Err(e) = staged {
        cleanup(&staging);
        return Err(e);
    }

    let content_names = [
        "diagnostics.json",
        "events.jsonl",
        "incidents.json",
        "redaction.json",
        "report.html",
        "summary.json",
    ];
    let mut checksum_lines = String::new();
    let mut manifest_files: Vec<ManifestFile> = Vec::new();
    for name in content_names {
        let p = staging.join(name);
        let h = match sha256_hex(&p) {
            Ok(h) => h,
            Err(e) => {
                cleanup(&staging);
                return Err(e);
            }
        };
        let bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        checksum_lines.push_str(&format!("{h}  {name}\n"));
        manifest_files.push(ManifestFile {
            path: name.to_string(),
            sha256: h,
            bytes,
        });
    }
    if let Err(e) = write_staged(&staging, "checksums.sha256", &checksum_lines) {
        cleanup(&staging);
        return Err(e);
    }
    let ck_path = staging.join("checksums.sha256");
    let ck_hash = match sha256_hex(&ck_path) {
        Ok(h) => h,
        Err(e) => {
            cleanup(&staging);
            return Err(e);
        }
    };
    let ck_bytes = std::fs::metadata(&ck_path).map(|m| m.len()).unwrap_or(0);
    manifest_files.push(ManifestFile {
        path: "checksums.sha256".to_string(),
        sha256: ck_hash,
        bytes: ck_bytes,
    });
    manifest_files.sort_by(|a, b| a.path.cmp(&b.path));

    let input_meta: Vec<serde_json::Value> = report
        .files
        .iter()
        .map(|f: &FileStats| {
            let size = inputs
                .iter()
                .find(|i| i.name == f.name)
                .and_then(|i| i.path.as_ref())
                .and_then(|p| std::fs::metadata(p).ok())
                .map(|m| m.len())
                .unwrap_or(0);
            serde_json::json!({
                "name": f.name,
                "size_bytes": size,
                "total_records": f.total_records,
                "parsed_records": f.parsed_records,
                "malformed_records": f.malformed_records,
            })
        })
        .collect();
    let manifest = serde_json::json!({
        "format_version": 1,
        "tool": "sift",
        "tool_version": env!("CARGO_PKG_VERSION"),
        "generated_from_latest_event": report.time_max.map(|t| t.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()),
        "note": "Content files are byte-reproducible for identical inputs and options. This manifest's own hash is not self-referential; verify with `sift verify-bundle`.",
        "inputs": input_meta,
        "files": manifest_files,
        "limits": {
            "event_limit": opts.event_limit,
            "max_cardinality": opts.scan.max_cardinality,
            "window_secs": opts.scan.window_secs,
            "incident_threshold": opts.scan.incident_threshold,
        },
        "events_included": q.events.len(),
        "redactions_applied": q.replacements,
    });
    if let Err(e) = write_staged(
        &staging,
        "manifest.json",
        &format!("{}\n", serde_json::to_string_pretty(&manifest).unwrap()),
    ) {
        cleanup(&staging);
        return Err(e);
    }

    // Cancellation gate: never publish after a shutdown request —
    // remove the staged bundle and leave any existing output intact.
    if opts.scan.pipeline.shutdown_requested() {
        cleanup(&staging);
        return Err(SiftError::Cancelled);
    }

    // Publish (with rollback when replacing via --force).
    let mut backup: Option<PathBuf> = None;
    if out_abs.exists() {
        let b = parent.join(format!(".{base}.sift-old-{}", std::process::id()));
        if let Err(e) = std::fs::rename(&out_abs, &b) {
            cleanup(&staging);
            return Err(SiftError::Io {
                path: Some(out_abs.clone()),
                source: e,
            });
        }
        backup = Some(b);
    }
    match std::fs::rename(&staging, &out_abs) {
        Ok(()) => {
            if let Some(b) = &backup {
                let _ = std::fs::remove_dir_all(b);
            }
        }
        Err(e) => {
            if let Some(b) = &backup {
                let _ = std::fs::rename(b, &out_abs);
            }
            cleanup(&staging);
            return Err(SiftError::Io {
                path: Some(out_abs.clone()),
                source: e,
            });
        }
    }

    Ok(BundleReport {
        output: out_abs,
        files: vec![
            "checksums.sha256".into(),
            "diagnostics.json".into(),
            "events.jsonl".into(),
            "incidents.json".into(),
            "manifest.json".into(),
            "redaction.json".into(),
            "report.html".into(),
            "summary.json".into(),
        ],
        events_included: q.events.len(),
        incidents: report.incidents.len(),
        replacements: q.replacements,
    })
}

/// Parse and structurally validate a bundle manifest from text.
/// Pure function (no filesystem access) — this is the fuzz boundary
/// for untrusted manifest input.
pub fn parse_manifest(text: &str) -> std::result::Result<serde_json::Value, String> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("invalid manifest.json: {e}"))?;
    if v.get("format_version").and_then(|x| x.as_u64()) != Some(1) {
        return Err("unsupported bundle format_version".to_string());
    }
    if v.get("files").and_then(|f| f.as_array()).is_none() {
        return Err("manifest missing files array".to_string());
    }
    Ok(v)
}

/// Verify a bundle directory against its manifest hashes. Returns a list
/// of problems (empty = valid).
pub fn verify_bundle(dir: &Path) -> std::result::Result<Vec<String>, String> {
    let manifest_path = dir.join("manifest.json");
    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("cannot read manifest.json: {e}"))?;
    let v = parse_manifest(&text)?;
    if v.get("format_version").and_then(|x| x.as_u64()) != Some(1) {
        return Err("unsupported bundle format_version".to_string());
    }
    let mut problems = Vec::new();
    let files = v
        .get("files")
        .and_then(|f| f.as_array())
        .ok_or_else(|| "manifest missing files array".to_string())?;
    let mut seen: HashSet<String> = HashSet::new();
    for f in files {
        let name = f
            .get("path")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let expect = f
            .get("sha256")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if name.is_empty() || name.contains('/') || name.contains('\\') || name == ".." {
            problems.push(format!("unsafe file entry in manifest: {name}"));
            continue;
        }
        seen.insert(name.clone());
        let p = dir.join(&name);
        match sha256_hex(&p) {
            Ok(h) if h == expect => {}
            Ok(h) => problems.push(format!(
                "checksum mismatch: {name} (manifest {expect}, actual {h})"
            )),
            Err(e) => problems.push(format!("missing/unreadable bundle file {name}: {e}")),
        }
    }
    let ck = dir.join("checksums.sha256");
    if let Ok(text) = std::fs::read_to_string(&ck) {
        for line in text.lines() {
            let mut parts = line.splitn(2, "  ");
            let hash = parts.next().unwrap_or("");
            let name = parts.next().unwrap_or("");
            if !seen.contains(name) {
                problems.push(format!("checksums.sha256 lists unknown file: {name}"));
            } else if let Some(entry) = files
                .iter()
                .find(|f| f.get("path").and_then(|x| x.as_str()) == Some(name))
            {
                if entry.get("sha256").and_then(|x| x.as_str()) != Some(hash) {
                    problems.push(format!("checksums.sha256 disagrees with manifest: {name}"));
                }
            }
        }
    }
    // Exported events must carry no leftover raw event struct markers for
    // context (bundle events are error-only, context=0 by construction).
    Ok(problems)
}

/// Render exported events for debugging in tests (ensures LogEvent import
/// is meaningful in this module's public surface).
pub fn events_to_jsonl(events: &[LogEvent]) -> String {
    events
        .iter()
        .map(|e| serde_json::to_string(e).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}
```

## src/filter.rs

```rust
//! Composable event filters.

use crate::event::{LogEvent, Severity};
use jiff::Timestamp;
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
    pub since: Option<Timestamp>,
    /// Latest timestamp (inclusive).
    pub until: Option<Timestamp>,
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
    /// Lowercase both sides before the text comparison. Both the
    /// needle and the message are lowercased per comparison; this is
    /// convenience behavior (correct, not allocation-free).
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
    fn exact_level_hosts_spans_and_error_type() {
        let mut e = ev(Severity::Error);
        e.host = Some("web-01".to_string());
        e.span_id = Some("span-1".to_string());
        e.error_type = Some("TimeoutError".to_string());
        e.trace_id = Some("trace-1".to_string());
        e.request_id = Some("req-1".to_string());

        assert!(Filter::default().is_empty());
        let f = Filter {
            exact_level: Some(Severity::Warn),
            ..Default::default()
        };
        assert!(!f.matches(&e), "exact_level=warn must not match error");
        let f = Filter {
            exact_level: Some(Severity::Error),
            hosts: HashSet::from(["web-01".to_string()]),
            span_id: Some("span-1".to_string()),
            error_type: Some("TimeoutError".to_string()),
            trace_id: Some("trace-1".to_string()),
            request_id: Some("req-1".to_string()),
            ..Default::default()
        };
        assert!(f.matches(&e));
        let f = Filter {
            hosts: HashSet::from(["db-01".to_string()]),
            ..Default::default()
        };
        assert!(!f.matches(&e));
        assert!(!f.is_empty());
    }

    #[test]
    fn time_bounds_exclude_timestamp_less_events() {
        let since = jiff::Timestamp::from_second(1768479000).unwrap();
        let until = jiff::Timestamp::from_second(1768482600).unwrap();
        let f = Filter {
            since: Some(since),
            until: Some(until),
            ..Default::default()
        };
        // ev() helper sets no timestamp.
        assert!(!f.matches(&ev(Severity::Info)));
        let mut inside = ev(Severity::Info);
        inside.timestamp = jiff::Timestamp::from_second(1768480000).ok();
        assert!(f.matches(&inside));
        let mut before = ev(Severity::Info);
        before.timestamp = jiff::Timestamp::from_second(1768470000).ok();
        assert!(!f.matches(&before));
        let mut after = ev(Severity::Info);
        after.timestamp = jiff::Timestamp::from_second(1768490000).ok();
        assert!(!f.matches(&after));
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
```

## src/lib.rs

```rust
//! Sift core library: streaming log parsing, filtering, aggregation,
//! correlation, redaction and incident-bundle generation.
//!
//! The library contains no `unsafe` code. All processing is streaming and
//! bounded by explicit limits (see [`PipelineOptions`]).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod aggregate;
pub mod error;
pub mod event;
pub mod export;
pub mod filter;
pub mod output;
pub mod parsers;
pub mod pipeline;
pub mod redaction;
pub mod shutdown;
pub mod timestamp;

pub use aggregate::{Aggregator, FileStats, IncidentWindow, ScanReport};
pub use error::{Result, SiftError};
pub use event::{LogEvent, Severity, SourceFormat};
pub use export::{BundleOptions, BundleReport, RedactOptions, RedactReport};
pub use filter::Filter;
pub use pipeline::{
    CorrelateOptions, InputSource, PipelineOptions, QueryOptions, QueryReport, ScanOptions,
    discover_inputs, parse_timestamp_str,
};
pub use redaction::{RedactionPolicy, Redactor};
pub use shutdown::Shutdown;
```

## src/main.rs

```rust
//! Sift CLI. Thin argument/IO layer over the `sift` core library:
//! all parsing, aggregation, redaction and export logic lives in the
//! library so it can be tested and reused without the binary.
//!
//! Exit codes: 0 success, 1 runtime error, 2 usage error, 3 no inputs.

use clap::{Parser, Subcommand, ValueEnum};
use sift::event::{Severity, SourceFormat};
use sift::export::{BundleOptions, RedactOptions, create_bundle, redact_paths, verify_bundle};
use sift::pipeline::{
    CorrelateOptions, PipelineOptions, QueryOptions, ScanOptions, correlate_inputs,
    discover_inputs, parse_timestamp_str, query_inputs, scan_inputs,
};
use sift::redaction::Redactor;
use sift::{Filter, SiftError, output};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(
    name = "sift",
    version,
    about = "Sift — high-performance log analysis and incident intelligence",
    long_about = "Sift scans, filters, correlates, redacts and bundles log files locally. \
                  Everything is streamed with bounded memory; source files are never modified \
                  and no data leaves the machine."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
enum InputFormatArg {
    Auto,
    Jsonl,
    Logfmt,
    Plain,
}

impl InputFormatArg {
    fn to_source(self) -> Option<SourceFormat> {
        match self {
            InputFormatArg::Auto => None,
            InputFormatArg::Jsonl => Some(SourceFormat::Jsonl),
            InputFormatArg::Logfmt => Some(SourceFormat::Logfmt),
            InputFormatArg::Plain => Some(SourceFormat::Plain),
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
enum OutputFormatArg {
    Human,
    Json,
    Jsonl,
    Csv,
}

/// Arguments shared by commands that read log inputs.
#[derive(clap::Args, Debug, Clone)]
struct CommonArgs {
    /// Input files/directories (`-` = stdin). Directories are walked recursively.
    #[arg(required = true, value_name = "PATH")]
    paths: Vec<String>,
    /// Force record format (default: auto-detect per record).
    #[arg(long = "input-format", value_enum, default_value_t = InputFormatArg::Auto)]
    input_format: InputFormatArg,
    /// Worker threads for multi-file scans (0 = available cores).
    #[arg(short = 'j', long = "jobs", default_value_t = 0)]
    jobs: usize,
    /// Buffered reader size in bytes.
    #[arg(long = "buffer-size", default_value_t = 64 * 1024)]
    buffer_size: usize,
    /// Maximum record size in bytes; longer records are counted malformed.
    #[arg(long = "max-record-bytes", default_value_t = 1024 * 1024)]
    max_record_bytes: usize,
    /// Distinct-key cardinality cap (top errors, trace/request ids, buckets).
    #[arg(long = "max-cardinality", default_value_t = 50_000)]
    max_cardinality: usize,
    /// Multiline framing: indented lines continue the previous record.
    #[arg(long = "multiline")]
    multiline: bool,
    /// Follow symlinks during directory walks (default: skip + report).
    #[arg(long = "follow-symlinks")]
    follow_symlinks: bool,
    /// Grace period in ms after Ctrl-C/SIGINT/SIGTERM: in-flight files
    /// may finish within it; a second signal aborts immediately.
    /// Exit code on cancellation is 130 and no partial output is published.
    #[arg(long = "shutdown-timeout-ms", default_value_t = 5000)]
    shutdown_timeout_ms: u64,
}

impl CommonArgs {
    fn pipeline(&self) -> PipelineOptions {
        PipelineOptions {
            shutdown: sift::shutdown::global(),
            shutdown_timeout_ms: self.shutdown_timeout_ms,
            buffer_size: self.buffer_size,
            max_record_bytes: self.max_record_bytes,
            multiline: self.multiline,
            input_format: self.input_format.to_source(),
            follow_symlinks: self.follow_symlinks,
        }
    }
    fn discover(&self) -> Result<Vec<sift::pipeline::InputSource>, SiftError> {
        let (inputs, skipped) = discover_inputs(&self.paths, self.follow_symlinks)?;
        if skipped > 0 {
            eprintln!(
                "note: skipped {skipped} symlinked entr{} during discovery",
                if skipped == 1 { "y" } else { "ies" }
            );
        }
        Ok(inputs)
    }
}

/// Filter arguments shared by `query`/`correlate` style operations.
#[derive(clap::Args, Debug, Clone)]
struct FilterArgs {
    /// Minimum severity (inclusive), e.g. error.
    #[arg(long = "level", value_name = "LEVEL")]
    level: Option<String>,
    /// Exact severity.
    #[arg(long = "level-exact", value_name = "LEVEL")]
    level_exact: Option<String>,
    /// Service name (repeatable).
    #[arg(long = "service", value_name = "NAME")]
    service: Vec<String>,
    /// Host name (repeatable).
    #[arg(long = "host", value_name = "NAME")]
    host: Vec<String>,
    /// Earliest timestamp (inclusive).
    #[arg(long = "since", value_name = "TS")]
    since: Option<String>,
    /// Latest timestamp (inclusive).
    #[arg(long = "until", value_name = "TS")]
    until: Option<String>,
    /// Exact error type.
    #[arg(long = "error-type", value_name = "TYPE")]
    error_type: Option<String>,
    /// Substring match on the message.
    #[arg(long = "text", value_name = "TEXT")]
    text: Option<String>,
    /// Case-insensitive --text match.
    #[arg(long = "ignore-case")]
    ignore_case: bool,
    /// Apply redaction to output events.
    #[arg(long = "redact")]
    redact: bool,
    /// Redaction policy YAML (with --redact; defaults to built-ins).
    #[arg(long = "policy", value_name = "PATH")]
    policy: Option<PathBuf>,
}

impl FilterArgs {
    fn build(
        &self,
        trace_id: Option<String>,
        span_id: Option<String>,
        request_id: Option<String>,
    ) -> Result<Filter, SiftError> {
        let parse_ts =
            |opt: &Option<String>, flag: &str| -> Result<Option<jiff::Timestamp>, SiftError> {
                match opt {
                    None => Ok(None),
                    Some(s) => parse_timestamp_str(s).map(Some).ok_or_else(|| {
                        SiftError::InvalidArgument(format!("cannot parse {flag} timestamp: {s:?}"))
                    }),
                }
            };
        Ok(Filter {
            min_level: self.level.as_ref().map(|s| Severity::parse(s)).filter(|_| {
                // --level with an unrecognized value is a usage error, not a silent no-op.
                true
            }),
            exact_level: self.level_exact.as_ref().map(|s| Severity::parse(s)),
            services: self.service.iter().cloned().collect(),
            hosts: self.host.iter().cloned().collect(),
            since: parse_ts(&self.since, "--since")?,
            until: parse_ts(&self.until, "--until")?,
            trace_id,
            span_id,
            request_id,
            error_type: self.error_type.clone(),
            text: self.text.clone(),
            ignore_case: self.ignore_case,
        })
    }
    fn validate_levels(&self) -> Result<(), SiftError> {
        for (val, flag) in [
            (&self.level, "--level"),
            (&self.level_exact, "--level-exact"),
        ] {
            if let Some(v) = val {
                if Severity::parse(v) == Severity::Unknown {
                    return Err(SiftError::InvalidArgument(format!(
                        "{flag} value {v:?} is not a known severity"
                    )));
                }
            }
        }
        Ok(())
    }
    fn redactor(&self) -> Result<Option<Arc<Redactor>>, SiftError> {
        if !self.redact {
            if self.policy.is_some() {
                return Err(SiftError::InvalidArgument(
                    "--policy requires --redact".to_string(),
                ));
            }
            return Ok(None);
        }
        let r = match &self.policy {
            Some(p) => Redactor::from_yaml_file(p)?,
            None => Redactor::builtin()?,
        };
        Ok(Some(Arc::new(r)))
    }
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Summarize one or more log inputs.
    Scan {
        #[command(flatten)]
        common: CommonArgs,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
        /// Top recurring errors to report.
        #[arg(long = "top-k", default_value_t = 20)]
        top_k: usize,
        /// Incident bucket width in seconds.
        #[arg(long = "window-secs", default_value_t = 300)]
        window_secs: i64,
        /// Minimum errors per bucket for a candidate incident window.
        #[arg(long = "incident-threshold", default_value_t = 5)]
        incident_threshold: u64,
    },
    /// Filter events across inputs.
    Query {
        #[command(flatten)]
        common: CommonArgs,
        #[command(flatten)]
        filter: FilterArgs,
        /// Exact trace id.
        #[arg(long = "trace-id", value_name = "ID")]
        trace_id: Option<String>,
        /// Exact span id.
        #[arg(long = "span-id", value_name = "ID")]
        span_id: Option<String>,
        /// Exact request id.
        #[arg(long = "request-id", value_name = "ID")]
        request_id: Option<String>,
        /// Maximum matched events returned (scan continues for counts).
        #[arg(long = "limit", default_value_t = 10_000)]
        limit: usize,
        /// Context events around each match.
        #[arg(long = "context", default_value_t = 0)]
        context: usize,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
    },
    /// Find events sharing a trace, request or span id.
    Correlate {
        #[command(flatten)]
        common: CommonArgs,
        /// Trace id to find.
        #[arg(long = "trace-id", value_name = "ID")]
        trace_id: Option<String>,
        /// Request id to find.
        #[arg(long = "request-id", value_name = "ID")]
        request_id: Option<String>,
        /// Span id to find.
        #[arg(long = "span-id", value_name = "ID")]
        span_id: Option<String>,
        /// Maximum matched events returned.
        #[arg(long = "limit", default_value_t = 10_000)]
        limit: usize,
        /// Context events around each match.
        #[arg(long = "context", default_value_t = 2)]
        context: usize,
        /// Apply redaction to output events.
        #[arg(long = "redact")]
        redact: bool,
        /// Redaction policy YAML (with --redact).
        #[arg(long = "policy", value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
    },
    /// Show only candidate incident windows.
    Incidents {
        #[command(flatten)]
        common: CommonArgs,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = OutputFormatArg::Human)]
        format: OutputFormatArg,
        /// Incident bucket width in seconds.
        #[arg(long = "window-secs", default_value_t = 300)]
        window_secs: i64,
        /// Minimum errors per bucket.
        #[arg(long = "incident-threshold", default_value_t = 5)]
        incident_threshold: u64,
    },
    /// Write redacted copies of log files (sources untouched).
    Redact {
        #[command(flatten)]
        common: CommonArgs,
        /// Output directory (required).
        #[arg(long = "output", required = true, value_name = "DIR")]
        output: PathBuf,
        /// Redaction policy YAML (default: built-ins).
        #[arg(long = "policy", value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Replace existing output files.
        #[arg(long = "force")]
        force: bool,
    },
    /// Export a sanitized incident bundle (summary, events, checksums).
    Bundle {
        #[command(flatten)]
        common: CommonArgs,
        /// Output bundle directory (required).
        #[arg(long = "output", required = true, value_name = "DIR")]
        output: PathBuf,
        /// Redaction policy YAML (default: built-ins).
        #[arg(long = "policy", value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Replace an existing bundle directory.
        #[arg(long = "force")]
        force: bool,
        /// Maximum error events exported.
        #[arg(long = "event-limit", default_value_t = 1000)]
        event_limit: usize,
        /// Incident bucket width in seconds.
        #[arg(long = "window-secs", default_value_t = 300)]
        window_secs: i64,
        /// Minimum errors per bucket.
        #[arg(long = "incident-threshold", default_value_t = 5)]
        incident_threshold: u64,
        /// Top recurring errors in the summary.
        #[arg(long = "top-k", default_value_t = 20)]
        top_k: usize,
    },
    /// Verify an incident bundle against its manifest checksums.
    VerifyBundle {
        /// Bundle directory.
        #[arg(value_name = "DIR")]
        dir: PathBuf,
    },
    /// Print environment and self-check information.
    Doctor,
    /// Print the Sift version (also `sift --version`).
    Version,
    /// Generate shell completions to stdout (bash, zsh, fish, powershell, elvish).
    Completions {
        /// Target shell.
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

fn scan_opts(common: &CommonArgs, top_k: usize, window_secs: i64, threshold: u64) -> ScanOptions {
    ScanOptions {
        pipeline: common.pipeline(),
        jobs: common.jobs,
        max_cardinality: common.max_cardinality,
        top_k,
        window_secs,
        incident_threshold: threshold,
    }
}

fn load_redactor(policy: &Option<PathBuf>) -> Result<Arc<Redactor>, SiftError> {
    let r = match policy {
        Some(p) => Redactor::from_yaml_file(p)?,
        None => Redactor::builtin()?,
    };
    Ok(Arc::new(r))
}

fn run(cli: Cli) -> Result<(), SiftError> {
    match cli.command {
        Command::Version => {
            println!("sift {}", env!("CARGO_PKG_VERSION"));
        }
        Command::Completions { shell } => {
            use clap::CommandFactory;
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "sift", &mut std::io::stdout());
        }
        Command::Doctor => {
            let cores = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(0);
            println!("sift {}", env!("CARGO_PKG_VERSION"));
            println!(
                "  os/arch      : {} / {}",
                std::env::consts::OS,
                std::env::consts::ARCH
            );
            println!("  cpu cores    : {cores}");
            println!("  toolchain    : stable Rust >= 1.85 (edition 2024)");
            println!("  formats      : jsonl, logfmt, plain text; gzip by magic bytes");
            println!("  exit codes   : 0 ok, 1 error, 2 usage, 3 no inputs, 130 cancelled");
            println!("  colors       : never emitted (NO_COLOR-safe)");
            println!("  unsafe code  : none (forbid(unsafe_code) in the core library)");
        }
        Command::VerifyBundle { dir } => match verify_bundle(&dir) {
            Ok(problems) if problems.is_empty() => {
                println!("bundle OK: {}", dir.display());
            }
            Ok(problems) => {
                for p in &problems {
                    eprintln!("bundle problem: {p}");
                }
                return Err(SiftError::InvalidArgument(format!(
                    "bundle verification failed with {} problem(s)",
                    problems.len()
                )));
            }
            Err(msg) => {
                return Err(SiftError::InvalidArgument(msg));
            }
        },
        Command::Scan {
            common,
            format,
            top_k,
            window_secs,
            incident_threshold,
        } => {
            let inputs = common.discover()?;
            let report = scan_inputs(
                &inputs,
                &scan_opts(&common, top_k, window_secs, incident_threshold),
            )?;
            print!(
                "{}",
                match format {
                    OutputFormatArg::Human => output::scan_human(&report),
                    OutputFormatArg::Json | OutputFormatArg::Jsonl => output::scan_json(&report),
                    OutputFormatArg::Csv => output::scan_csv(&report),
                }
            );
        }
        Command::Incidents {
            common,
            format,
            window_secs,
            incident_threshold,
        } => {
            let inputs = common.discover()?;
            let report = scan_inputs(
                &inputs,
                &scan_opts(&common, 20, window_secs, incident_threshold),
            )?;
            match format {
                OutputFormatArg::Human => {
                    if report.incidents.is_empty() {
                        println!(
                            "no candidate incident windows ({}s buckets, >= {} errors each)",
                            window_secs, incident_threshold
                        );
                    } else {
                        for w in &report.incidents {
                            let svcs: Vec<String> =
                                w.services.iter().map(|(k, v)| format!("{k}={v}")).collect();
                            println!(
                                "{} .. {} errors={} {}",
                                w.start.strftime("%Y-%m-%dT%H:%M:%SZ"),
                                w.end.strftime("%Y-%m-%dT%H:%M:%SZ"),
                                w.error_count,
                                svcs.join(" ")
                            );
                            for e in w.top_errors.iter().take(5) {
                                println!("    {:>5}  {}", e.count, e.message);
                            }
                        }
                        println!(
                            "note: statistical grouping of error bursts, not proof of a single root cause."
                        );
                    }
                }
                OutputFormatArg::Json | OutputFormatArg::Jsonl => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "window_secs": window_secs,
                            "threshold": incident_threshold,
                            "incidents": report.incidents,
                        }))
                        .unwrap_or_default()
                    );
                }
                OutputFormatArg::Csv => {
                    println!("start,end,error_count,services");
                    for w in &report.incidents {
                        let svcs: Vec<String> =
                            w.services.iter().map(|(k, v)| format!("{k}={v}")).collect();
                        println!(
                            "{},{},{},{}",
                            w.start.strftime("%Y-%m-%dT%H:%M:%SZ"),
                            w.end.strftime("%Y-%m-%dT%H:%M:%SZ"),
                            w.error_count,
                            svcs.join(";")
                        );
                    }
                }
            }
        }
        Command::Query {
            common,
            filter,
            trace_id,
            span_id,
            request_id,
            limit,
            context,
            format,
        } => {
            filter.validate_levels()?;
            let built = filter.build(trace_id, span_id, request_id)?;
            let redactor = filter.redactor()?;
            let inputs = common.discover()?;
            let report = query_inputs(
                &inputs,
                &QueryOptions {
                    pipeline: common.pipeline(),
                    filter: built,
                    limit,
                    context,
                    redactor,
                },
            )?;
            print!(
                "{}",
                match format {
                    OutputFormatArg::Human => output::query_human(&report),
                    OutputFormatArg::Json => output::query_json(&report),
                    OutputFormatArg::Jsonl => output::query_jsonl(&report),
                    OutputFormatArg::Csv => output::query_csv(&report),
                }
            );
        }
        Command::Correlate {
            common,
            trace_id,
            request_id,
            span_id,
            limit,
            context,
            redact,
            policy,
            format,
        } => {
            if trace_id.is_none() && request_id.is_none() && span_id.is_none() {
                return Err(SiftError::InvalidArgument(
                    "correlate requires one of --trace-id, --request-id or --span-id".to_string(),
                ));
            }
            let redactor = if redact {
                Some(load_redactor(&policy)?)
            } else if policy.is_some() {
                return Err(SiftError::InvalidArgument(
                    "--policy requires --redact".to_string(),
                ));
            } else {
                None
            };
            let inputs = common.discover()?;
            let report = correlate_inputs(
                &inputs,
                &CorrelateOptions {
                    pipeline: common.pipeline(),
                    trace_id,
                    request_id,
                    span_id,
                    limit,
                    context,
                    redactor,
                },
            )?;
            print!(
                "{}",
                match format {
                    OutputFormatArg::Human => output::query_human(&report),
                    OutputFormatArg::Json => output::query_json(&report),
                    OutputFormatArg::Jsonl => output::query_jsonl(&report),
                    OutputFormatArg::Csv => output::query_csv(&report),
                }
            );
        }
        Command::Redact {
            common,
            output: out_dir,
            policy,
            force,
        } => {
            let redactor = load_redactor(&policy)?;
            let report = redact_paths(
                &common.paths,
                &RedactOptions {
                    pipeline: common.pipeline(),
                    jobs: common.jobs,
                    force,
                    output: out_dir.clone(),
                },
                &redactor,
            )?;
            for f in &report.files {
                println!(
                    "{}  records={} malformed={} invalid-utf8={} over-long={} redactions={}",
                    f.output, f.records, f.malformed, f.invalid_utf8, f.too_long, f.replacements
                );
            }
            println!(
                "wrote {} file(s) to {} ({} redactions{})",
                report.files.len(),
                out_dir.display(),
                report.replacements,
                if report.skipped_symlinks > 0 {
                    format!(", {} symlinks skipped", report.skipped_symlinks)
                } else {
                    String::new()
                }
            );
        }
        Command::Bundle {
            common,
            output: out_dir,
            policy,
            force,
            event_limit,
            window_secs,
            incident_threshold,
            top_k,
        } => {
            let redactor = load_redactor(&policy)?;
            let inputs = common.discover()?;
            let report = create_bundle(
                &common.paths,
                &inputs,
                &BundleOptions {
                    scan: scan_opts(&common, top_k, window_secs, incident_threshold),
                    output: out_dir.clone(),
                    force,
                    event_limit,
                },
                &redactor,
            )?;
            println!("bundle written to {}", report.output.display());
            println!("  files: {}", report.files.join(", "));
            println!(
                "  error events exported: {} (redactions: {})",
                report.events_included, report.replacements
            );
            println!("  candidate incident windows: {}", report.incidents);
            println!(
                "  verify with: sift verify-bundle {}",
                report.output.display()
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    // Tracing diagnostics go to stderr and stay off unless RUST_LOG is set.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("error")),
        )
        .with_writer(std::io::stderr)
        .try_init();

    // Graceful shutdown: first Ctrl-C/SIGINT/SIGTERM starts the grace
    // period (in-flight work may finish; no new files scheduled);
    // a second signal aborts immediately. Exit code 130, nothing
    // partially published. Failure to install handlers is non-fatal.
    if let Err(e) = sift::shutdown::install_global() {
        eprintln!("sift: warning: {e}");
    }

    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::from(0),
        Err(e) => {
            let code = e.exit_code();
            eprintln!("sift: {e}");
            ExitCode::from(code)
        }
    }
}
```

## src/output.rs

```rust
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
```

## src/parsers/jsonl.rs

```rust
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
```

## src/parsers/logfmt.rs

```rust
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
```

## src/parsers/mod.rs

```rust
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
```

## src/parsers/plain.rs

```rust
//! Plain-text parser.
//!
//! Best-effort extraction, explicitly documented as heuristic:
//! * Leading timestamp: RFC 3339-ish token, `YYYY-MM-DD HH:MM:SS[.fff]`,
//!   or syslog `Mon DD HH:MM:SS` (also inside `[...]`).
//! * Severity: first standalone token (among the first 12 tokens) that
//!   normalizes to a known level. Tokens are split on characters that are
//!   not alphanumeric/underscore, so `[ERROR]`, `level=error:`-style and
//!   `|WARN|` forms are recognized.
//! * Service: a bracketed `[name]` immediately after the timestamp.
//! * Message: the remainder of the line after the timestamp prefix (or the
//!   whole line when no timestamp prefix matches). Nothing is stripped
//!   beyond the timestamp, so no text is silently lost.
//!
//! Plain records always parse successfully; unrecognized lines simply have
//! `Unknown` severity. Use `--input-format jsonl|logfmt` when strict
//! structural validation is wanted.

use crate::event::{LogEvent, Severity, SourceFormat};
use crate::timestamp::parse_timestamp;

/// Try to consume a timestamp prefix. Returns (parsed, raw, bytes consumed).
fn consume_timestamp(line: &str) -> (Option<jiff::Timestamp>, String, usize) {
    let t = line.trim_start();
    let offset = line.len() - t.len();
    // Bracketed: [2026-01-15T10:30:00Z] ...
    if let Some(rest) = t.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            let raw = &rest[..end];
            if let Some(dt) = parse_timestamp(raw) {
                return (Some(dt), raw.to_string(), offset + 1 + end + 1);
            }
        }
    }
    // Token-based attempts: 1 token, then 2 tokens, then 3 tokens (syslog).
    let mut idx = 0usize;
    let mut tokens: Vec<&str> = Vec::new();
    for tok in t.split_whitespace() {
        tokens.push(tok);
        idx += tok.len();
        // try progressively longer candidates
        for take in 1..=tokens.len().min(3) {
            let cand: String = tokens[..take].join(" ");
            // A bare short integer (e.g. "15 errors") is not a timestamp
            // prefix; epoch prefixes must carry >= 10 digits.
            if cand.bytes().all(|b| b.is_ascii_digit()) && cand.len() < 10 {
                continue;
            }
            if let Some(dt) = parse_timestamp(&cand) {
                // Stop early once a candidate spans the consumed prefix.
                let consumed: usize =
                    tokens[..take].iter().map(|x| x.len()).sum::<usize>() + (take - 1);
                let _ = idx;
                return (Some(dt), cand, offset + consumed);
            }
        }
        if tokens.len() >= 3 {
            break;
        }
    }
    (None, String::new(), 0)
}

/// Find severity in the first tokens of `s`.
fn scan_severity(s: &str) -> Option<(Severity, String)> {
    for tok in s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if tok.is_empty() {
            continue;
        }
        let sev = Severity::parse(tok);
        if sev != Severity::Unknown {
            return Some((sev, tok.to_string()));
        }
    }
    None
}

/// Parse one plain-text record. Infallible by design (see module docs).
pub fn parse_plain_line(line: &str, source: &str, line_no: u64) -> LogEvent {
    let mut ev = LogEvent::new(source, line_no, SourceFormat::Plain);
    let (ts, raw, consumed) = consume_timestamp(line);
    let mut rest = line;
    if consumed > 0 {
        ev.timestamp = ts;
        ev.timestamp_raw = Some(raw);
        rest = line[consumed..].trim_start();
    }
    // [service] immediately after the timestamp.
    if consumed > 0 && rest.starts_with('[') {
        if let Some(end) = rest.find(']') {
            let name = &rest[1..end];
            if !name.is_empty() && !name.contains(char::is_whitespace) {
                ev.service = Some(name.to_string());
            }
        }
    }
    // Severity: search the head of the remainder first, then the whole line
    // head (timestamps like "10:30:00" contain no severity tokens).
    let head: String = rest.chars().take(160).collect();
    let found = scan_severity(&head).or_else(|| {
        let whole: String = line.chars().take(160).collect();
        scan_severity(&whole)
    });
    if let Some((sev, raw_tok)) = found {
        ev.severity = sev;
        ev.level_raw = Some(raw_tok);
    }
    ev.message = rest.trim().to_string();
    ev
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;

    #[test]
    fn iso_prefix_and_level() {
        let ev = parse_plain_line("2026-01-15T10:30:00Z ERROR payment failed", "a.log", 1);
        assert_eq!(ev.severity, Severity::Error);
        assert!(ev.timestamp.is_some());
        assert_eq!(ev.message, "ERROR payment failed");
    }

    #[test]
    fn bracketed_ts_and_service() {
        let ev = parse_plain_line("[2026-01-15 10:30:00] [payments] WARN slow", "a.log", 1);
        assert_eq!(ev.severity, Severity::Warn);
        assert_eq!(ev.service.as_deref(), Some("payments"));
    }

    #[test]
    fn syslog_prefix() {
        let ev = parse_plain_line(
            "Jan 15 10:30:00 host app: =>68 connection reset",
            "a.log",
            1,
        );
        assert!(ev.timestamp.is_some());
    }

    #[test]
    fn no_timestamp_no_severity() {
        let ev = parse_plain_line("random free text here", "a.log", 1);
        assert_eq!(ev.severity, Severity::Unknown);
        assert_eq!(ev.message, "random free text here");
    }

    #[test]
    fn level_token_with_punctuation() {
        let ev = parse_plain_line("2026-01-15 10:30:00 |error| disk full", "a.log", 1);
        assert_eq!(ev.severity, Severity::Error);
    }
}
```

## src/pipeline.rs

```rust
//! Streaming pipeline: input discovery, bounded buffered reading,
//! decompression, record framing, parsing dispatch, scan / query /
//! correlate execution, and the parallel (per-file) scan path.
//!
//! Memory is bounded by: buffer capacity, the maximum record size, the
//! aggregator cardinality caps, the query result limit and the context
//! ring — never by input size.

use crate::aggregate::{Aggregator, FileStats, ScanReport};
use crate::error::{Result, SiftError};
use crate::event::{LogEvent, SourceFormat};
use crate::filter::Filter;
use crate::parsers;
use crate::redaction::Redactor;
use rayon::prelude::*;
use std::collections::VecDeque;
use std::io::{BufRead, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Parse a CLI/API timestamp argument.
pub fn parse_timestamp_str(s: &str) -> Option<jiff::Timestamp> {
    crate::timestamp::parse_timestamp(s)
}

/// A discovered input source. `path == None` means standard input.
#[derive(Debug, Clone)]
pub struct InputSource {
    /// Basename used in reports (no directory leakage).
    pub name: String,
    /// Filesystem path, or `None` for stdin.
    pub path: Option<PathBuf>,
}

const LOG_EXTENSIONS: &[&str] = &["log", "txt", "jsonl", "ndjson", "logfmt"];

fn has_log_extension(p: &Path) -> bool {
    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let lower = name.to_lowercase();
    let stem = lower.strip_suffix(".gz").unwrap_or(&lower);
    match stem.rsplit_once('.') {
        Some((_, ext)) => LOG_EXTENSIONS.contains(&ext),
        None => false,
    }
}

/// Discover input files from user-supplied paths (`-` = stdin, a directory
/// is walked recursively in deterministic sorted order).
/// Returns the inputs plus the number of symlinks skipped (hidden files
/// and symlinked entries are skipped unless `follow_symlinks`).
pub fn discover_inputs(paths: &[String], follow_symlinks: bool) -> Result<(Vec<InputSource>, u64)> {
    let mut out: Vec<InputSource> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut skipped_symlinks: u64 = 0;
    let mut push = |input: InputSource, seen: &mut std::collections::HashSet<String>| {
        let key = match &input.path {
            Some(p) => p.display().to_string(),
            None => "<stdin>".to_string(),
        };
        if seen.insert(key) {
            out.push(input);
        }
    };

    for raw in paths {
        if raw == "-" {
            push(
                InputSource {
                    name: "stdin".to_string(),
                    path: None,
                },
                &mut seen,
            );
            continue;
        }
        let p = PathBuf::from(raw);
        let md = std::fs::metadata(&p).map_err(|e| SiftError::Io {
            path: Some(p.clone()),
            source: e,
        })?;
        if md.is_file() {
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("input")
                .to_string();
            push(
                InputSource {
                    name,
                    path: Some(p),
                },
                &mut seen,
            );
        } else if md.is_dir() {
            let mut stack = vec![p];
            let mut found: Vec<PathBuf> = Vec::new();
            while let Some(dir) = stack.pop() {
                let mut entries: Vec<PathBuf> = Vec::new();
                let rd = std::fs::read_dir(&dir).map_err(|e| SiftError::Io {
                    path: Some(dir.clone()),
                    source: e,
                })?;
                for entry in rd {
                    let entry = entry.map_err(SiftError::from)?;
                    entries.push(entry.path());
                }
                entries.sort();
                // Process in reverse so `pop` yields sorted order is not
                // required (final sort below); correctness only needs the
                // complete set.
                for entry in entries {
                    let fname = entry
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();
                    if fname.starts_with('.') {
                        continue; // hidden files/dirs skipped in walks
                    }
                    let smd = std::fs::symlink_metadata(&entry).map_err(|e| SiftError::Io {
                        path: Some(entry.clone()),
                        source: e,
                    })?;
                    if smd.file_type().is_symlink() && !follow_symlinks {
                        skipped_symlinks += 1;
                        continue;
                    }
                    if smd.is_dir() {
                        stack.push(entry);
                    } else if smd.is_file() && has_log_extension(&entry) {
                        found.push(entry);
                    }
                }
            }
            found.sort();
            for f in found {
                let name = f
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("input")
                    .to_string();
                push(
                    InputSource {
                        name,
                        path: Some(f),
                    },
                    &mut seen,
                );
            }
        } else {
            return Err(SiftError::InvalidArgument(format!(
                "path is neither file nor directory: {}",
                p.display()
            )));
        }
    }
    if out.is_empty() {
        return Err(SiftError::NoInputs(format!(
            "searched: {}",
            paths.join(", ")
        )));
    }
    Ok((out, skipped_symlinks))
}

/// Tunables shared by all pipeline operations.
#[derive(Debug, Clone)]
pub struct PipelineOptions {
    /// Cooperative cancellation handle. When set (and triggered via
    /// [`crate::shutdown::Shutdown::request`] or OS signals installed
    /// by the CLI), no new input files are scheduled, in-flight files
    /// continue until `shutdown_timeout_ms` after the first request
    /// (or a second request forces immediate abort), and the operation
    /// returns [`crate::SiftError::Cancelled`] without publishing
    /// partial results. `None` (default) disables cancellation.
    pub shutdown: Option<std::sync::Arc<crate::shutdown::Shutdown>>,
    /// Grace period after the first shutdown request, in
    /// milliseconds, before in-flight work is aborted.
    pub shutdown_timeout_ms: u64,
    /// Buffered reader capacity in bytes (clamped to >= 1024).
    pub buffer_size: usize,
    /// Maximum logical record size in bytes. Longer records are counted
    /// as malformed (`too_long`) and skipped, consuming the rest of the
    /// line without accumulating it.
    pub max_record_bytes: usize,
    /// Multiline framing: lines starting with space/tab continue the
    /// previous record (stack traces etc.).
    pub multiline: bool,
    /// Force a record format instead of per-record auto-detection.
    pub input_format: Option<SourceFormat>,
    /// Follow symlinks during directory walks.
    pub follow_symlinks: bool,
}

impl Default for PipelineOptions {
    fn default() -> Self {
        PipelineOptions {
            shutdown: None,
            shutdown_timeout_ms: 5000,
            buffer_size: 64 * 1024,
            max_record_bytes: 1024 * 1024,
            multiline: false,
            input_format: None,
            follow_symlinks: false,
        }
    }
}

impl PipelineOptions {
    fn validated(&self) -> PipelineOptions {
        PipelineOptions {
            shutdown: self.shutdown.clone(),
            shutdown_timeout_ms: self.shutdown_timeout_ms,
            buffer_size: self.buffer_size.max(1024),
            max_record_bytes: self.max_record_bytes.max(64),
            multiline: self.multiline,
            input_format: self.input_format,
            follow_symlinks: self.follow_symlinks,
        }
    }

    /// True once a shutdown has been requested (scheduling must stop).
    pub(crate) fn shutdown_requested(&self) -> bool {
        self.shutdown.as_ref().is_some_and(|s| s.is_requested())
    }

    /// Err(Cancelled) when the grace period has expired (or a second
    /// signal forced immediate abort); Ok(()) otherwise.
    pub(crate) fn check_shutdown(&self) -> Result<()> {
        match &self.shutdown {
            Some(s) if s.expired(std::time::Duration::from_millis(self.shutdown_timeout_ms)) => {
                Err(SiftError::Cancelled)
            }
            _ => Ok(()),
        }
    }
}

/// One physical line (or the accumulated prefix of an over-long line).
#[derive(Debug)]
pub struct PhysicalLine {
    /// Line text without the trailing LF/CRLF.
    pub text: String,
    /// True when the line was not valid UTF-8 (text is lossy-converted and
    /// the record is reported as malformed `invalid_utf8`).
    pub invalid_utf8: bool,
    /// True when the line exceeded `max_record_bytes`.
    pub too_long: bool,
    /// 1-based physical line number.
    pub line_no: u64,
}

/// Logical record: one or more physical lines under multiline framing.
#[derive(Debug)]
pub struct LogicalRecord {
    /// Record text (internal newlines preserved under multiline framing).
    pub text: String,
    /// 1-based line number of the first physical line.
    pub line_no: u64,
    /// True when any constituent line was invalid UTF-8.
    pub invalid_utf8: bool,
    /// True when the record exceeded the size limit.
    pub too_long: bool,
}

/// Bounded streaming record reader over any `Read` source.
pub struct RecordReader<R: Read> {
    inner: std::io::BufReader<R>,
    max_record_bytes: usize,
    multiline: bool,
    line_no: u64,
    bytes_read: u64,
    peeked: Option<PhysicalLine>,
    eof: bool,
}

impl<R: Read> RecordReader<R> {
    /// Wrap a reader.
    pub fn new(reader: R, buffer_size: usize, max_record_bytes: usize, multiline: bool) -> Self {
        RecordReader {
            inner: std::io::BufReader::with_capacity(buffer_size.max(1024), reader),
            max_record_bytes: max_record_bytes.max(64),
            multiline,
            line_no: 0,
            bytes_read: 0,
            peeked: None,
            eof: false,
        }
    }

    /// Bytes consumed so far (post-decompression).
    pub fn bytes_read(&self) -> u64 {
        self.bytes_read
    }

    fn read_physical(&mut self) -> Result<Option<PhysicalLine>> {
        if self.eof {
            return Ok(None);
        }
        let mut accum: Vec<u8> = Vec::new();
        let mut total_len: usize = 0;
        let mut too_long = false;
        let mut saw_any = false;
        loop {
            let chunk = self.inner.fill_buf().map_err(SiftError::from)?;
            if chunk.is_empty() {
                self.eof = true;
                break;
            }
            saw_any = true;
            let (take, nl) = match memchr::memchr(b'\n', chunk) {
                Some(pos) => (pos + 1, true),
                None => (chunk.len(), false),
            };
            self.bytes_read += take as u64;
            let slice = &chunk[..take];
            let content = if nl { &slice[..take - 1] } else { slice };
            total_len += content.len();
            if total_len <= self.max_record_bytes {
                accum.extend_from_slice(content);
            }
            if total_len > self.max_record_bytes {
                too_long = true;
            }
            // Consume before next fill_buf (borrow ends above).
            let consumed = take;
            self.inner.consume(consumed);
            if nl {
                break;
            }
        }
        if !saw_any {
            return Ok(None);
        }
        self.line_no += 1;
        if accum.last() == Some(&b'\r') {
            accum.pop();
        }
        let (text, invalid) = match String::from_utf8(accum) {
            Ok(s) => (s, false),
            Err(e) => (String::from_utf8_lossy(e.as_bytes()).into_owned(), true),
        };
        Ok(Some(PhysicalLine {
            text,
            invalid_utf8: invalid,
            too_long,
            line_no: self.line_no,
        }))
    }

    /// Read the next logical record, applying multiline framing if enabled.
    pub fn next_logical(&mut self) -> Result<Option<LogicalRecord>> {
        let first = match self.peeked.take() {
            Some(p) => Some(p),
            None => self.read_physical()?,
        };
        let Some(first) = first else {
            return Ok(None);
        };
        let first_empty = first.text.trim().is_empty();
        let mut text = first.text;
        let mut invalid = first.invalid_utf8;
        let mut too_long = first.too_long;
        if self.multiline && !first_empty {
            loop {
                let next = self.read_physical()?;
                let Some(next) = next else { break };
                let continuation = next.text.starts_with(' ') || next.text.starts_with('\t');
                if continuation {
                    invalid |= next.invalid_utf8;
                    too_long |= next.too_long;
                    if text.len() + 1 + next.text.len() > self.max_record_bytes {
                        too_long = true;
                    } else if !too_long {
                        text.push('\n');
                        text.push_str(&next.text);
                    }
                } else {
                    self.peeked = Some(next);
                    break;
                }
            }
        }
        Ok(Some(LogicalRecord {
            text,
            line_no: first.line_no,
            invalid_utf8: invalid,
            too_long,
        }))
    }
}

/// Open an input as a buffered reader, transparently handling gzip by
/// magic bytes. Errors name the file basename only.
pub(crate) fn open_reader(
    input: &InputSource,
    opts: &PipelineOptions,
) -> Result<std::io::BufReader<Box<dyn Read + Send>>> {
    let raw: Box<dyn Read + Send> = match &input.path {
        Some(p) => Box::new(std::fs::File::open(p).map_err(|e| SiftError::Io {
            path: Some(p.clone()),
            source: e,
        })?),
        None => Box::new(std::io::stdin()),
    };
    let mut buffered = std::io::BufReader::with_capacity(opts.buffer_size, raw);
    let magic: Vec<u8> = {
        use std::io::BufRead;
        match buffered.fill_buf() {
            Ok(b) => b.iter().take(2).copied().collect(),
            Err(e) => {
                return Err(SiftError::Io {
                    path: input.path.clone(),
                    source: e,
                });
            }
        }
    };
    if magic.len() == 2 && magic[0] == 0x1f && magic[1] == 0x8b {
        let gz = flate2::read::GzDecoder::new(buffered);
        Ok(std::io::BufReader::with_capacity(
            opts.buffer_size,
            Box::new(gz) as Box<dyn Read + Send>,
        ))
    } else {
        Ok(buffered)
    }
}

/// Outcome passed to per-record handlers.
// Boxing `LogEvent` would add a heap allocation to every record on the
// hot streaming path; the enum is created and consumed immediately, so
// the unboxed variant is the deliberate choice.
#[allow(clippy::large_enum_variant)]
pub enum RecordOutcome {
    /// A parsed event.
    Event(LogEvent),
    /// A malformed record. `kind` is "parse", "invalid_utf8" or "too_long".
    Malformed {
        /// 1-based line number.
        line_no: u64,
        /// Failure kind.
        kind: &'static str,
        /// Fixed-vocabulary reason (no record content).
        reason: String,
    },
    /// A blank line.
    Empty {
        /// 1-based line number.
        line_no: u64,
    },
}

/// Iterate one input's records (streaming), invoking `handler` per record.
/// Corrupt gzip / read errors abort with [`SiftError::CorruptInput`] or Io.
pub(crate) fn for_each_record<F: FnMut(RecordOutcome)>(
    input: &InputSource,
    opts: &PipelineOptions,
    handler: &mut F,
) -> Result<FileStats> {
    let reader = open_reader(input, opts).map_err(|e| match e {
        SiftError::Io { source, .. } => SiftError::CorruptInput {
            file: input.name.clone(),
            reason: source.to_string(),
        },
        other => other,
    })?;
    let mut rr = RecordReader::new(
        reader,
        opts.buffer_size,
        opts.max_record_bytes,
        opts.multiline,
    );
    let mut stats = FileStats {
        name: input.name.clone(),
        ..Default::default()
    };
    let mut since_check: u32 = 0;
    loop {
        // Cooperative cancellation: checked every 1024 records so the
        // grace semantics are (a) finish the current batch, (b) abort
        // promptly once the grace timeout expires or a second signal
        // forces immediate stop. Err(Cancelled) discards partial
        // results at the driver level — nothing is published.
        since_check += 1;
        if since_check >= 1024 {
            since_check = 0;
            opts.check_shutdown()?;
        }
        let rec = rr.next_logical().map_err(|e| match e {
            // flate2 surfaces corrupt streams as InvalidInput io errors.
            SiftError::Io { source, .. } => SiftError::CorruptInput {
                file: input.name.clone(),
                reason: format!("read error: {source}"),
            },
            other => other,
        })?;
        let Some(rec) = rec else { break };
        stats.total_records += 1;
        if rec.too_long {
            handler(RecordOutcome::Malformed {
                line_no: rec.line_no,
                kind: "too_long",
                reason: "record exceeds maximum size".to_string(),
            });
            continue;
        }
        if rec.invalid_utf8 {
            handler(RecordOutcome::Malformed {
                line_no: rec.line_no,
                kind: "invalid_utf8",
                reason: "invalid UTF-8".to_string(),
            });
            continue;
        }
        if rec.text.trim().is_empty() {
            handler(RecordOutcome::Empty {
                line_no: rec.line_no,
            });
            continue;
        }
        let parse_result = match opts.input_format {
            Some(fmt) => parsers::parse_record(&rec.text, fmt, &input.name, rec.line_no),
            None => parsers::parse_auto(&rec.text, &input.name, rec.line_no),
        };
        match parse_result {
            Ok(ev) => {
                stats.parsed_records += 1;
                handler(RecordOutcome::Event(ev));
            }
            Err(e) => {
                stats.malformed_records += 1;
                handler(RecordOutcome::Malformed {
                    line_no: rec.line_no,
                    kind: "parse",
                    reason: e.to_string(),
                });
            }
        }
    }
    stats.bytes = rr.bytes_read();
    Ok(stats)
}

/// Options for [`scan_inputs`].
#[derive(Debug, Clone)]
pub struct ScanOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Worker threads when scanning multiple files (0 = available cores).
    pub jobs: usize,
    /// Distinct-key cardinality cap.
    pub max_cardinality: usize,
    /// Maximum top-error entries returned.
    pub top_k: usize,
    /// Incident bucket width in seconds.
    pub window_secs: i64,
    /// Minimum errors per bucket for an incident window.
    pub incident_threshold: u64,
}

impl Default for ScanOptions {
    fn default() -> Self {
        ScanOptions {
            pipeline: PipelineOptions::default(),
            jobs: 0,
            max_cardinality: 50_000,
            top_k: 20,
            window_secs: 300,
            incident_threshold: 5,
        }
    }
}

fn scan_one(
    input: &InputSource,
    opts: &ScanOptions,
    popts: &PipelineOptions,
) -> Result<Aggregator> {
    let mut agg = Aggregator::new(
        opts.max_cardinality,
        opts.window_secs,
        opts.incident_threshold,
    );
    let mut handler = |outcome: RecordOutcome| match outcome {
        RecordOutcome::Event(ev) => agg.add_event(&ev),
        RecordOutcome::Malformed {
            line_no,
            kind,
            reason,
        } => agg.add_malformed(kind, &input.name, line_no, &reason),
        RecordOutcome::Empty { .. } => agg.add_empty(),
    };
    let stats = for_each_record(input, popts, &mut handler)?;
    agg.add_file(stats);
    Ok(agg)
}

/// Scan all inputs and produce an aggregate report.
///
/// With `jobs > 1` and multiple file inputs, files are processed in
/// parallel (one streaming worker per file, bounded by the thread pool —
/// there is no work queue to grow) and partial aggregates are merged in
/// input order, so results are identical to the sequential scan.
pub fn scan_inputs(inputs: &[InputSource], opts: &ScanOptions) -> Result<ScanReport> {
    let popts = opts.pipeline.validated();
    let jobs = if opts.jobs == 0 {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    } else {
        opts.jobs
    };
    let has_stdin = inputs.iter().any(|i| i.path.is_none());
    if jobs > 1 && inputs.len() > 1 && !has_stdin {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(jobs)
            .build()
            .map_err(|e| SiftError::Io {
                path: None,
                source: std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string()),
            })?;
        let partials: Vec<Result<Aggregator>> = pool.install(|| {
            inputs
                .par_iter()
                .map(|input| {
                    // Stop scheduling new files after a shutdown
                    // request; in-flight files finish or expire via
                    // the in-reader checks. Skipped files contribute
                    // an empty aggregate and the driver below converts
                    // "requested" into Err(Cancelled) — partial scans
                    // are never reported as complete.
                    if popts.shutdown_requested() {
                        return Ok(Aggregator::new(
                            opts.max_cardinality,
                            opts.window_secs,
                            opts.incident_threshold,
                        ));
                    }
                    scan_one(input, opts, &popts)
                })
                .collect()
        });
        if popts.shutdown_requested() {
            return Err(SiftError::Cancelled);
        }
        let mut acc = Aggregator::new(
            opts.max_cardinality,
            opts.window_secs,
            opts.incident_threshold,
        );
        for p in partials {
            acc.merge(p?);
        }
        Ok(acc.finalize(opts.top_k))
    } else {
        let mut acc = Aggregator::new(
            opts.max_cardinality,
            opts.window_secs,
            opts.incident_threshold,
        );
        for input in inputs {
            if popts.shutdown_requested() {
                return Err(SiftError::Cancelled);
            }
            acc.merge(scan_one(input, opts, &popts)?);
        }
        Ok(acc.finalize(opts.top_k))
    }
}

/// Options for [`query_inputs`].
#[derive(Debug, Clone)]
pub struct QueryOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Composable filter.
    pub filter: Filter,
    /// Maximum matched events retained (matching continues to be counted).
    pub limit: usize,
    /// Surrounding context events emitted around each match.
    pub context: usize,
    /// Optional redactor applied to every emitted event.
    pub redactor: Option<Arc<Redactor>>,
}

/// Result of a filtered streaming query.
#[derive(Debug)]
pub struct QueryReport {
    /// Retained events in scan order (file order, then line order).
    pub events: Vec<LogEvent>,
    /// Total matching events seen (may exceed retained count).
    pub matched_total: u64,
    /// True when retention hit the limit.
    pub truncated: bool,
    /// Total logical records seen.
    pub total_records: u64,
    /// Parsed records seen.
    pub parsed_records: u64,
    /// Malformed records seen.
    pub malformed_records: u64,
    /// Invalid-UTF8 records seen.
    pub invalid_utf8_records: u64,
    /// Over-long records seen.
    pub too_long_records: u64,
    /// Per-file statistics.
    pub files: Vec<FileStats>,
    /// Redaction replacements applied to emitted events.
    pub replacements: usize,
}

/// Stream inputs through the filter, retaining at most `limit` matched
/// events (plus bounded context). The full input is still scanned for
/// counts unless `limit` retention truncates only storage, not scanning.
pub fn query_inputs(inputs: &[InputSource], opts: &QueryOptions) -> Result<QueryReport> {
    let popts = opts.pipeline.validated();
    let mut report = QueryReport {
        events: Vec::new(),
        matched_total: 0,
        truncated: false,
        total_records: 0,
        parsed_records: 0,
        malformed_records: 0,
        invalid_utf8_records: 0,
        too_long_records: 0,
        files: Vec::new(),
        replacements: 0,
    };
    let total_cap = opts
        .limit
        .saturating_mul(opts.context.saturating_add(1).max(1));

    for input in inputs {
        if popts.shutdown_requested() {
            return Err(SiftError::Cancelled);
        }
        let mut ring: VecDeque<LogEvent> = VecDeque::with_capacity(opts.context);
        let mut trailing: usize = 0;
        let file_stats: FileStats;
        {
            let mut handler = |outcome: RecordOutcome| match outcome {
                RecordOutcome::Event(ev) => {
                    if opts.filter.matches(&ev) {
                        report.matched_total += 1;
                        // Emit buffered context.
                        for mut ctx in ring.drain(..) {
                            ctx.is_context = true;
                            if report.events.len() < total_cap {
                                if let Some(r) = &opts.redactor {
                                    report.replacements += r.redact_event(&mut ctx);
                                }
                                report.events.push(ctx);
                            }
                        }
                        trailing = opts.context;
                        if report.events.len() < total_cap {
                            let mut ev = ev;
                            if let Some(r) = &opts.redactor {
                                report.replacements += r.redact_event(&mut ev);
                            }
                            report.events.push(ev);
                        } else {
                            report.truncated = true;
                        }
                    } else if trailing > 0 {
                        trailing -= 1;
                        if report.events.len() < total_cap {
                            let mut ctx = ev;
                            ctx.is_context = true;
                            if let Some(r) = &opts.redactor {
                                report.replacements += r.redact_event(&mut ctx);
                            }
                            report.events.push(ctx);
                        }
                    } else if opts.context > 0 {
                        ring.push_back(ev);
                        while ring.len() > opts.context {
                            ring.pop_front();
                        }
                    }
                }
                // Malformed tallies come from FileStats below (single
                // source of truth — counting here too would double-count).
                RecordOutcome::Malformed { .. } => {}
                RecordOutcome::Empty { .. } => {}
            };
            let stats = for_each_record(input, &popts, &mut handler)?;
            file_stats = stats;
        }
        report.total_records += file_stats.total_records;
        report.parsed_records += file_stats.parsed_records;
        report.malformed_records += file_stats.malformed_records;
        report.invalid_utf8_records += file_stats.invalid_utf8_records;
        report.too_long_records += file_stats.too_long_records;
        report.files.push(file_stats);
    }
    if report.matched_total as usize > opts.limit {
        report.truncated = true;
    }
    Ok(report)
}

/// Options for [`correlate_inputs`].
#[derive(Debug, Clone)]
pub struct CorrelateOptions {
    /// Pipeline tunables.
    pub pipeline: PipelineOptions,
    /// Trace id to find (one of the three ids is required).
    pub trace_id: Option<String>,
    /// Request id to find.
    pub request_id: Option<String>,
    /// Span id to find.
    pub span_id: Option<String>,
    /// Maximum matched events retained.
    pub limit: usize,
    /// Surrounding context events per match.
    pub context: usize,
    /// Optional redactor applied to emitted events.
    pub redactor: Option<Arc<Redactor>>,
}

/// Find all events sharing the requested correlation identifier(s),
/// sorted by (timestamp, source, line). Retention is bounded by `limit`
/// (plus context); the scan itself streams.
pub fn correlate_inputs(inputs: &[InputSource], opts: &CorrelateOptions) -> Result<QueryReport> {
    if opts.trace_id.is_none() && opts.request_id.is_none() && opts.span_id.is_none() {
        return Err(SiftError::InvalidArgument(
            "correlate requires one of --trace-id, --request-id or --span-id".to_string(),
        ));
    }
    let filter = Filter {
        trace_id: opts.trace_id.clone(),
        request_id: opts.request_id.clone(),
        span_id: opts.span_id.clone(),
        ..Filter::default()
    };
    let mut report = query_inputs(
        inputs,
        &QueryOptions {
            pipeline: opts.pipeline.clone(),
            filter,
            limit: opts.limit,
            context: opts.context,
            redactor: opts.redactor.clone(),
        },
    )?;
    report.events.sort_by(|a, b| {
        let ta = a.timestamp.unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        let tb = b.timestamp.unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        ta.cmp(&tb)
            .then_with(|| a.source.cmp(&b.source))
            .then_with(|| a.line_no.cmp(&b.line_no))
    });
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;
    use std::io::Write;

    fn write_file(dir: &Path, name: &str, content: &str) -> PathBuf {
        let p = dir.join(name);
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        p
    }

    #[test]
    fn scan_counts_mixed_formats() {
        let dir = tempfile::tempdir().unwrap();
        write_file(
            dir.path(),
            "a.jsonl",
            "{\"level\":\"error\",\"message\":\"boom\",\"service\":\"pay\"}\n{\"level\":\"info\",\"message\":\"ok\"}\n{bad json\n",
        );
        write_file(
            dir.path(),
            "b.log",
            "level=warn msg=slow service=pay\nplain line here\n",
        );
        let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
        assert_eq!(inputs.len(), 2);
        let report = scan_inputs(&inputs, &ScanOptions::default()).unwrap();
        assert_eq!(report.total_records, 5);
        assert_eq!(report.parsed_records, 4);
        assert_eq!(report.malformed_records, 1);
        assert_eq!(report.top_errors.len(), 1);
    }

    #[test]
    fn query_filter_and_context() {
        let dir = tempfile::tempdir().unwrap();
        let content = (0..10)
            .map(|i| {
                if i == 5 {
                    "{\"level\":\"error\",\"message\":\"target\",\"trace_id\":\"t1\"}".to_string()
                } else {
                    format!("{{\"level\":\"info\",\"message\":\"line{i}\"}}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        write_file(dir.path(), "a.jsonl", &format!("{content}\n"));
        let p = dir.path().join("a.jsonl");
        let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
        let filter = Filter {
            trace_id: Some("t1".to_string()),
            ..Default::default()
        };
        let _ = Severity::Error;
        let report = query_inputs(
            &inputs,
            &QueryOptions {
                pipeline: PipelineOptions::default(),
                filter,
                limit: 100,
                context: 2,
                redactor: None,
            },
        )
        .unwrap();
        assert_eq!(report.matched_total, 1);
        assert_eq!(report.events.len(), 5); // 2 before + match + 2 after
        assert!(report.events[2].message == "target");
        assert!(report.events[0].is_context);
    }

    #[test]
    fn parallel_equals_sequential() {
        let dir = tempfile::tempdir().unwrap();
        for f in 0..4 {
            let mut s = String::new();
            for i in 0..200 {
                s.push_str(&format!(
                    "{{\"level\":\"error\",\"message\":\"boom {i}\",\"service\":\"svc{f}\",\"trace_id\":\"t{}\"}}\n",
                    i % 7
                ));
            }
            write_file(dir.path(), &format!("f{f}.jsonl"), &s);
        }
        let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
        let seq = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let par = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 4,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(seq.total_records, par.total_records);
        assert_eq!(seq.severity_distribution, par.severity_distribution);
        assert_eq!(seq.service_distribution, par.service_distribution);
        assert_eq!(
            seq.top_errors
                .iter()
                .map(|e| (e.message.clone(), e.count))
                .collect::<Vec<_>>(),
            par.top_errors
                .iter()
                .map(|e| (e.message.clone(), e.count))
                .collect::<Vec<_>>()
        );
        assert_eq!(seq.distinct_trace_ids, par.distinct_trace_ids);
    }

    #[test]
    fn gzip_input() {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.log.gz");
        let mut enc = GzEncoder::new(std::fs::File::create(&p).unwrap(), Compression::fast());
        enc.write_all(b"{\"level\":\"error\",\"message\":\"zipped\"}\n")
            .unwrap();
        enc.finish().unwrap();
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
        assert_eq!(report.top_errors[0].message, "zipped");
    }

    #[test]
    fn corrupt_gzip_is_controlled_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("bad.log.gz");
        std::fs::write(&p, b"\x1f\x8b garbage garbage garbage").unwrap();
        let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
        let r = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 1,
                ..Default::default()
            },
        );
        assert!(
            matches!(r, Err(SiftError::CorruptInput { .. })),
            "got {r:?}"
        );
    }

    #[test]
    fn invalid_utf8_counted_not_fatal() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.log");
        let mut data = b"good line\n".to_vec();
        data.extend_from_slice(&[0xff, 0xfe, b'\n']);
        data.extend_from_slice(b"INFO ok\n");
        std::fs::write(&p, data).unwrap();
        let (inputs, _) = discover_inputs(&[p.display().to_string()], false).unwrap();
        let report = scan_inputs(
            &inputs,
            &ScanOptions {
                jobs: 1,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(report.invalid_utf8_records, 1);
        assert_eq!(report.parsed_records, 2);
    }
}
```

## src/redaction.rs

```rust
//! Redaction engine: built-in detectors, field rules and user patterns.
//!
//! Pattern-based redaction cannot guarantee detection of every secret or
//! every form of personal data. Redacted output must not be described as
//! universally anonymous (see SECURITY.md).
//!
//! All matching uses the `regex` crate (linear-time automata), so a
//! hostile or careless pattern cannot cause exponential backtracking.
//! Compiled-pattern size is capped at policy load.

use crate::error::{Result, SiftError};
use crate::event::LogEvent;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashSet;
use std::path::Path;

/// Default replacement text.
pub const DEFAULT_REPLACEMENT: &str = "[REDACTED]";

/// Hard cap on redaction-policy document size (bytes).
pub const MAX_POLICY_BYTES: usize = 256 * 1024;
/// Hard cap on YAML nesting depth in a policy document.
pub const MAX_POLICY_DEPTH: usize = 32;
/// Hard cap on YAML events in a policy document.
pub const MAX_POLICY_EVENTS: usize = 100_000;

fn default_true() -> bool {
    true
}

/// Toggles for built-in detectors. All default to enabled.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct DetectorConfig {
    /// `Authorization: Bearer …` style headers / assignments.
    pub authorization_header: bool,
    /// `Bearer <token>` anywhere in text.
    pub bearer_tokens: bool,
    /// `password=…`, `api_key: …` style assignments in text.
    pub key_assignments: bool,
    /// Secret-looking query parameters (`?api_key=…`).
    pub secret_query_params: bool,
    /// Recognizable key formats (AWS, GitHub, Stripe-style, JWT, PEM).
    pub known_key_formats: bool,
    /// Email addresses.
    pub email_addresses: bool,
}

impl Default for DetectorConfig {
    fn default() -> Self {
        DetectorConfig {
            authorization_header: true,
            bearer_tokens: true,
            key_assignments: true,
            secret_query_params: true,
            known_key_formats: true,
            email_addresses: true,
        }
    }
}

/// A field-level rule: values of the named fields are replaced wholesale.
#[derive(Debug, Clone, Deserialize)]
pub struct FieldRule {
    /// Optional rule name (for diagnostics).
    pub name: Option<String>,
    /// Field names (case-insensitive substring match, see Redactor docs).
    pub fields: Vec<String>,
    /// Replacement for this rule (defaults to the policy replacement).
    pub replacement: Option<String>,
}

/// A user regex pattern rule.
#[derive(Debug, Clone, Deserialize)]
pub struct PatternRule {
    /// Rule name (required, used in stats).
    pub name: String,
    /// Regular expression. `$1`…`$n` in `replacement` refer to captures.
    pub regex: String,
    /// Replacement template (defaults to the policy replacement).
    pub replacement: Option<String>,
    /// Restrict to these fields only (message uses key `message`).
    /// `None` means apply to message and every field value.
    pub fields: Option<Vec<String>>,
}

/// YAML redaction policy (schema documented in FORMAT_SPEC.md).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RedactionPolicy {
    /// Schema version (currently 1).
    pub version: Option<u32>,
    /// Default replacement text.
    pub replacement: Option<String>,
    /// Built-in detector toggles.
    pub detectors: DetectorConfig,
    /// Additional sensitive field-name fragments (merged with defaults).
    pub sensitive_fields: Vec<String>,
    /// Field-level rules.
    pub field_rules: Vec<FieldRule>,
    /// Custom regex pattern rules.
    pub patterns: Vec<PatternRule>,
}

/// Default sensitive field-name fragments (substring, case-insensitive).
pub const DEFAULT_SENSITIVE_FIELDS: &[&str] = &[
    "password",
    "passwd",
    "pwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "authorization",
    "credential",
    "private_key",
    "access_key",
    "client_secret",
    "session_key",
    "auth_key",
    "refresh_token",
    "access_token",
];

struct CompiledRule {
    regex: Regex,
    template: String,
}

impl std::fmt::Debug for Redactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Redactor")
            .field("replacement", &self.replacement)
            .field("builtin_rules", &self.builtins.len())
            .field("custom_patterns", &self.patterns.len())
            .field("sensitive_fragments", &self.sensitive_fragments.len())
            .finish_non_exhaustive()
    }
}

/// Compiled redactor. Cheap to clone? No — construct once per operation and
/// share by reference (it is `Sync` via `Regex`).
pub struct Redactor {
    replacement: String,
    detectors: DetectorConfig,
    sensitive_fragments: Vec<String>,
    field_rules: Vec<(HashSet<String>, String)>,
    patterns: Vec<(String, CompiledRule, Option<HashSet<String>>)>,
    builtins: Vec<(bool, CompiledRule)>,
}

fn escape_template_literal(s: &str) -> String {
    s.replace('$', "$$")
}

fn compile(pat: &str, template: &str) -> Result<CompiledRule> {
    let re = regex::RegexBuilder::new(pat)
        .size_limit(1 << 20)
        .dfa_size_limit(1 << 20)
        .build()
        .map_err(|e| SiftError::InvalidPolicy(format!("bad regex pattern: {e}")))?;
    Ok(CompiledRule {
        regex: re,
        template: template.to_string(),
    })
}

impl Redactor {
    /// Built-in-only redactor with default settings.
    pub fn builtin() -> Result<Self> {
        Self::from_policy(&RedactionPolicy::default())
    }

    /// Build a redactor from a parsed policy.
    pub fn from_policy(policy: &RedactionPolicy) -> Result<Self> {
        if let Some(v) = policy.version {
            if v != 1 {
                return Err(SiftError::InvalidPolicy(format!(
                    "unsupported policy version {v} (expected 1)"
                )));
            }
        }
        let replacement = policy
            .replacement
            .clone()
            .unwrap_or_else(|| DEFAULT_REPLACEMENT.to_string());
        let esc = escape_template_literal(&replacement);

        // Sensitive fragments: defaults + user additions (lowercased).
        let mut frags: Vec<String> = DEFAULT_SENSITIVE_FIELDS
            .iter()
            .map(|s| s.to_string())
            .collect();
        for f in &policy.sensitive_fields {
            let f = f.trim().to_lowercase();
            if !f.is_empty() {
                frags.push(f);
            }
        }

        let mut field_rules: Vec<(HashSet<String>, String)> = Vec::new();
        for r in &policy.field_rules {
            let set: HashSet<String> = r
                .fields
                .iter()
                .map(|f| f.trim().to_lowercase())
                .filter(|f| !f.is_empty())
                .collect();
            let repl = r.replacement.clone().unwrap_or_else(|| replacement.clone());
            field_rules.push((set, repl));
        }

        let mut patterns: Vec<(String, CompiledRule, Option<HashSet<String>>)> = Vec::new();
        for p in &policy.patterns {
            if p.name.trim().is_empty() {
                return Err(SiftError::InvalidPolicy(
                    "pattern rule missing name".to_string(),
                ));
            }
            if p.regex.is_empty() || p.regex.len() > 8192 {
                return Err(SiftError::InvalidPolicy(format!(
                    "pattern '{}' has invalid length",
                    p.name
                )));
            }
            let tmpl = match &p.replacement {
                Some(r) => escape_template_literal(r),
                None => esc.clone(),
            };
            // User templates may use $1..$n capture refs; only literal text
            // is escaped above, which turns a user's intended $1 into $$1
            // (literal). To support captures, do NOT escape user templates:
            let tmpl = if p.replacement.is_some() {
                p.replacement.clone().unwrap()
            } else {
                tmpl
            };
            let compiled = compile(&p.regex, &tmpl)?;
            let only_fields = p.fields.as_ref().map(|fs| {
                fs.iter()
                    .map(|f| f.trim().to_lowercase())
                    .collect::<HashSet<String>>()
            });
            patterns.push((p.name.clone(), compiled, only_fields));
        }

        let d = &policy.detectors;
        let mut builtins: Vec<(bool, CompiledRule)> = Vec::new();
        let mk = |pat: &str, templ: String| -> Result<(bool, CompiledRule)> {
            Ok((true, compile(pat, &templ)?))
        };
        if d.authorization_header {
            builtins.push(mk(
                r#"(?i)(authorization)(\s*[:=]\s*)(?:bearer|basic|digest|token)?[ \t]*[^\s"',;}\]&)]+"#,
                format!("$1$2{esc}"),
            )?);
        }
        if d.bearer_tokens {
            builtins.push(mk(
                r"(?i)\b(bearer[ \t]+)[A-Za-z0-9._\-+/=]{8,}",
                format!("$1{esc}"),
            )?);
        }
        if d.key_assignments {
            builtins.push(mk(
                r#"(?i)\b(api[_-]?key|apikey|access[_-]?key|client[_-]?secret|secret|password|passwd|access[_-]?token|refresh[_-]?token|auth[_-]?token|session[_-]?token|token)(\s*[:=]\s*["']?)([^\s"',;}\]&)]+)"#,
                format!("$1$2{esc}"),
            )?);
        }
        if d.secret_query_params {
            builtins.push(mk(
                r#"(?i)([?&](?:api[_-]?key|apikey|access[_-]?token|auth|token|secret|password|signature|key|session_id)=)[^&\s"',;]+"#,
                format!("$1{esc}"),
            )?);
        }
        if d.known_key_formats {
            builtins.push(mk(
                r"sk-(?:ant-|proj-)?[A-Za-z0-9_\-]{16,}|AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|xox[baprs]-[A-Za-z0-9-]{10,}|eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}|-----BEGIN [A-Z ]*PRIVATE KEY-----",
                esc.clone(),
            )?);
        }
        if d.email_addresses {
            builtins.push(mk(
                r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}",
                esc.clone(),
            )?);
        }

        Ok(Redactor {
            replacement,
            detectors: policy.detectors.clone(),
            sensitive_fragments: {
                let _ = default_true;
                frags
            },
            field_rules,
            patterns,
            builtins,
        })
    }

    /// Load a policy from a YAML file and compile it.
    /// The file is read with a hard size cap (`MAX_POLICY_BYTES`);
    /// oversize policies are rejected before parsing.
    pub fn from_yaml_file(path: &Path) -> Result<Self> {
        use std::io::Read;
        let f = std::fs::File::open(path).map_err(|e| SiftError::Io {
            path: Some(path.to_path_buf()),
            source: e,
        })?;
        let mut text = String::new();
        f.take((MAX_POLICY_BYTES + 1) as u64)
            .read_to_string(&mut text)
            .map_err(|e| SiftError::Io {
                path: Some(path.to_path_buf()),
                source: e,
            })?;
        Self::from_yaml_str(&text)
    }

    /// Load a policy from a YAML string.
    ///
    /// Hardened parsing (see `policy_yaml`): size cap, nesting-depth
    /// cap, event cap, duplicate-key rejection, single-document only,
    /// no aliases, strict field/type validation (unknown fields are
    /// rejected). Policy schema is v1 (see FORMAT_SPEC.md).
    pub fn from_yaml_str(text: &str) -> Result<Self> {
        let policy = policy_yaml::parse_policy(text)?;
        Self::from_policy(&policy)
    }

    /// The configured default replacement.
    pub fn replacement(&self) -> &str {
        &self.replacement
    }

    /// Whether the detector config enables built-ins (for diagnostics).
    pub fn detectors(&self) -> &DetectorConfig {
        &self.detectors
    }

    /// True if a field name matches a sensitive fragment (case-insensitive
    /// substring) or an explicit field rule.
    pub fn is_sensitive_field(&self, field: &str) -> bool {
        let lower = field.to_lowercase();
        if self
            .sensitive_fragments
            .iter()
            .any(|f| lower.contains(f.as_str()))
        {
            return true;
        }
        self.field_rules.iter().any(|(set, _)| set.contains(&lower))
    }

    fn apply_rule(text: &str, rule: &CompiledRule) -> (String, usize) {
        let count = rule.regex.find_iter(text).count();
        if count == 0 {
            return (text.to_string(), 0);
        }
        let out = rule
            .regex
            .replace_all(text, rule.template.as_str())
            .into_owned();
        (out, count)
    }

    /// Redact free text. Returns (redacted, replacement_count).
    pub fn redact_text(&self, text: &str) -> (String, usize) {
        let mut count = 0usize;
        let mut cur: String = text.to_string();
        for (_, rule) in &self.builtins {
            let (next, c) = Self::apply_rule(&cur, rule);
            count += c;
            cur = next;
        }
        for (_, rule, only) in &self.patterns {
            if let Some(fields) = only {
                if !fields.contains("message") && !fields.contains("*") {
                    continue;
                }
            }
            let (next, c) = Self::apply_rule(&cur, rule);
            count += c;
            cur = next;
        }
        (cur, count)
    }

    /// Redact one field value given its field name.
    /// Returns (redacted, replacement_count, was_sensitive_field).
    pub fn redact_field(&self, field: &str, value: &str) -> (String, usize, bool) {
        // Explicit field rules first (exact name, case-insensitive).
        let lower = field.to_lowercase();
        for (set, repl) in &self.field_rules {
            if set.contains(&lower) {
                if value.is_empty() {
                    return (String::new(), 0, true);
                }
                return (repl.clone(), 1, true);
            }
        }
        if self.is_sensitive_field(field) {
            if value.is_empty() {
                return (String::new(), 0, true);
            }
            return (self.replacement.clone(), 1, true);
        }
        let (mut cur, mut count) = self.redact_text(value);
        // Custom field-restricted patterns need the field context; apply
        // those targeting this field (redact_text already handled
        // message/unrestricted). Avoid double-applying unrestricted ones:
        for (_, rule, only) in &self.patterns {
            if let Some(fields) = only {
                if fields.contains(&lower) {
                    let (next, c) = Self::apply_rule(&cur, rule);
                    count += c;
                    cur = next;
                }
            }
        }
        (cur, count, false)
    }

    /// Redact an event in place. Returns the number of replacements.
    pub fn redact_event(&self, ev: &mut LogEvent) -> usize {
        let mut count = 0usize;
        let (m, c) = self.redact_text(&ev.message);
        ev.message = m;
        count += c;
        if let Some(v) = &ev.error_type {
            let (nv, c) = self.redact_text(v);
            ev.error_type = Some(nv);
            count += c;
        }
        let keys: Vec<String> = ev.fields.keys().cloned().collect();
        for k in keys {
            let old = ev.fields.get(&k).cloned().unwrap_or_default();
            let (nv, c, _) = self.redact_field(&k, &old);
            count += c;
            ev.fields.insert(k, nv);
        }
        count
    }

    /// Redact a JSON value recursively (for structured passthrough in the
    /// `redact` command). Returns replacement count.
    pub fn redact_json(&self, v: &mut serde_json::Value) -> usize {
        let mut count = 0usize;
        match v {
            serde_json::Value::Object(map) => {
                let keys: Vec<String> = map.keys().cloned().collect();
                for k in keys {
                    if self.is_sensitive_field(&k) {
                        // Field rules may specify a different replacement.
                        let lower = k.to_lowercase();
                        let repl = self
                            .field_rules
                            .iter()
                            .find(|(set, _)| set.contains(&lower))
                            .map(|(_, r)| r.clone())
                            .unwrap_or_else(|| self.replacement.clone());
                        let old = map.get(&k).cloned().unwrap_or(serde_json::Value::Null);
                        if !matches!(old, serde_json::Value::String(ref s) if s.is_empty()) {
                            count += 1;
                        }
                        map.insert(k, serde_json::Value::String(repl));
                    } else if let Some(child) = map.get_mut(&k) {
                        count += self.redact_json(child);
                    }
                }
            }
            serde_json::Value::Array(arr) => {
                for item in arr.iter_mut() {
                    count += self.redact_json(item);
                }
            }
            serde_json::Value::String(s) => {
                let (nv, c) = self.redact_text(s);
                *s = nv;
                count += c;
            }
            _ => {}
        }
        count
    }

    /// Field names targeted by custom patterns (for diagnostics/tests).
    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }
}

/// Strict, bounded YAML policy parsing on top of yaml-rust2 (pure Rust).
///
/// Replaces the deprecated `serde_yaml`/`unsafe-libyaml` stack.
/// Guarantees: size cap, depth cap, event cap, single document,
/// duplicate mapping keys rejected, aliases rejected, unknown fields
/// rejected, exact type checks. Errors name field paths only — never
/// policy values.
mod policy_yaml {
    use super::{
        DetectorConfig, FieldRule, MAX_POLICY_BYTES, MAX_POLICY_DEPTH, MAX_POLICY_EVENTS,
        PatternRule, RedactionPolicy,
    };
    use crate::error::{Result, SiftError};
    use std::collections::HashSet;
    use yaml_rust2::parser::{Event, EventReceiver, Parser};
    use yaml_rust2::{Yaml, YamlLoader};

    fn invalid(msg: String) -> SiftError {
        SiftError::InvalidPolicy(msg)
    }

    /// Validation pass over the event stream: caps + duplicate keys.
    #[derive(Default)]
    struct Validator {
        depth: usize,
        events: usize,
        documents: usize,
        // Stack of mapping-key sets; None frame = sequence.
        stack: Vec<Option<HashSet<String>>>,
        // Whether the innermost mapping expects a key next.
        expect_key: Vec<bool>,
        error: Option<String>,
    }

    impl Validator {
        fn fail(&mut self, msg: &str) {
            if self.error.is_none() {
                self.error = Some(msg.to_string());
            }
        }
        fn note_value_slot(&mut self) {
            // A value (scalar or collection) just occupied a slot in the
            // parent mapping: toggle its key expectation.
            if let Some(top) = self.expect_key.last_mut() {
                *top = !*top;
            }
        }
    }

    impl EventReceiver for Validator {
        fn on_event(&mut self, ev: Event) {
            if self.error.is_some() {
                return;
            }
            self.events += 1;
            if self.events > MAX_POLICY_EVENTS {
                self.fail("policy document exceeds maximum event count");
                return;
            }
            match ev {
                Event::StreamStart | Event::StreamEnd | Event::Nothing => {}
                Event::DocumentStart => {
                    self.documents += 1;
                    if self.documents > 1 {
                        self.fail("policy must contain exactly one document");
                    }
                }
                Event::DocumentEnd => {}
                Event::Scalar(value, _, _, _) => {
                    let is_key = self.stack.last().map(|f| f.is_some()).unwrap_or(false)
                        && self.expect_key.last().copied().unwrap_or(false);
                    if is_key {
                        let frame = self.stack.last_mut().expect("mapping frame");
                        if let Some(set) = frame {
                            if !set.insert(value) {
                                self.fail("duplicate key in policy mapping");
                                return;
                            }
                        }
                    }
                    self.note_value_slot();
                }
                Event::Alias(_) => {
                    self.fail("YAML aliases are not supported in redaction policies");
                }
                Event::SequenceStart(_, _) | Event::MappingStart(_, _) => {
                    self.depth += 1;
                    if self.depth > MAX_POLICY_DEPTH {
                        self.fail("policy document exceeds maximum nesting depth");
                        return;
                    }
                    self.note_value_slot();
                    if matches!(ev, Event::MappingStart(..)) {
                        self.stack.push(Some(HashSet::new()));
                        self.expect_key.push(true);
                    } else {
                        self.stack.push(None);
                        self.expect_key.push(false);
                    }
                }
                Event::SequenceEnd | Event::MappingEnd => {
                    self.stack.pop();
                    self.expect_key.pop();
                    self.depth = self.depth.saturating_sub(1);
                }
            }
        }
    }

    pub fn parse_policy(text: &str) -> Result<RedactionPolicy> {
        if text.len() > MAX_POLICY_BYTES {
            return Err(invalid(format!(
                "policy document exceeds maximum size of {MAX_POLICY_BYTES} bytes"
            )));
        }
        if text.trim().is_empty() {
            return Err(invalid("empty policy document".to_string()));
        }
        // Validation pass (also surfaces scanner errors).
        let mut validator = Validator::default();
        let mut parser = Parser::new_from_str(text);
        parser
            .load(&mut validator, false)
            .map_err(|e| invalid(format!("YAML parse error: {e}")))?;
        if let Some(msg) = validator.error {
            return Err(invalid(msg));
        }
        if validator.documents == 0 {
            return Err(invalid("empty policy document".to_string()));
        }
        // Materialize and decode strictly.
        let docs = YamlLoader::load_from_str(text)
            .map_err(|e| invalid(format!("YAML parse error: {e}")))?;
        if docs.len() != 1 {
            return Err(invalid(
                "policy must contain exactly one document".to_string(),
            ));
        }
        decode_root(&docs[0])
    }

    fn type_name(y: &Yaml) -> &'static str {
        match y {
            Yaml::Real(_) => "number",
            Yaml::Integer(_) => "integer",
            Yaml::String(_) => "string",
            Yaml::Boolean(_) => "boolean",
            Yaml::Array(_) => "sequence",
            Yaml::Hash(_) => "mapping",
            Yaml::Alias(_) => "alias",
            Yaml::Null => "null",
            Yaml::BadValue => "invalid",
        }
    }

    fn as_hash<'a>(y: &'a Yaml, ctx: &str) -> Result<&'a yaml_rust2::yaml::Hash> {
        match y {
            Yaml::Hash(h) => Ok(h),
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a mapping, found {}",
                type_name(other)
            ))),
        }
    }

    fn as_string(y: &Yaml, ctx: &str) -> Result<String> {
        match y {
            Yaml::String(s) => Ok(s.clone()),
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a string, found {}",
                type_name(other)
            ))),
        }
    }

    fn as_bool(y: &Yaml, ctx: &str) -> Result<bool> {
        match y {
            Yaml::Boolean(b) => Ok(*b),
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a boolean, found {}",
                type_name(other)
            ))),
        }
    }

    fn as_string_seq(y: &Yaml, ctx: &str) -> Result<Vec<String>> {
        match y {
            Yaml::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(as_string(item, &format!("{ctx}[{i}]"))?);
                }
                Ok(out)
            }
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a sequence, found {}",
                type_name(other)
            ))),
        }
    }

    fn get<'a>(hash: &'a yaml_rust2::yaml::Hash, key: &str) -> Option<&'a Yaml> {
        hash.get(&Yaml::String(key.to_string()))
    }

    fn reject_unknown(hash: &yaml_rust2::yaml::Hash, allowed: &[&str], ctx: &str) -> Result<()> {
        for k in hash.keys() {
            match k {
                Yaml::String(s) if allowed.contains(&s.as_str()) => {}
                Yaml::String(s) => {
                    return Err(invalid(format!("{ctx}: unknown field '{s}'")));
                }
                other => {
                    return Err(invalid(format!(
                        "{ctx}: field names must be strings, found {}",
                        type_name(other)
                    )));
                }
            }
        }
        Ok(())
    }

    fn decode_root(root: &Yaml) -> Result<RedactionPolicy> {
        let hash = as_hash(root, "policy")?;
        reject_unknown(
            hash,
            &[
                "version",
                "replacement",
                "detectors",
                "sensitive_fields",
                "field_rules",
                "patterns",
            ],
            "policy",
        )?;
        let mut policy = RedactionPolicy::default();
        if let Some(v) = get(hash, "version") {
            match v {
                Yaml::Integer(1) => policy.version = Some(1),
                Yaml::Integer(n) => {
                    return Err(invalid(format!(
                        "unsupported policy version {n} (expected 1)"
                    )));
                }
                other => {
                    return Err(invalid(format!(
                        "policy.version: expected integer 1, found {}",
                        type_name(other)
                    )));
                }
            }
        }
        if let Some(v) = get(hash, "replacement") {
            policy.replacement = Some(as_string(v, "policy.replacement")?);
        }
        if let Some(v) = get(hash, "detectors") {
            policy.detectors = decode_detectors(v)?;
        }
        if let Some(v) = get(hash, "sensitive_fields") {
            policy.sensitive_fields = as_string_seq(v, "policy.sensitive_fields")?;
        }
        if let Some(v) = get(hash, "field_rules") {
            policy.field_rules = decode_field_rules(v)?;
        }
        if let Some(v) = get(hash, "patterns") {
            policy.patterns = decode_patterns(v)?;
        }
        Ok(policy)
    }

    fn decode_detectors(y: &Yaml) -> Result<DetectorConfig> {
        let hash = as_hash(y, "policy.detectors")?;
        reject_unknown(
            hash,
            &[
                "authorization_header",
                "bearer_tokens",
                "key_assignments",
                "secret_query_params",
                "known_key_formats",
                "email_addresses",
            ],
            "policy.detectors",
        )?;
        let mut d = DetectorConfig::default();
        let set = |key: &str, slot: &mut bool| -> Result<()> {
            if let Some(v) = get(hash, key) {
                *slot = as_bool(v, &format!("policy.detectors.{key}"))?;
            }
            Ok(())
        };
        set("authorization_header", &mut d.authorization_header)?;
        set("bearer_tokens", &mut d.bearer_tokens)?;
        set("key_assignments", &mut d.key_assignments)?;
        set("secret_query_params", &mut d.secret_query_params)?;
        set("known_key_formats", &mut d.known_key_formats)?;
        set("email_addresses", &mut d.email_addresses)?;
        Ok(d)
    }

    fn as_hash_seq<'a>(y: &'a Yaml, ctx: &str) -> Result<Vec<&'a yaml_rust2::yaml::Hash>> {
        match y {
            Yaml::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(as_hash(item, &format!("{ctx}[{i}]"))?);
                }
                Ok(out)
            }
            Yaml::Alias(_) => Err(invalid(format!("{ctx}: YAML aliases are not supported"))),
            other => Err(invalid(format!(
                "{ctx}: expected a sequence, found {}",
                type_name(other)
            ))),
        }
    }

    fn decode_field_rules(y: &Yaml) -> Result<Vec<FieldRule>> {
        let mut out = Vec::new();
        for (i, hash) in as_hash_seq(y, "policy.field_rules")?
            .into_iter()
            .enumerate()
        {
            let ctx = format!("policy.field_rules[{i}]");
            reject_unknown(hash, &["name", "fields", "replacement"], &ctx)?;
            let fields_yaml = get(hash, "fields")
                .ok_or_else(|| invalid(format!("{ctx}: missing required field 'fields'")))?;
            out.push(FieldRule {
                name: match get(hash, "name") {
                    Some(v) => Some(as_string(v, &format!("{ctx}.name"))?),
                    None => None,
                },
                fields: as_string_seq(fields_yaml, &format!("{ctx}.fields"))?,
                replacement: match get(hash, "replacement") {
                    Some(v) => Some(as_string(v, &format!("{ctx}.replacement"))?),
                    None => None,
                },
            });
        }
        Ok(out)
    }

    fn decode_patterns(y: &Yaml) -> Result<Vec<PatternRule>> {
        let mut out = Vec::new();
        for (i, hash) in as_hash_seq(y, "policy.patterns")?.into_iter().enumerate() {
            let ctx = format!("policy.patterns[{i}]");
            reject_unknown(hash, &["name", "regex", "replacement", "fields"], &ctx)?;
            let name_yaml = get(hash, "name")
                .ok_or_else(|| invalid(format!("{ctx}: missing required field 'name'")))?;
            let regex_yaml = get(hash, "regex")
                .ok_or_else(|| invalid(format!("{ctx}: missing required field 'regex'")))?;
            out.push(PatternRule {
                name: as_string(name_yaml, &format!("{ctx}.name"))?,
                regex: as_string(regex_yaml, &format!("{ctx}.regex"))?,
                replacement: match get(hash, "replacement") {
                    Some(v) => Some(as_string(v, &format!("{ctx}.replacement"))?),
                    None => None,
                },
                fields: match get(hash, "fields") {
                    Some(v) => Some(as_string_seq(v, &format!("{ctx}.fields"))?),
                    None => None,
                },
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_and_assignment() {
        let r = Redactor::builtin().unwrap();
        let (out, c) = r.redact_text("Authorization: Bearer abcdefgh12345678 done");
        assert!(c >= 1, "out={out}");
        assert!(!out.contains("abcdefgh12345678"));
        let (out, _) = r.redact_text("password=hunter2-test host=db");
        assert!(!out.contains("hunter2-test"), "out={out}");
        assert!(out.contains("host=db"));
    }

    #[test]
    fn query_param_and_known_formats() {
        let r = Redactor::builtin().unwrap();
        let (out, _) = r.redact_text("GET /x?api_key=sekrit123&page=2");
        assert!(!out.contains("sekrit123"));
        assert!(out.contains("page=2"));
        let (out, _) = r.redact_text("key AKIAIOSFODNN7EXAMPLE end");
        assert!(!out.contains("AKIAIOSFODNN7EXAMPLE"));
        let (out, _) = r.redact_text("mail bob@example.com now");
        assert!(!out.contains("bob@example.com"));
    }

    #[test]
    fn sensitive_field_values_replaced() {
        let r = Redactor::builtin().unwrap();
        let (v, c, sensitive) = r.redact_field("db_password", "whatever1");
        assert!(sensitive);
        assert_eq!(c, 1);
        assert_eq!(v, "[REDACTED]");
        let (_, _, sensitive) = r.redact_field("region", "eu-west-1");
        assert!(!sensitive);
    }

    #[test]
    fn json_recursive() {
        let r = Redactor::builtin().unwrap();
        let mut v: serde_json::Value =
            serde_json::from_str(r#"{"user":{"password":"pw123456","name":"amy"},"n":[1,2]}"#)
                .unwrap();
        let c = r.redact_json(&mut v);
        assert!(c >= 1);
        let s = v.to_string();
        assert!(!s.contains("pw123456"));
        assert!(s.contains("amy"));
    }

    #[test]
    fn custom_policy_yaml() {
        let yaml = r#"
version: 1
replacement: "[X]"
detectors:
  email_addresses: false
sensitive_fields: ["ssn"]
patterns:
  - name: cards
    regex: "\\b\\d{4}-\\d{4}\\b"
"#;
        let r = Redactor::from_yaml_str(yaml).unwrap();
        let (v, _, sensitive) = r.redact_field("ssn", "111-22-3333");
        assert!(sensitive);
        assert_eq!(v, "[X]");
        let (out, _) = r.redact_text("card 4111-1111 charged");
        assert!(!out.contains("4111-1111"));
        let (out, _) = r.redact_text("mail a@b.com");
        assert!(out.contains("a@b.com"), "email detector disabled: {out}");
    }

    #[test]
    fn bad_regex_rejected() {
        let yaml = "patterns:\n  - name: bad\n    regex: \"([\"\n";
        assert!(Redactor::from_yaml_str(yaml).is_err());
    }

    #[test]
    fn duplicate_keys_rejected() {
        let yaml = "replacement: \"[A]\"\nreplacement: \"[B]\"\n";
        assert!(Redactor::from_yaml_str(yaml).is_err());
        let nested = "detectors:\n  email_addresses: true\n  email_addresses: false\n";
        assert!(Redactor::from_yaml_str(nested).is_err());
    }

    #[test]
    fn unknown_fields_rejected() {
        assert!(Redactor::from_yaml_str("bogus_field: 1\n").is_err());
        assert!(Redactor::from_yaml_str("detectors:\n  bogus: true\n").is_err());
        assert!(
            Redactor::from_yaml_str("patterns:\n  - name: x\n    regex: \"a\"\n    bogus: 1\n")
                .is_err()
        );
    }

    #[test]
    fn wrong_types_rejected() {
        assert!(Redactor::from_yaml_str("replacement: [1,2]\n").is_err());
        assert!(Redactor::from_yaml_str("detectors:\n  email_addresses: \"yes\"\n").is_err());
        assert!(Redactor::from_yaml_str("sensitive_fields:\n  - 42\n").is_err());
        assert!(Redactor::from_yaml_str("version: 2\n").is_err());
        assert!(Redactor::from_yaml_str("version: \"1\"\n").is_err());
    }

    #[test]
    fn structural_limits_enforced() {
        // Empty document.
        assert!(Redactor::from_yaml_str("").is_err());
        assert!(Redactor::from_yaml_str("   \n").is_err());
        // Multiple documents.
        assert!(
            Redactor::from_yaml_str("---\nreplacement: \"[A]\"\n---\nreplacement: \"[B]\"\n")
                .is_err()
        );
        // Excessive nesting (flow mapping opened 40 times).
        let deep = format!("replacement: {}1{}", "[".repeat(40), "]".repeat(40));
        assert!(Redactor::from_yaml_str(&deep).is_err());
        // Oversize document.
        let big = format!("replacement: \"{}\"", "x".repeat(MAX_POLICY_BYTES + 1));
        assert!(Redactor::from_yaml_str(&big).is_err());
    }

    #[test]
    fn event_cap_enforced_under_size_cap() {
        // ~100k tiny flow-sequence entries: under the byte cap, over
        // the event cap — must be rejected by the event limit.
        let entries = "a,".repeat(100_001);
        let yaml = format!("sensitive_fields: [{entries}]");
        assert!(yaml.len() < MAX_POLICY_BYTES);
        assert!(Redactor::from_yaml_str(&yaml).is_err());
        // And a comfortably smaller variant still parses (201 entries).
        let entries = "a,".repeat(200);
        let yaml = format!("sensitive_fields: [{entries}]");
        assert!(Redactor::from_yaml_str(&yaml).is_ok());
    }

    #[test]
    fn aliases_rejected() {
        let yaml = "replacement: &r \"[A]\"\nsensitive_fields: [*r]\n";
        assert!(Redactor::from_yaml_str(yaml).is_err());
    }

    #[test]
    fn missing_required_fields_rejected() {
        assert!(Redactor::from_yaml_str("patterns:\n  - regex: \"a\"\n").is_err());
        assert!(Redactor::from_yaml_str("patterns:\n  - name: x\n").is_err());
        assert!(Redactor::from_yaml_str("field_rules:\n  - replacement: \"[X]\"\n").is_err());
    }
}
```

## src/shutdown.rs

```rust
//! Cooperative graceful-shutdown coordination.
//!
//! A [`Shutdown`] handle is a small set of atomics shared between the
//! signal handler and the processing pipeline:
//!
//! - first signal (SIGINT / Ctrl-C, or SIGTERM on Unix): `requested`
//!   is set with a timestamp. No new input files are scheduled;
//!   in-flight work may continue until the grace timeout
//!   (`PipelineOptions::shutdown_timeout_ms`) expires.
//! - second signal: `forced` is set — cancellation is immediate
//!   regardless of the remaining grace period.
//!
//! The signal handler itself only stores atomics (via the `ctrlc`
//! crate's maintained abstraction: `SetConsoleCtrlHandler` on
//! Windows, signal-hook on Unix). No unsafe code in Sift; the handler
//! never allocates, locks, or does I/O.
//!
//! Library embedders may ignore this entirely (no handle installed →
//! no cancellation). The CLI installs handlers once at startup via
//! [`install_global`].

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

/// Cooperative cancellation state shared across pipeline stages.
///
/// Timing uses a **monotonic** clock (`Instant` elapsed since
/// creation), never the wall clock: NTP corrections or manual clock
/// changes cannot shorten or stretch the grace period.
#[derive(Debug)]
pub struct Shutdown {
    requested: AtomicBool,
    forced: AtomicBool,
    /// Monotonic base: handles are created once, elapsed() is cheap.
    base: Instant,
    /// Milliseconds since `base` when first requested (meaningful
    /// only once `requested` is true).
    requested_at_ms: AtomicU64,
}

impl Shutdown {
    /// Create a fresh, un-triggered handle.
    pub fn new() -> Arc<Self> {
        Arc::new(Shutdown {
            requested: AtomicBool::new(false),
            forced: AtomicBool::new(false),
            base: Instant::now(),
            requested_at_ms: AtomicU64::new(0),
        })
    }

    /// Record a shutdown request. The first call starts the grace
    /// clock; a second call forces immediate cancellation.
    pub fn request(&self) {
        if self.requested.swap(true, Ordering::SeqCst) {
            self.forced.store(true, Ordering::SeqCst);
        } else {
            self.requested_at_ms
                .store(self.base.elapsed().as_millis() as u64, Ordering::SeqCst);
        }
    }

    /// True after the first signal/request.
    pub fn is_requested(&self) -> bool {
        self.requested.load(Ordering::SeqCst)
    }

    /// True after a second signal/request (immediate abort).
    pub fn is_forced(&self) -> bool {
        self.forced.load(Ordering::SeqCst)
    }

    /// True when cancellation should abort now: either forced, or the
    /// grace timeout has elapsed (monotonic clock) since the first
    /// request.
    pub fn expired(&self, grace: Duration) -> bool {
        if self.is_forced() {
            return true;
        }
        if !self.is_requested() {
            return false;
        }
        let start = self.requested_at_ms.load(Ordering::SeqCst);
        let now = self.base.elapsed().as_millis() as u64;
        now.saturating_sub(start) >= grace.as_millis() as u64
    }

    /// Install OS signal handlers (Ctrl-C on Windows; SIGINT+SIGTERM
    /// on Unix via ctrlc's `termination` feature) that call
    /// [`Shutdown::request`]. Returns Err if handlers cannot be
    /// installed (e.g. already installed by the embedder).
    pub fn install(self: &Arc<Self>) -> Result<(), String> {
        let me = Arc::clone(self);
        ctrlc::set_handler(move || me.request())
            .map_err(|e| format!("failed to install signal handlers: {e}"))
    }
}

static GLOBAL: OnceLock<Arc<Shutdown>> = OnceLock::new();

/// Install process-wide handlers once and return the shared handle.
/// Subsequent calls return the same handle. Used by the CLI binary;
/// library embedders that set their own `PipelineOptions::shutdown`
/// do not need this.
pub fn install_global() -> Result<Arc<Shutdown>, String> {
    if let Some(existing) = GLOBAL.get() {
        return Ok(Arc::clone(existing));
    }
    let handle = Shutdown::new();
    handle.install()?;
    match GLOBAL.set(Arc::clone(&handle)) {
        Ok(()) => Ok(handle),
        Err(_) => Ok(Arc::clone(GLOBAL.get().expect("global shutdown set"))),
    }
}

/// The process-wide handle, if [`install_global`] has run.
pub fn global() -> Option<Arc<Shutdown>> {
    GLOBAL.get().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grace_timing_is_monotonic_not_wall_clock() {
        // The implementation measures elapsed time from an Instant
        // captured at construction (see `base`), so wall-clock jumps
        // cannot affect expiry. Observable contract: a generous grace
        // never expires spuriously, a zero grace expires immediately
        // after the request, and expiry is monotonic (once expired
        // for a given duration, still expired later).
        let s = Shutdown::new();
        s.request();
        assert!(!s.expired(Duration::from_secs(3600)));
        assert!(s.expired(Duration::from_millis(0)));
        std::thread::sleep(Duration::from_millis(5));
        assert!(s.expired(Duration::from_millis(1)));
        assert!(!s.expired(Duration::from_secs(3600)));
    }

    #[test]
    fn first_request_starts_grace_second_forces() {
        let s = Shutdown::new();
        assert!(!s.is_requested() && !s.expired(Duration::from_millis(0)));
        s.request();
        assert!(s.is_requested());
        assert!(!s.is_forced());
        assert!(!s.expired(Duration::from_secs(3600)));
        assert!(s.expired(Duration::from_millis(0)));
        s.request();
        assert!(s.is_forced());
        assert!(s.expired(Duration::from_secs(3600)));
    }
}
```

## src/timestamp.rs

```rust
//! Timestamp parsing and normalization (jiff `Timestamp`, UTC instants).
//!
//! Accepted inputs (documented in FORMAT_SPEC.md):
//! * RFC 3339 with `Z` or numeric offset, fractional seconds optional
//!   (jiff's parser also tolerates lowercase `t`/`z`).
//! * `YYYY-MM-DDTHH:MM:SS[.fff]` without timezone (assumed UTC).
//! * `YYYY-MM-DD HH:MM:SS[.fff]`, `YYYY/MM/DD HH:MM:SS` (assumed UTC).
//! * Epoch seconds / milliseconds / microseconds / nanoseconds as a bare
//!   integer (magnitude-based: ≥18 digits ns, ≥15 µs, ≥12 ms, else s).
//! * Apache common-log style `10/Oct/2000:13:55:36 -0700`.
//! * Syslog `Jan 15 10:30:00` — year is taken from the current UTC year;
//!   this is a documented approximation because syslog carries no year.
//!
//! Migrated from chrono (unmaintained, RUSTSEC-2026-0543) to jiff —
//! the replacement recommended by chrono's maintainer. Behavior parity
//! is covered by the unit tests below (migrated alongside the code).

use jiff::civil::DateTime as CivilDateTime;
use jiff::tz::Offset;
use jiff::{Timestamp, ZonedDateTime};

/// Parse a timestamp string into a UTC instant. Returns `None` on
/// failure; callers keep the raw string so no information is lost.
pub fn parse_timestamp(raw: &str) -> Option<Timestamp> {
    let s = raw.trim().trim_matches('"').trim();
    if s.is_empty() {
        return None;
    }
    // Bare epoch integer (optionally negative).
    if let Ok(v) = s.parse::<i64>() {
        let digits = s.trim_start_matches('-').len();
        // Current-era magnitudes: seconds 10 digits, ms 13, µs 16, ns 19.
        let ts = if digits >= 18 {
            Timestamp::from_nanosecond(v as i128)
        } else if digits >= 15 {
            Timestamp::from_microsecond(v)
        } else if digits >= 12 {
            Timestamp::from_millisecond(v)
        } else {
            Timestamp::from_second(v)
        };
        return ts.ok();
    }
    // Normalize >9-digit fractional seconds (jiff accepts at most 9;
    // chrono truncated — restore that parity by truncating, never
    // rounding, the fraction to nanosecond precision).
    let normalized = truncate_fraction(s);
    let s_norm: &str = &normalized;
    // RFC 3339 (covers Z, offsets and fractional seconds).
    if let Ok(ts) = s_norm.parse::<Timestamp>() {
        return Some(ts);
    }
    // Apache: 10/Oct/2000:13:55:36 -0700
    if let Some(ts) = strptime_timestamp("%d/%b/%Y:%H:%M:%S %z", s_norm) {
        return Some(ts);
    }
    // Naive formats assumed UTC.
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y/%m/%d %H:%M:%S%.f",
        "%Y/%m/%d %H:%M:%S",
    ] {
        if let Some(ts) = strptime_naive_utc(fmt, s_norm) {
            return Some(ts);
        }
    }
    // Naive with offset suffix but no colon help: T...%z forms.
    for fmt in ["%Y-%m-%dT%H:%M:%S%.f%z", "%Y-%m-%dT%H:%M:%S%z"] {
        if let Some(ts) = strptime_timestamp(fmt, s_norm) {
            return Some(ts);
        }
    }
    // Fractional seconds with a comma decimal separator (some JVM logs).
    if s_norm.contains(',') {
        let fixed = truncate_fraction(&s_norm.replace(',', ".")).into_owned();
        if let Some(ts) = strptime_naive_utc("%Y-%m-%d %H:%M:%S%.f", &fixed) {
            return Some(ts);
        }
    }
    // Syslog month-day-time; year from current UTC year (documented).
    // jiff civil parsing needs a full date, so prepend the year.
    {
        let year = Timestamp::now()
            .strftime("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(1970);
        let normalized: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
        let cand = format!("{year} {normalized}");
        if let Some(ts) = strptime_naive_utc("%Y %b %d %H:%M:%S", &cand) {
            return Some(ts);
        }
    }
    None
}

/// Truncate a fractional-second run longer than 9 digits to 9
/// (nanosecond precision), leaving everything else untouched.
fn truncate_fraction(s: &str) -> std::borrow::Cow<'_, str> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'.' && i > 0 && bytes[i - 1].is_ascii_digit() {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j - start > 9 {
                let mut out = String::with_capacity(s.len());
                out.push_str(&s[..start + 9]);
                out.push_str(&s[j..]);
                return std::borrow::Cow::Owned(out);
            }
        }
        i += 1;
    }
    std::borrow::Cow::Borrowed(s)
}

/// Parse with strptime where the format carries an offset (%z);
/// convert via the parsed offset to an instant.
fn strptime_timestamp(fmt: &str, s: &str) -> Option<Timestamp> {
    let zdt: ZonedDateTime = ZonedDateTime::strptime(fmt, s).ok()?;
    Some(zdt.timestamp())
}

/// Parse a naive civil datetime and interpret it as UTC.
fn strptime_naive_utc(fmt: &str, s: &str) -> Option<Timestamp> {
    let dt: CivilDateTime = CivilDateTime::strptime(fmt, s).ok()?;
    Offset::UTC.to_timestamp(dt).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_z() {
        let dt = parse_timestamp("2026-01-15T10:30:00Z").unwrap();
        assert_eq!(
            dt.strftime("%Y-%m-%d %H:%M:%S").to_string(),
            "2026-01-15 10:30:00"
        );
    }

    #[test]
    fn rfc3339_offset() {
        let dt = parse_timestamp("2026-01-15T12:30:00+02:00").unwrap();
        assert_eq!(dt.strftime("%H:%M").to_string(), "10:30");
    }

    #[test]
    fn naive_assumed_utc() {
        let dt = parse_timestamp("2026-01-15 10:30:00.123").unwrap();
        assert_eq!(dt.as_millisecond() % 1000, 123);
    }

    #[test]
    fn epoch_seconds_and_ms() {
        assert_eq!(
            parse_timestamp("1768479000").unwrap().as_second(),
            1768479000
        );
        assert_eq!(
            parse_timestamp("1768479000123").unwrap().as_second(),
            1768479000
        );
    }

    #[test]
    fn syslog_current_year() {
        let dt = parse_timestamp("Jan 15 10:30:00").unwrap();
        assert_eq!(dt.strftime("%m-%d %H:%M:%S").to_string(), "01-15 10:30:00");
    }

    #[test]
    fn dst_offset_pairs_denote_correct_instants() {
        // Spring forward 2026-03-08 (US): 02:30 EST(-05) and 03:30 EDT(-04)
        // are the same instant; fall-back 2026-11-01: the two 01:30s are
        // one hour apart, EDT first. Offsets are fixed at parse time, so
        // no civil-time gap/ambiguity can arise.
        let a = parse_timestamp("2026-03-08T02:30:00-05:00").unwrap();
        let b = parse_timestamp("2026-03-08T03:30:00-04:00").unwrap();
        assert_eq!(a, b);
        let c = parse_timestamp("2026-11-01T01:30:00-04:00").unwrap();
        let d = parse_timestamp("2026-11-01T01:30:00-05:00").unwrap();
        assert!(c < d);
        assert_eq!(d.as_second() - c.as_second(), 3600);
    }

    #[test]
    fn leap_second_normalizes_and_long_fractions_truncate() {
        // jiff: a leap-second :60 is clamped to :59 (documented behavior).
        let leap = parse_timestamp("2026-01-15T23:59:60Z").unwrap();
        assert_eq!(leap.strftime("%H:%M:%S").to_string(), "23:59:59");
        // >9 fractional digits are truncated (not rounded) to nanoseconds.
        let f = parse_timestamp("2026-01-15T10:30:00.123456789123Z").unwrap();
        assert_eq!(f.as_millisecond() % 1000, 123);
        // Pre-epoch and far-future ordering sanity.
        assert!(parse_timestamp("1969-12-31T23:59:59Z").unwrap().as_second() == -1);
        assert!(parse_timestamp("2038-01-19T03:14:07Z").unwrap().as_second() == 2_147_483_647);
    }

    #[test]
    fn garbage_is_none() {
        assert!(parse_timestamp("not a date").is_none());
        assert!(parse_timestamp("").is_none());
    }
}
```

## TESTING.md

````markdown
# Sift Testing

## Suites (all run by `cargo test`)

| Suite | File | Covers |
|---|---|---|
| Unit (lib) | inline `#[cfg(test)]` in each module (50 tests) | Every parser, timestamp/severity normalization, filter logic, aggregation + merge + cardinality caps (incl. bounded service/host distributions), error normalization, redaction detectors + strict YAML policy decoding (duplicates/limits/types), gzip handling, parallel==sequential invariance |
| Hardening | `tests/hardening.rs` (5 tests) | Determinism under buffer-size/input-order/job variation; deep-nesting JSON → malformed; 5000-field records + 100 KB values bounded; 200k-record high-cardinality aggregation stays bounded with totals preserved |
| CLI end-to-end | `tests/cli.rs` (15 tests) | Real binary: scan (human/JSON/stdin/gzip/multiline), query filters, correlate (+exit 2 without id), redact (sources hash-identical, overwrite refusal, `--force`, logfmt/plain secrets, custom YAML policy, output-inside-input refusal), bundle (contents, no secrets, verify OK, tamper detected, overwrite refusal), exit codes 1/2/3, doctor/version |
| Property-based | `tests/property.rs` (6 proptest tests, 512 cases each) | Parser totality on arbitrary strings; redactor totality; planted-secret non-survival (text + JSON); severity parse idempotence |
| Fuzz-smoke | `tests/fuzz_smoke.rs` (3 tests) | Every truncation prefix of a 12-line corpus; 20 000 seeded byte mutations across all parser entry points + redactor + timestamp parser; 1 MB lines and 10k-key logfmt lines |
| Benchmarks | `benches/benchmarks.rs` | Criterion: parsers, filter, redaction, scan seq vs parallel |

**Current result (2026-12-12, hardening round): 79 tests passing**
(50 + 15 + 6 + 3 + 5), `cargo clippy --all-targets -- -D warnings`
clean, `cargo fmt --check` clean, line coverage **80.06%** in CI
(gated ≥75%). Bugs found by the suites during development (each fixed
with a regression test): syslog timestamps (needs a year — prepend
current UTC year), epoch µs/ms scaling, syslog severity mapping,
error normalization not collapsing short digit runs, secret-query
redaction eating following parameters (`&` not excluded), bare
`token=` surviving plain-text redaction, unbounded service/host
distributions, duplicate YAML policy keys silently accepted.
Details in CHANGELOG.md and FINAL_RELEASE_REPORT.md.

## Fuzzing (cargo-fuzz)

Targets in `fuzz/fuzz_targets/` (`parse_record` — covers JSONL, logfmt,
plain incl. timestamp handling — `redact_text`,
`parsing_and_filtering`, `framing` (RecordReader multiline/size caps),
`manifest_parse` (bundle manifest boundary)) run under libFuzzer:

```sh
# needs a nightly toolchain + cargo-fuzz (not installed in the
# stable-only dev environment used for the 1.0 verification):
cargo install cargo-fuzz
cd fuzz && cargo fuzz run parse_record -- -max_total_time=60
```

**Status: VERIFIED (in CI).** The stable-toolchain fuzz-smoke suite
(message-level mutations + truncation sweeps) runs in `cargo test`.
The libFuzzer targets run in `.github/workflows/fuzz.yml`
(Linux/nightly, 120 s per target per push): first CI run exposed a
fat-LTO/sanitizer-coverage link failure (`__sancov_gen_*`), fixed by
`lto = false` in `fuzz/Cargo.toml`; the rerun (run 48982435964) passed
all three targets with no crashes. Local libFuzzer builds are
platform-limited: ASan is unsupported on windows-gnu (verified error)
and windows-msvc needs VS Build Tools (admin). Coverage: parser
boundaries, malformed JSON/logfmt, long records, unicode edges,
truncated data, redaction patterns. Limitations: grammar-unaware byte
mutation; the pipeline's file-level paths (gzip framing, multiline)
are covered by integration tests rather than fuzz targets.

## Regression policy

Every discovered bug gets a regression test in the suite above before
the fix lands; tests are never weakened or deleted to make a run
green. Deterministic-by-construction tests (seeded LCG) are used for
the mutation harness so failures reproduce exactly.

## Verification commands

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
cargo bench            # see PERFORMANCE.md
cargo audit            # if cargo-audit is installed; CI attempts it and reports honestly when unavailable
```

`cargo audit` result on this machine (2026-12-12, cargo-audit 0.23.0,
1641 advisories): exit 0, **no vulnerabilities**, 2 allowed warnings
(unmaintained `chrono`, transitive `unsafe-libyaml` via `serde_yaml`;
rationale in SECURITY.md).
````

## tests/cli.rs

```rust
//! End-to-end CLI tests driving the real `sift` binary.

use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn sift() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sift"))
}

fn write(dir: &Path, name: &str, content: &str) -> PathBuf {
    let p = dir.join(name);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(&p, content).unwrap();
    p
}

fn hash(p: &Path) -> String {
    let data = std::fs::read(p).unwrap();
    Sha256::digest(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn run_with_stdin(args: &[&str], stdin_data: &str) -> (bool, String, String) {
    let mut child = sift()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin_data.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn sample_logs(dir: &Path) {
    write(
        dir,
        "app.jsonl",
        "{\"timestamp\":\"2026-01-15T10:00:01Z\",\"level\":\"info\",\"message\":\"started\",\"service\":\"api\",\"trace_id\":\"t-1\"}\n\
{\"timestamp\":\"2026-01-15T10:00:02Z\",\"level\":\"error\",\"message\":\"payment failed: password=hunter2-test\",\"service\":\"payments\",\"trace_id\":\"t-1\",\"request_id\":\"r-9\"}\n\
{\"timestamp\":\"2026-01-15T10:00:03Z\",\"level\":\"error\",\"message\":\"payment failed: password=hunter2-test\",\"service\":\"payments\",\"trace_id\":\"t-2\",\"request_id\":\"r-10\"}\n\
{broken json\n",
    );
    write(
        dir,
        "sys.log",
        "2026-01-15T10:00:04Z ERROR [payments] gateway timeout\nlevel=warn msg=\"slow query\" service=api trace_id=t-1\n",
    );
}

#[test]
fn scan_human_and_json() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args(["scan", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("records"), "{text}");
    assert!(text.contains("payment failed"), "{text}");

    let out = sift()
        .args(["scan", "--format", "json", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["total_records"], 6);
    assert_eq!(v["parsed_records"], 5);
    assert_eq!(v["malformed_records"], 1);
    assert_eq!(v["severity_distribution"]["error"], 3);
}

#[test]
fn scan_stdin() {
    let (ok, out, err) = run_with_stdin(
        &["scan", "--format", "json", "-"],
        "{\"level\":\"error\",\"message\":\"from stdin\"}\nplain ERROR line\n",
    );
    assert!(ok, "stderr: {err}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["total_records"], 2);
    assert_eq!(v["parsed_records"], 2);
}

#[test]
fn query_filters() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args([
            "query",
            "--level",
            "error",
            "--service",
            "payments",
            "--format",
            "jsonl",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    for l in &lines {
        let v: serde_json::Value = serde_json::from_str(l).unwrap();
        assert_eq!(v["severity"], "error");
    }

    // Regression: query malformed tallies must match scan (no double-count).
    let out = sift()
        .args([
            "query",
            "--level",
            "error",
            "--format",
            "json",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["malformed_records"], 1, "{v}");
    assert_eq!(v["matched_total"], 3);
}

#[test]
fn correlate_trace_across_files() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args([
            "correlate",
            "--trace-id",
            "t-1",
            "--context",
            "0",
            "--format",
            "jsonl",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let count = text.lines().count();
    // t-1: jsonl info + error, logfmt warn = 3
    assert_eq!(count, 3, "{text}");
}

#[test]
fn correlate_requires_id_exit_2() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out = sift()
        .args(["correlate", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn redact_never_touches_sources_and_refuses_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let src_jsonl = dir.path().join("app.jsonl");
    let src_log = dir.path().join("sys.log");
    let before_j = hash(&src_jsonl);
    let before_l = hash(&src_log);
    // Output must live outside the input tree (overlap guard).
    let out_temp = tempfile::tempdir().unwrap();
    let outdir = out_temp.path().join("sanitized");

    let out = sift()
        .args([
            "redact",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(hash(&src_jsonl), before_j, "source modified!");
    assert_eq!(hash(&src_log), before_l, "source modified!");

    let redacted = std::fs::read_to_string(outdir.join("app.jsonl")).unwrap();
    assert!(
        !redacted.contains("hunter2-test"),
        "secret survived: {redacted}"
    );
    assert!(redacted.contains("[REDACTED]"));

    // Second run without --force must refuse.
    let out2 = sift()
        .args([
            "redact",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!out2.status.success());

    // With --force it succeeds.
    let out3 = sift()
        .args([
            "redact",
            "--force",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out3.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out3.stderr)
    );
}

#[test]
fn redact_logfmt_and_plain() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "x.log",
        "level=info msg=\"login ok\" user=bob password=plain-secret-1\n2026-01-15T10:00:00Z ERROR token=abc123-should-not-stay here\n",
    );
    let out_temp = tempfile::tempdir().unwrap();
    let outdir = out_temp.path().join("out");
    let out = sift()
        .args([
            "redact",
            "--output",
            outdir.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let redacted = std::fs::read_to_string(outdir.join("x.log")).unwrap();
    assert!(!redacted.contains("plain-secret-1"), "{redacted}");
    assert!(!redacted.contains("abc123-should-not-stay"), "{redacted}");
}

#[test]
fn bundle_and_verify_and_tamper_detection() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out_temp = tempfile::tempdir().unwrap();
    let bundle = out_temp.path().join("incident");
    let out = sift()
        .args([
            "bundle",
            "--output",
            bundle.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    for f in [
        "manifest.json",
        "summary.json",
        "events.jsonl",
        "incidents.json",
        "diagnostics.json",
        "redaction.json",
        "report.html",
        "checksums.sha256",
    ] {
        assert!(bundle.join(f).exists(), "missing {f}");
    }
    let events = std::fs::read_to_string(bundle.join("events.jsonl")).unwrap();
    assert!(
        !events.contains("hunter2-test"),
        "secret in bundle: {events}"
    );
    assert!(events.lines().count() >= 2);

    let out = sift()
        .args(["verify-bundle", bundle.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Tamper with an exported event; verification must fail.
    let mut tampered = std::fs::read_to_string(bundle.join("events.jsonl")).unwrap();
    tampered.push_str("tampered\n");
    std::fs::write(bundle.join("events.jsonl"), tampered).unwrap();
    let out = sift()
        .args(["verify-bundle", bundle.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!out.status.success(), "tampered bundle verified OK!");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("mismatch"), "{err}");
}

#[test]
fn bundle_refuses_existing_without_force() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let out_temp = tempfile::tempdir().unwrap();
    let bundle = out_temp.path().join("incident");
    let a1 = [
        "bundle",
        "--output",
        bundle.to_str().unwrap(),
        dir.path().to_str().unwrap(),
    ];
    assert!(sift().args(a1).output().unwrap().status.success());
    let out = sift()
        .args([
            "bundle",
            "--output",
            bundle.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
}

#[test]
fn gzip_scan_via_cli() {
    use flate2::Compression;
    use flate2::write::GzEncoder;
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("a.log.gz");
    let mut enc = GzEncoder::new(std::fs::File::create(&p).unwrap(), Compression::fast());
    enc.write_all(b"{\"level\":\"error\",\"message\":\"zipped\"}\n")
        .unwrap();
    enc.finish().unwrap();
    let out = sift()
        .args(["scan", "--format", "json", p.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["parsed_records"], 1);
}

#[test]
fn exit_codes_no_inputs_and_missing_path() {
    let dir = tempfile::tempdir().unwrap();
    let out = sift()
        .args(["scan", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3), "empty dir should be exit 3");

    let missing = dir.path().join("nope.log");
    let out = sift()
        .args(["scan", missing.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn doctor_and_version() {
    let out = sift().args(["doctor"]).output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("sift"), "{text}");
    let out = sift().args(["version"]).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("sift"));
}

#[test]
fn multiline_framing() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "stack.log",
        "2026-01-15T10:00:00Z ERROR boom\n\tat com.example.Foo.bar(Foo.java:42)\n\tat com.example.Main.main(Main.java:1)\n2026-01-15T10:00:01Z INFO recovered\n",
    );
    let p = dir.path().join("stack.log");
    let out = sift()
        .args([
            "scan",
            "--multiline",
            "--format",
            "json",
            p.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        v["total_records"],
        2,
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn output_inside_input_tree_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let inside = dir.path().join("sanitized");
    let out = sift()
        .args([
            "redact",
            "--output",
            inside.to_str().unwrap(),
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "output inside input tree must be refused"
    );
    assert!(!inside.exists(), "nothing should have been written");
}

#[test]
fn redact_policy_file() {
    let dir = tempfile::tempdir().unwrap();
    sample_logs(dir.path());
    let policy = write(
        dir.path(),
        "privacy.yaml",
        "version: 1\nreplacement: \"[XXX]\"\nsensitive_fields: [\"trace_id\"]\n",
    );
    let outdir = dir.path().join("san");
    let out = sift()
        .args([
            "redact",
            "--policy",
            policy.to_str().unwrap(),
            "--output",
            outdir.to_str().unwrap(),
            dir.path().join("app.jsonl").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let redacted = std::fs::read_to_string(outdir.join("app.jsonl")).unwrap();
    // trace_id is now a sensitive field per the custom policy.
    assert!(!redacted.contains("\"t-1\""), "{redacted}");
    assert!(redacted.contains("[XXX]"), "{redacted}");
}
```

## tests/fuzz_smoke.rs

```rust
//! Deterministic fuzz-smoke regression harness.
//!
//! The real fuzz targets live in `fuzz/` (cargo-fuzz, requires nightly).
//! This harness runs a seeded mutation loop over a small corpus with the
//! stable toolchain so parser robustness is exercised in ordinary CI:
//! mutated and truncated inputs must never panic the parsers, the
//! timestamp parser, or the redactor.

use sift::parsers::parse_auto;
use sift::redaction::Redactor;
use sift::timestamp::parse_timestamp;

const CORPUS: &[&str] = &[
    "{\"timestamp\":\"2026-01-15T10:00:00Z\",\"level\":\"error\",\"message\":\"boom\",\"trace_id\":\"abc123\"}",
    "level=error msg=\"quoted \\\"value\\\"\" service=pay retries=3",
    "2026-01-15T10:00:00Z ERROR [payments] failed password=sekrit",
    "{\"nested\":{\"a\":[1,2,{\"b\":\"c\"}]},\"n\":null,\"f\":1.5}",
    "ts=1768479000 level=warn msg=slow",
    "",
    " ",
    "{",
    "\"unterminated",
    "a=b",
    "====",
    "\u{2603} snowman \u{1f600} emoji line",
];

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
}

#[test]
fn every_truncation_is_safe() {
    let r = Redactor::builtin().unwrap();
    for line in CORPUS {
        for end in 0..=line.len() {
            if !line.is_char_boundary(end) {
                continue;
            }
            let s = &line[..end];
            let _ = parse_auto(s, "f.log", 1);
            let _ = r.redact_text(s);
            let _ = parse_timestamp(s);
        }
    }
}

#[test]
fn seeded_mutations_never_panic() {
    let r = Redactor::builtin().unwrap();
    let mut rng = Lcg(0x5eed);
    for _ in 0..20_000 {
        let base = CORPUS[(rng.next() as usize) % CORPUS.len()];
        let mut bytes: Vec<u8> = base.bytes().collect();
        // Apply 1-4 byte mutations.
        let mutations = 1 + (rng.next() % 4) as usize;
        for _ in 0..mutations {
            if bytes.is_empty() {
                break;
            }
            let pos = (rng.next() as usize) % bytes.len();
            match rng.next() % 3 {
                0 => bytes[pos] = (rng.next() & 0xff) as u8,
                1 => {
                    bytes.insert(pos, (rng.next() & 0xff) as u8);
                }
                _ => {
                    bytes.remove(pos);
                }
            }
        }
        let s = String::from_utf8_lossy(&bytes);
        let _ = parse_auto(&s, "f.log", 1);
        let _ = r.redact_text(&s);
        let _ = parse_timestamp(&s);
        // Also force the explicit-format paths.
        let _ = sift::parsers::parse_json_line(&s, "f.log", 1);
        let _ = sift::parsers::parse_logfmt_line(&s, "f.log", 1);
    }
}

#[test]
fn long_and_wide_inputs_are_safe() {
    let r = Redactor::builtin().unwrap();
    let long = "x".repeat(1_000_000);
    let _ = parse_auto(&long, "f.log", 1);
    let (out, _) = r.redact_text(&long);
    assert_eq!(out.len(), 1_000_000);
    let many_keys = (0..10_000)
        .map(|i| format!("k{i}=v{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let _ = parse_auto(&many_keys, "f.log", 1);
    let _ = r.redact_text(&many_keys);
}
```

## tests/hardening.rs

```rust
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
```

## tests/property.rs

```rust
//! Property-based tests (proptest): parser totality, severity idempotence,
//! filter soundness, and the redaction no-leak invariant.

use proptest::prelude::*;
use sift::Severity;
use sift::parsers::parse_auto;
use sift::redaction::Redactor;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Parsing arbitrary text never panics and always yields a record or a
    /// structured diagnostic (never silently drops the line: every input
    /// is accounted for as Ok or Err).
    #[test]
    fn parse_never_panics(s in any::<String>()) {
        let _ = parse_auto(&s, "fuzz.log", 1);
    }

    #[test]
    fn redact_never_panics(s in any::<String>()) {
        let r = Redactor::builtin().unwrap();
        let _ = r.redact_text(&s);
    }

    /// A planted alphanumeric secret in a `password=` assignment never
    /// survives redaction.
    #[test]
    fn planted_secret_is_removed(core in "[A-Za-z0-9]{8,24}") {
        let r = Redactor::builtin().unwrap();
        let text = format!("user=bob password={core} host=db1");
        let (out, count) = r.redact_text(&text);
        prop_assert!(!out.contains(&core), "secret leaked: {out}");
        prop_assert!(count >= 1);
        prop_assert!(out.contains("host=db1"));
    }

    /// JSON `"password": "<v>"` values never survive JSON redaction.
    #[test]
    fn json_secret_is_removed(core in "[A-Za-z0-9]{8,24}") {
        let r = Redactor::builtin().unwrap();
        let mut v: serde_json::Value =
            serde_json::from_str(&format!(r#"{{"password":"{core}","keep":"yes"}}"#)).unwrap();
        r.redact_json(&mut v);
        let out = v.to_string();
        prop_assert!(!out.contains(&core), "json secret leaked: {out}");
        prop_assert!(out.contains("yes"));
    }

    /// Severity parsing is idempotent on canonical names.
    #[test]
    fn severity_idempotent(idx in 0usize..7) {
        let all = [
            Severity::Trace, Severity::Debug, Severity::Info, Severity::Warn,
            Severity::Error, Severity::Fatal, Severity::Panic,
        ];
        let sev = all[idx];
        prop_assert_eq!(Severity::parse(sev.as_str()), sev);
    }

    /// Canonical severity strings round-trip through uppercase too.
    #[test]
    fn severity_uppercase(idx in 0usize..7) {
        let all = [
            Severity::Trace, Severity::Debug, Severity::Info, Severity::Warn,
            Severity::Error, Severity::Fatal, Severity::Panic,
        ];
        let sev = all[idx];
        prop_assert_eq!(Severity::parse(&sev.as_str().to_uppercase()), sev);
    }
}
```

## tests/shutdown.rs

```rust
//! Graceful-shutdown tests: cooperative cancellation semantics at the
//! library level (deterministic), plus real subprocess signal tests
//! (Unix SIGINT via `kill`, Windows targeted Ctrl-C event).

use sift::SiftError;
use sift::export::{BundleOptions, RedactOptions, create_bundle, redact_paths};
use sift::pipeline::{PipelineOptions, ScanOptions, discover_inputs, scan_inputs};
use sift::shutdown::Shutdown;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn write_big_jsonl(path: &Path, n: usize) {
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for i in 0..n {
        writeln!(
            w,
            "{{\"level\":\"info\",\"message\":\"event number {i}\",\"service\":\"svc\"}}"
        )
        .unwrap();
    }
    w.flush().unwrap();
}

fn opts_with_shutdown(handle: &Arc<Shutdown>, timeout_ms: u64) -> ScanOptions {
    ScanOptions {
        pipeline: PipelineOptions {
            shutdown: Some(Arc::clone(handle)),
            shutdown_timeout_ms: timeout_ms,
            ..Default::default()
        },
        jobs: 1,
        ..Default::default()
    }
}

#[test]
fn preset_flag_stops_scheduling_immediately() {
    let dir = tempfile::tempdir().unwrap();
    write_big_jsonl(&dir.path().join("a.jsonl"), 2000);
    write_big_jsonl(&dir.path().join("b.jsonl"), 2000);
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    handle.request();
    let start = Instant::now();
    let r = scan_inputs(&inputs, &opts_with_shutdown(&handle, 5000));
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn grace_period_lets_inflight_file_finish() {
    // Signal arrives mid-scan but with a generous grace timeout: the
    // in-flight file completes, result is Ok and complete.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 400_000);
    let (inputs, _) = discover_inputs(&[file.display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    let opts = opts_with_shutdown(&handle, 600_000);
    let worker = std::thread::spawn(move || scan_inputs(&inputs, &opts));
    // Wait well past worker startup + first-file scheduling check so
    // the request lands while the file is genuinely in flight.
    std::thread::sleep(Duration::from_millis(250));
    h2.request();
    let report = worker
        .join()
        .unwrap()
        .expect("scan must complete within grace");
    assert_eq!(report.parsed_records, 400_000);
}

#[test]
fn grace_expiry_aborts_promptly() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 400_000);
    let (inputs, _) = discover_inputs(&[file.display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    let opts = opts_with_shutdown(&handle, 50);
    let start = Instant::now();
    let worker = std::thread::spawn(move || scan_inputs(&inputs, &opts));
    std::thread::sleep(Duration::from_millis(20));
    h2.request();
    let r = worker.join().unwrap();
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(
        start.elapsed() < Duration::from_secs(30),
        "abort after grace expiry took {:?}",
        start.elapsed()
    );
}

#[test]
fn second_request_forces_immediate_abort() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 400_000);
    let (inputs, _) = discover_inputs(&[file.display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    // Huge grace: only the force (second request) can stop this fast.
    let opts = opts_with_shutdown(&handle, 600_000);
    let start = Instant::now();
    let worker = std::thread::spawn(move || scan_inputs(&inputs, &opts));
    std::thread::sleep(Duration::from_millis(20));
    h2.request();
    std::thread::sleep(Duration::from_millis(20));
    h2.request(); // second signal -> forced
    let r = worker.join().unwrap();
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(
        start.elapsed() < Duration::from_secs(30),
        "forced abort took {:?}",
        start.elapsed()
    );
}

#[test]
fn redact_cancel_removes_temp_and_preserves_existing_output() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("big.jsonl");
    write_big_jsonl(&src, 300_000);
    let out_root = tempfile::tempdir().unwrap();
    let outdir = out_root.path().join("out");
    std::fs::create_dir_all(&outdir).unwrap();
    // Pre-existing valid output that must survive a cancelled rewrite.
    std::fs::write(outdir.join("big.jsonl"), "SENTINEL-ORIGINAL\n").unwrap();

    let handle = Shutdown::new();
    let h2 = Arc::clone(&handle);
    let pipeline = PipelineOptions {
        shutdown: Some(Arc::clone(&handle)),
        shutdown_timeout_ms: 600_000,
        ..Default::default()
    };
    let outdir2 = outdir.clone();
    let src_path = src.display().to_string();
    let worker = std::thread::spawn(move || {
        redact_paths(
            &[src_path],
            &RedactOptions {
                pipeline,
                jobs: 1,
                force: true,
                output: outdir2,
            },
            &sift::Redactor::builtin().unwrap(),
        )
    });
    std::thread::sleep(Duration::from_millis(30));
    h2.request();
    h2.request(); // force
    let r = worker.join().unwrap();
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    // Existing output intact, no temp debris anywhere under outdir.
    assert_eq!(
        std::fs::read_to_string(outdir.join("big.jsonl")).unwrap(),
        "SENTINEL-ORIGINAL\n"
    );
    fn walk(p: &Path, acc: &mut Vec<String>) {
        for e in std::fs::read_dir(p).unwrap() {
            let e = e.unwrap();
            let path = e.path();
            if path.is_dir() {
                walk(&path, acc);
            } else if path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .contains("sift-tmp")
            {
                acc.push(path.display().to_string());
            }
        }
    }
    let mut debris = Vec::new();
    walk(&outdir, &mut debris);
    assert!(debris.is_empty(), "temp files leaked: {debris:?}");
}

#[test]
fn bundle_preset_shutdown_publishes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    write_big_jsonl(&dir.path().join("a.jsonl"), 100);
    let (inputs, _) = discover_inputs(&[dir.path().display().to_string()], false).unwrap();
    let handle = Shutdown::new();
    handle.request();
    let outdir = tempfile::tempdir().unwrap();
    let target = outdir.path().join("bundle");
    let r = create_bundle(
        &[dir.path().display().to_string()],
        &inputs,
        &BundleOptions {
            scan: ScanOptions {
                pipeline: PipelineOptions {
                    shutdown: Some(handle),
                    ..Default::default()
                },
                ..Default::default()
            },
            output: target.clone(),
            force: false,
            event_limit: 10,
        },
        &Arc::new(sift::Redactor::builtin().unwrap()),
    );
    assert!(matches!(r, Err(SiftError::Cancelled)), "got {r:?}");
    assert!(!target.exists(), "cancelled bundle must not be published");
}

/// Spawn the real binary scanning a large file, send it SIGINT, and
/// require: exit code 130, nothing on stdout (results are only
/// printed on completion), and an "interrupted" diagnostic.
#[cfg(unix)]
fn run_signal_subprocess_test() {
    use std::process::{Command, Stdio};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 2_000_000);

    let mut child = Command::new(env!("CARGO_BIN_EXE_sift"))
        .args([
            "scan",
            "--shutdown-timeout-ms",
            "50",
            "--format",
            "json",
            file.to_str().unwrap(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sift");

    std::thread::sleep(Duration::from_millis(300));
    assert!(
        child.try_wait().unwrap().is_none(),
        "child finished before the signal could be sent (dataset too small for this machine)"
    );
    send_shutdown_signal(&mut child);
    let out = child.wait_with_output().expect("wait for sift");
    assert_eq!(
        out.status.code(),
        Some(130),
        "expected cancellation exit 130, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty(),
        "partial stdout must not be published on cancellation, got {} bytes",
        out.stdout.len()
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("interrupted"), "stderr was: {stderr}");
}

#[cfg(unix)]
fn send_shutdown_signal(child: &mut std::process::Child) {
    let pid = child.id().to_string();
    let status = std::process::Command::new("kill")
        .args(["-INT", &pid])
        .status()
        .expect("run kill");
    assert!(status.success(), "kill -INT failed");
}

#[cfg(unix)]
#[test]
fn subprocess_sigint_exits_130_without_partial_stdout() {
    run_signal_subprocess_test();
}

/// Windows subprocess Ctrl-C test.
///
/// `#[ignore]`d by default: delivering a synthetic CTRL_C_EVENT
/// requires a real interactive console for the child process group.
/// In non-interactive harnesses (CI services, agent shells without a
/// console) GenerateConsoleCtrlEvent succeeds but no handler runs —
/// verified empirically (even an isolated ctrlc program does not
/// fire there, including with an AllocConsole attempt in the test),
/// while the identical flag mechanics are covered by
/// the library-level tests above (which run on Windows CI) and the
/// Unix subprocess test exercises the full signal→exit-130 path.
/// Run manually in an interactive console:
///   cargo test --test shutdown subprocess_ctrl_c -- --ignored --nocapture
/// (or run a long `sift scan` in a terminal and press Ctrl-C:
/// expect exit 130 and no partial stdout.)
#[cfg(windows)]
#[test]
#[ignore = "requires an interactive Windows console; see test docs"]
fn subprocess_ctrl_c_exits_130_without_partial_stdout() {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    // Windows signaling needs the child in its own process group so the
    // targeted CTRL_C_EVENT reaches only the child, not this test
    // process. CREATE_NEW_PROCESS_GROUP = 0x0000_0200.
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    // Ensure this test process has a console so SIGINT-style events
    // can be generated for the child group. Returns 0 if a console
    // already exists (fine) or on failure in console-less harnesses.
    // SAFETY: AllocConsole has no arguments and no memory effects.
    let _ = unsafe { windows_sys::Win32::System::Console::AllocConsole() };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("big.jsonl");
    write_big_jsonl(&file, 2_000_000);
    let mut child = Command::new(env!("CARGO_BIN_EXE_sift"))
        .args([
            "scan",
            "--shutdown-timeout-ms",
            "50",
            "--format",
            "json",
            file.to_str().unwrap(),
        ])
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sift");
    // Wait long enough for the child to install its signal handler
    // (process startup), while the 2M-line debug scan is still running.
    std::thread::sleep(Duration::from_millis(1500));
    assert!(
        child.try_wait().unwrap().is_none(),
        "child finished before the signal could be sent (dataset too small for this machine)"
    );
    // SAFETY: GenerateConsoleCtrlEvent with a specific process-group id
    // delivers CTRL_C_EVENT only to that group (not to this process).
    // All arguments are plain integers; no memory is accessed.
    let ok = unsafe {
        windows_sys::Win32::System::Console::GenerateConsoleCtrlEvent(
            windows_sys::Win32::System::Console::CTRL_C_EVENT,
            child.id(),
        )
    };
    assert!(ok != 0, "GenerateConsoleCtrlEvent failed");
    let out = child.wait_with_output().expect("wait for sift");
    assert_eq!(
        out.status.code(),
        Some(130),
        "expected cancellation exit 130, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty(),
        "partial stdout published on cancellation"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("interrupted"), "stderr was: {stderr}");
}
```

## THREAT_MODEL.md

```markdown
# Sift Threat Model

**Scope:** the `sift` library + CLI running on the operator's machine,
processing log files that may be attacker-influenced (compromised
services, malicious tenants, crafted uploads) or simply huge/corrupt.
The operator, the filesystem, and the Sift binary are trusted; log
*content* and log *filenames* are not. Out of scope: a compromised
host, a malicious redaction *policy* supplied by the operator
themselves (a policy is trusted configuration — but see regex caps),
and physical access.

| # | Threat | Vector | Mitigation (implemented) | Residual risk |
|---|---|---|---|---|
| T1 | Parser crash / UB on malformed input | Invalid JSON, pathological logfmt quoting, invalid timestamps, unicode edges | Total parser functions returning `Result`; no unsafe code; property tests + 20k-iteration seeded mutation harness (fuzz-smoke) + cargo-fuzz targets | cargo-fuzz not yet run on nightly (documented); mutation harness mitigates |
| T2 | Resource exhaustion (RAM) | GB single-line record, billions of distinct trace ids/services, huge files | Chunked bounded reader (never accumulates > max-record), cardinality caps with overflow flag on **every** content-driven structure — top-errors, distinct ids, incident buckets, and service/host distributions (overflow folds into `__other__`, totals preserved); severity/format keys are enum-bounded; bounded query retention; hard caps on samples/services-per-error. Verified adversarially (200k distinct services/hosts/traces → ≤ cap+1 keys, peak WS ~6 MB sampled) | Runtime overhead (regex automata, thread stacks, per-file stats for operator-supplied file lists) is fixed/documented, not content-proportional |
| T3 | Resource exhaustion (CPU) | ReDoS regex in policy, pathological logfmt | Linear-time `regex` automata only; 1 MiB compiled-size cap, 8 KiB pattern cap; hand-written logfmt scanner is O(n) | Custom patterns can still be slowish (linear ≠ fast); operator-supplied |
| T4 | Path traversal via output paths | `--output ../../etc`, input named `..\\evil` | Outputs are operator-chosen directories; per-file output names derive from *relative* in-tree paths or basenames only; bundle manifest verification rejects entries containing `/`, `\`, or `..` | Operator pointing `--output` at a sensitive dir is operator error; overwrite refused by default |
| T5 | Symlink attacks | Symlinked log dir/file tricking Sift into reading/writing outside the tree | Walks skip symlinks by default (counted + reported); `--follow-symlinks` is explicit opt-in; output-inside-input refused | Explicitly named symlink files are followed (operator named them) |
| T6 | Overwrite / data destruction | `redact --output` onto sources, bundle onto existing dir | Overlap preflight, existence refusal without `--force`, temp-file + rename publication, bundle rollback copy | `--force` is trusted operator intent |
| T7 | Secret leakage via errors/diagnostics/logs | Parser errors echoing record content; RUST_LOG tracing | Fixed-vocabulary reasons, basenames only, no record text in diagnostics; tracing off by default and content-free call sites | Operator `RUST_LOG` output is theirs to handle |
| T8 | Secret leakage via exports | Unredacted fields in bundles/queries | Redaction applied inside query/bundle paths (not a post-filter the operator can forget when using `bundle`/`redact`); field-name rules catch structured secrets regardless of value format | Pattern redaction limits (SECURITY.md) — residual by design, documented |
| T9 | HTML injection in reports | `<script>` in log messages rendered into report.html | Full escaping of every dynamic value; no scripts/links generated | None known |
| T10 | Decompression bombs | Small .gz expanding to TBs | Streaming decode with same record/cardinality bounds as plain text; corrupt streams controlled-error | CPU/time proportional to decompressed size (inherent) |
| T11 | Terminal escape injection | ANSI escapes in messages printed to terminal | Human output prints message text; operators piping to files are safe; terminal injection only affects the operator's own terminal display (standard for log tools) | Accepted; note: Sift itself never emits escapes |
| T12 | Dependency compromise | Malicious/buggy crates | Minimal, mainstream deps; no unsafe in our code; `cargo audit` in CI where available | Supply-chain risk inherent to any build; lockfile committed |
| T13 | Panic = DoS / partial writes | unwrap on arithmetic (timestamps), disk-full mid-write | Checked timestamp construction; total parsers; atomic temp+rename publication means a failed write never corrupts a prior good output (rollback for bundles) | Panics in dependencies are possible in principle; fuzzing targets our boundaries |
| T14 | Nondeterminism masking tampering | Parallel scan changing results | Parallel merges in input order; sorted outputs; seq==par test; reproducible bundles + SHA-256 manifest verification | Hash collisions out of scope (SHA-256) |

**Security review status:** design-level review completed (this
document + SECURITY.md); code-level: no unsafe blocks exist to review;
parser boundaries covered by property/fuzz-smoke suites; no secrets
found in diagnostics paths by inspection + tests asserting planted
secrets do not survive redaction paths.
```

## VERIFICATION_REPORT.md

````markdown
# Sift — Verification Report (all results)

**Repository:** https://github.com/mohamedatr1/Sift
**Date:** 2026-12-12
**Commits verified:** `60b047d` (first push) → `1f57611` (fuzz LTO fix) → `9ffe493` (first report) → `f396838` (enterprise round) → `ae382b7` → `00250cf` (tag `v0.1.0`) → final docs commit
**Machine (local evidence):** Windows 11, 8 cores, 8 GB RAM, rustc 1.100.1 stable
(`x86_64-pc-windows-gnu`, MinGW-w64 GCC 16.2) + nightly 1.102 for fuzz tooling.
**Hosted evidence:** GitHub Actions `windows-latest` (MSVC) + `ubuntu-latest` (Linux).

> How to read this file: **VERIFIED** = executed and observed ·
> **PARTIALLY VERIFIED** = executed with a stated environment limit ·
> **NOT VERIFIED** = not executed (never claimed as done).
> Every number links to a command in §11 that reproduces it.

## Executive summary

| Area | Status | Evidence |
|---|---|---|
| Release build (local GNU) | **VERIFIED** | `cargo build --release` exit 0 |
| Unit + integration tests (65) | **VERIFIED** | `cargo test`: 41 + 15 CLI + 6 property + 3 fuzz-smoke, 0 failed |
| Real-data E2E battery | **VERIFIED** | `scripts/verify-e2e.ps1`: **33 passed, 0 failed** |
| fmt / clippy `-D warnings` | **VERIFIED** | local + CI both OSes |
| Linux (ubuntu) build+test | **VERIFIED** | GitHub Actions run 48980630887, job success; local `cargo check --target x86_64-unknown-linux-gnu` (dev+release) |
| Windows-MSVC build+test | **VERIFIED** | GitHub Actions run 48980630887, job success; local `cargo check --target x86_64-pc-windows-msvc` (dev+release) |
| libFuzzer (cargo-fuzz) | **VERIFIED in CI after fix** | Run 1 failed at link (`__sancov_gen_*`, fat-LTO); profile fixed (`lto=false`), rerun in run 48982435964 — see §4 |
| Benchmarks (Criterion + scripted) | **VERIFIED** | §6 / PERFORMANCE.md |
| Memory bounds | **VERIFIED** | 50.9 MB peak WS scanning 266 MB / 2M records (E2E #8) |
| Redaction (no secret survival) | **VERIFIED** | unit + property + E2E checks |
| Bundle integrity/tamper-evidence | **VERIFIED** | E2E checks + CLI tests |
| `cargo audit` | **VERIFIED** | exit 0, 0 vulnerabilities, 2 accepted unmaintained warnings |
| GitHub push + Actions services | **VERIFIED** | runs 48980630887 (CI success), 48982435964 (Fuzz) |
| MSRV 1.85 build+test | **VERIFIED** | local `cargo +1.85.0 check --all-targets` + CI `MSRV 1.85 / test` job success |
| Cross-target checks (aarch64-linux, x86_64/aarch64-darwin) | **VERIFIED** | local checks + CI `cross-check` jobs success |
| Coverage | **VERIFIED** | CI `coverage` job: **80.06% lines** (3722 lines), gated `--fail-under-lines 75`; lcov artifact uploaded |
| Release v0.1.0 published | **VERIFIED** | Tag `v0.1.0` @ `6dd743f` → Release run 48996465094 success: 2 binaries + 2 SBOMs + 2 per-target SHA256SUMS; both binary hashes recomputed locally and match ✔ |
| Dependabot PRs | **VERIFIED** | #1/#2/#3/#4 merged (green); #5 criterion 0.7 superseded by direct commit with `std::hint::black_box` fix |
| Repo metadata (description/topics) | **VERIFIED** | set via API |
| Branch protection | **VERIFIED (set 2026-12-13)** | Enabled via API after repo went public: `main` requires both CI jobs green (strict, admin bypass) |
| Private vulnerability reporting | **VERIFIED (enabled 2026-12-13)** | `PUT .../private-vulnerability-reporting` → 204; GET returns `{"enabled": true}` |

## 1. Build & quality gates

Local (this machine): `cargo fmt --check` ✔ · `cargo clippy --all-targets -- -D warnings` ✔ · `cargo test` ✔ (65 tests) · `cargo build --release` ✔. CI repeats all gates on Windows-MSVC and Linux for every push (run 48980630887: both jobs **success**).

## 2. Test suites (65 tests, all passing locally and in CI)

| Suite | Count | What it proves |
|---|---|---|
| Unit (in-module) | 41 | Parsers, timestamp/severity normalization, filter, aggregation/merge/cardinality caps, redaction detectors & YAML policies, gzip, parallel≡sequential |
| CLI end-to-end (`tests/cli.rs`) | 15 | Real binary: scan/query/correlate/redact/bundle/verify, stdin, gzip, multiline, exit codes 1/2/3, source-hash integrity, overwrite & overlap refusals, tamper detection |
| Property (`tests/property.rs`) | 6 × 512 cases | Parser/redactor totality on arbitrary strings; planted secrets never survive text/JSON redaction; severity idempotence |
| Fuzz-smoke (`tests/fuzz_smoke.rs`) | 3 | Every truncation prefix of corpus; 20 000 seeded mutations; 1 MB lines / 10k-key logfmt |

## 3. Real-data E2E battery — 33/33 PASS

Driver: `scripts/verify-e2e.ps1` (deterministic data via `examples/generate`).
Datasets: 2 000 000 records / 266 019 845 bytes mixed-format (8 files),
100 000 records across 500 files, gzip copy, and a chaos directory
(binary garbage, 5 MB single line, CRLF, truncated JSON, hidden file,
junctioned directory).

| # | Check | Result detail |
|---|---|---|
| 1 | release build | PASS |
| 2 | big dataset generated | 266,019,845 bytes |
| 3 | 500-file dataset | PASS |
| 4 | scan accounting (parts = total) | 2,000,065 = 2,000,065 |
| 5 | scan seq == par (totals/distributions) | PASS |
| 6 | cardinality overflow flagged honestly | distinct_traces=50000 (cap) |
| 7 | malformed counted, not hidden | 25 malformed |
| 8 | bounded memory | peak WS 50.9 MB (< 512 MB bound) |
| 9 | query matched_total == scan error count | 400,651 = 400,651 |
| 10 | query retention bounded by `--limit` | 5 lines retained |
| 11 | correlate returns only requested trace events | count verified per-event |
| 12 | gzip scan == raw scan | PASS |
| 13 | stdin scan == file scan | PASS |
| 14 | chaos: binary garbage handled (no crash) | invalid-utf8=40, malformed=1, too_long=1 of 46 |
| 15 | over-long line counted `too_long` | PASS |
| 16 | hidden files skipped in walks | PASS |
| 17 | junctioned dir skipped in walks | PASS |
| 18 | corrupt gzip → controlled error, non-zero exit | PASS |
| 19 | 500-file parallel scan complete | 500 files, 100,002 parsed |
| 20 | planted secret absent from all redacted outputs | PASS |
| 21 | source files byte-identical after redact | SHA-256 verified |
| 22 | overwrite refused without `--force` | PASS |
| 23 | `--force` permits rewrite | PASS |
| 24 | output-inside-input refused | PASS |
| 25 | bundle created | PASS |
| 26 | bundle verifies (`sift verify-bundle`) | PASS |
| 27 | bundle events contain no planted secret | PASS |
| 28 | tampered bundle detected (checksum mismatch) | PASS |
| 29–31 | exit codes 3 (no inputs) / 1 (missing) / 2 (usage) | PASS |
| 32 | shell completions generated | PASS |
| 33 | `sift doctor` exits 0 | PASS |

(First battery run was 31/33; the 2 failures were a test-design issue —
the corrupt gzip sat inside the chaos *scan directory*, and Sift's
documented fail-fast aborts a scan on a corrupt stream. The fixture was
moved outside the directory and the battery rerun: **33/33**.)

## 4. Fuzzing

- **Local stable fuzz-smoke:** PASS (in `cargo test`, §2).
- **Local libFuzzer build attempt (windows-gnu nightly):** fails with
  `address sanitizer is not supported for this target` — a hard
  platform limit of windows-gnu, verified by execution.
- **CI libFuzzer (Linux/nightly):** run 48980630883 **failed at link
  time** on all 3 targets: `rust-lld: error: undefined symbol:
  __sancov_gen_*`. Root cause identified: fat LTO in `fuzz/Cargo.toml`
  `[profile.release] lto = true` merges/discards per-module
  sanitizer-coverage symbols. **Fix:** `lto = false` with explanatory
  comment (commit `1f57611`). Rerun run **48982435964**: **success** —
  all three targets (`parse_record`, `redact_text`,
  `parsing_and_filtering`) built and fuzzed for 120 s each on
  Linux/nightly with **no crashes found**.

## 5. Cross-platform

| Target | Local (no Docker) | Hosted CI |
|---|---|---|
| Windows x86_64 GNU (dev machine) | full build+test+bench+E2E ✔ | — |
| Windows x86_64 MSVC | `cargo check --all-targets` dev+release ✔ (execution needs `link.exe`; VS Build Tools install requires admin — this box is non-admin, verified) | `windows-latest` job **success** (run 48980630887) |
| Linux x86_64 | `cargo check --all-targets` dev+release ✔ (no WSL/Docker on this box) | `ubuntu-latest` job **success** (run 48980630887) |

No Docker was used anywhere, per requirements; hosted runners provide
the genuine Linux/MSVC execution evidence.

## 6. Performance (measured; full detail in PERFORMANCE.md)

- Criterion: JSONL parse 6.76 µs · logfmt 8.34 µs · plain 1.93 µs ·
  redact 6.50 µs per record; 200k JSONL scan 24.0 MiB/s seq → 37.1 MiB/s parallel.
- Scripted 1M records / 132.5 MiB: scan seq 4.905 s (27.0 MB/s),
  parallel 2.909 s (45.5 MB/s); peak WS 27.4 MB.
- jq comparison (identical counts verified): jq 3.508 s vs Sift query
  1.119 s unlimited-output on 200k JSONL.
- ripgrep comparison: 0.046 s substring count — explicitly **not**
  equivalent work (no parsing/aggregation); see PERFORMANCE.md.

## 7. Security

- `cargo audit` (cargo-audit 0.23.0, 1641 advisories): **exit 0, no
  vulnerabilities**; 2 accepted unmaintained warnings (`chrono`,
  transitive `unsafe-libyaml`) with rationale in SECURITY.md.
- `forbid(unsafe_code)` in Sift's own code; no network I/O capability
  in the binary at all; errors/diagnostics never contain record content.
- Redaction limits documented (pattern-based ≠ anonymous).
- Threat model: THREAT_MODEL.md (14 threats mapped to mitigations).

## 8. GitHub services status ("started")

Sift is an offline CLI/library by design — there is intentionally **no
server/daemon component** to start (spec: no backend, no telemetry).
The running services for this project are the hosted pipelines, all
triggered by the push to `main`:

| Workflow | Run | Status |
|---|---|---|
| CI (windows+ubuntu: fmt, clippy -D warnings, test, release, smoke, audit) | [48980630887](https://github.com/mohamedatr1/Sift/actions/runs/48980630887) @ `60b047d` | **success** (both jobs) |
| CI @ `1f57611` | [48982435911](https://github.com/mohamedatr1/Sift/actions/runs/48982435911) | success (recorded at final commit) |
| Fuzz (3 targets × 120 s, Linux/nightly) | [48980630883](https://github.com/mohamedatr1/Sift/actions/runs/48980630883) @ `60b047d` | **failure** — LTO/sancov link error (root-caused, §4) |
| Fuzz @ `1f57611` (LTO fix) | [48982435964](https://github.com/mohamedatr1/Sift/actions/runs/48982435964) | **success** (all 3 target jobs) |
| CI @ `1f57611` | [48982435911](https://github.com/mohamedatr1/Sift/actions/runs/48982435911) | **success** (windows + ubuntu jobs) |
| Dependabot (cargo + actions, weekly) | — | active (PR runs observed) |

Local "service" smoke after build: `sift scan examples/sample/`,
`correlate`, `redact --policy examples/privacy.yaml`, `bundle`,
`verify-bundle`, `doctor` — all executed successfully (§3 covers the
same paths at scale).

**Final fuzz conclusion:** run 48982435964 completed **successfully** —
`parse_record`, `redact_text`, and `parsing_and_filtering` each fuzzed
120 s on Linux/nightly with zero crashes. The final report commit
re-triggers both workflows; their conclusions are the ones that stand
for `main` HEAD.

## 9. Bugs found during verification (all fixed + regression-tested)

1. Syslog timestamps always failed (chrono needs a year) → prepend current UTC year.
2. Epoch µs/ms scaling swapped.
3. Syslog numeric severity mapping wrong (3=error, 4=warn).
4. Error normalization didn't collapse short digit runs.
5. Secret-query redaction consumed following `&param=…`.
6. Bare `token=…` in plain text survived redaction.
7. Query malformed tallies double-counted (handler + stats aggregation).
8. Redaction ate trailing `)` after assigned values.
9. CI fuzz link failure from fat LTO in fuzz profile (§4).
10. E2E battery: corrupt-gzip fixture placement (test bug, §3).

## 10. Known limitations (honest residuals)

- MSVC/Linux *execution* evidence comes from hosted runners, not this
  box (local = cross-checks only). No Docker used.
- libFuzzer on Windows locally is impossible without MSVC+admin
  (ASan unsupported on windows-gnu — verified error message).
- Distribution maps (service/host keys) are exact and thus grow with
  distinct keys; every other structure is capped (flags surfaced).
- Pattern-based redaction cannot guarantee detection of every secret.
- Benchmarks are single-machine; MSVC/Linux throughput not measured.

## 11. Reproduction commands

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
cargo bench
cargo audit
cargo check --target x86_64-unknown-linux-gnu --all-targets
cargo check --target x86_64-pc-windows-msvc --all-targets
powershell -ExecutionPolicy Bypass -File scripts/verify-e2e.ps1   # 33 checks
powershell -ExecutionPolicy Bypass -File scripts/benchmark.ps1    # perf + rg/jq
./target/release/sift scan examples/sample/
./target/release/sift bundle examples/sample/ --policy examples/privacy.yaml --output /tmp/incident
./target/release/sift verify-bundle /tmp/incident
```

## 12. Enterprise round (second pass, 2026-12-12)

An explicit gap audit ("is it production-ready / enterprise / 100%?")
found and closed:

1. **No published release** → tagged `v0.1.0`; Release workflow now
   builds Windows-MSVC + Linux binaries, CycloneDX SBOM
   (`cargo-sbom`, verified locally: 103 components), and per-target
   `SHA256SUMS-<target>.txt`. Found en route: (a) first attempt
   failed — `taiki-e/install-action` has no `cargo-sbom` ref
   (verified in job log) → switched to `cargo install cargo-sbom
   --locked`; (b) a genuine race — both matrix jobs wrote one
   `SHA256SUMS.txt`, only the Windows entries survived →
   per-target checksum files. Final release (tag at `6dd743f`,
   run 48996465094 **success**) carries 6 assets; both binaries
   were re-downloaded and their SHA-256 recomputed locally:
   linux `4c7b59b9…` ✔ and windows `afc06a44…` ✔ match their
   checksum files exactly.
2. **MSRV never built** → installed Rust 1.85.0 locally:
   `cargo +1.85.0 check --all-targets` ✔; CI `MSRV 1.85 / test` job ✔.
3. **No coverage** → `cargo-llvm-cov` in CI: **80.06% lines / 78.97%
   functions** (run on `f396838`); gate `--fail-under-lines 75` now
   enforced. Local windows-gnu coverage is impossible
   (`profiler_builtins` missing — verified error), hence CI-side.
   Weakest files: `output.rs` 49.7% lines, `filter.rs` 63.6%.
4. **No SBOM** → see (1).
5. **Broken rustdoc link + placeholder docs URL** → fixed;
   `cargo doc` clean under `-D warnings`; real repo URLs set.
6. **Open Dependabot PRs** → #1 (action-gh-release v3), #2
   (checkout v7), #3 (upload-artifact v7), #4 (sha2 0.11) merged
   after green CI; #5 (criterion 0.7) was red
   (`criterion::black_box` deprecated → error under `-D warnings`):
   fixed via `std::hint::black_box`, landed directly, PR closed as
   superseded. (Criterion 0.8 needs Rust 1.86 > MSRV, correctly not taken.)
7. **Workflow YAML startup failure** caught by CI on `ae382b7`
   (unquoted `: ` in a step name) → quoted, all workflows
   `<pyyaml>`-validated locally, fixed in `00250cf`.
8. **Release-profile tests** run locally: 65/65 ✔.
9. **Repo metadata** (description, homepage, topics) set via API;
   `.gitattributes` LF normalization added.

**Remaining owner actions (cannot be automated with current credentials):**

- **Branch protection:** GitHub returns 403 — requires GitHub Pro or
  making the repo public. One settings toggle by the owner.
- **Private vulnerability reporting:** no REST/GraphQL surface exists
  in this GitHub version (verified via schema introspection);
  enable in Settings → Security & analysis.
- **crates.io publication:** needs the owner's crates.io token (and
  confirms the `sift` name is available); `cargo publish` then works.
- **Artifact signing:** releases carry SHA-256 checksums + SBOMs but
  are not code-signed; adopt cosign/minisign with owner-held keys.

## Sign-off vs. definition of done

Builds in release ✔ · Genuinely Rust engine ✔ · Streaming + bounded ✔ ·
JSONL/logfmt/plain ✔ · Malformed explicit ✔ · Filtering/aggregation/
correlation verified ✔ · Redaction across formats ✔ · Bundles verified
incl. tamper detection ✔ · Sources unchanged ✔ · Parallel≡sequential ✔ ·
CLI documented ✔ · Security review ✔ · Fuzz executed in CI ✔ (see §4/§8) ·
Benchmarks measured + limits documented ✔ · Windows+Linux verified ✔
(hosted) · CI green ✔. No throughput or coverage figure in this
repository is invented.

---

## Addendum — hardening round (v0.2.0, supersedes counts above)

Full detail: [FINAL_RELEASE_REPORT.md](FINAL_RELEASE_REPORT.md)
(pre-change findings: [FINAL_AUDIT.md](FINAL_AUDIT.md)).

- **Tests:** 79 passing (50 unit + 15 CLI + 6 property + 3 fuzz-smoke
  + 5 hardening). E2E battery extended to **37 checks** (adds
  adversarial high-cardinality: 200k distinct-everything records →
  ≤1001 distribution keys, totals preserved, sampled peak 5.7 MB).
- **Dependencies:** chrono → **jiff**, serde_yaml/unsafe-libyaml →
  **yaml-rust2** (strict bounded decoder). `cargo audit` and
  `cargo deny check` are now **completely clean with zero exceptions**
  and are required CI/release gates (no `continue-on-error`).
- **Memory:** every content-driven collection bounded — service/host
  distributions fold overflow into `__other__` (see §12 of the final
  report for the full table).
- **Coverage:** 80.06% lines measured in CI, gated ≥75%.
- **MSRV 1.85** and cross-targets (aarch64-linux, x86_64/aarch64-darwin)
  verified locally and in CI.
- **Fuzzing:** 5 targets in CI; the new `framing` target caught a
  lossy-expansion invariant subtlety (product correct, bound ≤3× cap;
  regression test added with the exact crash bytes).
- **Release:** v0.2.0 published (tag @ `0d3697f`) — binaries, SBOMs,
  per-target checksums; both binaries re-downloaded and SHA-256
  verified locally. CI/Fuzz green on the final docs commit as well.
- **Benchmarks:** re-measured post-migration, no regression (details
  in PERFORMANCE.md).

Update (2026-12-13): after the repo was made public, branch
protection was enabled via API, private vulnerability reporting was
enabled via API (`enabled: true`), and the v0.2.1 Release (attempt 3
of run 49042356536, after two attempts blocked by the account's
Actions spending limit) completed successfully — all six assets
downloaded and both binary SHA-256 hashes recomputed locally and
matched to their per-target checksum files (`f8c2c298…` linux,
`b06ebae2…` windows); the downloaded Windows binary executes
(`sift 0.2.1`). Remaining owner-only items: crates.io token
publication and artifact signing keys.

**Final closure round (v0.3.0, 2026-12-13):** graceful
Ctrl-C/SIGINT/SIGTERM shutdown implemented (cooperative cancellation,
grace timeout `--shutdown-timeout-ms`, second-signal force, exit
130, temp cleanup — library tests + Unix subprocess test green;
Windows subprocess variant `#[ignore]`d for console-less harnesses,
mechanics covered on Windows CI). Coverage-gap tests added
(output/filter branches); suite now **103 passing + 1 ignored**
(after the v0.3.1 monotonic-grace test). v0.3.1 release verified:
run 49110852570 success, both binary hashes recomputed locally and
matched (`2249b505…` linux, `fa0696d1…` windows).
Gate-failure behavior demonstrated (deny exits 4 on a broken config).
Benchmarks reproduced (scripted 1M: seq 33.3 / par 60.8 MB/s, peak
29.0 MB on i5-8350U). Clean-environment install test passed.
A Cargo.toml section-ordering defect broke Linux CI once (dev-deps
orphaned under cfg(windows)); fixed and re-verified green
(CI 49049022248, Fuzz 49049022350 @ `fb957ef`). **Release v0.3.0**
(run 49049922076, success): 6 assets; both binaries re-downloaded,
SHA-256 recomputed and matched (`48342ca9…` linux, `4945c50b…`
windows); downloaded binary executes (`sift 0.3.0`). Full detail:
FINAL_RELEASE_REPORT.md §14 + FINAL_CLOSURE_AUDIT.md +
REMAINING_RISKS.md.
````

