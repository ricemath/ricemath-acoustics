//! The Schroeder decay curve of a room impulse response, and the reverberation times from it:
//! the early decay time (EDT), T20, T30 and a decay time over any range.
//!
//! Row `SCHROEDER-DECAY-AND-REVERBERATION-TIMES`. Spec: `spec/decay.yaml`.
//! Replay and property tests: `tests/decay.rs`.
//!
//! Functions (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn schroeder_decay<T: Float>(impulse: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn decay_time<T: Float>(impulse: &[T], sample_rate: T, range: DecayRange, scratch: &mut [T]) -> Result<T, Error>
//! pub fn decay_time_between<T: Float>(impulse: &[T], sample_rate: T, start_db: T, end_db: T, scratch: &mut [T]) -> Result<T, Error>
//! ```
//!
//! `DecayRange` is `crate::DecayRange` (`src/types.rs`; `levels_db` gives its start and end
//! level). The impulse response starts at the direct sound: the caller removes the samples
//! before it. The decay curve (energy decay curve) is `EDC_i = 10 log10(sum_{j >= i} h_j^2 /
//! sum_j h_j^2)`; it starts at 0 dB and does not rise; a tail of zeros gives
//! `T::NEG_INFINITY`. `schroeder_decay` writes `EDC_i` to `out[i]` for each sample of
//! `impulse` (`out` may be longer; its other values are not changed). A decay time is
//! `-60 / slope` with the least-squares slope (dB per second) of the curve over the samples
//! with `end_db <= EDC_i <= start_db` (sample `i` at the time `i / sample_rate`).
//!
//! Inputs, checked first in the order of the arguments: `impulse` (`crate::error::check_slice`);
//! `out` and `scratch` at least as long as `impulse`, else `Error::InvalidInput` `"out"` or
//! `"scratch"`; `sample_rate` finite and greater than 0 (`check_positive`); `start_db` finite
//! and at most 0, else `Error::InvalidInput` `"start_db"`; `end_db` finite and less than
//! `start_db`, else `Error::InvalidInput` `"end_db"`. `Error::NoValue`: an impulse of zeros;
//! a curve whose last value is above `end_db` (the decay does not reach it); fewer than 2
//! samples in the range; a slope that is not negative; a result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Every sum is a Kahan sum (`y = v - c; t = s + y;
//! c = (t - s) - y; s = t`); an index `x` is a `T` counter that adds `T::ONE` per sample:
//!
//! ```text
//! m = max |h_i|;  g_i = (h_i / m) (h_i / m)
//! backward Kahan sum from the last sample: after g_i is added, out[i] = s (the running sum)
//! total = out[0];  out[i] = 10 log10(out[i] / total)     (so out[0] is exactly 0)
//! decay_time_between: the curve in scratch; the points i with end_db <= EDC_i <= start_db;
//!   k = their count; xm = (sum x_i) / k; dm = (sum EDC_i) / k;
//!   sxy = sum (x_i - xm) (EDC_i - dm); sxx = sum (x_i - xm) (x_i - xm);
//!   slope = sxy / sxx (dB per sample); T = -60 / (slope sample_rate)
//! decay_time: decay_time_between with the levels of range.levels_db() through T::from_f64
//! ```

use crate::error::{Error, check_positive, check_slice, invalid, value};
use crate::float::Float;
use crate::types::DecayRange;

/// Compensated sum `y = v - c; t = s + y; c = (t - s) - y; s = t`.
struct Kahan<T: Float> {
    sum: T,
    compensation: T,
}

impl<T: Float> Default for Kahan<T> {
    fn default() -> Self {
        Self {
            sum: T::ZERO,
            compensation: T::ZERO,
        }
    }
}

impl<T: Float> Kahan<T> {
    fn add(&mut self, value: T) {
        let y = value - self.compensation;
        let t = self.sum + y;
        self.compensation = (t - self.sum) - y;
        self.sum = t;
    }
}

/// The Schroeder decay curve `EDC_i = 10 log10(sum_{j >= i} h_j^2 / sum_j h_j^2)`.
///
/// `impulse` is not empty and every sample is finite. `out` is at least as long as
/// `impulse`: `out[i]` receives `EDC_i` and any later slot is left unchanged. The curve
/// starts at 0 dB and does not rise. A tail of zeros is [`Float::NEG_INFINITY`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"impulse"` when the slice is empty or a sample is not finite,
/// and `"out"` when `out` is shorter than `impulse`. [`Error::NoValue`] when every sample
/// is zero.
///
/// # Example
///
/// ```
/// let mut out = [1.0];
/// ricemath_acoustics::decay::schroeder_decay(&[4.0_f64], &mut out).unwrap();
/// assert_eq!(out[0], 0.0);
/// ```
pub fn schroeder_decay<T: Float>(impulse: &[T], out: &mut [T]) -> Result<(), Error> {
    check_slice("impulse", impulse)?;
    if out.len() < impulse.len() {
        return Err(invalid("out", "must be at least as long as the impulse"));
    }
    let maximum = impulse
        .iter()
        .fold(T::ZERO, |max, sample| max.max(sample.abs()));
    if maximum <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the impulse is zero",
        });
    }
    let mut energy = Kahan::default();
    for (index, sample) in impulse.iter().enumerate().rev() {
        let scaled = *sample / maximum;
        energy.add(scaled * scaled);
        if let Some(slot) = out.get_mut(index) {
            *slot = energy.sum;
        }
    }
    let total = energy.sum;
    for slot in out.iter_mut().take(impulse.len()) {
        *slot = T::TEN * (*slot / total).log10();
    }
    Ok(())
}

