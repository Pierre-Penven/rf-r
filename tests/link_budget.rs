//! End-to-end link budgets checked against values computed independently
//! from the textbook formulas (Python, `math.log10`): a GEO Ku-band bent-pipe
//! link, a LEO Ka-band downlink with an Eb/N0 margin, and flux-density checks.

mod common;

use common::assert_close;
use rf_r::prelude::*;

const ELEVATION_DEG: f64 = 30.0;
const BANDWIDTH_HZ: f64 = 36e6;
const UPLINK_FREQ_HZ: f64 = 14e9;
const DOWNLINK_FREQ_HZ: f64 = 11.7e9;
const CARRIER_TO_INTERFERENCE_DB: f64 = 22.0;

fn slant_range() -> f64 {
    slant_range_geo_m(ELEVATION_DEG.to_radians())
}

fn uplink_eirp() -> f64 {
    // 100 W into a 2.4 m dish, 1 dB feeder loss
    eirp_dbw(
        watts_to_dbw(100.0),
        parabolic_gain_dbi(2.4, UPLINK_FREQ_HZ, 0.65),
        1.0,
    )
}

fn uplink() -> Link {
    Link {
        eirp_dbw: uplink_eirp(),
        path_loss_db: fspl_db(slant_range(), UPLINK_FREQ_HZ),
        extra_losses_db: 1.0,
        g_over_t_db_k: 3.0,
    }
}

fn downlink() -> Link {
    // 1.2 m dish, 50 K antenna + 75 K LNB
    let system_temp_k = 50.0 + 75.0;
    Link {
        eirp_dbw: 50.0,
        path_loss_db: fspl_db(slant_range(), DOWNLINK_FREQ_HZ),
        extra_losses_db: 0.5,
        g_over_t_db_k: g_over_t_db_k(
            parabolic_gain_dbi(1.2, DOWNLINK_FREQ_HZ, 0.65),
            system_temp_k,
        ),
    }
}

#[test]
fn slant_range_at_30_degrees() {
    assert_close(slant_range(), 38_611_732.051_574_45, 1e-3);
}

#[test]
fn uplink_eirp_matches_reference() {
    assert_close(uplink_eirp(), 68.062_502_509_549_56, 1e-9);
}

#[test]
fn uplink_cn_matches_reference() {
    assert_close(uplink().cn_db(BANDWIDTH_HZ), 15.993_915_065_326_69, 1e-9);
}

#[test]
fn downlink_g_over_t_matches_reference() {
    assert_close(downlink().g_over_t_db_k, 20.513_958_987_547_845, 1e-9);
}

#[test]
fn downlink_cn_matches_reference() {
    assert_close(downlink().cn_db(BANDWIDTH_HZ), 17.504_215_021_966_502, 1e-9);
}

#[test]
fn total_cn_matches_reference() {
    let total = combine_cn_db(&[
        uplink().cn_db(BANDWIDTH_HZ),
        downlink().cn_db(BANDWIDTH_HZ),
        CARRIER_TO_INTERFERENCE_DB,
    ]);
    assert_close(total, 13.077_772_203_994_307, 1e-9);
}

#[test]
fn uplink_flux_at_satellite_matches_reference() {
    // PFD after the 1 dB atmospheric loss
    let pfd = pfd_dbw_m2(uplink_eirp() - 1.0, slant_range());
    assert_close(pfd, -95.663_981_804_990_91, 1e-9);
}

#[test]
fn downlink_pfd_per_4_khz_matches_reference() {
    // 50 dBW spread evenly over a 36 MHz carrier, at the 30° elevation ground station
    let pfd = pfd_dbw_m2(50.0, slant_range());
    assert_close(pfd, -112.726_484_314_540_47, 1e-9);
    assert_close(
        pfd_in_bandwidth_dbw_m2(pfd, BANDWIDTH_HZ, 4e3),
        -152.268_909_408_933_72,
        1e-9,
    );
}

#[test]
fn uplink_eirp_from_saturation_flux_density_matches_reference() {
    // Saturation flux density -88 dBW/m², 6 dB input back-off, 1 dB atmospheric loss
    let operating_pfd = -88.0 - 6.0;
    let required_eirp = eirp_from_pfd_dbw(operating_pfd, slant_range()) + 1.0;
    assert_close(required_eirp, 69.726_484_314_540_47, 1e-9);
}

mod leo_ka_downlink {
    //! 550 km orbit, 20° elevation, 20 GHz, 0.6 m terminal, 200 Mbit/s.

    use super::assert_close;
    use rf_r::prelude::*;

    const ORBIT_ALTITUDE_M: f64 = 550e3;
    const ELEVATION_DEG: f64 = 20.0;
    const FREQ_HZ: f64 = 20e9;
    const BIT_RATE_BPS: f64 = 200e6;
    const REQUIRED_EBN0_DB: f64 = 4.0;

    fn slant_range() -> f64 {
        slant_range_m(
            ELEVATION_DEG.to_radians(),
            EARTH_RADIUS_M + ORBIT_ALTITUDE_M,
        )
    }

    fn system_temperature_k() -> f64 {
        // 80 K antenna + LNB with a 1.2 dB noise figure
        80.0 + noise_temperature_k(1.2)
    }

    fn downlink() -> Link {
        Link {
            eirp_dbw: 30.0,
            path_loss_db: fspl_db(slant_range(), FREQ_HZ),
            extra_losses_db: 2.5,
            g_over_t_db_k: g_over_t_db_k(
                parabolic_gain_dbi(0.6, FREQ_HZ, 0.6),
                system_temperature_k(),
            ),
        }
    }

    #[test]
    fn slant_range_matches_reference() {
        assert_close(slant_range(), 1_293_772.490_540_76, 1e-3);
    }

    #[test]
    fn system_temperature_matches_reference() {
        assert_close(system_temperature_k(), 172.294_454_181_358_05, 1e-9);
    }

    #[test]
    fn g_over_t_matches_reference() {
        assert_close(downlink().g_over_t_db_k, 17.409_007_834_210_612, 1e-9);
    }

    #[test]
    fn cn0_matches_reference() {
        assert_close(downlink().cn0_dbhz(), 92.802_633_622_114_46, 1e-9);
    }

    #[test]
    fn ebn0_margin_matches_reference() {
        let margin = margin_db(downlink().ebn0_db(BIT_RATE_BPS), REQUIRED_EBN0_DB);
        assert_close(margin, 5.792_333_665_474_644, 1e-9);
    }
}
