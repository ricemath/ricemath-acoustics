//! The Schroeder decay curve of a room impulse response, and the reverberation times from it:
//! the early decay time (EDT), T20, T30 and a decay time over any range.
//!
//! Status: planned. Row `SCHROEDER-DECAY-AND-REVERBERATION-TIMES` writes this module and its
//! test file `tests/decay.rs`, and sets `status: implemented` in `spec/decay.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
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
