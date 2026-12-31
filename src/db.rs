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
use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, finish};

/// Turns a power ratio into decibels. Use it to compare two powers.
///
/// The level in decibels of a power ratio: `10 log10(ratio)`.
///
/// # Usage
///
/// Use this for a dimensionless power ratio to a chosen reference; use
/// [`db_from_amplitude_ratio`] for a pressure or voltage amplitude ratio.
/// `ratio` must be finite and nonnegative, but zero has no finite level.
/// Divide power by reference power first; do not pass a power with units or square the ratio.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a negative or nonfinite `ratio`.
/// [`Error::NoValue`] for zero `ratio`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db_from_power_ratio;
/// let level = db_from_power_ratio(1000.0_f64).unwrap();
/// assert_eq!(level.to_bits(), 30.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use [`db_from_amplitude_ratio`] for pressures and voltages. [`power_ratio_from_db`] is the
/// inverse. See [decibel](https://en.wikipedia.org/wiki/Decibel).
///
/// # See also
///
/// - [`power_ratio_from_db`]: the inverse conversion.
/// - [`db_from_amplitude_ratio`]: uses an amplitude ratio rather than power.
///
/// Citation: `spec/db.yaml` (definitions of the decibel; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/db.md#db_from_power_ratio`.
pub fn db_from_power_ratio<T: Float>(ratio: T) -> Result<T, Error> {
    check_non_negative("ratio", ratio)?;
    value(T::TEN * ratio.log10())
}

/// Turns a pressure ratio or a voltage ratio into decibels. Use it to show a sound pressure as a
/// level.
///
/// The level in decibels of an amplitude ratio (a sound pressure, a voltage): `20 log10(ratio)`.
///
/// # Usage
///
/// Use this for a dimensionless amplitude ratio, such as sound pressure divided by reference
/// pressure; use [`db_from_power_ratio`] if the ratio already represents power.
/// `ratio` must be finite and nonnegative, but zero has no finite level.
/// Use matching units for amplitude and reference; do not square the ratio before calling.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a negative or nonfinite `ratio`.
/// [`Error::NoValue`] for zero `ratio`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db_from_amplitude_ratio;
/// let level = db_from_amplitude_ratio(10.0_f64).unwrap();
/// assert_eq!(level.to_bits(), 20.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use [`db_from_power_ratio`] for powers. [`amplitude_ratio_from_db`] is the inverse. See
/// [decibel](https://en.wikipedia.org/wiki/Decibel) and [root-power
/// quantity](https://en.wikipedia.org/wiki/Root-power_quantity).
///
/// # See also
///
/// - [`amplitude_ratio_from_db`]: the inverse conversion.
/// - [`db_from_power_ratio`]: converts a power ratio instead.
///
/// Citation: `spec/db.yaml` (definitions of the decibel; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/db.md#db_from_amplitude_ratio`.
pub fn db_from_amplitude_ratio<T: Float>(ratio: T) -> Result<T, Error> {
    check_non_negative("ratio", ratio)?;
    value(T::TEN * T::TWO * ratio.log10())
}

/// Turns a level in decibels back into a power ratio. Use it when you need real power values again.
///
/// The power ratio of a level in decibels: `10^(level / 10)`.
///
/// # Usage
///
/// Use this to recover a dimensionless power ratio from a finite `level` in dB.
/// Multiply by the chosen reference power to get a power with units; negative levels are valid.
/// Use [`amplitude_ratio_from_db`] for pressure or voltage ratios instead.
/// Large levels can overflow the ratio, especially in `f32`; very negative levels can round
/// it to zero. Use [`db_sum`] or [`db_mean`] to combine levels without forming large ratios.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `level`.
/// [`Error::NoValue`] if the ratio overflows to a nonfinite value.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::power_ratio_from_db;
/// let ratio = power_ratio_from_db(20.0_f64).unwrap();
/// assert_eq!(ratio.to_bits(), 100.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// It is the inverse of [`db_from_power_ratio`]. Use [`amplitude_ratio_from_db`] for pressures. See
/// [decibel](https://en.wikipedia.org/wiki/Decibel).
///
/// # See also
///
/// - [`db_from_power_ratio`]: the inverse conversion for positive ratios.
/// - [`amplitude_ratio_from_db`]: amplitude rather than power ratio.
/// - [`db_sum`]: sum levels without overflowing intermediate power ratios.
///
/// Citation: `spec/db.yaml` (definitions of the decibel; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/db.md#power_ratio_from_db`.
pub fn power_ratio_from_db<T: Float>(level: T) -> Result<T, Error> {
    check_finite("level", level)?;
    value((level / T::TEN).exp10())
}

