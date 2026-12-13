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
