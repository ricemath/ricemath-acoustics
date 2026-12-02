//! Routes O/X replay and P properties for daily exposure and noise dose.
#[cfg(test)]
mod common;
use ricemath_acoustics::levels::{allowed_duration, daily_exposure_level, dose_to_twa, noise_dose};
use ricemath_acoustics::{Error, Float};

fn properties<T: Float>() {
    let t = T::from_f64;
    let (lc, tc) = (t(85.0), t(8.0));
    for q in [t(3.0), t(4.0), t(5.0)] {
        let dose = noise_dose(&[lc], &[tc], lc, tc, q, lc).unwrap();
        common::close::<T>(dose.to_f64(), 100.0, 32.0);
        common::close::<T>(dose_to_twa(dose, lc, q).unwrap().to_f64(), 85.0, 32.0);
        let full = allowed_duration(lc, lc, tc, q).unwrap();
        let half = allowed_duration(lc + q, lc, tc, q).unwrap();
        common::close::<T>(full.to_f64(), 2.0 * half.to_f64(), 32.0);
    }
    let (levels, durations) = ([t(70.0), t(85.0), t(94.0)], [t(2.0), t(3.0), t(0.5)]);
    let q = T::TEN * T::TWO.log10();
    let dose = noise_dose(&levels, &durations, lc, tc, q, t(0.0)).unwrap();
    let lex = daily_exposure_level(&levels, &durations, tc).unwrap();
    common::close::<T>(dose_to_twa(dose, lc, q).unwrap().to_f64(), lex.to_f64(), 128.0);
    // A zero-duration extreme must not suppress the only positive contribution.
    let extreme = if T::MANTISSA_DIGITS == 24 { t(380.0) } else { t(3500.0) };
    common::close::<T>(daily_exposure_level(&[extreme, lc], &[T::ZERO, tc], tc).unwrap().to_f64(), 85.0, 32.0);
    assert!(matches!(noise_dose(&[lc], &[tc], lc, tc, q, lc + T::ONE), Err(Error::NoValue { .. })));
}

#[test]
fn occupational_properties_both_types() {
    properties::<f64>();
    properties::<f32>();
}
