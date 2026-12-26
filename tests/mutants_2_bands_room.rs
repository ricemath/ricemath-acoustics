//! Boundary tests that kill mutants of the band, room, weighting and level code.

use ricemath_acoustics::room::{
    eyring_mean_coefficient, rectangular_mode_frequency, sabine_absorption_area,
    schroeder_frequency,
};
use ricemath_acoustics::weighting::sos_response_db;
use ricemath_acoustics::Error;

#[test]
fn sos_response_rejects_a0_other_than_one() {
    let row = [1.0_f64, 0.0, -1.0, 2.0, 0.0, 0.0];
    let e = sos_response_db(&[row], 1000.0, 48000.0).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { .. }));
    let row = [1.0_f64, 0.0, -1.0, 0.5, 0.0, 0.0];
    let e = sos_response_db(&[row], 1000.0, 48000.0).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { .. }));
}

/// `24 ln 10`, the constant of the reverberation formulas, as the exact quarter of a time.
const K: f64 = 55.262_042_231_857_095;

#[test]
fn sabine_zero_absorption_area_is_a_value_not_an_error() {
    // 55.26.. V / (c T) equals 4 m V exactly, so the area is exactly zero.
    let r = sabine_absorption_area(1.0_f64, K / 4.0, 1.0, 1.0);
    assert_eq!(r.unwrap().to_bits(), 0.0_f64.to_bits());
    let e = sabine_absorption_area(1.0_f64, K / 4.0 * 0.5, 1.0, 1.0);
    assert!(e.is_ok());
    let e = sabine_absorption_area(1.0_f64, K / 4.0 * 2.0, 1.0, 1.0).unwrap_err();
    assert!(matches!(e, Error::NoValue { .. }));
}

#[test]
fn eyring_zero_mean_coefficient_is_a_value_not_an_error() {
    let r = eyring_mean_coefficient(1.0_f64, 1.0, K / 4.0, 1.0, 1.0);
    assert_eq!(r.unwrap().to_bits(), 0.0_f64.to_bits());
    let e = eyring_mean_coefficient(1.0_f64, 1.0, K / 4.0 * 2.0, 1.0, 1.0).unwrap_err();
    assert!(matches!(e, Error::NoValue { .. }));
}

#[test]
fn schroeder_frequency_is_exact_under_powers_of_two_in_the_direct_path() {
    for (t, v, c) in [
        (0.7_f64, 123.0, 343.0),
        (1.9, 55.5, 331.0),
        (2.3, 8000.0, 340.0),
    ] {
        let f = schroeder_frequency(t, v, c).unwrap();
        let f4t = schroeder_frequency(4.0 * t, v, c).unwrap();
        let f4v = schroeder_frequency(t, 4.0 * v, c).unwrap();
        assert_eq!(f4t.to_bits(), (2.0 * f).to_bits());
        assert_eq!(f4v.to_bits(), (0.5 * f).to_bits());
    }
}

#[test]
fn schroeder_frequency_recovers_a_direct_underflow() {
    // The direct product underflows to zero; the true value is near 3.3e-301.
    let f = schroeder_frequency(1.0e-300_f64, 1.0e-300, 1.0e-200).unwrap();
    assert!(f > 1.0e-301 && f < 1.0e-300, "{f:e}");
}

#[test]
fn rectangular_mode_frequency_recovers_an_overflow_of_the_ratio() {
    // speed / length overflows to infinity but half of it is finite.
    let f = rectangular_mode_frequency([0.5_f64; 3], [1, 0, 0], 1.5e308).unwrap();
    assert!(f.is_finite());
    assert!((f / 1.5e308 - 1.0).abs() < 1e-9, "{f:e}");
}

#[test]
fn rectangular_mode_frequency_is_zero_free_for_a_zero_order_axis() {
    let f = rectangular_mode_frequency([5.0_f64; 3], [1, 0, 0], 340.0).unwrap();
    assert!((f - 34.0).abs() < 1e-12);
}
