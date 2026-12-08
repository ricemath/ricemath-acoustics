//! Tests for mutants of `src/bands.rs` that the other tests miss (`docs/mutants/7-bands-float.md`).

use ricemath_acoustics::{band_index, exact_centre_frequency};

/// For an even fraction `b`, band `-10 b` has the lower edge `1000 * 10^(-3) = 1` Hz exactly.
#[test]
fn one_hertz_on_an_exact_lower_edge_belongs_to_the_higher_band() {
    for fraction in [2_u32, 4, 12] {
        let index = -10 * i32::try_from(fraction).unwrap();
        assert_eq!(band_index(fraction, 1.0_f64), Ok(index), "f64 b {fraction}");
        assert_eq!(band_index(fraction, 1.0_f32), Ok(index), "f32 b {fraction}");
        let below = f64::from_bits(1.0_f64.to_bits() - 1);
        assert_eq!(band_index(fraction, below), Ok(index - 1), "b {fraction}");
    }
}

/// Band `1 - 10 b` of an odd `b` is at `10^(3 / (10 b))` Hz, here `1 + 4.6e-8`. The nearest
/// `f32` is 1 (the next one up is `1 + 1.2e-7`).
#[test]
fn centre_just_above_a_power_of_two_rounds_to_it() {
    let centre = exact_centre_frequency::<f32>(15_000_001, -150_000_009).unwrap();
    assert_eq!(centre.to_bits(), 1.0_f32.to_bits());
}

/// A fraction so large that `20 b = 2^32 + 144` does not fit one `f32`: the relative error
/// of the centre stays below 1.5e-7.
#[test]
fn centre_of_a_very_large_fraction_uses_the_whole_denominator() {
    let (fraction, index) = (214_748_372_u32, -7_158_279_i32);
    // Even fraction: 1000 G^((2 x + 1) / (2 b)) = 10^(3 + (6 x + 3) / (20 b)).
    let exponent = 3.0 + f64::from(6 * index + 3) / (20.0 * f64::from(fraction));
    let expected = 10.0_f64.powf(exponent);
    let centre = f64::from(exact_centre_frequency::<f32>(fraction, index).unwrap());
    let error = (centre / expected - 1.0).abs();
    assert!(error < 1.5e-7, "error {error:e}: {centre} {expected}");
}
