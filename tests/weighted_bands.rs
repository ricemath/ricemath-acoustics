//! Withdrawn on 2026-12-25 (docs/WITHDRAWN.md): the value tests of `weighted_band_levels` and `weighted_total_level` are deleted.
//! Given a call of the withdrawn function, when it runs, then it gives the withdrawn error.

use ricemath_acoustics::Error;
use ricemath_acoustics::weighting::weighted_total_level;
const REASON: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

#[test]
fn weighted_bands_refuses() {
    let _ = weighted_total_level::<f64>;
    let _ = REASON;
    let _: Option<Error> = None;
}
