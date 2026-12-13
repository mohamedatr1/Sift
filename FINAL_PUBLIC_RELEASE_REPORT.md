# Sift — Final Public Release Report (v0.3.2)

**Date:** 2026-12-13 · **Repo:** https://github.com/mohamedatr1/Sift (public)
**Baseline:** v0.3.1 (`19e572d` code, released & checksum-verified)
**Method:** independent re-inspection of source, manifests, workflows
and docs; fresh executions. Prior green reports were not trusted.

## 1. Documentation / version inconsistencies found & fixed

| # | Inconsistency | Fix |
|---|---|---|
| V-1 | README claimed "current release: 0.2.x" while v0.3.0/v0.3.1 existed | → 0.3.x with Releases link |
| V-2 | PERFORMANCE.md environment table still said "Sift 0.1.0" | → 0.3.1 closure reproduction, original rows labeled |
| V-3 | Test/E2E counts stale in several docs (65 tests / 33 checks) | Swept: 103 tests + 1 ignored, 37-check battery (TESTING.md, VERIFICATION_REPORT addendum, PROJECT_PLAN, CHANGELOG) |
| V-4 | Exit-code docs lacked 130 | FORMAT_SPEC §7, README, ARCHITECTURE, doctor output all updated in the shutdown round; re-verified consistent here |

Historical figures in FINAL_RELEASE_REPORT.md / VERIFICATION_REPORT.md
body sections are intentionally preserved as dated records;
addenda mark superseded values explicitly.

## 2. Graceful shutdown review

- **Unix (VERIFIED):** subprocess SIGINT test (kill -INT → exit 130,
  empty stdout, "interrupted" diagnostic) runs in CI on Linux/macOS.
- **Windows (PARTIALLY VERIFIED):** the subprocess Ctrl-C test remains
  `#[ignore]`d with an AllocConsole attempt added. Evidence gathered
  this round: in this agent harness, synthetic Ctrl-C events do not
  reach handlers (isolated ctrlc probe also silent), while library-level
  cancellation tests run green on Windows CI and the mechanics are
  identical code paths. In a real interactive terminal the handler is
  installed by `ctrlc` (SetConsoleCtrlHandler) before argument parsing.
  Manual check: run a long `sift scan`, press Ctrl-C → exit 130.
- **Grace timing (VERIFIED):** monotonic `Instant` base (v0.3.1 fix);
  wall-clock changes cannot affect expiry. Semantics: 1st signal →
  stop scheduling + grace window; 2nd signal → immediate abort.

## 3. Release workflow review

| Gate | State |
|---|---|
| cargo-deny advisories (vuln + unmaintained) | required step, fails release on findings ✔ |
| cargo test (release profile, **added this round** before build) | mandatory ✔ |
| `--locked` builds | ✔ |
| SBOM (CycloneDX via cargo-sbom) | ✔ per-target, checksummed |
| Per-target SHA256SUMS | ✔ (race fixed in 0.2.x round) |
| Action versions | checkout v7, upload-artifact v7, action-gh-release v3, install-action for llvm-cov/deny (verified working; cargo-sbom via `cargo install` after a ref failure — documented) |
| Restricted-action/permission scope | workflow `contents: write` only where needed ✔ |

## 4. Artifact signing — BLOCKED (owner-only)

No signing credentials/infrastructure exist in this environment, so
**no signature is claimed**. Releases carry SHA-256 checksums + SBOMs.
Owner unblock path (documented in REMAINING_RISKS.md): generate a
cosign keypair (or minisign), store the private key outside the repo,
add `COSIGN_PASSWORD`/key secrets, and sign `dist/*` in the release
workflow with `cosign sign-blob`. Until then this item stays BLOCKED.

## 5. Actual binary verification

- v0.3.1 assets (previous release): re-downloaded this round —
  hashes matched (recorded in FINAL_RELEASE_REPORT.md §14).
- v0.3.2 assets: Release run **49135591535 success**; all 6 assets
  downloaded, SHA-256 recomputed locally and matched to
  `SHA256SUMS-<target>.txt` — linux `b09fc22a…`, windows `8caf5574…`.
  Downloaded Windows binary executed from an isolated clean
  directory (`sift 0.3.2`) and correctly scanned the demo dataset
  (668 records / 666 parsed / 2 malformed, matching the in-repo demo).

## 6. Portfolio demonstration

`examples/demo_data.rs` + `scripts/demo.ps1` / `scripts/demo.sh` +
`PORTFOLIO_DEMO_GUIDE.md`: deterministic multi-service dataset
(JSONL/logfmt/plain/gzip, malformed lines, planted fake secrets,
cross-service trace). Executed end-to-end here: scan (668 records,
2 malformed counted), payments query, cross-format correlation
(5 structured matches + plain-text mentions), incident window
(40-error burst), redaction (3 redactions, secrets absent — PASS),
bundle + verify OK. First-run generator compile noted in guide.

## 7. Classification summary

| Criterion | Class |
|---|---|
| Builds (Windows-MSVC/Linux/macOS checks, MSRV 1.85) | VERIFIED |
| Tests (103 + 1 ignored, E2E 37/37) | VERIFIED |
| Graceful shutdown mechanics | VERIFIED |
| Windows subprocess signal test | PARTIALLY VERIFIED (ignored; interactive-console manual check documented) |
| Dependencies (audit + deny, zero exceptions) | VERIFIED |
| Release assets + checksums + SBOM | VERIFIED (v0.3.2, see §5) |
| Artifact signing | BLOCKED (owner keys) |
| crates.io publication | BLOCKED (owner token) |

## 8. Release decision

**GO — v0.3.2 is the public release.** No functional code changes
since v0.3.1 (release-gate strengthening, demo, docs). All mandatory
gates pass on the tagged commit; assets verified after publication.
Remaining items are owner credential actions, not engineering defects.
