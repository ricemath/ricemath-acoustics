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

/// Turns the impulse response of a room into its decay curve in dB. Use it to see how the sound
/// energy falls with time.
///
/// The Schroeder decay curve `EDC_i = 10 log10(sum_{j >= i} h_j^2 / sum_j h_j^2)`.
///
/// # Usage
///
/// Use to inspect the backward-integrated energy decay in dB; use [`decay_time`]
/// for a fitted reverberation time instead. `impulse` must be nonempty and finite,
/// with at least one nonzero sample; its amplitude unit cancels in normalization.
/// Remove samples before the direct sound first. `out` must be at least as long
/// as `impulse`; later slots are unchanged. The curve starts at 0 dB and does not
/// rise; a tail of zeros gives [`Float::NEG_INFINITY`], not a finite level.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `impulse`, or `out` shorter
/// than `impulse`. [`Error::NoValue`] if all impulse samples are zero.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::schroeder_decay;
/// let mut out = [0.0; 4];
/// schroeder_decay(&[1.0_f64, 0.5, 0.25, 0.0], &mut out).unwrap();
/// assert_eq!(out[0].to_bits(), 0.0_f64.to_bits());
/// assert_eq!(out[3], f64::NEG_INFINITY);
/// ```
///
/// # How it fits
///
/// [`decay_time`] and [`decay_time_between`] read a reverberation time from this curve. The method
/// is a backward sum of the squared samples (the Schroeder integration), see
/// [reverberation](https://en.wikipedia.org/wiki/Reverberation).
///
/// # See also
///
/// [`decay_time`] fits EDT, T20 or T30; [`decay_time_between`] fits custom dB bounds.
///
/// Citation: `spec/decay.yaml` (Schroeder 1965 and ISO 3382-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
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

/// Withdrawn: the fixed evaluation ranges are a choice of a standard; `decay_time_between`, where the caller gives the range, stays. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you the reverberation time of a room from its measured impulse response, in seconds.
/// Choose the early decay time, T20 or T30.
///
/// The reverberation time `-60 / slope` over one [`DecayRange`], in seconds.
///
/// # Usage
///
/// Use to estimate a reverberation time in seconds from an impulse response.
/// `impulse` must be nonempty and finite, starting at the direct sound; its
/// amplitude unit cancels. `sample_rate` must be finite and positive, in Hz.
/// `scratch` must be at least as long as `impulse` and receives the decay curve.
/// EDT uses 0 to -10 dB, T20 -5 to -25 dB, and T30 -5 to -35 dB; use
/// [`decay_time_between`] for other bounds. A short response may not reach the
/// range end. Do not pass seconds per sample as `sample_rate`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `impulse`, a nonfinite or
/// nonpositive `sample_rate`, or `scratch` shorter than `impulse`.
/// [`Error::NoValue`] for an all-zero impulse, a curve that does not reach the
/// range end, fewer than two samples in range, a nonnegative or undefined slope,
/// or a nonfinite time.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::{decay_time, DecayRange};
/// // A short illustrative response sampled at 48 kHz.
/// let mut scratch = [0.0; 3];
/// let t = decay_time(&[4.0_f64, 2.0, 1.0], 48_000.0, DecayRange::EarlyDecay, &mut scratch).unwrap();
/// // The first two integrated energies are 21 and 5.
/// let expected = 6.0 / ((21.0_f64 / 5.0).log10() * 48_000.0);
/// assert!((t - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// It uses the curve of [`schroeder_decay`]. Use [`decay_time_between`] for another range. Compare
/// the result with [`crate::room::sabine_reverberation_time`]. The fit is a [least-squares
/// line](https://en.wikipedia.org/wiki/Linear_regression); see
/// [reverberation](https://en.wikipedia.org/wiki/Reverberation).
///
/// # See also
///
/// [`decay_time_between`] accepts custom bounds; [`schroeder_decay`] returns the curve;
/// [`DecayRange::levels_db`] gives each standard range's endpoints.
///
/// Citation: `spec/decay.yaml` (Schroeder 1965 and ISO 3382-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn decay_time<T: Float>(
    impulse: &[T],
    sample_rate: T,
    range: DecayRange,
    scratch: &mut [T],
) -> Result<T, Error> {
    if true { return Err(Error::NoValue { reason: "withdrawn" }); } // TEMP-PROOF
    // Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
    let (start, end) = range.levels_db();
    decay_time_between(
        impulse,
        sample_rate,
        T::from_f64(start),
        T::from_f64(end),
        scratch,
    )
}

/// Tells you the reverberation time of a room from its impulse response, for a range of levels that
/// you choose. Use it when the standard ranges do not fit.
///
/// The reverberation time `-60 / slope` from `start_db` to `end_db`, in seconds.
///
/// # Usage
///
/// Use to estimate a reverberation time in seconds from an impulse response.
/// `impulse` must be nonempty and finite, starting at the direct sound; its
/// amplitude unit cancels. `sample_rate` must be finite and positive, in Hz.
/// `scratch` must be at least as long as `impulse` and receives the decay curve.
/// Use finite dB bounds `end_db < start_db <= 0`; use [`decay_time`] for EDT,
/// T20 or T30 instead. The fit needs two samples in range and must reach `end_db`.
/// Do not pass seconds per sample as `sample_rate`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `impulse`, a nonfinite or
/// nonpositive `sample_rate`, or `scratch` shorter than `impulse`. Also returned
/// for nonfinite `start_db` or `end_db`, `start_db > 0`, or `end_db >= start_db`.
/// [`Error::NoValue`] for an all-zero impulse, a curve that does not reach the
/// range end, fewer than two samples in range, a nonnegative or undefined slope,
/// or a nonfinite time.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::decay_time_between;
/// // A short illustrative response sampled at 48 kHz.
/// let mut scratch = [0.0; 3];
/// let t = decay_time_between(&[4.0_f64, 2.0, 1.0], 48_000.0, 0.0, -10.0, &mut scratch).unwrap();
/// // The first two integrated energies are 21 and 5.
/// let expected = 6.0 / ((21.0_f64 / 5.0).log10() * 48_000.0);
/// assert!((t - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// [`decay_time`] does the same for the standard ranges. The decay curve is the one of
/// [`schroeder_decay`]. The fit is a [least-squares
/// line](https://en.wikipedia.org/wiki/Linear_regression).
///
/// # See also
///
/// [`crate::decay_time`] selects a standard range; [`schroeder_decay`] returns the curve.
///
/// Citation: `spec/decay.yaml` (Schroeder 1965 and ISO 3382-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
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

#[cfg(test)]
mod tests {
    use super::reverberation_time;

    // Two levels near -2^52: `level + mean` rounds, `level - mean` is exact. The last level
    // equals `end_db`, so the decay reaches the end of the window.
    #[test]
    fn centred_slope_is_exact_and_end_level_is_reached() {
        let top = -(2.0_f64.powi(52));
        let curve = [top, top - 2.0];
        let t = reverberation_time(&curve, 2, 1.0, 0.0, top - 2.0).unwrap();
        // Slope is exactly -2 per sample, so the time is 60 / 2 = 30 s.
        assert_eq!(t.to_bits(), 30.0_f64.to_bits());
    }
}