/// Turns a level in decibels back into a pressure or voltage ratio. Use it to find a pressure from
/// a level.
///
/// The amplitude ratio of a level in decibels: `10^(level / 20)`.
///
/// # Usage
///
/// Use this to recover a dimensionless amplitude ratio from a finite `level` in dB.
/// Multiply by the reference amplitude to get pressure or voltage; negative levels are valid.
/// Use [`power_ratio_from_db`] when you need a power ratio instead; do not interchange them.
/// Very large levels can overflow, and very negative levels can round the ratio to zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `level`.
/// [`Error::NoValue`] if the ratio overflows to a nonfinite value.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::amplitude_ratio_from_db;
/// let ratio = amplitude_ratio_from_db(40.0_f64).unwrap();
/// assert_eq!(ratio.to_bits(), 100.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// It is the inverse of [`db_from_amplitude_ratio`]. Use [`power_ratio_from_db`] for powers. See
/// [decibel](https://en.wikipedia.org/wiki/Decibel).
///
/// # See also
///
/// - [`db_from_amplitude_ratio`]: the inverse conversion for positive ratios.
/// - [`power_ratio_from_db`]: power rather than amplitude ratio.
///
/// Citation: `spec/db.yaml` (definitions of the decibel; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/db.md#amplitude_ratio_from_db`.
pub fn amplitude_ratio_from_db<T: Float>(level: T) -> Result<T, Error> {
    check_finite("level", level)?;
    value((level / (T::TEN * T::TWO)).exp10())
}

/// The largest level of a slice that is not empty.
fn largest<T: Float>(levels: &[T]) -> T {
    levels.iter().fold(T::NEG_INFINITY, |a, &b| a.max(b))
}

/// Tells you the total level of several sounds that play at the same time. Two equal levels give 3
/// dB more than one.
///
/// The energy sum of levels in decibels: `10 log10(sum of 10^(L_i / 10))`.
///
/// # Usage
///
/// Use this to combine incoherent sources expressed in dB relative to the same reference.
/// `levels` must be nonempty and contain only finite values; negative levels are valid.
/// Do not add dB values arithmetically or use this for coherent pressure amplitudes.
/// Use [`db_mean`] for the energy mean of equal-duration levels, rather than their total.
/// The largest level is taken out first, avoiding overflow of intermediate power ratios
/// for large levels in either `f32` or `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty `levels` or any nonfinite level.
/// [`Error::NoValue`] if the calculation produces a nonfinite result, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db_sum;
/// let total = db_sum(&[90.0_f64, 90.0]).unwrap();
/// let expected = 93.010_299_956_639_81;
/// assert!((total - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Use [`db_mean`] for the average and [`db_difference`] to remove one source. The method adds the
/// energies of the levels, as in [decibel](https://en.wikipedia.org/wiki/Decibel) arithmetic.
///
/// # See also
///
/// - [`db_mean`]: energy mean rather than total.
/// - [`db_difference`]: remove a background contribution from a total.
///
/// Citation: `spec/db.yaml` (definitions of the decibel; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/db.md#db_sum`.
pub fn db_sum<T: Float>(levels: &[T]) -> Result<T, Error> {
    check_slice("levels", levels)?;
    let m = largest(levels);
    let s = levels
        .iter()
        .fold(T::ZERO, |s, &l| s + ((l - m) / T::TEN).exp10());
    value(m + T::TEN * s.log10())
}

/// Tells you the average level of several sounds of equal duration, as a mean of energies and not
/// of dB numbers.
///
/// The energy mean of levels in decibels: `10 log10((1 / n) sum of 10^(L_i / 10))`.
///
/// # Usage
///
/// Use this for the energy mean of equal-duration levels in dB with the same reference.
/// `levels` must be nonempty and finite; negative levels are valid.
/// This is not an arithmetic mean of dB values; do not give unequal durations equal weight.
/// Use [`db_sum`] for simultaneous incoherent sources instead.
/// The stable form avoids large intermediate power ratios and preserves accuracy near 0 dB.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty `levels` or any nonfinite level.
/// [`Error::NoValue`] if the calculation produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db_mean;
/// let mean = db_mean(&[80.0_f64, 80.0, 80.0]).unwrap();
/// assert_eq!(mean.to_bits(), 80.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`db_sum`] gives the total. For pressure samples, [`crate::levels::equivalent_level`] does the
/// same in one call. See [decibel](https://en.wikipedia.org/wiki/Decibel).
///
/// # See also
///
/// - [`db_sum`]: total level rather than energy mean.
/// - [`crate::equivalent_level`]: equivalent level directly from sampled pressures.
///
/// Citation: `spec/db.yaml` (definitions of the decibel; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/db.md#db_mean`.
pub fn db_mean<T: Float>(levels: &[T]) -> Result<T, Error> {
    check_slice("levels", levels)?;
    let m = largest(levels);
    let (e, n) = levels.iter().fold((T::ZERO, T::ZERO), |(e, n), &l| {
        (e + (((l - m) * T::LN_10) / T::TEN).exp_m1(), n + T::ONE)
    });
    value(m + (T::TEN / T::LN_10) * (e / n).ln_1p())
}

