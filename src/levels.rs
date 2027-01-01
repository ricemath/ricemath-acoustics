//! Levels of a sampled sound pressure and of a set of levels: the equivalent continuous level
//! (Leq), the sound exposure level (SEL), and the exceedance level (Ln).
//!
//! Row `EQUIVALENT-AND-EXCEEDANCE-LEVELS`. Spec: `spec/levels.yaml`.
//! Replay and property tests: `tests/levels.rs` (time weighting: `tests/time_weighting.rs`).
//!
//! Public functions (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn equivalent_level<T: Float>(pressures: &[T], reference: T) -> Result<T, Error>
//! pub fn exposure_level<T: Float>(pressures: &[T], sample_rate: T, reference: T) -> Result<T, Error>
//! pub fn exposure_level_from_leq<T: Float>(leq: T, duration: T) -> Result<T, Error>
//! pub fn exceedance_level<T: Float>(levels: &mut [T], percent: T) -> Result<T, Error>
//! ```
//!
//! Definitions: `Leq = 10 log10((1/n) sum p_i^2 / reference^2)`; `SEL = 10 log10((sum p_i^2 /
//! sample_rate) / (reference^2 T0))` with `T0 = 1` second (the sample rate in hertz);
//! `exposure_level_from_leq = leq + 10 log10(duration / T0)` (duration in seconds); the
//! exceedance level `Ln` (`n = percent`) is the level that `percent` per cent of the levels
//! reach or pass, by the nearest-rank rule below. `exceedance_level` reorders the slice (it
//! sorts it, largest first); it allocates nothing.
//!
//! Inputs, checked first in the order of the arguments: `pressures` and `levels`
//! (`crate::error::check_slice`: not empty, each value finite); `reference`, `sample_rate`
//! and `duration` finite and greater than 0 (`crate::error::check_positive`); `leq` finite
//! (`crate::error::check_finite`); `percent` finite, at least 0 and at most 100, else
//! `Error::InvalidInput` `"percent"`. Pressures that are all 0 give `Error::NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! m = max |p_i|;  s = sum of (p_i / m) (p_i / m), plain sum in slice order;  n = count (sum of 1)
//! Leq = 20 log10(m / reference) + 10 log10(s / n)
//! SEL = 20 log10(m / reference) + 10 log10(s / sample_rate)
//! exposure_level_from_leq = leq + 10 log10(duration)
//! Ln: sort the levels largest first (sort_unstable_by with total_cmp);
//!     r = the smallest integer r >= 1 with 100 r >= percent n (count r up from 1, in T);
//!     the level at rank r (1-based)
//! ```
//!
//! Scaling by `m` keeps every square finite: a pressure of 1e20 in `f32` has a square above
//! the largest `f32`. Each result goes through `crate::error::value`.

use crate::error::{Error, check_finite, check_positive, check_slice, invalid, value};
use crate::float::Float;
use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, finish};

/// Tells you the steady level that has the same sound energy as a changing sound (Leq). Use it to
/// give one number for a noisy period.
///
/// Returns `10 log10(mean(p²) / reference²)` in decibels.
///
/// # Usage
///
/// Use for the average energy level (Leq) of equally spaced pressure samples;
/// use [`exposure_level`] when the total exposure over time matters.
/// `pressures` must be nonempty and finite; `reference` must be finite and positive,
/// in the same pressure unit (for example Pa). Negative samples are valid.
/// Samples are scaled before squaring, including large `f32` pressures.
/// Do not supply dB values as pressures; an all-zero signal has no finite level.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `pressures` slice, or a
/// nonfinite or nonpositive `reference`. [`Error::NoValue`] for all-zero pressures
/// or a result that is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::equivalent_level;
/// let leq = equivalent_level(&[0.02_f64; 8], 0.000_02).unwrap();
/// assert!((leq - 60.0).abs() <= 16.0 * f64::EPSILON * 60.0);
/// ```
///
/// # How it fits
///
/// [`exposure_level`] gives the total energy instead of the average. [`crate::db::db_mean`]
/// averages levels that you already have. See [sound
/// exposure](https://en.wikipedia.org/wiki/Sound_exposure).
///
/// # See also
///
/// [`exposure_level`] includes duration; [`exposure_level_from_leq`] uses an existing Leq;
/// [`crate::db_mean`] averages levels already expressed in dB.
///
/// Citation: `spec/levels.yaml` (definitions of Leq, SEL and Ln; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/levels.md#equivalent_level`.
pub fn equivalent_level<T: Float>(pressures: &[T], reference: T) -> Result<T, Error> {
    check_slice("pressures", pressures)?;
    check_positive("reference", reference)?;
    let (maximum, sum, count) = scaled_squares(pressures)?;
    value(T::from_f64(20.0) * (maximum / reference).log10() + T::TEN * (sum / count).log10())
}

