# 0002 — Parallelism: per-file workers, deterministic merge

**Status:** accepted after measurement (see PERFORMANCE.md).

**Context.** Alternatives: (a) chunk-based intra-file parallelism
(byte-range splitting with boundary resync), (b) a bounded
producer–consumer channel pipeline (reader → N parsers → aggregator),
(c) per-file parallelism with partial aggregates.

**Decision.** (c). Sequential is the baseline and the fallback
(single file, stdin, `--jobs 1`). Multi-file scans distribute files
over a bounded rayon pool; partial aggregates merge in input order.

**Rationale.** Log corpora for incident work are naturally multi-file;
per-file parallelism needs no queues, locks, or resync heuristics,
and merge commutativity + sorted finalize make results identical to
sequential (test-asserted). Intra-file chunking (a) risks boundary
bugs (multiline, gzip, CRLF) for gains only when a single file
dominates — measured here: multi-file workloads are the common case
and parallel scan scales with cores (PERFORMANCE.md). If a future
workload is single-huge-file dominated, (a) can be added behind the
same aggregator-merge interface.

**Consequences.** `--jobs` has no effect on single-file scans (by
design, documented in help). Stdin is always sequential.
