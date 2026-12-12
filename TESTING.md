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
