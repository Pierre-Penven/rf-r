# Changelog

All notable changes to `rf-r` are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- `log_sum(+inf, +inf)` returned `NaN`; it now returns `+inf`, like `log_sum_all`.
- `combine_cn2_db(-inf, -inf)` returned `NaN`; it now returns `-inf`, like `combine_cn_db`.
- `pfd_in_bandwidth_dbw_m2` ignored a `NaN` or negative bandwidth and returned the total PFD; it now returns `NaN`.
- `log_diff` lost precision when its two inputs were nearly equal (error of 9e-6 dB at a 1e-10 dB difference); it is now accurate to about 1e-14 dB.
- `noise_temperature_k`, `noise_figure_db` and `lossy_line_noise_temperature_k` lost relative precision for
  very small noise figures, temperatures and losses; they now use `exp_m1`/`ln_1p`.
- The docs of `slant_range_m` claimed a `NaN` result for any orbit below the Earth radius; they now describe the actual behaviour.

### Changed

- `combine_cn2_db` and `combine_cn_db` are now computed as inverse power sums of `log_sum` and `log_sum_all`
  (shared implementation). `combine_cn_db` is about 19 % faster on 4096 values.
- `criterion` is used without default features: no HTML charts from `cargo bench`, and 21 fewer crates in `Cargo.lock`.

### Security

- Dev dependency `serde_json` (through `criterion`) updated from 1.0.154 to 1.0.157 for
  [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649). The library itself has no dependencies.
- The yanked `pin-project-lite` 0.2.17 is no longer in `Cargo.lock`.

### Added

- A runnable doc example for every public function and struct, checked by `scripts/docs/check_doc_examples.py` in `make docs-check`.
- Property tests (`tests/properties.rs`) and LEO Ka-band and flux-density end-to-end scenarios (`tests/link_budget.rs`).
- `SECURITY.md`, this changelog, and ADRs [0005](docs/adr/0005-ieee-754-special-values-instead-of-result.md) and
  [0006](docs/adr/0006-lean-dev-dependencies-and-dependency-free-property-tests.md).
- CI: weekly scheduled run, job timeouts, cancellation of superseded runs, no persisted checkout credentials, and a run of the example.
- `deny.toml` and a `cargo deny` check (`make deny`, CI job `deny`): MIT, Apache-2.0 or Unicode-3.0 licences only,
  crates.io as the only source, no wildcard versions; dev dependencies included.

## [0.1.0] - 2026-11-06

### Added

- First version: dB math, FSPL, antennas, noise, link budget, flux density and geometry, with README,
  arc42, C4, technical design, ADRs 0001–0004 and CI.
