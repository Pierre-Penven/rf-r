//! Property tests: identities and bounds that must hold for any valid input.
//!
//! Inputs come from a fixed-seed generator (`common::Samples`), so the tests
//! are deterministic and need no extra dependency. Each property is checked on
//! `CASES` samples spread over the full range the function is meant for.

mod common;

use common::{Samples, assert_close};
use rf_r::prelude::*;

const CASES: usize = 10_000;
const SEED: u64 = 0x5EED_2F2F_0000_0001;
/// `10·log10(2)`: what two equal powers add.
const DOUBLING_DB: f64 = 3.010_299_956_639_812;

#[test]
fn to_db_and_from_db_round_trip_over_600_decades() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let linear = samples.log_uniform(-300.0, 300.0);
        assert_close(from_db(to_db(linear)) / linear, 1.0, 1e-12);
    }
}

#[test]
fn log_sum_is_commutative_and_between_max_and_max_plus_3_db() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let (a, b) = (samples.uniform(-1e5, 1e5), samples.uniform(-1e5, 1e5));
        let sum = log_sum(a, b);
        assert_eq!(sum.to_bits(), log_sum(b, a).to_bits());
        assert!(sum >= a.max(b) && sum <= a.max(b) + DOUBLING_DB + 1e-9);
    }
}

#[test]
fn log_sum_matches_linear_power_sum() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let (a, b) = (
            samples.uniform(-100.0, 100.0),
            samples.uniform(-100.0, 100.0),
        );
        let linear_sum = 10f64.powf(a / 10.0) + 10f64.powf(b / 10.0);
        assert_close(log_sum(a, b), 10.0 * linear_sum.log10(), 1e-9);
    }
}

#[test]
fn log_sum_all_matches_pairwise_log_sum() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let values = [
            samples.uniform(-50.0, 50.0),
            samples.uniform(-50.0, 50.0),
            samples.uniform(-50.0, 50.0),
        ];
        let pairwise = log_sum(log_sum(values[0], values[1]), values[2]);
        assert_close(log_sum_all(&values), pairwise, 1e-9);
    }
}

#[test]
fn log_diff_recovers_a_term_of_log_sum() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let a = samples.uniform(-100.0, 100.0);
        let b = a + samples.uniform(-30.0, 10.0);
        assert_close(log_diff(log_sum(a, b), b), a, 1e-9);
    }
}

#[test]
fn combine_cn_is_the_inverse_power_sum_and_below_the_worst_term() {
    let mut samples = Samples::new(SEED);
    for case in 0..CASES {
        let count = 1 + case % 8;
        let values: Vec<f64> = (0..count).map(|_| samples.uniform(-20.0, 60.0)).collect();
        let negated: Vec<f64> = values.iter().map(|v| -v).collect();
        let total = combine_cn_db(&values);
        let worst = values.iter().copied().fold(f64::INFINITY, f64::min);
        let count_db = to_db(f64::from(u8::try_from(count).unwrap_or(u8::MAX)));

        assert_close(total, -log_sum_all(&negated), 1e-12);
        assert!(total <= worst + 1e-12 && total >= worst - count_db - 1e-12);
    }
}

#[test]
fn combine_cn_does_not_depend_on_order() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let mut values = [
            samples.uniform(0.0, 40.0),
            samples.uniform(0.0, 40.0),
            samples.uniform(0.0, 40.0),
            samples.uniform(0.0, 40.0),
        ];
        let forward = combine_cn_db(&values);
        values.reverse();
        assert_close(combine_cn_db(&values), forward, 1e-12);
    }
}

#[test]
fn combine_cn2_matches_combine_cn_of_two() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let (a, b) = (samples.uniform(-1e4, 1e4), samples.uniform(-1e4, 1e4));
        assert_close(combine_cn2_db(a, b), combine_cn_db(&[a, b]), 1e-9);
    }
}