/// Tells you the level of a source when you know the total level and the level of the background
/// noise. Use it to remove noise from a measurement.
///
/// The energy difference of two levels: the level of a source from the total level and the
/// level of the background, `10 log10(10^(total / 10) - 10^(background / 10))`.
///
/// # Usage
///
/// Use this to recover a source level by removing incoherent background energy from a total.
/// `total` and `background` are finite levels in dB with the same reference; negative levels
/// are valid, but `total` must exceed `background`.
/// Do not subtract the dB numbers directly. The stable form handles a total close to background,
/// though a difference rounded away in `f32` cannot be recovered; use `f64` for finer inputs.
/// Use [`db_sum`] to combine contributions instead.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `total` or `background`.
/// [`Error::NoValue`] if `total <= background` or the calculation produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db_difference;
/// let source = db_difference(93.010_299_956_639_81_f64, 90.0).unwrap();
/// assert!((source - 90.0).abs() <= 16.0 * f64::EPSILON * 90.0);
/// ```
///
/// # How it fits
///
/// It is the opposite of [`db_sum`]. Both levels need the same reference. See
/// [decibel](https://en.wikipedia.org/wiki/Decibel).
///
/// # See also
///
/// - [`db_sum`]: combine source and background levels.
/// - [`db_mean`]: average equal-duration levels by energy.
///
/// Citation: `spec/db.yaml` (definitions of the decibel; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/db.md#db_difference`.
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

/// The level in decibels of a power ratio with its uncertainty.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`db_from_power_ratio`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`db_from_power_ratio_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`db_from_power_ratio`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::db::{db_from_power_ratio, db_from_power_ratio_u};
/// let r = db_from_power_ratio_u(Measured::new(100.0_f64, 1.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), db_from_power_ratio(100.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`db_from_power_ratio`]: the plain function.
/// - [`db_from_power_ratio_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`db_from_power_ratio`]: see the references there.
pub fn db_from_power_ratio_u<T: Float>(ratio: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    db_from_power_ratio_propagate([ratio.value()], [ratio.std_dev()], None).map(|p| p.output)
}

/// The level in decibels of a power ratio with its uncertainty. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`db_from_power_ratio`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`db_from_power_ratio`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db::db_from_power_ratio_propagate;
/// let p = db_from_power_ratio_propagate([100.0_f64], [1.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`db_from_power_ratio_u`]: one measured number for each input.
/// - [`db_from_power_ratio`]: the plain function.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`db_from_power_ratio`]: see the references there.
pub fn db_from_power_ratio_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = db_from_power_ratio(values[0])?;
    let [ratio] = values.map(Float::to_f64);
    let gradient = { [10.0 / (ratio * core::f64::consts::LN_10)] };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [Limit::new("ratio", Some(0.0), None)],
        gradient,
        extra,
    )
}

/// The level in decibels of an amplitude ratio with its uncertainty.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`db_from_amplitude_ratio`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`db_from_amplitude_ratio_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`db_from_amplitude_ratio`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::db::{db_from_amplitude_ratio, db_from_amplitude_ratio_u};
/// let r = db_from_amplitude_ratio_u(Measured::new(100.0_f64, 1.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), db_from_amplitude_ratio(100.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`db_from_amplitude_ratio`]: the plain function.
/// - [`db_from_amplitude_ratio_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`db_from_amplitude_ratio`]: see the references there.
pub fn db_from_amplitude_ratio_u<T: Float>(
    ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    db_from_amplitude_ratio_propagate([ratio.value()], [ratio.std_dev()], None).map(|p| p.output)
}

/// The level in decibels of an amplitude ratio with its uncertainty. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`db_from_amplitude_ratio`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`db_from_amplitude_ratio`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db::db_from_amplitude_ratio_propagate;
/// let p = db_from_amplitude_ratio_propagate([100.0_f64], [1.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`db_from_amplitude_ratio_u`]: one measured number for each input.
/// - [`db_from_amplitude_ratio`]: the plain function.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`db_from_amplitude_ratio`]: see the references there.
pub fn db_from_amplitude_ratio_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = db_from_amplitude_ratio(values[0])?;
    let [ratio] = values.map(Float::to_f64);
    let gradient = { [20.0 / (ratio * core::f64::consts::LN_10)] };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [Limit::new("ratio", Some(0.0), None)],
        gradient,
        extra,
    )
}