/// Tells you the total sound energy of an event, as the level of a one-second sound (SEL). A longer
/// event of the same loudness gives a higher value.
///
/// Returns `10 log10(sum(p²) / sample_rate / reference²)` in decibels,
/// with a reference duration of one second and `sample_rate` in hertz.
///
/// # Usage
///
/// Use for sound exposure level (SEL), referenced to one second; use
/// [`equivalent_level`] for a duration-independent average energy level.
/// `pressures` must be nonempty and finite; `reference` must be finite and positive
/// in the same pressure unit (for example Pa). `sample_rate` is finite and positive
/// in Hz, not seconds per sample. Samples are scaled before squaring.
/// Do not supply dB values as pressures; all-zero pressures have no finite SEL.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `pressures` slice, or
/// nonfinite or nonpositive `sample_rate` or `reference`. [`Error::NoValue`] for
/// all-zero pressures or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::exposure_level;
/// // One second at constant pressure, sampled at 48 kHz.
/// let sel = exposure_level(&[0.02_f64; 48_000], 48_000.0, 0.000_02).unwrap();
/// assert!((sel - 60.0).abs() <= 16.0 * f64::EPSILON * 60.0);
/// ```
///
/// # How it fits
///
/// [`exposure_level_from_leq`] gives the same number from an average level and a duration.
/// [`equivalent_level`] is the average. See [sound
/// exposure](https://en.wikipedia.org/wiki/Sound_exposure).
///
/// # See also
///
/// [`equivalent_level`] returns Leq; [`exposure_level_from_leq`] uses Leq and duration.
///
/// Citation: `spec/levels.yaml` (definitions of Leq, SEL and Ln; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/levels.md#exposure_level`.
pub fn exposure_level<T: Float>(pressures: &[T], sample_rate: T, reference: T) -> Result<T, Error> {
    check_slice("pressures", pressures)?;
    check_positive("sample_rate", sample_rate)?;
    check_positive("reference", reference)?;
    let (maximum, sum, _) = scaled_squares(pressures)?;
    value(T::from_f64(20.0) * (maximum / reference).log10() + T::TEN * (sum / sample_rate).log10())
}

/// Turns a known average level and a duration into the sound exposure level. Use it when you do not
/// have the pressure samples.
///
/// Returns the sound exposure level `leq + 10 log10(duration / T0)`,
/// where `T0 = 1` second and `duration` is in seconds.
///
/// # Usage
///
/// Use to convert an existing Leq in dB to SEL without retaining pressure samples;
/// use [`exposure_level`] if the samples and sample rate are available instead.
/// `leq` must be finite; `duration` must be finite and positive, in seconds.
/// The reference duration is one second. Do not pass milliseconds or a sample
/// count as `duration`; a zero duration has no finite exposure level.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `leq`, or nonfinite or nonpositive
/// `duration`. [`Error::NoValue`] if the result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::exposure_level_from_leq;
/// let sel = exposure_level_from_leq(60.0_f64, 10.0).unwrap();
/// assert!((sel - 70.0).abs() <= 16.0 * f64::EPSILON * 70.0);
/// ```
///
/// # How it fits
///
/// Get the average level from [`equivalent_level`]. [`exposure_level`] works from the samples. See
/// [sound exposure](https://en.wikipedia.org/wiki/Sound_exposure).
///
/// # See also
///
/// [`equivalent_level`] computes Leq from pressures; [`exposure_level`] computes SEL directly.
///
/// Citation: `spec/levels.yaml` (definitions of Leq, SEL and Ln; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/levels.md#exposure_level_from_leq`.
pub fn exposure_level_from_leq<T: Float>(leq: T, duration: T) -> Result<T, Error> {
    check_finite("leq", leq)?;
    check_positive("duration", duration)?;
    value(leq + T::TEN * duration.log10())
}

