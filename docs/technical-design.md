# rf-r technical design

Companion to the [arc42 architecture](arc42/architecture.md) and the [C4 diagrams](c4/).
The API reference generated from the code is `cargo doc --no-deps --open`.

## Overview

`rf-r` is a pure-computation Rust library. Every public function takes `f64` values (or `f64` slices) and returns `f64`.
Units are encoded in the names. Functions are `#[inline]`, allocate nothing, keep no state and do no I/O.
Edge inputs follow IEEE-754 (`-inf`, `+inf`, `NaN`) instead of returning `Result`. See the ADRs in [`adr/`](adr/) for why.

## Components

| Module | Public items | Depends on |
|---|---|---|
| `constants` | `SPEED_OF_LIGHT`, `BOLTZMANN`, `BOLTZMANN_DBW`, `T0_K`, `EARTH_RADIUS_M`, `GEO_RADIUS_M`, `GEO_ALTITUDE_M`, `FSPL_CONST_SI_DB`, `FSPL_CONST_KM_GHZ_DB`, `FOUR_PI_DB` | none |
| `db` | `to_db`, `from_db`, `amplitude_to_db`, `amplitude_from_db`, `watts_to_dbw`, `dbw_to_watts`, `watts_to_dbm`, `dbm_to_watts`, `dbw_to_dbm`, `dbm_to_dbw`, `log_sum`, `log_sum_all`, `log_diff`, `to_db_in_place`, `from_db_in_place` | none |
| `fspl` | `wavelength_m`, `frequency_hz`, `fspl_db`, `fspl_db_km_ghz`, `fspl_db_batch` | `constants`, `db` |
| `antenna` | `HPBW_FACTOR_DEG`, `aperture_gain_dbi`, `parabolic_gain_dbi`, `half_power_beamwidth_deg`, `g_over_t_db_k` | `db`, `fspl` |
| `noise` | `NoiseStage`, `noise_temperature_k`, `noise_figure_db`, `lossy_line_noise_temperature_k`, `noise_density_dbw_hz`, `noise_power_dbw`, `cascade_noise_temperature_k` | `constants`, `db` |
| `link` | `Link` (`cn0_dbhz`, `cn_db`, `ebn0_db`), `eirp_dbw`, `cn0_dbhz`, `cn_db`, `ebn0_db`, `margin_db`, `combine_cn2_db`, `combine_cn_db` | `constants`, `db` |
| `flux` | `spreading_loss_db`, `pfd_dbw_m2`, `eirp_from_pfd_dbw`, `pfd_in_bandwidth_dbw_m2`, `gain_one_square_meter_db`, `received_power_from_pfd_dbw` | `constants`, `db`, `fspl` |
| `geometry` | `slant_range_m`, `slant_range_geo_m`, `elevation_rad` | `constants` |
| `prelude` | re-exports all of the above | all |

## Data model

No persistent data. The two public structs are plain `Copy` value types:

| Struct | Fields |
|---|---|
| `link::Link` | `eirp_dbw`, `path_loss_db`, `extra_losses_db`, `g_over_t_db_k` |
| `noise::NoiseStage` | `gain_db`, `noise_temp_k` |

## Interfaces

Rust API only. No CLI, network or file interface. Formulas:

| Function | Formula |
|---|---|
| `to_db(x)` / `from_db(x)` | `10·log10(x)` / `10^(x/10)` |
| `log_sum_all(xs)` | `max + 10·log10(Σ 10^((xi − max)/10))` |
| `combine_cn_db(xs)` | `−log_sum_all(−xs)` = `min − 10·log10(Σ 10^((min − xi)/10))` |
| `log_diff(a, b)` | `a + 10·log10(−expm1((b − a)·ln10/10))` |
| `noise_temperature_k(NF)` / `noise_figure_db(T)` | `T0·expm1(NF·ln10/10)` / `10·log1p(T/T0)/ln10` |
| `fspl_db(d, f)` | `20·log10(d·f) + 20·log10(4π/c)` |
| `parabolic_gain_dbi(D, f, η)` | `10·log10(η·(π·D·f/c)²)` |
| `half_power_beamwidth_deg(D, f)` | `70·λ/D` |
| `cn0_dbhz(EIRP, L, G/T)` | `EIRP − L + G/T − 10·log10(k)` |
| `pfd_dbw_m2(EIRP, d)` | `EIRP − 10·log10(4π·d²)` |
| `cascade_noise_temperature_k` | `T1 + T2/G1 + T3/(G1·G2) + …` |
| `slant_range_m(e, r)` | `sqrt(r² − Re²·cos²e) − Re·sin e` |

Example:

```rust
use rf_r::prelude::*;

let cn = Link {
    eirp_dbw: 52.0,
    path_loss_db: fspl_db(38_000e3, 12e9),
    extra_losses_db: 0.5,
    g_over_t_db_k: 20.0,
}
.cn_db(36e6);
```

## Key flows

**Total C/N of a bent-pipe satellite link**: uplink `Link::cn_db`, then downlink `Link::cn_db`, then
`combine_cn_db(&[up, down, c_over_i, c_over_im])`. Error paths: a `NaN` in any input gives a `NaN` total.
A `-inf` contribution (no carrier) gives `-inf`. `+inf` contributions (no impairment) are ignored.

**Flux to received power**: `pfd_dbw_m2` gives the flux at the receiver, then `received_power_from_pfd_dbw`
gives the power at the antenna output. This equals the Friis result `EIRP + G − FSPL`, which is covered by a unit test
and a property test.

