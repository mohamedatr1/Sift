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
| 4. Filtering & aggregation | Composable filters, distributions, bounded top-K, distinct-id caps, diagnostics samples | VERIFIED | Filter/aggregate tests |
| 5. Parallel processing | Per-file workers in bounded rayon pool, deterministic merge | VERIFIED (Windows/GNU) | `parallel_equals_sequential` test + benchmarks |
| 6. Correlation & incidents | Trace/request/span correlation with bounded context; candidate incident windows | VERIFIED | CLI tests |
| 7. Redaction & safe exports | YAML policy, built-in detectors, atomic writes, overlap/overwrite guards, symlinks skipped by default | VERIFIED | Redaction + CLI tests (incl. source-hash unchanged) |
| 8. CLI & reports | scan/query/correlate/incidents/redact/bundle/verify-bundle/doctor/version; human/JSON/JSONL/CSV; standalone HTML report | VERIFIED | CLI end-to-end tests |
| 9. Performance | Criterion benches, generated datasets, seq-vs-parallel, rg/jq comparisons, memory sampling | VERIFIED | PERFORMANCE.md (measured numbers only) |
| 10. Testing | Unit, integration, property (proptest), deterministic fuzz-smoke; cargo-fuzz targets | VERIFIED (65 tests + 33-check E2E battery `scripts/verify-e2e.ps1`); libFuzzer executes in CI (`.github/workflows/fuzz.yml`) — local ASan on windows-gnu verified unsupported | `cargo test`; `scripts/verify-e2e.ps1` 33/33; see TESTING.md / VERIFICATION_REPORT.md |
| 11. Cross-platform & release | CI (fmt/clippy/test/build on Windows+Linux), release workflow with checksums | VERIFIED compile for linux-gnu + windows-msvc targets locally (`cargo check --target … --all-targets`); full test execution on Windows-MSVC + Linux via GitHub-hosted runners (no Docker needed) | .github/workflows/; VERIFICATION_REPORT.md |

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
- [x] cargo-audit run (exit 0; no vulnerabilities; 2 accepted unmaintained-dependency warnings — see SECURITY.md)