/// Tells you the level that a sound is louder than for a chosen percent of the time (Ln). L10 shows
/// the loud peaks.
///
/// Returns the level at rank `max(1, ceil(percent * count / 100))` after
/// sorting `levels` largest first in place, without allocation.
///
/// # Usage
///
/// Use for the nearest-rank exceedance level Ln of finite dB levels, rather than
/// [`equivalent_level`], which averages pressure energy. `levels` must be nonempty;
/// `percent` must be finite in `[0, 100]`. L0 is the largest level, L100 the smallest.
/// Pass a percentage, not a fraction. This is not an interpolated percentile.
/// The slice is sorted largest first in place; invalid inputs leave it unchanged.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `levels` slice, or a
/// nonfinite `percent` or one outside `[0, 100]`. The selected level is checked
/// for finiteness; valid inputs always select a finite level.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::exceedance_level;
/// let mut levels = [60.0_f64, 80.0, 70.0];
/// let l50 = exceedance_level(&mut levels, 50.0).unwrap();
/// assert_eq!(l50.to_bits(), 70.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Feed it levels that you measured in short steps. [`equivalent_level`] gives the energy average
/// of the same data. The method is a [percentile](https://en.wikipedia.org/wiki/Percentile) by the
/// nearest rank.
///
/// # See also
///
/// [`equivalent_level`] averages sampled pressure energy; [`crate::db_mean`] averages dB levels
/// by energy rather than selecting a rank.
///
/// Citation: `spec/levels.yaml` (definitions of Leq, SEL and Ln; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/levels.md#exceedance_level`.
pub fn exceedance_level<T: Float>(levels: &mut [T], percent: T) -> Result<T, Error> {
    check_slice("levels", levels)?;
    check_finite("percent", percent)?;
    let hundred = T::from_f64(100.0);
    if percent < T::ZERO || percent > hundred {
        return Err(invalid("percent", "must be between 0 and 100"));
    }
    levels.sort_unstable_by(|a, b| b.to_f64().total_cmp(&a.to_f64()));
    let count = levels.iter().fold(T::ZERO, |n, _| n + T::ONE);
    let target = percent * count;
    let mut rank = T::ZERO;
    let mut selected = T::ZERO;
    for &level in levels.iter() {
        rank = rank + T::ONE;
        selected = level;
        if hundred * rank >= target {
            break;
        }
    }
    value(selected)
}

/// The Fast time constant in seconds.
pub const TIME_CONSTANT_FAST: f64 = 0.125;
/// The Slow time constant in seconds.
pub const TIME_CONSTANT_SLOW: f64 = 1.0;

/// Writes the time-weighted mean square of a pressure signal, as a sound level meter with Fast or
/// Slow response does. Use it to follow how the level changes with time.
///
/// Writes the exponentially time-weighted mean square of each sample to `out`:
/// `y_n = y_(n-1) + g (p_n² - y_(n-1))`, `y_-1 = 0`, `g = 1 - exp(-1 / (sample_rate time_constant))`.
///
/// Pressures must be nonempty and finite; `sample_rate` (hertz) and `time_constant` (seconds)
/// finite and positive; `out` not shorter than `pressures` (the rest of it does not change).
///
/// # Usage
///
/// Use this to get the Fast or Slow time-weighted mean square of a pressure signal in Pa².
/// Pass [`TIME_CONSTANT_FAST`] or [`TIME_CONSTANT_SLOW`] as `time_constant`. Take 10 log10 of
/// a value divided by the reference squared to get a level.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; `out` is then unchanged.
/// [`Error::NoValue`]: a mean square is not finite in `T`; `out` is written up to that sample.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::levels::{TIME_CONSTANT_FAST, exponential_mean_squares};
/// let mut out = [0.0_f64; 4];
/// exponential_mean_squares(&[1.0; 4], 8000.0, TIME_CONSTANT_FAST, &mut out).unwrap();
/// assert!(out[0] > 0.0 && out[3] > out[0] && out[3] < 1.0);
/// ```
///
/// # How it fits
///
/// [`max_time_weighted_level`] takes the largest value of this series as a level. [`peak_level`]
/// uses no time weighting. See [time constant](https://en.wikipedia.org/wiki/Time_constant) for the
/// exponential average.
///
/// # See also
///
/// - [`max_time_weighted_level`]: the maximum of this series as a level (Lmax).
/// - [`peak_level`]: the peak level without time weighting.
///
/// Citation: `spec/time_weighting.yaml` (definitions of time weighting and the peak level; read:
/// none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/levels.md#exponential_mean_squares`.
pub fn exponential_mean_squares<T: Float>(
    pressures: &[T],
    sample_rate: T,
    time_constant: T,
    out: &mut [T],
) -> Result<(), Error> {
    check_slice("pressures", pressures)?;
    check_positive("sample_rate", sample_rate)?;
    check_positive("time_constant", time_constant)?;
    if out.len() < pressures.len() {
        return Err(invalid("out", "must not be shorter than pressures"));
    }
    let g = gain(sample_rate, time_constant);
    let mut y = T::ZERO;
    for (slot, &p) in out.iter_mut().zip(pressures) {
        y = value(y + g * (p * p - y))?;
        *slot = y;
    }
    Ok(())
}