/// The reverberation time `-60 / slope` over one [`DecayRange`], in seconds.
///
/// `slope` is the least-squares slope, in decibels per second, of the Schroeder curve on
/// the samples inside the range. EDT is 0 dB to -10 dB, T20 is -5 dB to -25 dB and T30 is
/// -5 dB to -35 dB. `sample_rate` is in hertz. `scratch` must be at least as long as
/// `impulse` and holds the decay curve.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad argument: `"impulse"`, `"sample_rate"` or
/// `"scratch"`. [`Error::NoValue`] when the impulse is zero, the curve does not reach the
/// end of the range, fewer than two samples lie in the range, the slope is not negative,
/// or the time is not finite.
///
/// # Example
///
/// ```
/// let mut scratch = [0.0; 3];
/// let t = ricemath_acoustics::decay::decay_time(
///     &[4.0_f64, 2.0, 1.0],
///     1.0,
///     ricemath_acoustics::DecayRange::EarlyDecay,
///     &mut scratch,
/// )
/// .unwrap();
/// // Squares 16, 4, 1. EDT uses the first two levels; the time is 6 / log10(21/5) seconds.
/// assert!((t - 9.626_966_436_126).abs() < 1e-9);
/// ```
pub fn decay_time<T: Float>(
    impulse: &[T],
    sample_rate: T,
    range: DecayRange,
    scratch: &mut [T],
) -> Result<T, Error> {
    let (start, end) = range.levels_db();
    decay_time_between(
        impulse,
        sample_rate,
        T::from_f64(start),
        T::from_f64(end),
        scratch,
    )
}

/// The reverberation time `-60 / slope` from `start_db` to `end_db`, in seconds.
///
/// `slope` is the least-squares slope, in decibels per second, of the Schroeder curve on
/// the samples with `end_db <= EDC_i <= start_db`. Sample `i` is at time `i / sample_rate`
/// (`sample_rate` in hertz). `start_db` is finite and at most 0; `end_db` is finite and
/// less than `start_db`. `scratch` must be at least as long as `impulse`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad argument, in signature order (`"impulse"`,
/// `"sample_rate"`, `"start_db"`, `"end_db"`, `"scratch"`). [`Error::NoValue`] when the
/// impulse is zero, the curve does not reach `end_db`, fewer than two samples lie in the
/// range, the slope is not negative, or the time is not finite.
///
/// # Example
///
/// ```
/// let mut scratch = [0.0; 3];
/// let t = ricemath_acoustics::decay::decay_time_between(
///     &[4.0_f64, 2.0, 1.0],
///     1.0,
///     0.0,
///     -10.0,
///     &mut scratch,
/// )
/// .unwrap();
/// // Same impulse as EDT: the time is 6 / log10(21/5) seconds.
/// assert!((t - 9.626_966_436_126).abs() < 1e-9);
/// ```
pub fn decay_time_between<T: Float>(
    impulse: &[T],
    sample_rate: T,
    start_db: T,
    end_db: T,
    scratch: &mut [T],
) -> Result<T, Error> {
    check_slice("impulse", impulse)?;
    check_positive("sample_rate", sample_rate)?;
    if !start_db.is_finite() || start_db > T::ZERO {
        return Err(invalid("start_db", "must be finite and at most 0"));
    }
    if !end_db.is_finite() || end_db >= start_db {
        return Err(invalid("end_db", "must be finite and less than start_db"));
    }
    if scratch.len() < impulse.len() {
        return Err(invalid(
            "scratch",
            "must be at least as long as the impulse",
        ));
    }
    schroeder_decay(impulse, scratch)?;
    reverberation_time(scratch, impulse.len(), sample_rate, start_db, end_db)
}

/// `end_db <= level <= start_db` (a NaN level is outside the window).
fn in_window<T: Float>(level: T, start_db: T, end_db: T) -> bool {
    end_db <= level && level <= start_db
}

/// The last sample of the curve is above `end_db`, so the decay never reaches it.
fn stops_above_end<T: Float>(curve: &[T], n: usize, end_db: T) -> bool {
    curve
        .iter()
        .take(n)
        .next_back()
        .is_some_and(|&level| level > end_db)
}

/// Centred least-squares time. `curve` holds `EDC_i` in its first `n` slots.
fn reverberation_time<T: Float>(
    curve: &[T],
    n: usize,
    sample_rate: T,
    start_db: T,
    end_db: T,
) -> Result<T, Error> {
    if stops_above_end(curve, n, end_db) {
        return Err(Error::NoValue {
            reason: "the decay does not reach end_db",
        });
    }
    let mut sum_x = Kahan::default();
    let mut sum_level = Kahan::default();
    let mut count = T::ZERO;
    let mut x = T::ZERO;
    for &level in curve.iter().take(n) {
        if in_window(level, start_db, end_db) {
            sum_x.add(x);
            sum_level.add(level);
            count = count + T::ONE;
        }
        x = x + T::ONE;
    }
    if count < T::TWO {
        return Err(Error::NoValue {
            reason: "fewer than 2 points in the range",
        });
    }
    let x_mean = sum_x.sum / count;
    let level_mean = sum_level.sum / count;
    let mut cross = Kahan::default();
    let mut square = Kahan::default();
    x = T::ZERO;
    for &level in curve.iter().take(n) {
        if in_window(level, start_db, end_db) {
            let dx = x - x_mean;
            cross.add(dx * (level - level_mean));
            square.add(dx * dx);
        }
        x = x + T::ONE;
    }
    let slope = cross.sum / square.sum;
    // NaN is not a negative slope; `partial_cmp` rejects it together with zero and above.
    if slope.partial_cmp(&T::ZERO) != Some(core::cmp::Ordering::Less) {
        return Err(Error::NoValue {
            reason: "the slope is not negative",
        });
    }
    value(-T::from_f64(60.0) / (slope * sample_rate))
}