#[test]
fn fspl_adds_6_db_per_doubling_and_matches_km_ghz_variant() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let distance_m = samples.log_uniform(2.0, 8.0);
        let freq_hz = samples.log_uniform(8.0, 11.0);
        let loss = fspl_db(distance_m, freq_hz);

        assert_close(
            fspl_db(2.0 * distance_m, freq_hz) - loss,
            2.0 * DOUBLING_DB,
            1e-9,
        );
        assert_close(
            fspl_db(distance_m, 2.0 * freq_hz) - loss,
            2.0 * DOUBLING_DB,
            1e-9,
        );
        assert_close(fspl_db_km_ghz(distance_m / 1e3, freq_hz / 1e9), loss, 1e-9);
    }
}

#[test]
fn elevation_inverts_slant_range_for_leo_to_geo_orbits() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let elevation = samples.uniform(0.5, 89.5).to_radians();
        let orbit_radius_m = EARTH_RADIUS_M + samples.log_uniform(5.3, 7.6);
        let range = slant_range_m(elevation, orbit_radius_m);
        assert_close(elevation_rad(range, orbit_radius_m), elevation, 1e-9);
    }
}

#[test]
fn noise_figure_and_temperature_round_trip() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let noise_figure = samples.log_uniform(-4.0, 1.3);
        assert_close(
            noise_figure_db(noise_temperature_k(noise_figure)) / noise_figure,
            1.0,
            1e-12,
        );
    }
}

#[test]
fn cascade_of_two_stages_follows_friis() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let first = NoiseStage {
            gain_db: samples.uniform(-3.0, 60.0),
            noise_temp_k: samples.uniform(1.0, 1000.0),
        };
        let second = NoiseStage {
            gain_db: samples.uniform(-3.0, 60.0),
            noise_temp_k: samples.uniform(1.0, 1000.0),
        };
        let expected = first.noise_temp_k + second.noise_temp_k / 10f64.powf(first.gain_db / 10.0);
        let total = cascade_noise_temperature_k(&[first, second]);
        assert_close(total / expected, 1.0, 1e-12);
    }
}

#[test]
fn received_power_via_flux_equals_friis() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let eirp = samples.uniform(0.0, 70.0);
        let gain = samples.uniform(0.0, 60.0);
        let distance_m = samples.log_uniform(5.0, 8.0);
        let freq_hz = samples.log_uniform(8.5, 10.7);
        let via_flux = received_power_from_pfd_dbw(pfd_dbw_m2(eirp, distance_m), gain, freq_hz);
        assert_close(via_flux, eirp + gain - fspl_db(distance_m, freq_hz), 1e-9);
    }
}

#[test]
fn pfd_in_reference_bandwidth_never_exceeds_total() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let total = samples.uniform(-200.0, -50.0);
        let occupied_hz = samples.log_uniform(3.0, 9.0);
        let reference_hz = samples.log_uniform(3.0, 7.0);
        let expected = total - (10.0 * (occupied_hz / reference_hz).log10()).max(0.0);
        let in_reference = pfd_in_bandwidth_dbw_m2(total, occupied_hz, reference_hz);
        assert!(in_reference <= total);
        assert_close(in_reference, expected, 1e-9);
    }
}

#[test]
fn eirp_from_pfd_inverts_pfd() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let eirp = samples.uniform(-20.0, 90.0);
        let distance_m = samples.log_uniform(2.0, 8.0);
        assert_close(
            eirp_from_pfd_dbw(pfd_dbw_m2(eirp, distance_m), distance_m),
            eirp,
            1e-9,
        );
    }
}

#[test]
fn link_ebn0_equals_cn_when_bit_rate_equals_bandwidth() {
    let mut samples = Samples::new(SEED);
    for _ in 0..CASES {
        let link = Link {
            eirp_dbw: samples.uniform(10.0, 80.0),
            path_loss_db: samples.uniform(150.0, 215.0),
            extra_losses_db: samples.uniform(0.0, 10.0),
            g_over_t_db_k: samples.uniform(-10.0, 40.0),
        };
        let rate = samples.log_uniform(3.0, 9.0);
        assert_close(link.ebn0_db(rate), link.cn_db(rate), 0.0);
    }
}