/// Tells you the largest time-weighted level of a pressure signal (Lmax), in dB. Use it for the
/// loudest moment with Fast or Slow response.
///
/// Returns the maximum time-weighted level `10 log10(max y_n / reference²)` in
/// decibels, with `y_n` as in [`exponential_mean_squares`] (Lmax).
///
/// Inputs as there, `reference` finite and positive. Samples are scaled before squaring.
///
/// # Usage
///
/// Use this for the Lmax of a recorded pressure signal in Pa. `reference` is the reference
/// pressure, usually 20 µPa. Pass a time constant of Fast or Slow as for the series function.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument. [`Error::NoValue`]
/// means the largest mean square is zero or the result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::levels::{TIME_CONSTANT_SLOW, max_time_weighted_level};
/// let l = max_time_weighted_level(&[1.0_f64; 8], 8.0, TIME_CONSTANT_SLOW, 1.0).unwrap();
/// assert!(l < 0.0); // One second of unit pressure does not reach the final level.
/// ```
///
/// # How it fits
///
/// It takes the maximum of the series of [`exponential_mean_squares`]. [`peak_level`] gives the
/// highest instantaneous pressure instead.
///
/// # See also
///
/// - [`exponential_mean_squares`]: the full time-weighted series.
/// - [`peak_level`]: the peak level (Lpeak).
///
/// Citation: `spec/time_weighting.yaml` (definitions of time weighting and the peak level; read:
/// none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/levels.md#max_time_weighted_level`.
pub fn max_time_weighted_level<T: Float>(
    pressures: &[T],
    sample_rate: T,
    time_constant: T,
    reference: T,
) -> Result<T, Error> {
    check_slice("pressures", pressures)?;
    check_positive("sample_rate", sample_rate)?;
    check_positive("time_constant", time_constant)?;
    check_positive("reference", reference)?;
    let (maximum, _, _) = scaled_squares(pressures)?;
    let g = gain(sample_rate, time_constant);
    let (mut y, mut largest) = (T::ZERO, T::ZERO);
    for &pressure in pressures {
        let scaled = pressure / maximum;
        y = y + g * (scaled * scaled - y);
        largest = largest.max(y);
    }
    // A largest mean square of 0 gives -inf, which `value` reports as NoValue.
    value(T::from_f64(20.0) * (maximum / reference).log10() + T::TEN * largest.log10())
}

/// Tells you the level of the highest instantaneous pressure of a signal (Lpeak), in dB. Use it for
/// short, sharp sounds.
///
/// Returns the peak level `20 log10(max |p| / reference)` in decibels (Lpeak).
///
/// Pressures must be nonempty and finite; `reference` finite and positive.
///
/// # Usage
///
/// Use this for the highest instantaneous pressure of a signal, in decibels. `pressures` are
/// in Pa and `reference` is usually 20 µPa. No frequency or time weighting is applied.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument. [`Error::NoValue`]
/// means all pressures are zero or the result is not finite in `T`.
///
/// # Examples
///
/// ```
/// let l = ricemath_acoustics::levels::peak_level(&[0.5_f64, -10.0], 1.0).unwrap();
/// assert!((l - 20.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// It applies no time weighting. [`max_time_weighted_level`] gives the loudest time-weighted level.
/// See [sound pressure](https://en.wikipedia.org/wiki/Sound_pressure).
///
/// # See also
///
/// - [`max_time_weighted_level`]: the maximum time-weighted level (Lmax).
/// - [`exponential_mean_squares`]: the time-weighted mean square series.
///
/// Citation: `spec/time_weighting.yaml` (definitions of time weighting and the peak level; read:
/// none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/levels.md#peak_level`.
pub fn peak_level<T: Float>(pressures: &[T], reference: T) -> Result<T, Error> {
    check_slice("pressures", pressures)?;
    check_positive("reference", reference)?;
    let (maximum, _, _) = scaled_squares(pressures)?;
    value(T::from_f64(20.0) * (maximum / reference).log10())
}

/// The step factor `1 - exp(-1 / (sample_rate time_constant))`.
fn gain<T: Float>(sample_rate: T, time_constant: T) -> T {
    -(-T::ONE / (sample_rate * time_constant)).exp_m1()
}

/// Largest magnitude, scaled sum of squares, and count in slice order.
/// Call only after validating all public arguments.
fn scaled_squares<T: Float>(pressures: &[T]) -> Result<(T, T, T), Error> {
    let maximum = pressures.iter().fold(T::ZERO, |m, p| m.max(p.abs()));
    if maximum <= T::ZERO {
        return Err(Error::NoValue {
            reason: "all pressures are zero",
        });
    }
    let mut sum = T::ZERO;
    let mut count = T::ZERO;
    for &pressure in pressures {
        let scaled = pressure / maximum;
        sum = sum + scaled * scaled;
        count = count + T::ONE;
    }
    Ok((maximum, sum, count))
}

/// Tells you the exposure level of a day from the levels and the durations of its parts, scaled to
/// a reference duration. Use it for a work shift with different noise periods.
///
/// Returns daily exposure `10 log10(sum(t_i 10^(L_i/10)) / reference_duration)`.
/// # Errors
/// [`Error::InvalidInput`] names invalid inputs (`durations` for empty/unequal slices).
/// [`Error::NoValue`]: zero exposure or nonfinite result.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::levels::daily_exposure_level(&[85.0_f64], &[8.0], 8.0).unwrap() - 85.0).abs() < 1e-12);
/// ```
/// # Usage
/// Finite dB levels, nonnegative durations, positive reference duration; same time unit.
///
/// # How it fits
///
/// [`noise_dose`] gives the dose in percent for the same parts of the day. See [occupational
/// noise](https://en.wikipedia.org/wiki/Occupational_noise).
///
/// # See also
/// [`noise_dose`].
///
/// Citation: `spec/noise_dose.yaml` (dose definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/levels.md#daily_exposure_level`.
pub fn daily_exposure_level<T: Float>(
    levels: &[T],
    durations: &[T],
    reference_duration: T,
) -> Result<T, Error> {
    check_intervals(levels, durations)?;
    check_positive("reference_duration", reference_duration)?;
    let log = log_sum(levels, durations, T::ZERO, T::TEN, T::NEG_INFINITY);
    value(T::TEN * (log - reference_duration.log10()))
}

