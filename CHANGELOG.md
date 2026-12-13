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
