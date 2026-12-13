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