/// Tells you the noise dose in percent from the levels and the durations of the parts of a day. Use
/// it to compare an exposure with a criterion.
///
/// Returns noise dose in percent: `100 sum(t_i / T_i)` for `L_i >= threshold`.
/// `T_i = criterion_duration 2^(-(L_i - criterion_level) / exchange_rate)`.
/// # Errors
/// [`Error::InvalidInput`] names invalid inputs; empty/unequal slices name `durations`.
/// [`Error::NoValue`]: no selected exposure, zero dose or nonfinite result.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::levels::noise_dose(&[85.0_f64], &[8.0], 85.0, 8.0, 3.0, 80.0).unwrap() - 100.0).abs() < 1e-10);
/// ```
/// # Usage
/// Finite dB levels/threshold, nonnegative durations, positive criterion duration and exchange rate.
///
/// # How it fits
///
/// [`allowed_duration`] gives the time that a level is allowed. [`dose_to_twa`] turns the dose into
/// a time-weighted average level. See [occupational
/// noise](https://en.wikipedia.org/wiki/Occupational_noise).
///
/// # See also
/// [`dose_to_twa`].
///
/// Citation: `spec/noise_dose.yaml` (dose definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/levels.md#noise_dose`.
pub fn noise_dose<T: Float>(
    levels: &[T],
    durations: &[T],
    criterion_level: T,
    criterion_duration: T,
    exchange_rate: T,
    threshold: T,
) -> Result<T, Error> {
    check_intervals(levels, durations)?;
    check_finite("criterion_level", criterion_level)?;
    check_positive("criterion_duration", criterion_duration)?;
    check_positive("exchange_rate", exchange_rate)?;
    check_finite("threshold", threshold)?;
    let step = exchange_rate / T::TWO.log10();
    let log = log_sum(levels, durations, criterion_level, step, threshold);
    positive_result((T::TWO + log - criterion_duration.log10()).exp10())
}

/// Tells you how long a level is allowed for a criterion, in the unit of the criterion duration.
/// Use it to see how fast the allowed time falls as the level rises.
///
/// Returns the allowed duration at a finite dB `level` for a supplied criterion.
/// Duration is `criterion_duration 2^(-(level - criterion_level) / exchange_rate)`.
/// # Errors
/// [`Error::InvalidInput`] names a nonfinite level or nonpositive/nonfinite criterion
/// duration or exchange rate. [`Error::NoValue`] means the result is zero or nonfinite.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::levels::allowed_duration(88.0_f64, 85.0, 8.0, 3.0).unwrap() - 4.0).abs() < 1e-12);
/// ```
/// # Usage
/// Supply criterion values; increasing level by the exchange rate halves time.
///
/// # How it fits
///
/// [`noise_dose`] adds up the shares of the allowed times. Each increase by the exchange rate
/// halves the time. See [occupational noise](https://en.wikipedia.org/wiki/Occupational_noise).
///
/// # See also
/// [`noise_dose`].
///
/// Citation: `spec/noise_dose.yaml` (dose definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/levels.md#allowed_duration`.
pub fn allowed_duration<T: Float>(
    level: T,
    criterion_level: T,
    criterion_duration: T,
    exchange_rate: T,
) -> Result<T, Error> {
    check_finite("level", level)?;
    check_finite("criterion_level", criterion_level)?;
    check_positive("criterion_duration", criterion_duration)?;
    check_positive("exchange_rate", exchange_rate)?;
    positive_result(
        (criterion_duration.log10() - (level - criterion_level) / exchange_rate * T::TWO.log10())
            .exp10(),
    )
}

/// Turns a noise dose in percent into a time-weighted average level in dB. Use it to report a dose
/// as a level.
///
/// Returns `criterion_level + exchange_rate log2(dose / 100)` in dB.
/// # Errors
/// [`Error::InvalidInput`] names invalid inputs; [`Error::NoValue`]: zero dose or nonfinite result.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::levels::dose_to_twa(100.0_f64, 85.0, 3.0).unwrap() - 85.0).abs() < 1e-12);
/// ```
/// # Usage
/// Nonnegative percent dose, finite criterion level, positive finite exchange rate.
///
/// # How it fits
///
/// Get the dose from [`noise_dose`]. See [occupational
/// noise](https://en.wikipedia.org/wiki/Occupational_noise).
///
/// # See also
/// [`noise_dose`].
///
/// Citation: `spec/noise_dose.yaml` (dose definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/levels.md#dose_to_twa`.
pub fn dose_to_twa<T: Float>(dose: T, criterion_level: T, exchange_rate: T) -> Result<T, Error> {
    crate::error::check_non_negative("dose", dose)?;
    check_finite("criterion_level", criterion_level)?;
    check_positive("exchange_rate", exchange_rate)?;
    value(criterion_level + exchange_rate * (dose.log10() - T::TWO) / T::TWO.log10())
}

