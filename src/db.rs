//! Decibel arithmetic: levels from power and amplitude ratios and back, and the energy sum,
//! the energy mean and the energy difference of levels.
//!
//! Row: seed. Spec: `spec/db.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the `_f32`
//! twin), the functions of this module.
//!
//! A level `L` in decibels belongs to the power ratio `10^(L / 10)` and to the amplitude ratio
//! `10^(L / 20)`. The functions are free of a reference value: give a ratio to the reference
//! (for example a sound pressure to 20 micropascal, a sound power to 1 picowatt).
//!
//! Methods (design point C7 of `PLAN.md`):
//!
//! ```text
//! db_sum:        m = max(L);  s = sum of exp10((L_i - m) / 10) in slice order;  m + 10 log10(s)
//! db_mean:       e_i = exp_m1(((L_i - m) ln 10) / 10); e = sum of e_i in slice order;
//!                n = count of levels (sum of 1);  m + (10 / ln 10) ln_1p(e / n)
//! db_difference: d = total - background;  r = -exp_m1(-(d ln 10) / 10);  total + 10 log10(r)
//! ```
//!
//! The sum and the mean take the largest level out first: no power ratio overflows or
//! underflows (a level of 400 dB is above the largest `f32` power ratio). The mean adds the
//! `exp_m1` terms, so a mean near 0 dB (levels near 0 dB) keeps its accuracy. The difference uses
//! `exp_m1`, so a total just above its background keeps its accuracy.

use crate::error::{Error, check_finite, check_non_negative, check_slice, value};
use crate::float::Float;

/// The level in decibels of a power ratio: `10 log10(ratio)`.
///
/// `ratio` is finite and at least 0. A ratio of 0 has no level.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ratio"` for a negative, infinite or NaN ratio;
/// [`Error::NoValue`] for a ratio of 0.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::db::db_from_power_ratio;
/// assert_eq!(db_from_power_ratio(1000.0_f64).unwrap(), 30.0);
/// ```
pub fn db_from_power_ratio<T: Float>(ratio: T) -> Result<T, Error> {
    check_non_negative("ratio", ratio)?;
    value(T::TEN * ratio.log10())
}

/// The level in decibels of an amplitude ratio (a sound pressure, a voltage): `20 log10(ratio)`.
///
/// `ratio` is finite and at least 0. A ratio of 0 has no level.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ratio"` for a negative, infinite or NaN ratio;
/// [`Error::NoValue`] for a ratio of 0.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::db::db_from_amplitude_ratio;
/// // 1 pascal to 20 micropascal: 93.98 dB.
/// let l = db_from_amplitude_ratio(1.0_f64 / 2e-5).unwrap();
/// assert!((l - 93.979_400_086_720_37).abs() < 1e-12);
/// ```
pub fn db_from_amplitude_ratio<T: Float>(ratio: T) -> Result<T, Error> {
    check_non_negative("ratio", ratio)?;
    value(T::TEN * T::TWO * ratio.log10())
}

/// The power ratio of a level in decibels: `10^(level / 10)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"level"` for an infinite or NaN level; [`Error::NoValue`] when the
/// ratio is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::db::power_ratio_from_db;
/// assert_eq!(power_ratio_from_db(20.0_f64).unwrap(), 100.0);
/// ```
pub fn power_ratio_from_db<T: Float>(level: T) -> Result<T, Error> {
    check_finite("level", level)?;
    value((level / T::TEN).exp10())
}

/// The amplitude ratio of a level in decibels: `10^(level / 20)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"level"` for an infinite or NaN level; [`Error::NoValue`] when the
/// ratio is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::db::amplitude_ratio_from_db;
/// assert_eq!(amplitude_ratio_from_db(40.0_f64).unwrap(), 100.0);
/// ```
pub fn amplitude_ratio_from_db<T: Float>(level: T) -> Result<T, Error> {
    check_finite("level", level)?;
    value((level / (T::TEN * T::TWO)).exp10())
}

/// The largest level of a slice that is not empty.
fn largest<T: Float>(levels: &[T]) -> T {
    levels.iter().fold(T::NEG_INFINITY, |a, &b| a.max(b))
}

