# 0006. Lean dev dependencies and dependency-free property tests

Date: 2026-12-07
Status: Proposed

## Context

`rf-r` has no runtime dependencies, but its dev dependencies are still part of the supply chain: they run
on developer machines and in CI. With its default features, `criterion` pulled 74 crates into `Cargo.lock`,
including `plotters`, `rayon`, and a wasm-only chain (`web-sys`, `js-sys`, `futures-util`) with a yanked
`pin-project-lite` that `cargo audit` reported on every run.

The test suite also needed property tests (identities checked over many inputs). `proptest` is the usual
choice, but with its default features it adds more than ten crates (`rand`, `rusty-fork`, `tempfile`, `regex-syntax` and their dependencies), and version 1.12 needs Rust 1.88.

## Options considered

1. Keep `criterion` defaults and add `proptest`.
2. `criterion` without default features (only `cargo_bench_support`), and property tests driven by a small
   fixed-seed generator (`SplitMix64`, ~20 lines in `tests/common/mod.rs`).
3. Drop `criterion` and write a hand-made timing harness.

For the policy on what may enter the tree:

- `cargo audit` alone: catches known vulnerabilities, but not licences or where a crate comes from.
- `cargo audit` plus a `cargo-deny` policy (`deny.toml`) for licences, bans and sources.

## Decision

Option 2. Benchmarks keep criterion's statistics and baselines. Property tests stay deterministic: the same
inputs on every run, so a failure always reproduces.

Every dependency, dev dependencies included, must also pass `cargo deny check licenses bans sources`
(`make deny`, CI job `deny`): only MIT, Apache-2.0 or Unicode-3.0 licences, only crates.io as a source
(no other registry, no git dependency), and no wildcard versions. Advisories stay with `cargo audit`.

## Consequences

- `Cargo.lock` went from 74 to 53 crates, and the yanked crate is gone.
- Benchmarks no longer write HTML charts (the `plotters` feature), and criterion's analysis runs on one thread.
  The timing results are the same.
- Property tests have no shrinking. A failure reports the exact input through `assert_close`, which is enough
  for one-line numeric properties.
- `cargo audit` runs in CI on every push, on every pull request and weekly, so new advisories are caught even
  when the code does not change.
- A dependency with another licence or source fails CI until `deny.toml` is changed in a reviewed pull request.
  cargo-deny skips dev dependencies in its licence check by default, so `deny.toml` sets `include-dev = true`;
  without it only `rf-r` itself would be checked.
- Contributors need `cargo-deny` installed to run `make check` (`cargo install --locked cargo-deny`).
- A new dev dependency needs a reason in its pull request, and if it is significant, a new ADR.