fn check_intervals<T: Float>(levels: &[T], durations: &[T]) -> Result<(), Error> {
    levels.iter().try_for_each(|&l| check_finite("levels", l))?;
    if durations.is_empty() || durations.len() != levels.len() {
        return Err(invalid("durations", "must be nonempty and match levels"));
    }
    durations
        .iter()
        .try_for_each(|&t| crate::error::check_non_negative("durations", t))
}

// Logarithmic times prevent intermediate overflow/underflow in t_i times energy.
// Shift by the largest contributing exponent, excluding zero-duration intervals.
fn log_sum<T: Float>(levels: &[T], times: &[T], origin: T, step: T, threshold: T) -> T {
    let terms = || {
        levels
            .iter()
            .zip(times)
            .filter(|&(&l, &t)| t > T::ZERO && l >= threshold)
            .map(|(&l, &t)| (l - origin) / step + t.log10())
    };
    let largest = terms().fold(T::NEG_INFINITY, Float::max);
    let sum = terms().fold(T::ZERO, |s, e| s + (e - largest).exp10());
    largest + sum.log10()
}

fn positive_result<T: Float>(result: T) -> Result<T, Error> {
    check_positive("result", result).map_err(|_| Error::NoValue {
        reason: "the positive result is not representable",
    })?;
    Ok(result)
}
/// The exposure level of a leq and a duration with their uncertainty.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`exposure_level_from_leq`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`exposure_level_from_leq_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`exposure_level_from_leq`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::levels::{exposure_level_from_leq, exposure_level_from_leq_u};
/// let r = exposure_level_from_leq_u(Measured::new(80.0_f64, 1.0).unwrap(), Measured::new(3600.0_f64, 60.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), exposure_level_from_leq(80.0_f64, 3600.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`exposure_level_from_leq`]: the plain function.
/// - [`exposure_level_from_leq_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/levels.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`exposure_level_from_leq`]: see the references there.
pub fn exposure_level_from_leq_u<T: Float>(
    leq: Measured<T>,
    duration: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    exposure_level_from_leq_propagate(
        [leq.value(), duration.value()],
        [leq.std_dev(), duration.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The exposure level of a leq and a duration with their uncertainty. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`exposure_level_from_leq`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`exposure_level_from_leq`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::levels::exposure_level_from_leq_propagate;
/// let p = exposure_level_from_leq_propagate([80.0_f64, 3600.0_f64], [1.0, 60.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`exposure_level_from_leq_u`]: one measured number for each input.
/// - [`exposure_level_from_leq`]: the plain function.
///
/// Citation: `spec/levels.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`exposure_level_from_leq`]: see the references there.
pub fn exposure_level_from_leq_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let value = exposure_level_from_leq(values[0], values[1])?;
    let [_leq, duration] = values.map(Float::to_f64);
    let gradient = { [1.0, 10.0 / (duration * core::f64::consts::LN_10)] };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("leq", None, None),
            Limit::new("duration", Some(0.0), None),
        ],
        gradient,
        extra,
    )
}

