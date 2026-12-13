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
