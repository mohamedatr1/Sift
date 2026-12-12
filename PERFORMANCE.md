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
| Sift | 0.1.0, commit at time of run (see git log) |

## Criterion microbenchmarks (`cargo bench`)

Criterion 0.5, release profile, 100 samples (10 for scans). Dataset
for scan benches: 200 000 generated JSONL records in 4 files
(≈ 33.6 MiB), generated deterministically by the bench harness.

| Benchmark | Median | Notes |
|---|---|---|
| parse one JSONL record | 6.76 µs | ~180-byte record, full `serde_json` parse + normalization |
| parse one logfmt record | 8.34 µs | hand-written scanner |
| parse one plain record | 1.93 µs | timestamp + severity heuristics |
| filter 1 024 events (level+service) | 266 µs | ≈ 0.26 µs/event |
| redact one secret-bearing line | 6.50 µs | 6 built-in detectors |
| scan 200k JSONL, sequential | 1.399 s · 24.0 MiB/s | jobs=1 |
| scan 200k JSONL, parallel | 0.907 s · 37.1 MiB/s | jobs=0 (8 threads, 4 files → ≤4 workers busy) |

Interpretation: JSON parsing dominates scan cost (≈ 25 MB/s/core
matches the per-record parse benchmark). Parallel speedup here is
1.54× because only 4 files exist for 8 threads — file count caps
useful workers in the per-file model (DECISIONS/0002). The 1M-record
run below (also 4 files) shows the same shape.

## End-to-end scripted benchmark (`scripts/benchmark.ps1`)

Dataset: `examples/generate` with `--records 1000000 --files 4`
(mixed formats cycling jsonl/logfmt/plain/jsonl, ~20% error records,
seed 42) = **138 887 076 bytes (132.5 MiB), 1 000 032 logical records**
(1 000 020 parsed, 12 malformed — the generator's planted invalid
lines). Best of 3 runs each:

| Operation | Best time | Throughput |
|---|---|---|
| `sift scan --jobs 1 --format json` | 4.905 s | 27.0 MB/s |
| `sift scan --jobs 0 --format json` (parallel) | 2.909 s | 45.5 MB/s (1.69×) |
| `sift query --level error --format jsonl` (mixed dir) | 3.179 s | 41.7 MB/s over input bytes |
| Parallel scan peak working set (50 ms sampling) | **27.4 MB** | for 132.5 MiB input / 1M records |

The 27.4 MB peak is the bounded-memory claim made concrete:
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
| `jq -c 'select(.level=="error")'` | 3.508 s | all 39 916 matches, reserialized |
| `sift query --level error --format jsonl` (default limit 10 000) | 0.868 s | first 10 000 matches retained (bounded), scan completes for counts |
| `sift query --level error --format jsonl --limit 1000000` | 1.119 s | all 39 916 matches |

Caveats, plainly: jq's task here is single-format parse→filter→emit
with unbounded output; Sift additionally normalizes into its event
model (aliases, timestamps, severity) — and with equal (unlimited)
output it measured ≈ 3.1× faster on this box for this file. The
bounded-retention variant (0.868 s) is *not* doing equal output work
and is listed only to show the retention effect. jq processes one
file per invocation in this comparison because the generated
mixed-format directory is outside jq's domain; multi-file formats
are precisely where Sift's normalized model applies and jq does not
compete.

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