/// The allowed duration of a noise level with the uncertainty of the inputs.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`allowed_duration`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`allowed_duration_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`allowed_duration`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::levels::{allowed_duration, allowed_duration_u};
/// let r = allowed_duration_u(Measured::new(90.0_f64, 1.0).unwrap(), Measured::new(85.0_f64, 0.5).unwrap(), Measured::new(8.0_f64, 0.1).unwrap(), Measured::new(3.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), allowed_duration(90.0_f64, 85.0_f64, 8.0_f64, 3.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`allowed_duration`]: the plain function.
/// - [`allowed_duration_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/levels.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`allowed_duration`]: see the references there.
pub fn allowed_duration_u<T: Float>(
    level: Measured<T>,
    criterion_level: Measured<T>,
    criterion_duration: Measured<T>,
    exchange_rate: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    allowed_duration_propagate(
        [
            level.value(),
            criterion_level.value(),
            criterion_duration.value(),
            exchange_rate.value(),
        ],
        [
            level.std_dev(),
            criterion_level.std_dev(),
            criterion_duration.std_dev(),
            exchange_rate.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The allowed duration of a noise level with the uncertainty of the inputs. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`allowed_duration`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`allowed_duration`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::levels::allowed_duration_propagate;
/// let p = allowed_duration_propagate([90.0_f64, 85.0_f64, 8.0_f64, 3.0_f64], [1.0, 0.5, 0.1, 0.1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`allowed_duration_u`]: one measured number for each input.
/// - [`allowed_duration`]: the plain function.
///
/// Citation: `spec/levels.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`allowed_duration`]: see the references there.
pub fn allowed_duration_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let value = allowed_duration(values[0], values[1], values[2], values[3])?;
    let [level, criterion_level, criterion_duration, exchange_rate] = values.map(Float::to_f64);
    let gradient = {
        let out = criterion_duration
            * libm::exp(-(level - criterion_level) / exchange_rate * core::f64::consts::LN_2);
        [
            -out * core::f64::consts::LN_2 / exchange_rate,
            out * core::f64::consts::LN_2 / exchange_rate,
            out / criterion_duration,
            out * core::f64::consts::LN_2 * (level - criterion_level)
                / (exchange_rate * exchange_rate),
        ]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("level", None, None),
            Limit::new("criterion_level", None, None),
            Limit::new("criterion_duration", Some(0.0), None),
            Limit::new("exchange_rate", Some(0.0), None),
        ],
        gradient,
        extra,
    )
}

/// The time-weighted average level of a dose with the uncertainty of the inputs.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`dose_to_twa`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`dose_to_twa_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`dose_to_twa`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::levels::{dose_to_twa, dose_to_twa_u};
/// let r = dose_to_twa_u(Measured::new(100.0_f64, 5.0).unwrap(), Measured::new(85.0_f64, 0.5).unwrap(), Measured::new(3.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), dose_to_twa(100.0_f64, 85.0_f64, 3.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dose_to_twa`]: the plain function.
/// - [`dose_to_twa_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/levels.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`dose_to_twa`]: see the references there.
pub fn dose_to_twa_u<T: Float>(
    dose: Measured<T>,
    criterion_level: Measured<T>,
    exchange_rate: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    dose_to_twa_propagate(
        [dose.value(), criterion_level.value(), exchange_rate.value()],
        [
            dose.std_dev(),
            criterion_level.std_dev(),
            exchange_rate.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The time-weighted average level of a dose with the uncertainty of the inputs. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`dose_to_twa`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`dose_to_twa`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::levels::dose_to_twa_propagate;
/// let p = dose_to_twa_propagate([100.0_f64, 85.0_f64, 3.0_f64], [5.0, 0.5, 0.1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`dose_to_twa_u`]: one measured number for each input.
/// - [`dose_to_twa`]: the plain function.
///
/// Citation: `spec/levels.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`dose_to_twa`]: see the references there.
pub fn dose_to_twa_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let value = dose_to_twa(values[0], values[1], values[2])?;
    let [dose, _criterion_level, exchange_rate] = values.map(Float::to_f64);
    let gradient = {
        [
            exchange_rate / (dose * core::f64::consts::LN_2),
            1.0,
            libm::log2(dose) - libm::log2(100.0),
        ]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("dose", Some(0.0), None),
            Limit::new("criterion_level", None, None),
            Limit::new("exchange_rate", Some(0.0), None),
        ],
        gradient,
        extra,
    )
}

#[rustfmt::skip]
#[path = "generated/levels.rs"]
mod forms;
pub use forms::*;

use crate::uncertain::{add_independent, copy_values, independent_result};
/// Pressure contributions for Leq and SEL, scaled to avoid squaring large amplitudes.
fn pressure_sd<T: Float>(pressures: &[Measured<T>], values: &[T]) -> Result<f64, UncertainError> {
    let scale = values.iter().fold(0.0_f64, |a, v| a.max(v.to_f64().abs()));
    let sum = values
        .iter()
        .map(|v| {
            let q = v.to_f64() / scale;
            q * q
        })
        .sum::<f64>();
    let mut sd = 0.0;
    for input in pressures {
        let slope =
            (20.0 / core::f64::consts::LN_10) * (input.value().to_f64() / scale) / sum / scale;
        add_independent(&mut sd, *input, "pressures", slope)?;
    }
    Ok(sd)
}

/// [`equivalent_level`] for independent measured inputs.
///
/// # Usage
/// Pressures and reference use the same unit; sample rate, when supplied, is in Hz.
/// Caller work slices must have at least the input length. No allocation occurs.
/// The returned value is the plain call, bit for bit.
///
/// Precision: derivatives are evaluated in f64 and rounded once to the caller's type.
///
/// # Errors
/// Returns the plain error for invalid values or short work storage, `BadStdDev` for invalid
/// standard deviations, and `Unavailable` for a nonfinite derivative or propagated deviation.
///
/// # Examples
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// let r = ricemath_acoustics::levels::equivalent_level_u(&[Measured::new(1.0_f64, 0.01).unwrap(); 2], Measured::new(1.0, 0.0).unwrap(), &mut [0.0; 2]).unwrap();
/// assert!(r.std_dev() > 0.0);
/// ```
///
/// # See also
/// [`equivalent_level`] supplies the value and its units.
///
/// # References
///
/// Same as [`equivalent_level`]: see the references there.
pub fn equivalent_level_u<T: Float>(
    pressures: &[Measured<T>],
    reference: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let values = copy_values(pressures, work, "pressures")?;
    let value = equivalent_level(values, reference.value())?;
    let mut sd = pressure_sd(pressures, values)?;
    add_independent(
        &mut sd,
        reference,
        "reference",
        -20.0 / core::f64::consts::LN_10 / reference.value().to_f64(),
    )?;
    independent_result(value, sd)
}

/// [`exposure_level`] for independent measured inputs.
///
/// # Usage
/// Pressures and reference use the same unit; sample rate, when supplied, is in Hz.
/// Caller work slices must have at least the input length. No allocation occurs.
/// The returned value is the plain call, bit for bit.
///
/// Precision: derivatives are evaluated in f64 and rounded once to the caller's type.
///
/// # Errors
/// Returns the plain error for invalid values or short work storage, `BadStdDev` for invalid
/// standard deviations, and `Unavailable` for a nonfinite derivative or propagated deviation.
///
/// # Examples
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// let r = ricemath_acoustics::levels::exposure_level_u(&[Measured::new(1.0_f64, 0.01).unwrap(); 2], Measured::new(1000.0, 0.0).unwrap(), Measured::new(1.0, 0.0).unwrap(), &mut [0.0; 2]).unwrap();
/// assert!(r.std_dev() > 0.0);
/// ```
///
/// # See also
/// [`exposure_level`] supplies the value and its units.
///
/// # References
///
/// Same as [`exposure_level`]: see the references there.
pub fn exposure_level_u<T: Float>(
    pressures: &[Measured<T>],
    sample_rate: Measured<T>,
    reference: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let values = copy_values(pressures, work, "pressures")?;
    let value = exposure_level(values, sample_rate.value(), reference.value())?;
    let mut sd = pressure_sd(pressures, values)?;
    add_independent(
        &mut sd,
        reference,
        "reference",
        -20.0 / core::f64::consts::LN_10 / reference.value().to_f64(),
    )?;
    add_independent(
        &mut sd,
        sample_rate,
        "sample_rate",
        -10.0 / core::f64::consts::LN_10 / sample_rate.value().to_f64(),
    )?;
    independent_result(value, sd)
}

/// [`daily_exposure_level`] for independent measured inputs.
///
/// # Usage
/// Levels are in dB; durations and reference duration use the same time unit. Work slices correspond to the two lists.
/// Caller work slices must have at least the input length. No allocation occurs.
/// The returned value is the plain call, bit for bit.
///
/// Precision: derivatives are evaluated in f64 and rounded once to the caller's type.
///
/// # Errors
/// Returns the plain error for invalid values or short work storage, `BadStdDev` for invalid
/// standard deviations, and `Unavailable` for a nonfinite derivative or propagated deviation.
///
/// # Examples
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// let r = ricemath_acoustics::levels::daily_exposure_level_u(&[Measured::new(85.0_f64, 1.0).unwrap()], &[Measured::new(8.0, 0.0).unwrap()], Measured::new(8.0, 0.0).unwrap(), &mut [0.0; 1], &mut [0.0; 1]).unwrap();
/// assert!(r.std_dev() > 0.0);
/// ```
///
/// # See also
/// [`daily_exposure_level`] supplies the value and its units.
///
/// # References
///
/// Same as [`daily_exposure_level`]: see the references there.
pub fn daily_exposure_level_u<T: Float>(
    levels: &[Measured<T>],
    durations: &[Measured<T>],
    reference_duration: Measured<T>,
    level_work: &mut [T],
    duration_work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let lv = copy_values(levels, level_work, "levels")?;
    let dv = copy_values(durations, duration_work, "durations")?;
    let value = daily_exposure_level(lv, dv, reference_duration.value())?;
    let log = log_sum(lv, dv, T::ZERO, T::TEN, T::NEG_INFINITY).to_f64();
    let mut sd = 0.0;
    for (level, duration) in levels.iter().zip(durations) {
        let dt = (10.0 / core::f64::consts::LN_10)
            * libm::pow(10.0, level.value().to_f64() / 10.0 - log);
        let dl = if duration.value() > T::ZERO {
            libm::pow(
                10.0,
                level.value().to_f64() / 10.0 + libm::log10(duration.value().to_f64()) - log,
            )
        } else {
            0.0
        };
        add_independent(&mut sd, *level, "levels", dl)?;
        add_independent(&mut sd, *duration, "durations", dt)?;
    }
    add_independent(
        &mut sd,
        reference_duration,
        "reference_duration",
        -10.0 / core::f64::consts::LN_10 / reference_duration.value().to_f64(),
    )?;
    independent_result(value, sd)
}
