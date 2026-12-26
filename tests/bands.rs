//! Withdrawn on 2026-12-25 (docs/WITHDRAWN.md): the value tests of `exact_centre_frequency`, `band_edges` and `band_index` are deleted.
//! Given a call of the withdrawn function, when it runs, then it gives the withdrawn error.

use ricemath_acoustics::Error;
use ricemath_acoustics::bands::{band_edges, band_index, exact_centre_frequency};
const REASON: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

#[test]
fn bands_refuses() {
    assert_eq!(
        exact_centre_frequency::<f64>(3, 0),
        Err(Error::NoValue { reason: REASON })
    );
    assert_eq!(
        band_edges::<f64>(3, 0),
        Err(Error::NoValue { reason: REASON })
    );
    assert_eq!(
        band_index(3, 1000.0_f64),
        Err(Error::NoValue { reason: REASON })
    );
}
