//! Boundary regressions and exact properties for the third mutation audit.

#[cfg(test)]
mod common;

use ricemath_acoustics::room::{fitzroy_reverberation_time, rectangular_mode_frequency};
use ricemath_acoustics::Float;

#[test]
fn quiet_nan_conversion_preserves_sign_and_payload() {
    // Quiet bit already set: OR must preserve it, rather than toggle it off.
    for (input, expected) in [
        (0x7ff8_0000_0000_0000, 0x7fc0_0000),
        (0xfffc_0000_0000_0000, 0xffe0_0000),
        (0x7ff0_0000_2000_0000, 0x7fc0_0001),
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(input)).to_bits(),
            expected
        );
    }
}

#[test]
fn rectangular_mode_recovers_an_underflow_before_multiplication() {
    // speed / length rounds to zero, but a large order restores a representable subnormal result.
    // With order 2^31, the exact frequency is 2^-1045.
    let frequency =
        rectangular_mode_frequency([2.0_f64.powi(100); 3], [1 << 31, 0, 0], 2.0_f64.powi(-975))
            .unwrap();
    let expected = f64::from_bits(1 << 29);
    assert!(
        common::within((frequency / expected - 1.0).abs(), 1e-8),
        "frequency={frequency:e}, expected={expected:e}"
    );
}

#[test]
fn fitzroy_equal_absorption_agrees_with_eyring() {
    let actual =
        fitzroy_reverberation_time(100.0_f64, [20.0, 40.0, 60.0], [0.5; 3], 343.0).unwrap();
    let expected =
        ricemath_acoustics::eyring_reverberation_time(100.0, 120.0, 0.5, 343.0, 0.0).unwrap();
    assert!(common::within((actual / expected - 1.0).abs(), 1e-14));
}

#[test]
fn zero_duration_is_excluded_before_exponent_overflow() {
    // The second interval has no exposure, even when its exponent would overflow.
    let dose = ricemath_acoustics::levels::noise_dose(
        &[0.0_f64, f64::MAX],
        &[1.0, 0.0],
        0.0,
        1.0,
        0.001,
        0.0,
    )
    .unwrap();
    assert_eq!(dose.to_bits(), 100.0_f64.to_bits());
}

#[test]
fn fitzroy_perfect_absorption_has_positive_zero_time() {
    // No wall pair stores reverberant energy, so the time is positive zero.
    let time = fitzroy_reverberation_time(100.0_f64, [20.0, 40.0, 60.0], [1.0; 3], 343.0).unwrap();
    assert_eq!(time.to_bits(), 0.0_f64.to_bits());
}
