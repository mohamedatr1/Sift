# Sift — Final Audit (pre-hardening baseline, 2026-12-12)

Scope: complete source, manifests, lockfile, transitive deps, parsers,
aggregation, pipeline, redaction, correlation, export, CLI, scripts,
benchmarks, tests, fuzz targets, CI, docs. Baseline commit: `d1055db`
(+ generator scripts). This audit was written **before** hardening
changes; fixes are tracked in FINAL_RELEASE_REPORT.md.

## Dependency state (cargo tree --depth 1, cargo audit)

Direct deps: chrono 0.4.46, clap 4.6, clap_complete 4.6, csv 1.4,
flate2 1.1, memchr 2.8, rayon 1.12, regex 1.13, serde 1.0, serde_json
1.0, serde_yaml 0.9.34+deprecated, sha2 0.11, thiserror 2, tracing,
tracing-subscriber. Dev: criterion 0.7, proptest 1.11, tempfile 3.27.

`cargo audit` (1641 advisories): **0 vulnerabilities**, 2 warnings:

| Advisory | Crate | Class | Root cause |
|---|---|---|---|
| RUSTSEC-2026-0543 | chrono | unmaintained (all versions, no fix) | maintainer soft-deprecated chrono, recommends **jiff** (or `time`) |
| RUSTSEC-2024-0449 | unsafe-libyaml | unmaintained | c2rust transpilation of libyaml, pulled by deprecated `serde_yaml` (archived Mar 2024) |

Researched replacements (crates.io, 2026-12-12):

- **jiff 1.1.1** — MSRV **1.85** ✔, maintained by BurntSushi, pure Rust,
  named successor to chrono. `time` 0.3.55 needs Rust 1.88 ✘.
- YAML: `serde-saphyr` (safe, maintained) needs Rust **1.89** ✘;
  `yaml_serde` still sits on c2rust unsafe libyaml ✘ (moves the problem);
  `serde_yml` 0.0.13 is itself a deprecated shim over `noyalib` (1.89 ✘);
  `oneyaml` 1.2 (MSRV 1.85) is new; **`yaml-rust2` 0.13.2 (MSRV 1.85 ✔,
  pure-Rust YAML 1.2 parser, actively released)** — chosen, with a strict
  hand-written policy decoder (the only serde-YAML consumer is one typed
  policy struct, so manual decoding is small and auditable).

## Memory-bound audit (pre-hardening)

| Structure | Bound | Verdict |
|---|---|---|
| Read buffer / record size | `--buffer-size` / `--max-record-bytes` ✔ | bounded |
| Top-error keys, distinct trace/request ids, incident buckets | `--max-cardinality` + overflow flag ✔ | bounded |
| Query retention + context ring | `--limit`/`--context` ✔ | bounded |
| Diagnostics samples | hard cap 50 ✔ | bounded |
| Bundle exported events | `--event-limit` ✔ | bounded |
| Per-event fields map | bounded by record bytes; values capped 4096 chars ✔-ish | field *count* per record bounded by record size; acceptable, document |
| **Service distribution (BTreeMap)** | **none — grows with distinct service names** | **FINDING M-1** |
| **Host distribution (BTreeMap)** | **none — grows with distinct host names** | **FINDING M-2** |
| Severity distribution | keys are 8 enum variants | inherently bounded ✔ |
| Format distribution | keys are 3 enum variants | inherently bounded ✔ |
| Span IDs | never stored | ✔ |
| FileStats list | grows with input file count (operator-supplied list, not content) | document |
| Redaction stats | scalar counters ✔ | bounded |
| Regex automata | size-capped at compile ✔ | bounded |
| serde_json nesting | serde_json default recursion limit (128) → malformed ✔ (needs explicit test) | verify |

## Parser / pipeline audit notes

- JSONL: serde_json Value parse; non-object → malformed; field values
  truncated at 4096 chars with `_sift_truncated` marker. Deep nesting
  behavior relies on serde_json's recursion guard — add explicit test.
- logfmt: hand-written O(n) scanner; char-Vec allocation per line is
  O(line length) ✔.
- Plain: heuristic timestamp/severity; scan head bounded to 160 chars.
- Framing: chunked reader never accumulates > max-record; multiline
  continuation respects cap. Invalid UTF-8 → counted malformed.
- gzip: magic-byte detection, streaming decode; corrupt stream aborts
  scan with controlled `CorruptInput` (fail-fast, documented).
- Determinism: discovery sorted ✔, distributions BTree ✔, top-errors
  sorted ✔, incidents sorted ✔, correlate sorted ✔. Parallel merge in
  input order ✔. **Not yet tested:** buffer-size invariance, input
  order permutation invariance (add tests).
- Ctrl-C: default OS termination; temp+rename publication means no
  output corruption; no graceful-drain handler (document).

## Redaction audit notes

- Detectors run on message/fields/error_type; field-name rules first.
- Existing tests cover bearer/assignments/query-params/known-formats/
  email/nested JSON/logfmt/plain/custom YAML. Gaps to close:
  duplicate YAML keys silently last-wins (serde_yaml), no policy size
  limit, no nesting limit — all addressed by the yaml-rust2 decoder.
- Export paths all go through temp-file + rename; overlap/overwrite
  preflight ✔; bundle checksums verified + tamper test ✔.

## CI / release audit notes

- `cargo audit` step is `continue-on-error: true` in ci.yml — a
  security gate that cannot fail the build is not a gate. **FINDING C-1.**
- No license/ban/source policy (`cargo deny` absent). **FINDING C-2.**
- Builds not run with `--locked` in CI (lockfile drift invisible). **C-3.**
- Coverage gate exists (75% lines, measured 80.06%) ✔; MSRV job ✔;
  cross-target checks ✔; fuzz job (120 s × targets) ✔ — expand targets.

## Findings register (to fix in this round)

| ID | Severity | Finding |
|---|---|---|
| D-1 | high (supply chain) | chrono unmaintained (2026-0543) → migrate to jiff |
| D-2 | high (supply chain) | serde_yaml + unsafe-libyaml unmaintained (2024-0449) → yaml-rust2 + strict decoder w/ dup-key & size/depth limits |
| D-3 | medium | no license/ban/source policy → cargo-deny config + CI gate; audit continue-on-error removed |
| M-1/M-2 | high (memory) | service/host distributions unbounded → bounded folding into `__other__` + overflow flag + tests + adversarial E2E |
| M-3 | medium | JSON deep-nesting / huge field counts untested → add tests |
| T-1 | medium | determinism under buffer-size/input-order variation untested → add tests |
| F-1 | medium | fuzz targets miss framing + bundle manifest parsing → add targets + CI matrix entries |
| R-1 | medium | duplicate YAML keys silently accepted → reject (decoder) |
| C-1..C-3 | medium | CI security gate can't fail; no deny; no --locked → fix |

Baseline verified state entering this round: 65 tests pass, E2E battery
33/33, CI+Fuzz green on `d1055db`, release v0.1.0 published (checksums
verified), coverage 80.06%.
