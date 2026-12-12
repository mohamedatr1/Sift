# Sift — Final Closure Audit (2026-12-12, independent re-verification)

Supersedes the pre-hardening FINAL_AUDIT.md (preserved in git history at
`d1055db`). Method: re-inspect current tree + execute probes; no prior
report treated as proof. Baseline: HEAD `82952fe`, tree clean,
`cargo audit` exit 0 (145 crates), `cargo deny check` ok.

## Findings register (closure round)

| ID | Severity | Component | Issue | Verification method |
|---|---|---|---|---|
| C-1 | medium | timestamps (jiff) | DST-boundary offsets, leap seconds, >9-digit fractions unverified | probe tests: same-instant via EST/EDT offsets must compare equal; leap-second and fraction behavior documented either way |
| C-2 | medium | YAML decoder | Event-count cap (100k) implemented but untested at the boundary | test: >100k-event policy rejected; just-under accepted |
| C-3 | medium | gzip reader | CRC-corrupt trailer and mid-stream truncation behavior unverified | tests: both must be controlled `CorruptInput`, no panic, no partial counts presented as success |
| C-4 | medium | discovery/paths | Unicode filenames on Windows unverified | test: scan dir containing `日本語.log` |
| C-5 | low | outputs | "Never emits ANSI" claim untested | test: human outputs contain no ESC byte |
| C-6 | medium | bundle export | Byte-reproducibility of two bundles from identical inputs untested | test: build twice, compare every file's SHA-256 |
| C-7 | medium | bundle verify | Manifest path-traversal entries (`../x`) — code rejects, untested | test: crafted manifest → unsafe-entry problem reported |
| C-8 | medium | redaction | Pathological custom regex (`(a+)+$`) resource behavior untested | test: completes quickly (linear engine) on 200k-char input |
| C-9 | medium | aggregation | High-cardinality proof at 200k; brief asks millions-scale | extend unit test to 1M distinct-everything records; E2E sampled RSS |
| C-10 | low | JSONL parser | Duplicate JSON keys: behavior (serde last-wins) undocumented | test + FORMAT_SPEC note |
| C-11 | low | plain parser | Severity search is bound to first 160 chars — undocumented bound | FORMAT_SPEC note |
| C-12 | medium | CI gates | Gate *failure* behavior (deny/audit actually failing CI) never demonstrated | local negative test: deliberately broken deny config must exit non-zero; workflow inspected for `continue-on-error` |
| C-13 | medium | benchmarks | Published numbers are historical; reproduce on current code + record CPU/RAM/OS | rerun criterion + scripted 1M; record environment in PERFORMANCE.md |
| C-14 | medium | clean install | Release binary never run in a stripped environment | download v0.2.x asset, run with cleared env against generated data |
| C-15 | low | files changing mid-read / Ctrl-C | Inherent streaming/OS semantics; must be documented, not claimed | docs in FINAL_RELEASE_REPORT limitations |

## Confirmed-clean areas (re-verified this round)

- chrono / serde_yaml / unsafe-libyaml absent from graph
  (`cargo tree -i` ×3); audit + deny clean, zero exceptions.
- Bounded structures inventory: see FINAL_RELEASE_REPORT.md §4 table
  (re-audited in code this round: severity/format enum-bounded by
  construction; span IDs never stored; attribute keys are per-record
  only and bounded by the record cap).
- Sequential ≡ parallel, buffer-size and input-order invariance:
  hardening tests (re-run this round).
- Redaction: sources unchanged (hash-verified), temp+rename
  publication, overlap/overwrite refusals, tamper-evident bundles.

## Exit criteria for this closure

All C-items either fixed with regression tests or explicitly
classified PARTIALLY VERIFIED / BLOCKED with reasons in
FINAL_RELEASE_REPORT.md. Version bump + tagged release with
verified assets; `all_project_sift.md` regenerated.