/// The energy sum of levels in decibels: `10 log10(sum of 10^(L_i / 10))`.
///
/// The levels of incoherent sources add to this total level. The method takes the largest
/// level out first (module doc), so no power ratio overflows.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"levels"` for an empty slice or a level that is infinite or NaN;
/// [`Error::NoValue`] when the sum is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::db::db_sum;
/// // Two equal sources: 3.01 dB more.
/// let l = db_sum(&[90.0_f64, 90.0]).unwrap();
/// assert!((l - 93.010_299_956_639_81).abs() < 1e-12);
/// ```
pub fn db_sum<T: Float>(levels: &[T]) -> Result<T, Error> {
    check_slice("levels", levels)?;
    let m = largest(levels);
    let s = levels
        .iter()
        .fold(T::ZERO, |s, &l| s + ((l - m) / T::TEN).exp10());
    value(m + T::TEN * s.log10())
}

/// The energy mean of levels in decibels: `10 log10((1 / n) sum of 10^(L_i / 10))`.
///
/// This is the equivalent continuous level of `n` levels of equal duration.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"levels"` for an empty slice or a level that is infinite or NaN;
/// [`Error::NoValue`] when the mean is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::db::db_mean;
/// let l = db_mean(&[80.0_f64, 80.0, 80.0]).unwrap();
/// assert!((l - 80.0).abs() < 1e-13);
/// ```
pub fn db_mean<T: Float>(levels: &[T]) -> Result<T, Error> {
    check_slice("levels", levels)?;
    let m = largest(levels);
    let (e, n) = levels.iter().fold((T::ZERO, T::ZERO), |(e, n), &l| {
        (e + (((l - m) * T::LN_10) / T::TEN).exp_m1(), n + T::ONE)
    });
    value(m + (T::TEN / T::LN_10) * (e / n).ln_1p())
}

/// The energy difference of two levels: the level of a source from the total level and the
/// level of the background, `10 log10(10^(total / 10) - 10^(background / 10))`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"total"` or `"background"` for an infinite or NaN level;
/// [`Error::NoValue`] when `total` is not greater than `background` (no source energy).
///
/// # Example
///
/// ```
/// use ricemath_acoustics::db::db_difference;
/// // A total 3.01 dB above the background: the source is as loud as the background.
/// let l = db_difference(93.010_299_956_639_81_f64, 90.0).unwrap();
/// assert!((l - 90.0).abs() < 1e-11);
/// ```
pub fn db_difference<T: Float>(total: T, background: T) -> Result<T, Error> {
    check_finite("total", total)?;
    check_finite("background", background)?;
    let d = total - background;
    if d.is_nan() || d <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the total level must be greater than the background level",
        });
    }
    let r = -(-(d * T::LN_10) / T::TEN).exp_m1();
    value(total + T::TEN * r.log10())
}

#[cfg(test)]
mod tests {
    use super::{
        amplitude_ratio_from_db, db_difference, db_from_amplitude_ratio, db_from_power_ratio,
        db_mean, db_sum, power_ratio_from_db,
    };
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn exact_values() {
        assert_eq!(db_from_power_ratio(1.0_f64), Ok(0.0));
        assert_eq!(db_from_power_ratio(100.0_f32), Ok(20.0));
        assert_eq!(db_from_amplitude_ratio(10.0_f64), Ok(20.0));
        assert_eq!(power_ratio_from_db(0.0_f64), Ok(1.0));
        assert_eq!(amplitude_ratio_from_db(0.0_f32), Ok(1.0));
        assert_eq!(db_sum(&[42.5_f64]), Ok(42.5));
        assert_eq!(db_mean(&[42.5_f32, 42.5]), Ok(42.5));
    }

    #[test]
    fn large_levels_do_not_overflow() {
        let l = db_sum(&[380.0_f32, 380.0]).unwrap();
        assert!(Float::abs(l - 383.010_3) < 1e-3);
        let l = db_mean(&[3000.0_f64, 3000.0]).unwrap();
        assert!(Float::abs(l - 3000.0) < 1e-12);
    }

    #[test]
    fn errors() {
        assert!(matches!(
            db_from_power_ratio(0.0_f64),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            db_from_amplitude_ratio(-1.0_f32),
            Err(Error::InvalidInput { name: "ratio", .. })
        ));
        assert!(matches!(
            power_ratio_from_db(400.0_f32),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            db_sum::<f64>(&[]),
            Err(Error::InvalidInput { name: "levels", .. })
        ));
        assert!(matches!(
            db_difference(90.0_f64, 90.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            db_difference(f64::NAN, 90.0),
            Err(Error::InvalidInput { name: "total", .. })
        ));
    }
}