/// The power ratio of a level with its uncertainty.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`power_ratio_from_db`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`power_ratio_from_db_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`power_ratio_from_db`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::db::{power_ratio_from_db, power_ratio_from_db_u};
/// let r = power_ratio_from_db_u(Measured::new(60.0_f64, 1.5).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), power_ratio_from_db(60.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`power_ratio_from_db`]: the plain function.
/// - [`power_ratio_from_db_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`power_ratio_from_db`]: see the references there.
pub fn power_ratio_from_db_u<T: Float>(level: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    power_ratio_from_db_propagate([level.value()], [level.std_dev()], None).map(|p| p.output)
}

/// The power ratio of a level with its uncertainty. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`power_ratio_from_db`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`power_ratio_from_db`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db::power_ratio_from_db_propagate;
/// let p = power_ratio_from_db_propagate([60.0_f64], [1.5], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`power_ratio_from_db_u`]: one measured number for each input.
/// - [`power_ratio_from_db`]: the plain function.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`power_ratio_from_db`]: see the references there.
pub fn power_ratio_from_db_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = power_ratio_from_db(values[0])?;
    let [level] = values.map(Float::to_f64);
    let gradient = {
        [libm::exp(level * core::f64::consts::LN_10 / 10.0) * core::f64::consts::LN_10 / 10.0]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [Limit::new("level", None, None)],
        gradient,
        extra,
    )
}

/// The amplitude ratio of a level with its uncertainty.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`amplitude_ratio_from_db`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`amplitude_ratio_from_db_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`amplitude_ratio_from_db`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::db::{amplitude_ratio_from_db, amplitude_ratio_from_db_u};
/// let r = amplitude_ratio_from_db_u(Measured::new(60.0_f64, 1.5).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), amplitude_ratio_from_db(60.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`amplitude_ratio_from_db`]: the plain function.
/// - [`amplitude_ratio_from_db_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`amplitude_ratio_from_db`]: see the references there.
pub fn amplitude_ratio_from_db_u<T: Float>(
    level: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    amplitude_ratio_from_db_propagate([level.value()], [level.std_dev()], None).map(|p| p.output)
}

/// The amplitude ratio of a level with its uncertainty. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`amplitude_ratio_from_db`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`amplitude_ratio_from_db`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db::amplitude_ratio_from_db_propagate;
/// let p = amplitude_ratio_from_db_propagate([60.0_f64], [1.5], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`amplitude_ratio_from_db_u`]: one measured number for each input.
/// - [`amplitude_ratio_from_db`]: the plain function.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`amplitude_ratio_from_db`]: see the references there.
pub fn amplitude_ratio_from_db_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = amplitude_ratio_from_db(values[0])?;
    let [level] = values.map(Float::to_f64);
    let gradient = {
        [libm::exp(level * core::f64::consts::LN_10 / 20.0) * core::f64::consts::LN_10 / 20.0]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [Limit::new("level", None, None)],
        gradient,
        extra,
    )
}

/// The level of a sound without the background, with the uncertainty of the inputs.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`db_difference`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`db_difference_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`db_difference`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::db::{db_difference, db_difference_u};
/// let r = db_difference_u(Measured::new(70.0_f64, 0.5).unwrap(), Measured::new(60.0_f64, 0.5).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), db_difference(70.0_f64, 60.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`db_difference`]: the plain function.
/// - [`db_difference_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`db_difference`]: see the references there.
pub fn db_difference_u<T: Float>(
    total: Measured<T>,
    background: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    db_difference_propagate(
        [total.value(), background.value()],
        [total.std_dev(), background.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The level of a sound without the background, with the uncertainty of the inputs. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`db_difference`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`db_difference`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::db::db_difference_propagate;
/// let p = db_difference_propagate([70.0_f64, 60.0_f64], [0.5, 0.5], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`db_difference_u`]: one measured number for each input.
/// - [`db_difference`]: the plain function.
///
/// Citation: `spec/db.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`db_difference`]: see the references there.
pub fn db_difference_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let value = db_difference(values[0], values[1])?;
    let [total, background] = values.map(Float::to_f64);
    let gradient = {
        let d = total - background;
        let om = -libm::expm1(-d * core::f64::consts::LN_10 / 10.0);
        [1.0 / om, -(1.0 - om) / om]
    };
    let extra = {
        let (st, sb) = (std_devs[0].to_f64(), std_devs[1].to_f64());
        let r = correlation.map_or(0.0, |m| m[0][1].to_f64());
        let sd = libm::sqrt((st * st + sb * sb - 2.0 * r * st * sb).max(0.0));
        let d = values[0].to_f64() - values[1].to_f64();
        (sd > 0.0 && d - 2.0 * sd < 0.0).then_some(crate::uncertain::Warning {
            kind: crate::uncertain::WarningKind::NearLimit,
            input: "total",
        })
    };
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("total", None, None),
            Limit::new("background", None, None),
        ],
        gradient,
        extra,
    )
}

#[rustfmt::skip]
#[path = "generated/db.rs"]
mod forms;
pub use forms::*;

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
