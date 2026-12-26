//! Withdrawn on 2026-12-25 (docs/WITHDRAWN.md): the value tests of `band_filter` are deleted.
//! Given a call of the withdrawn function, when it runs, then it gives the withdrawn error.

use ricemath_acoustics::Error;
use ricemath_acoustics::bands::band_filter;
const REASON: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

#[test]
fn band_filters_refuses() {
    let mut sos = [[0.0_f64; 6]; 5];
    assert_eq!(
        band_filter(3, 0, 4, 48_000.0, &mut sos),
        Err(Error::NoValue { reason: REASON })
    );
}
