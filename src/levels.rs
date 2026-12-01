//! Levels of a sampled sound pressure and of a set of levels: the equivalent continuous level
//! (Leq), the sound exposure level (SEL), and the exceedance level (Ln).
//!
//! Row `TIME-WEIGHTING-LMAX-LPEAK` adds the exponential time weighting, Lmax and Lpeak
//! (spec `spec/time_weighting.yaml`, tests `tests/time_weighting.rs`).
//!
//! Row `EQUIVALENT-AND-EXCEEDANCE-LEVELS`. Spec: `spec/levels.yaml`.
//! Replay and property tests: `tests/levels.rs`.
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

/// Returns `10 log10(mean(p²) / reference²)` in decibels.
///
/// Pressures must be nonempty and finite; `reference` must be finite and positive.
/// Samples are scaled by their largest magnitude before squaring.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument. [`Error::NoValue`]
/// means all pressures are zero or the result is not finite in `T`.
///
/// # Example
///
/// ```
/// let l = ricemath_acoustics::levels::equivalent_level(&[1.0_f64; 8], 1.0).unwrap();
/// assert!(l.abs() < 1e-12); // Zero decibels within rounding error.
/// ```
pub fn equivalent_level<T: Float>(pressures: &[T], reference: T) -> Result<T, Error> {
    check_slice("pressures", pressures)?;
    check_positive("reference", reference)?;
    let (maximum, sum, count) = scaled_squares(pressures)?;
    value(T::from_f64(20.0) * (maximum / reference).log10() + T::TEN * (sum / count).log10())
}

/// Returns `10 log10(sum(p²) / sample_rate / reference²)` in decibels,
/// with a reference duration of one second and `sample_rate` in hertz.
///
/// Pressures must be nonempty and finite. `sample_rate` and `reference` must be
/// finite and positive. Samples are scaled before squaring.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument, checked in signature
/// order. [`Error::NoValue`] means all pressures are zero or the result is not finite.
///
/// # Example
///
/// ```
/// let l = ricemath_acoustics::levels::exposure_level(&[1.0_f64; 8], 8.0, 1.0).unwrap();
/// assert!(l.abs() < 1e-12); // Unit pressure for one second gives zero decibels.
/// ```
pub fn exposure_level<T: Float>(pressures: &[T], sample_rate: T, reference: T) -> Result<T, Error> {
    check_slice("pressures", pressures)?;
    check_positive("sample_rate", sample_rate)?;
    check_positive("reference", reference)?;
    let (maximum, sum, _) = scaled_squares(pressures)?;
    value(T::from_f64(20.0) * (maximum / reference).log10() + T::TEN * (sum / sample_rate).log10())
}

/// Returns the sound exposure level `leq + 10 log10(duration / T0)`,
/// where `T0 = 1` second and `duration` is in seconds.
///
/// `leq` must be finite; `duration` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument. [`Error::NoValue`]
/// means the result is not finite in `T`.
///
/// # Example
///
/// ```
/// let l = ricemath_acoustics::levels::exposure_level_from_leq(60.0_f64, 10.0).unwrap();
/// assert!((l - 70.0).abs() < 1e-12);
/// ```
pub fn exposure_level_from_leq<T: Float>(leq: T, duration: T) -> Result<T, Error> {
    check_finite("leq", leq)?;
    check_positive("duration", duration)?;
    value(leq + T::TEN * duration.log10())
}

/// Returns the level at rank `max(1, ceil(percent * count / 100))` after
/// sorting `levels` largest first in place, without allocation.
///
/// Levels must be nonempty and finite; `percent` must be finite in `[0, 100]`.
/// Thus L0 is the largest level and L100 the smallest. Invalid inputs leave
/// the slice unchanged.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument. Each selected
/// result is checked for finiteness through [`Error::NoValue`].
///
/// # Example
///
/// ```
/// let mut levels = [20.0_f64, 80.0, 40.0];
/// let l = ricemath_acoustics::levels::exceedance_level(&mut levels, 50.0).unwrap();
/// assert_eq!(l.to_bits(), 40.0_f64.to_bits());
/// ```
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

/// The Fast time constant in seconds, for [`exponential_mean_squares`] and
/// [`max_time_weighted_level`].
pub const TIME_CONSTANT_FAST: f64 = 0.125;

/// The Slow time constant in seconds.
pub const TIME_CONSTANT_SLOW: f64 = 1.0;

/// Writes the exponentially time-weighted mean square of each sample to `out`:
/// `y_n = y_(n-1) + g (p_n² - y_(n-1))`, `y_-1 = 0`,
/// `g = 1 - exp(-1 / (sample_rate time_constant))`.
///
/// Pressures must be nonempty and finite; `sample_rate` (hertz) and
/// `time_constant` (seconds) must be finite and positive. `out` must be at least
/// as long as `pressures`; values after that length do not change.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`"out"` when it is
/// too short); `out` is then unchanged. [`Error::NoValue`] means a mean square is
/// not finite in `T`; `out` is then written only up to that sample.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::levels::{TIME_CONSTANT_FAST, exponential_mean_squares};
/// let mut out = [0.0_f64; 4];
/// exponential_mean_squares(&[1.0; 4], 8000.0, TIME_CONSTANT_FAST, &mut out).unwrap();
/// assert!(out[0] > 0.0 && out[3] > out[0] && out[3] < 1.0);
/// ```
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

/// Returns the maximum time-weighted level `10 log10(max y_n / reference²)` in
/// decibels, with `y_n` as in [`exponential_mean_squares`] (Lmax).
///
/// Pressures must be nonempty and finite; the other arguments finite and
/// positive. Samples are scaled by their largest magnitude before squaring.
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
    let mut y = T::ZERO;
    let mut largest = T::ZERO;
    for &pressure in pressures {
        let scaled = pressure / maximum;
        y = y + g * (scaled * scaled - y);
        largest = largest.max(y);
    }
    if largest <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the largest mean square is zero",
        });
    }
    value(T::from_f64(20.0) * (maximum / reference).log10() + T::TEN * largest.log10())
}

/// Returns the peak level `20 log10(max |p| / reference)` in decibels (Lpeak).
///
/// Pressures must be nonempty and finite; `reference` finite and positive.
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
