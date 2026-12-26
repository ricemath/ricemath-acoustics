//! Withdrawn on 2026-12-25 (docs/WITHDRAWN.md): the value tests of `weighting_filter` are deleted.
//! Given a call of the withdrawn function, when it runs, then it gives the withdrawn error.

use ricemath_acoustics::Error;
use ricemath_acoustics::Weighting;
use ricemath_acoustics::weighting::weighting_filter;
const REASON: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

#[test]
fn weighting_filters_refuses() {
    let mut sos = [[0.0_f64; 6]; 3];
    assert_eq!(
        weighting_filter(Weighting::A, 48_000.0, &mut sos),
        Err(Error::NoValue { reason: REASON })
    );
}
