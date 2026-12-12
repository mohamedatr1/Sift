# Sift Security Model

## Guarantees

1. **Local-first.** Sift performs no network I/O of any kind: no
   telemetry, no update checks, no external services. Log data never
   leaves the machine except through files the operator explicitly
   writes (`redact --output`, `bundle --output`).
2. **Sources are sacred.** Input files are opened read-only. `redact`
   and `bundle` refuse outputs that overlap inputs; tested by hashing
   sources before/after runs.
3. **No unsafe Rust** in the core library (`#![forbid(unsafe_code)]`).
   Memory safety is the compiler's, not the author's promise.
4. **No execution of input.** Log content is data only: never executed,
   never passed to a shell, never deserialized into executable
   structures, never used as a format string.
5. **Error messages are content-free.** Parser/redactor failures report
   fixed-vocabulary reasons and basenames — a failure cannot echo the
   secret it was processing. Diagnostics samples carry no record text.
6. **Bounded everything** (see ARCHITECTURE.md): malformed/hostile
   input degrades to counted malformed records and flags, not crashes
   or unbounded memory. All regexes use the linear-time `regex`
   automata with compiled-size caps — no ReDoS.
7. **Safe output publication.** File outputs are written to temp files
   in the destination directory, flushed/`sync_all`ed, then renamed.
   Overwrites require `--force`; bundle replacement keeps a rollback
   copy until the new bundle is complete.
8. **HTML reports are inert**: no scripts, no external references, and
   every dynamic string is HTML-escaped.

## Redaction — what it does and does not promise

Built-in detectors: authorization headers, bearer tokens,
`key=value`/ `key: value` secret assignments, secret query parameters,
recognizable key formats (AWS access keys, GitHub tokens, JWTs, PEM
private-key headers, `sk-…` keys), email addresses; plus whole-value
replacement for sensitive field names and user YAML field rules /
regex patterns.

**Pattern-based redaction cannot guarantee detection of every secret
or every form of personal information.** Secrets with novel formats,
encoded/encrypted values, secrets split across fields, or data the
detectors were configured to skip will pass through. Redacted output
must therefore **not** be described as universally anonymous — treat
it as *sanitized evidence*, still handle it as sensitive, and review
it before sharing. The policy file (`--policy`) is data, not code:
invalid policies fail closed with a usage error rather than silently
skipping redaction.

Known redaction gaps (documented, not hidden):

- A bare `token=…` in prose is redacted; a token presented without any
  key/assignment context and without a recognizable format may not be.
- Long random hex strings (hashes, ids) are deliberately *not*
  redacted by default — they are usually not secrets, and blanket
  redaction would destroy incident utility. Add a custom pattern if
  your environment needs it.
- Redaction is applied per logical record. A secret split across a
  multiline record boundary can evade text detectors (field-level
  rules still apply to structured fields).
- In `redact` exports, invalid-UTF-8 records are written lossily
  (counted in stats); over-long records are truncated at the limit.

## Reporting vulnerabilities

## Dependencies

`cargo audit` was run against the committed `Cargo.lock`
(2026-12-12): **no vulnerabilities**; two *unmaintained* warnings —
`chrono` (RUSTSEC-2026-0543) and `unsafe-libyaml` (transitive via
`serde_yaml`, RUSTSEC-2024-0449). Both are accepted consciously:
chrono is replaced only with a churnful migration to `time` for no
functional gain, and serde_yaml's libyaml port is a parser for
*operator-supplied policy files* (trusted configuration, not log
data). Note our own "no unsafe" guarantee covers Sift's code, not
every transitive dependency's internals.

This is a local tool; please open an issue on the repository with a
minimal reproducer (crafted log lines are ideal — they cannot contain
real secrets and still exercise the parsers). Do not attach real logs.
