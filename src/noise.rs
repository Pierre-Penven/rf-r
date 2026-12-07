//! Noise temperature, noise figure and noise power.
//!
//! NF ↔ T conversions use `exp_m1`/`ln_1p`, so they stay accurate for very
//! low-noise devices (noise figures of a few hundredths of a dB).

use crate::constants::{BOLTZMANN_DBW, T0_K};
use crate::db::{from_db, from_db_minus_one, to_db, to_db_one_plus};

/// One stage of a receive chain, used by [`cascade_noise_temperature_k`].
///
/// ```
/// use rf_r::noise::NoiseStage;
///
/// // LNA with 60 dB gain and a 1 dB noise figure
/// let lna = NoiseStage {
///     gain_db: 60.0,
///     noise_temp_k: rf_r::noise::noise_temperature_k(1.0),
/// };
/// assert!((lna.noise_temp_k - 75.09).abs() < 0.01);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseStage {
    /// Stage gain in dB (negative for a lossy element).
    pub gain_db: f64,
    /// Stage equivalent input noise temperature, K.
    pub noise_temp_k: f64,
}

/// Equivalent noise temperature from a noise figure: `T = T0·(F - 1)`.
///
/// A negative noise figure gives a negative (non-physical) temperature.
///
/// ```
/// // NF = 1 dB ≈ 75 K
/// let t = rf_r::noise::noise_temperature_k(1.0);
/// assert!((t - 75.09).abs() < 0.01);
/// ```
#[must_use]
#[inline]
pub fn noise_temperature_k(noise_figure_db: f64) -> f64 {
    T0_K * from_db_minus_one(noise_figure_db)
}

/// Noise figure from an equivalent noise temperature: `NF = 10·log10(1 + T/T0)`.
///
/// `-T0` gives `-inf`; temperatures below `-T0` give `NaN`.
///
/// ```
/// // A 35 K LNA has a noise figure of about 0.49 dB
/// let nf = rf_r::noise::noise_figure_db(35.0);
/// assert!((nf - 0.4949).abs() < 1e-4);
/// ```
#[must_use]
#[inline]
pub fn noise_figure_db(noise_temp_k: f64) -> f64 {
    to_db_one_plus(noise_temp_k / T0_K)
}

/// Noise temperature added by a passive loss at physical temperature
/// `physical_temp_k`: `T = (L - 1)·T_phys`, referred to the loss input.
///
/// ```
/// // 0.5 dB of waveguide at 290 K adds about 35.4 K
/// let t = rf_r::noise::lossy_line_noise_temperature_k(0.5, 290.0);
/// assert!((t - 35.385).abs() < 1e-3);
/// ```
#[must_use]
#[inline]
pub fn lossy_line_noise_temperature_k(loss_db: f64, physical_temp_k: f64) -> f64 {
    from_db_minus_one(loss_db) * physical_temp_k
}

/// Noise power spectral density in dBW/Hz: `10·log10(k·T)`.
///
/// `0` K gives `-inf`; a negative temperature gives `NaN`.
///
/// ```
/// // 100 K ≈ -208.6 dBW/Hz
/// let n0 = rf_r::noise::noise_density_dbw_hz(100.0);
/// assert!((n0 + 208.599).abs() < 1e-3);
/// ```
#[must_use]
#[inline]
pub fn noise_density_dbw_hz(noise_temp_k: f64) -> f64 {
    BOLTZMANN_DBW + to_db(noise_temp_k)
}

/// Noise power in dBW: `10·log10(k·T·B)`.
///
/// ```
/// // 290 K in 1 Hz ≈ -204 dBW (-174 dBm/Hz)
/// let n = rf_r::noise::noise_power_dbw(290.0, 1.0);
/// assert!((n + 203.98).abs() < 0.01);
/// ```
#[must_use]
#[inline]
pub fn noise_power_dbw(noise_temp_k: f64, bandwidth_hz: f64) -> f64 {
    BOLTZMANN_DBW + to_db(noise_temp_k * bandwidth_hz)
}

