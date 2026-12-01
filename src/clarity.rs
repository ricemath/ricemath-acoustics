//! Energy ratios of a room impulse response: the clarity (C50, C80), the definition (D50) and
//! the centre time.
//!
//! Status: planned. Row `CLARITY-DEFINITION-CENTRE-TIME` writes this module and its test file
//! `tests/clarity.rs`, and sets `status: implemented` in `spec/clarity.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn clarity<T: Float>(impulse: &[T], sample_rate: T, early_time: T) -> Result<T, Error>
//! pub fn definition<T: Float>(impulse: &[T], sample_rate: T, early_time: T) -> Result<T, Error>
//! pub fn centre_time<T: Float>(impulse: &[T], sample_rate: T) -> Result<T, Error>
//! ```
//!
//! The impulse response starts at the direct sound (sample 0 at time 0; the caller removes
//! the samples before it). Sample `i` is early when `i + 1/2 < early_time sample_rate` (so
//! `early_time = 0.08` at 48 kHz gives the 3840 samples 0 to 3839). With the early energy
//! `Ee` and the late energy `El`: clarity `C = 10 log10(Ee / El)` (C50: `early_time = 0.05`,
//! C80: `0.08`); definition `D = Ee / (Ee + El)` (a fraction, not per cent; D50: 0.05);
//! centre time `Ts = sum (i / sample_rate) h_i^2 / sum h_i^2` (seconds).
//!
//! Inputs, checked first in the order of the arguments: `impulse` (`crate::error::check_slice`);
//! `sample_rate` and `early_time` finite and greater than 0 (`check_positive`).
//! `Error::NoValue`: an impulse of zeros; `Ee = 0` or `El = 0` for the clarity; a result that
//! is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Every sum is a Kahan sum (`y = v - c; t = s + y;
//! c = (t - s) - y; s = t`) in sample order; the index `x` is a `T` counter that adds
//! `T::ONE` per sample:
//!
//! ```text
//! m = max |h_i|;  g_i = (h_i / m) (h_i / m);  b = early_time sample_rate
//! x + 1/2 < b: Ee += g_i, else El += g_i
//! C = 10 log10(Ee / El);   D = Ee / (Ee + El)
//! s0 = sum g_i;  s1 = sum x_i g_i;   Ts = s1 / (s0 sample_rate)
//! ```
