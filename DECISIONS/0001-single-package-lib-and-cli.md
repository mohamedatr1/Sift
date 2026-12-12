# 0001 — Single package: core library + CLI in one crate

**Status:** accepted.

**Context.** The spec asks for a reusable core library and a native
CLI, suggesting a possible workspace split. 

**Decision.** One Cargo package exposing `lib.rs` (the engine) and
`main.rs` (a thin Clap front-end). Internal modules are public where
the API benefits (`pipeline`, `aggregate`, `redaction`, `export`).

**Rationale.** The split buys little at this size and costs version
skew risk; a single package keeps `cargo test`/`cargo bench` simple
and the library API importable as `sift::...` today. If a second
binary or FFI consumer appears, the library boundary is already the
crate boundary.

**Consequences.** CLI-only dependencies (clap, tracing-subscriber)
are normal dependencies; acceptable (small, compiled once).
