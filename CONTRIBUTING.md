# Contributing to Sift

## Development setup

- Stable Rust ≥ 1.85 (edition 2024). Windows x86_64 (GNU or MSVC) and
  Linux x86_64 are supported development platforms.
- `cargo build` / `cargo test` / `cargo bench` for the usual loop.

## Before submitting

All of these must pass locally (CI enforces the same):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Ground rules

- **No unsafe code** in the core library (`#![forbid(unsafe_code)]`).
  If you believe unsafe is unavoidable, isolate it, document the
  safety invariants, and add tests — expect scrutiny.
- **Bounded everything.** New data structures over log content need an
  explicit bound or a documented reason (see `ARCHITECTURE.md`).
- **Errors must not contain log content.** Diagnostics use
  fixed-vocabulary reasons and basenames only.
- **Every bug gets a regression test**; never weaken or delete existing
  tests to make a run green.
- **Performance claims need measurements.** Benchmark before/after
  with `cargo bench` or `scripts/benchmark.*` and include the numbers.
- **Privacy:** never commit real logs or secrets. Test fixtures use
  obvious fakes (`hunter2-test`); the generator in `examples/` produces
  fully synthetic data.
- Update the relevant docs (`FORMAT_SPEC.md` for schemas/behavior,
  `CHANGELOG.md` under *Unreleased*, ADRs in `DECISIONS/` for
  structural decisions).

## Fuzzing

Parser/redactor changes should also pass the stable fuzz-smoke suite
(`tests/fuzz_smoke.rs`, runs in `cargo test`). The libFuzzer targets
in `fuzz/` run in CI (`.github/workflows/fuzz.yml`, Linux/nightly)
and can be run locally with a nightly toolchain:

```sh
cd fuzz && cargo fuzz run parse_record -- -max_total_time=120
```

Report security issues privately via GitHub's private vulnerability
reporting on the repository, not as public issues.
