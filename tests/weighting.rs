//! Withdrawn on 2026-12-25 (docs/WITHDRAWN.md): the value tests of `a_weighting`, `c_weighting` and `frequency_weighting` are deleted.
//! Given a call of the withdrawn function, when it runs, then it gives the withdrawn error.

use ricemath_acoustics::Error;
use ricemath_acoustics::Weighting;
use ricemath_acoustics::weighting::{a_weighting, c_weighting, frequency_weighting};
const REASON: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

#[test]
fn weighting_refuses() {
    assert_eq!(
        a_weighting(1000.0_f64),
        Err(Error::NoValue { reason: REASON })
    );
    assert_eq!(
        c_weighting(1000.0_f64),
        Err(Error::NoValue { reason: REASON })
    );
    assert_eq!(
        frequency_weighting(Weighting::A, 1000.0_f64),
        Err(Error::NoValue { reason: REASON })
    );
}
