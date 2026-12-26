//! The value tests of `band_index` and `exact_centre_frequency` are withdrawn
//! (`docs/WITHDRAWN.md`). The test names stay; each test now expects the withdrawn error, also
//! for the edge inputs that the old tests used.

use ricemath_acoustics::{band_index, exact_centre_frequency, Error};

/// Withdrawn: the exact lower edge 1 Hz is refused.
#[test]
fn one_hertz_on_an_exact_lower_edge_belongs_to_the_higher_band() {
    for fraction in [2_u32, 4, 12] {
        assert!(matches!(
            band_index(fraction, 1.0_f64),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            band_index(fraction, 1.0_f32),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Withdrawn: the centre of an odd fraction is refused.
#[test]
fn centre_just_above_a_power_of_two_rounds_to_it() {
    assert!(matches!(
        exact_centre_frequency::<f32>(15_000_001, -150_000_009),
        Err(Error::NoValue { .. })
    ));
}

/// Withdrawn: the centre of a very large fraction is refused.
#[test]
fn centre_of_a_very_large_fraction_uses_the_whole_denominator() {
    assert!(matches!(
        exact_centre_frequency::<f32>(214_748_372, -7_158_279),
        Err(Error::NoValue { .. })
    ));
}
