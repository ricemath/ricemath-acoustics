//! The value tests of `band_index` and `exact_centre_frequency` are deleted: both functions are
//! withdrawn (`docs/WITHDRAWN.md`). This file keeps the name and checks that the error stays,
//! also for the edge inputs that the old tests used.

use ricemath_acoustics::{band_index, exact_centre_frequency, Error};

/// Withdrawn: the old test named the exact lower edge 1 Hz; now the call is refused.
#[test]
fn one_hertz_on_an_exact_lower_edge_is_refused() {
    for fraction in [2_u32, 4, 12] {
        assert!(matches!(band_index(fraction, 1.0_f64), Err(Error::NoValue { .. })));
        assert!(matches!(band_index(fraction, 1.0_f32), Err(Error::NoValue { .. })));
    }
}

/// Withdrawn: the centre of a large or odd fraction is refused too.
#[test]
fn centre_of_a_large_fraction_is_refused() {
    assert!(matches!(
        exact_centre_frequency::<f32>(15_000_001, -150_000_009),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exact_centre_frequency::<f32>(214_748_372, -7_158_279),
        Err(Error::NoValue { .. })
    ));
}