**Uplink EIRP from saturation flux density**: `eirp_from_pfd_dbw(sfd − input_backoff, range) + atmospheric_loss`.

## Special values and numerical accuracy

All functions follow one contract, recorded in [ADR 0005](adr/0005-ieee-754-special-values-instead-of-result.md):

| Input | Result |
|---|---|
| `NaN` anywhere | `NaN`; no function swallows a `NaN` |
| Zero converted to dB (power, distance, bandwidth, temperature) | `-inf` (or `+inf` where it is subtracted, e.g. `cn_db(cn0, 0.0)`) |
| Negative value converted to dB | `NaN` |
| `log_sum`, `log_sum_all` | `-inf` is neutral; `+inf` absorbs; empty slice gives `-inf` |
| `combine_cn2_db`, `combine_cn_db` | `+inf` is neutral; `-inf` absorbs; empty slice gives `+inf` |
| `fspl_db_batch` with slices of different lengths | panics (documented under `# Panics`) |

Accuracy measures:
- Power sums are max-shifted, so no intermediate overflows or underflows for any finite input
  ([ADR 0003](adr/0003-stable-log-domain-sums.md)). C/N combinations reuse the same code as `-log_sum(-x)`.
- `10^(x/10) − 1` and `10·log10(1 + x)` go through crate-private helpers in `db` (`from_db_minus_one`,
  `to_db_one_plus`) built on `exp_m1`/`ln_1p`. They are used by `log_sum`, `log_diff` and the NF ↔ T conversions,
  which keeps full precision near 0 dB (e.g. `log_diff` of two values 1e-10 dB apart is exact to about 1e-14 dB).
- dB conversions match `10·log10` to a few ULPs ([ADR 0002](adr/0002-ln-exp-db-conversion.md)).

## Configuration

None. The library has no settings, environment variables or feature flags.

## Build, test and deploy

| Task | Command |
|---|---|
| Build | `cargo build --release` |
| Test (unit, property, integration, doc) | `cargo test --all-features` |
| Run the example | `cargo run --example geo_link_budget` |
| Lint | `cargo clippy --all-targets --all-features -- -D warnings` |
| Format check | `cargo fmt --all --check` |
| Coverage | `cargo llvm-cov --all-features --fail-under-lines 100` |
| Benchmarks | `cargo bench` |
| Dependency audit (known vulnerabilities) | `cargo audit` |
| Dependency policy (licences, bans, sources, see `deny.toml`) | `make deny` |
| Docs checks (files, arc42 sections, C4, links, a doc example on every public item) | `make docs-check` |
| Oldest supported Rust (1.85) | `make msrv` |
| Everything CI runs | `make check` |

CI (`.github/workflows/ci.yml`) runs these on every push and pull request to `main`, and weekly so that new
RustSec advisories are reported even when the code does not change.

Tests are organised as follows:

| Kind | Location | What it checks |
|---|---|---|
| Unit | `#[cfg(test)] mod tests` in each module | Formula, textbook values, identities, every special-value rule |
| Property | `tests/properties.rs` | Identities and bounds over 10 000 fixed-seed samples each (round trips, commutativity, inverse power sum, Friis, monotonicity) |
| End-to-end | `tests/link_budget.rs` | GEO Ku bent-pipe budget, LEO Ka downlink Eb/N0 margin, PFD per 4 kHz, uplink EIRP from SFD, against independent Python values |
| Doc | `///` examples | One runnable example per public item |
Dependabot (`.github/dependabot.yml`) opens weekly update PRs for Cargo dependencies and GitHub Actions.

## Operations

Not applicable: no running service, logs or metrics. Use benchmarks to watch for performance regressions.

## Security

Threat model, kept short because the crate is pure computation:

| Asset | Threat | Mitigation | Checked by |
|---|---|---|---|
| Correct results used in engineering or regulatory decisions (e.g. PFD limits) | Bad input gives a plausible but wrong number instead of `NaN` | Special-value contract (ADR 0005); no `NaN` is swallowed | Unit tests per rule, property tests |
| Library users' builds | Panic in a dependent program | No `unwrap`/`expect` in library code (`clippy::unwrap_used`, `expect_used` denied); only documented batch-length panics | clippy in CI |
| Developer machines and CI | Malicious or vulnerable dev dependency | No runtime dependencies; lean dev tree ([ADR 0006](adr/0006-lean-dev-dependencies-and-dependency-free-property-tests.md)); `Cargo.lock` with `--locked` builds; crates.io as the only source | `cargo audit` on push, PR and weekly; `cargo deny` sources check; Dependabot |
| Project licence (MIT) | A dependency with an incompatible licence | Allow-list of permissive licences in `deny.toml`, dev dependencies included | `cargo deny` licences check in CI |
| Repository | Leaked secret; tampered CI action | gitleaks; actions pinned to commit SHAs; read-only token, not persisted in checkouts | CI `secrets` job |

- No I/O, no parsing and no `unsafe` (`unsafe_code = "forbid"`). The attack surface is limited to the
  numeric values passed in by the caller.
- Vulnerability reports go through GitHub private reporting, see [SECURITY.md](../SECURITY.md).

## Known limitations

- Units are not type-checked ([ADR 0001](adr/0001-plain-f64-unit-suffixed-api.md)).
- Spherical Earth in `geometry`.
- `pfd_in_bandwidth_dbw_m2` assumes a flat spectrum over the occupied bandwidth.
- `half_power_beamwidth_deg` uses the empirical 70·λ/D factor, which depends on the illumination taper.
- No atmospheric, rain or scintillation models yet.