/// Friis cascade: `T = T1 + T2/G1 + T3/(G1·G2) + …`, referred to the first stage input.
///
/// Returns `0.0` for an empty chain. A stage with `-inf` dB gain (infinite
/// loss) makes the total `+inf` when a later stage has a positive noise temperature.
///
/// ```
/// use rf_r::noise::{NoiseStage, cascade_noise_temperature_k};
///
/// let chain = [
///     NoiseStage { gain_db: 20.0, noise_temp_k: 75.0 },   // LNA
///     NoiseStage { gain_db: 10.0, noise_temp_k: 1000.0 }, // mixer
/// ];
/// // 75 + 1000 / 100
/// assert!((cascade_noise_temperature_k(&chain) - 85.0).abs() < 1e-9);
/// ```
#[must_use]
pub fn cascade_noise_temperature_k(stages: &[NoiseStage]) -> f64 {
    let mut total_temp_k = 0.0;
    let mut preceding_gain = 1.0;
    for stage in stages {
        total_temp_k += stage.noise_temp_k / preceding_gain;
        preceding_gain *= from_db(stage.gain_db);
    }
    total_temp_k
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::assert_close;

    #[test]
    fn noise_temperature_of_zero_db_figure_is_zero() {
        assert_close(noise_temperature_k(0.0), 0.0, 1e-12);
    }

    #[test]
    fn noise_temperature_of_3_db_figure_is_about_t0() {
        assert_close(noise_temperature_k(3.010_299_956_639_812), T0_K, 1e-9);
    }

    #[test]
    fn noise_figure_and_temperature_round_trip() {
        for &nf in &[0.3, 1.0, 2.5, 10.0] {
            assert_close(noise_figure_db(noise_temperature_k(nf)), nf, 1e-12);
        }
    }

    #[test]
    fn noise_figure_below_minus_t0_is_nan() {
        assert!(noise_figure_db(-2.0 * T0_K).is_nan());
    }

    #[test]
    fn noise_figure_at_minus_t0_is_negative_infinity() {
        assert!(noise_figure_db(-T0_K) < f64::MIN);
    }

    #[test]
    fn lossy_line_temperature_reference_value() {
        // 3 dB loss at 290 K adds ≈ 288.6 K
        assert_close(lossy_line_noise_temperature_k(3.0, 290.0), 288.626, 1e-3);
        assert_close(lossy_line_noise_temperature_k(0.0, 290.0), 0.0, 1e-12);
    }

    #[test]
    fn noise_density_at_t0_is_minus_174_dbm_hz() {
        assert_close(noise_density_dbw_hz(T0_K) + 30.0, -173.975, 1e-3);
    }

    #[test]
    fn noise_power_scales_with_bandwidth() {
        let delta = noise_power_dbw(100.0, 36e6) - noise_density_dbw_hz(100.0);
        assert_close(delta, 10.0 * 36e6_f64.log10(), 1e-10);
    }

    #[test]
    fn noise_power_at_zero_temperature_is_negative_infinity() {
        assert!(noise_power_dbw(0.0, 1e6) < f64::MIN);
    }

    #[test]
    fn noise_power_with_negative_bandwidth_is_nan() {
        assert!(noise_power_dbw(290.0, -1.0).is_nan());
    }

    #[test]
    fn cascade_of_empty_chain_is_zero() {
        assert_close(cascade_noise_temperature_k(&[]), 0.0, 0.0);
    }

    #[test]
    fn cascade_of_single_stage_is_its_temperature() {
        let lna = NoiseStage {
            gain_db: 60.0,
            noise_temp_k: 50.0,
        };
        assert_close(cascade_noise_temperature_k(&[lna]), 50.0, 0.0);
    }

    #[test]
    fn cascade_follows_friis_formula() {
        let stages = [
            NoiseStage {
                gain_db: 20.0,
                noise_temp_k: 50.0,
            },
            NoiseStage {
                gain_db: 10.0,
                noise_temp_k: 500.0,
            },
            NoiseStage {
                gain_db: 0.0,
                noise_temp_k: 1000.0,
            },
        ];
        // 50 + 500/100 + 1000/1000
        assert_close(cascade_noise_temperature_k(&stages), 56.0, 1e-9);
    }

    #[test]
    fn cascade_with_lossy_first_stage_amplifies_later_noise() {
        let loss_db = 1.0;
        let stages = [
            NoiseStage {
                gain_db: -loss_db,
                noise_temp_k: lossy_line_noise_temperature_k(loss_db, 290.0),
            },
            NoiseStage {
                gain_db: 60.0,
                noise_temp_k: 50.0,
            },
        ];
        let expected = lossy_line_noise_temperature_k(loss_db, 290.0) + 50.0 * from_db(loss_db);
        assert_close(cascade_noise_temperature_k(&stages), expected, 1e-9);
    }

    #[test]
    fn noise_temperature_is_accurate_for_tiny_noise_figure() {
        // 10^(x/10) - 1 = x·ln10/10 to a relative 1e-10 for x = 1e-9 dB
        let nf_db = 1e-9;
        let expected = T0_K * nf_db * std::f64::consts::LN_10 / 10.0;
        assert_close(noise_temperature_k(nf_db) / expected, 1.0, 1e-9);
    }

    #[test]
    fn noise_figure_is_accurate_for_tiny_temperature() {
        // 10·log10(1 + y) = 10·y/ln10 to a relative 1e-11 for y = 1e-9 / 290
        let temp_k = 1e-9;
        let expected = 10.0 * (temp_k / T0_K) / std::f64::consts::LN_10;
        assert_close(noise_figure_db(temp_k) / expected, 1.0, 1e-9);
    }

    #[test]
    fn noise_conversions_propagate_nan() {
        assert!(noise_temperature_k(f64::NAN).is_nan());
        assert!(noise_figure_db(f64::NAN).is_nan());
        assert!(lossy_line_noise_temperature_k(f64::NAN, 290.0).is_nan());
    }

    #[test]
    fn noise_density_of_negative_temperature_is_nan() {
        assert!(noise_density_dbw_hz(-1.0).is_nan());
    }

    #[test]
    fn cascade_with_nan_stage_is_nan() {
        let stages = [NoiseStage {
            gain_db: 20.0,
            noise_temp_k: f64::NAN,
        }];
        assert!(cascade_noise_temperature_k(&stages).is_nan());
    }

    #[test]
    fn cascade_after_infinite_loss_is_infinite() {
        let stages = [
            NoiseStage {
                gain_db: f64::NEG_INFINITY,
                noise_temp_k: 0.0,
            },
            NoiseStage {
                gain_db: 60.0,
                noise_temp_k: 50.0,
            },
        ];
        assert!(cascade_noise_temperature_k(&stages) > f64::MAX);
    }
}
