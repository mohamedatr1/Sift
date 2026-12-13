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
