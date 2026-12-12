# 0005 — Bounded service/host distributions; chrono→jiff, serde_yaml→yaml-rust2

**Status:** accepted (supersedes the distribution exception in 0004;
0004's cap-and-flag principle otherwise stands).

**Context.** (1) Service/host distributions grew with distinct input
values — the last unbounded content-driven structures. (2) `chrono`
became unmaintained (RUSTSEC-2026-0543; maintainer recommends `jiff`).
(3) `serde_yaml` is archived; its `unsafe-libyaml` transitive dep is
unmaintained (RUSTSEC-2024-0449).

**Decisions.**
- Service/host distribution keys cap at `--max-cardinality`; overflow
  counts fold into an `"__other__"` bucket (totals always preserved,
  `cardinality_overflow` set). Severity/format keys are enum-bounded.
- `chrono` → **`jiff` 1.x** (MSRV 1.85 ✔, pure Rust, RFC 3339 serde
  strings — JSON timestamps now end in `Z` instead of `+00:00`).
  `time` was rejected: needs Rust 1.88.
- `serde_yaml` → **`yaml-rust2` + strict hand-written decoder**:
  256 KiB size cap, depth ≤ 32, ≤100k events, duplicate keys rejected,
  aliases rejected, unknown fields rejected, exact types. Rejected
  alternatives: `serde-saphyr`/`noyalib` (need Rust 1.89), `yaml_serde`
  (still c2rust unsafe core).

**Consequences.** Policy schema v1 is unchanged, but policies that
previously parsed leniently (duplicate keys, unknown fields, aliases)
now fail closed with a usage error — intentional hardening.
Distribution JSON may contain `"__other__"` under overflow.
