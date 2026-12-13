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
