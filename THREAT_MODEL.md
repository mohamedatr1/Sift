# Sift Threat Model

**Scope:** the `sift` library + CLI running on the operator's machine,
processing log files that may be attacker-influenced (compromised
services, malicious tenants, crafted uploads) or simply huge/corrupt.
The operator, the filesystem, and the Sift binary are trusted; log
*content* and log *filenames* are not. Out of scope: a compromised
host, a malicious redaction *policy* supplied by the operator
themselves (a policy is trusted configuration — but see regex caps),
and physical access.

| # | Threat | Vector | Mitigation (implemented) | Residual risk |
|---|---|---|---|---|
| T1 | Parser crash / UB on malformed input | Invalid JSON, pathological logfmt quoting, invalid timestamps, unicode edges | Total parser functions returning `Result`; no unsafe code; property tests + 20k-iteration seeded mutation harness (fuzz-smoke) + cargo-fuzz targets | cargo-fuzz not yet run on nightly (documented); mutation harness mitigates |
| T2 | Resource exhaustion (RAM) | GB single-line record, billions of distinct trace ids/services, huge files | Chunked bounded reader (never accumulates > max-record), cardinality caps with overflow flag on **every** content-driven structure — top-errors, distinct ids, incident buckets, and service/host distributions (overflow folds into `__other__`, totals preserved); severity/format keys are enum-bounded; bounded query retention; hard caps on samples/services-per-error. Verified adversarially (200k distinct services/hosts/traces → ≤ cap+1 keys, peak WS ~6 MB sampled) | Runtime overhead (regex automata, thread stacks, per-file stats for operator-supplied file lists) is fixed/documented, not content-proportional |
| T3 | Resource exhaustion (CPU) | ReDoS regex in policy, pathological logfmt | Linear-time `regex` automata only; 1 MiB compiled-size cap, 8 KiB pattern cap; hand-written logfmt scanner is O(n) | Custom patterns can still be slowish (linear ≠ fast); operator-supplied |
| T4 | Path traversal via output paths | `--output ../../etc`, input named `..\\evil` | Outputs are operator-chosen directories; per-file output names derive from *relative* in-tree paths or basenames only; bundle manifest verification rejects entries containing `/`, `\`, or `..` | Operator pointing `--output` at a sensitive dir is operator error; overwrite refused by default |
| T5 | Symlink attacks | Symlinked log dir/file tricking Sift into reading/writing outside the tree | Walks skip symlinks by default (counted + reported); `--follow-symlinks` is explicit opt-in; output-inside-input refused | Explicitly named symlink files are followed (operator named them) |
| T6 | Overwrite / data destruction | `redact --output` onto sources, bundle onto existing dir | Overlap preflight, existence refusal without `--force`, temp-file + rename publication, bundle rollback copy | `--force` is trusted operator intent |
| T7 | Secret leakage via errors/diagnostics/logs | Parser errors echoing record content; RUST_LOG tracing | Fixed-vocabulary reasons, basenames only, no record text in diagnostics; tracing off by default and content-free call sites | Operator `RUST_LOG` output is theirs to handle |
| T8 | Secret leakage via exports | Unredacted fields in bundles/queries | Redaction applied inside query/bundle paths (not a post-filter the operator can forget when using `bundle`/`redact`); field-name rules catch structured secrets regardless of value format | Pattern redaction limits (SECURITY.md) — residual by design, documented |
| T9 | HTML injection in reports | `<script>` in log messages rendered into report.html | Full escaping of every dynamic value; no scripts/links generated | None known |
| T10 | Decompression bombs | Small .gz expanding to TBs | Streaming decode with same record/cardinality bounds as plain text; corrupt streams controlled-error | CPU/time proportional to decompressed size (inherent) |
| T11 | Terminal escape injection | ANSI escapes in messages printed to terminal | Human output prints message text; operators piping to files are safe; terminal injection only affects the operator's own terminal display (standard for log tools) | Accepted; note: Sift itself never emits escapes |
| T12 | Dependency compromise | Malicious/buggy crates | Minimal, mainstream deps; no unsafe in our code; `cargo audit` in CI where available | Supply-chain risk inherent to any build; lockfile committed |
| T13 | Panic = DoS / partial writes | unwrap on arithmetic (timestamps), disk-full mid-write | Checked timestamp construction; total parsers; atomic temp+rename publication means a failed write never corrupts a prior good output (rollback for bundles) | Panics in dependencies are possible in principle; fuzzing targets our boundaries |
| T14 | Nondeterminism masking tampering | Parallel scan changing results | Parallel merges in input order; sorted outputs; seq==par test; reproducible bundles + SHA-256 manifest verification | Hash collisions out of scope (SHA-256) |

**Security review status:** design-level review completed (this
document + SECURITY.md); code-level: no unsafe blocks exist to review;
parser boundaries covered by property/fuzz-smoke suites; no secrets
found in diagnostics paths by inspection + tests asserting planted
secrets do not survive redaction paths.
