//! Helpers shared by the integration tests.

#![allow(
    dead_code,
    reason = "each test crate uses a different subset of these helpers"
)]

/// Asserts that `actual` is within `tolerance` of `expected`.
#[track_caller]
pub fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual} (tolerance {tolerance})"
    );
}

/// Deterministic pseudo-random sample generator (`SplitMix64`).
///
/// Property tests use a fixed seed so every run checks the same inputs and a
/// failure always reproduces.
pub struct Samples {
    state: u64,
}

impl Samples {
    /// Creates a generator with a fixed seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Uniform value in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        // 52 random mantissa bits under a zero exponent give a value in [1, 2).
        f64::from_bits(0x3FF0_0000_0000_0000 | (z >> 12)) - 1.0
    }

    /// Uniform value in `[low, high)`.
    pub fn uniform(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// Value whose base-10 logarithm is uniform in `[low_exp, high_exp)`.
    pub fn log_uniform(&mut self, low_exp: f64, high_exp: f64) -> f64 {
        10f64.powf(self.uniform(low_exp, high_exp))
    }
}
