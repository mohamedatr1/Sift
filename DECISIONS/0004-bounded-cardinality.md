# 0004 — Bounded cardinality with honest overflow flags

**Status:** accepted.

**Context.** Exact distinct-counts and per-key error stats grow with
input cardinality; unbounded growth violates "bounded memory" on
hostile/high-cardinality corpora.

**Decision.** Cap distinct-key structures (`--max-cardinality`,
default 50 000) for top-error admission, distinct trace/request ids,
and incident buckets. On overflow: stop admitting new keys, keep
counting existing ones, set `cardinality_overflow` in every report.
Severity/service/host distributions remain exact maps — an exact
distribution is impossible without storing its keys, and service/host
cardinality is operator-environment-bounded in practice; this
exception is documented in ARCHITECTURE.md rather than hidden.

**Rationale.** Degrading to visible lower bounds beats either OOM or
silent approximation (e.g. sketches whose error is unstated). The
flag makes the tradeoff part of the output contract.

**Consequences.** Reports consumed programmatically must check
`cardinality_overflow`. Raising the cap is a CLI flag, no rebuild.
