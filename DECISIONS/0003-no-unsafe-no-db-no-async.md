# 0003 — No unsafe code, no database, no async runtime

**Status:** accepted.

**Context.** Tempting optimizations: unsafe byte manipulation,
SQLite for a optional index, tokio for I/O.

**Decision.** None of the three. `#![forbid(unsafe_code)]` in the
library; one-shot analyses stream without persistent storage; all I/O
is blocking buffered streaming on a small thread pool.

**Rationale.** Correctness and auditability outrank speculative
speed: every hot path here (line scanning via memchr, JSON via
serde_json, linear regexes) is already served by safe, maintained
code. A database adds schema/ACID/recovery surface for a tool whose
correlate path is explicitly streaming-and-bounded; if profiling ever
shows random-access lookups dominating, an *optional* on-disk index
can be revisited behind the same API. Async buys nothing for
sequential file streams read by worker threads.

**Consequences.** Correlate re-reads inputs (fast, streaming) instead
of consulting an index — the right tradeoff for incident-scope
corpora. Revisit only with measurements.
