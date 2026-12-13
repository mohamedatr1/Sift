# Sift — Remaining risks & limitations (explicit, reviewed 2026-12-13)

Nothing here is a known release-blocking defect (all releases gates in
FINAL_RELEASE_REPORT.md pass). These are the residual risks a
deploying organization should accept knowingly.

## Security

- **Pattern-based redaction is best-effort.** Secrets with novel
  formats, encoded/encrypted values, values split across records, or
  deliberately detector-excluded content can pass through. Redacted
  output is sanitized, **not anonymous**. Mitigation: custom patterns
  + field rules; treat exports as sensitive. (`SECURITY.md`)
- **No artifact signing.** Releases carry SHA-256 checksums + SBOMs;
  authenticity rests on GitHub/TLS. Signing needs owner-held keys
  (cosign/minisign) — not yet adopted.
- **crates.io not published.** Distribution is GitHub Releases +
  `cargo install --path .` from a checkout. Publishing needs the
  owner's crates.io token (and name availability).

## Correctness / semantics

- **Overflow semantics:** under cardinality caps, distinct
  trace/request counts and top-error admission are lower bounds
  (flagged via `cardinality_overflow`); service/host named-key counts
  are exact with the tail in `__other__`. Consumers must check the flag.
- **Strict YAML policies:** duplicate keys, unknown fields, aliases,
  and wrong types are now rejected (previously tolerated). A lenient
  legacy policy may need a one-time cleanup.
- **Timestamp edges (jiff):** leap-second `:60` clamps to `:59`;
  instants beyond jiff's range (extreme year-9999 values) parse as
  `None` (raw string preserved, record still counted).
- **Files changing during processing** are read as-streamed; no
  snapshot isolation is claimed. A file replaced mid-scan yields a
  mix of old/new records, counted as read.

## Platform / operations

- **Windows signal delivery in automation:** the Windows subprocess
  Ctrl-C test is `#[ignore]`d — synthetic console events don't reach
  handlers in console-less harnesses (CI services, agent shells;
  verified empirically, including with an isolated ctrlc probe).
  Cancellation mechanics are covered by library-level tests on
  Windows CI and a real SIGINT subprocess test on Unix. In an
  interactive terminal, Ctrl-C works via the console subsystem.
- **MSVC local execution** evidence is hosted-runner based (dev box
  is non-admin; VS Build Tools need elevation). Cross-compilation
  checks for MSVC/Linux/macOS targets run locally and in CI.
- **Single-file scans are sequential** by design (per-file
  parallelism); a single huge file does not use all cores.

## Assurance limits

- **Fuzzing is time-boxed** (120 s/target/push in CI) plus a stable
  seeded-mutation suite — strong regression protection, not proof of
  absence. Local libFuzzer on windows-gnu is impossible (ASan
  unsupported there — verified error).
- **Coverage floor is 75% lines** (measured ~80%); rendering-heavy
  paths (`output.rs`) remain the thinnest area.
- **Benchmarks are single-machine** (i5-8350U dev box); throughput
  varies ±10–30% run-to-run there. Memory bounds are structural and
  reproduced (~29 MB at 132 MiB input), but absolute throughput on
  other hardware is **NOT VERIFIED**.
- **Branch protection** is enabled with admin bypass
  (`enforce_admins=false`) so the owner can still push directly;
  flip to enforced when a second maintainer exists.
