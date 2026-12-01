//! Energy ratios of a room impulse response: the clarity (C50, C80), the definition (D50) and
//! the centre time.
//!
//! Row: `CLARITY-DEFINITION-CENTRE-TIME`. Spec: `spec/clarity.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of this module.
//!
//! The impulse response starts at the direct sound (sample 0 at time 0; the caller removes
//! the samples before it). Sample `i` is early when `i + 1/2 < early_time * sample_rate`
//! (so `early_time = 0.08` at 48 kHz gives the 3840 samples 0 to 3839). With the early energy
//! `Ee` and the late energy `El`: clarity `C = 10 log10(Ee / El)` (C50: `early_time = 0.05`,
//! C80: `0.08`); definition `D = Ee / (Ee + El)` (a fraction, not per cent; D50: 0.05);
//! centre time `Ts = sum (i / sample_rate) h_i^2 / sum h_i^2` (seconds).
//!
//! Inputs, checked first in the order of the arguments: `impulse` (`crate::error::check_slice`);
//! `sample_rate` and `early_time` finite and greater than 0 (`check_positive`).
//! [`Error::NoValue`]: an impulse of zeros; `Ee = 0` or `El = 0` for the clarity; a result that
//! is not finite.
//!
//! Method (the tolerance factors of the fixture rows were measured for this operation order).
//! Every sum is a Kahan sum (`y = v - c; t = s + y; c = (t - s) - y; s = t`) in sample order;
//! the index `x` is a `T` counter that adds `T::ONE` per sample:
//!
//! ```text
//! m = max |h_i|;  g_i = (h_i / m) * (h_i / m);  b = early_time * sample_rate
//! x + 1/2 < b: Ee += g_i, else El += g_i
//! C = 10 log10(Ee / El);   D = Ee / (Ee + El)
//! s0 = sum g_i;  s1 = sum x_i * g_i;   Ts = s1 / (s0 * sample_rate)
//! ```

use crate::error::{Error, check_positive, check_slice, value};
use crate::float::Float;

/// A Kahan accumulator. The compensation is not added back into the sum: the fixture bounds
/// were measured for the running sum alone.
struct Acc<T> {
    sum: T,
    compensation: T,
}

impl<T: Float> Acc<T> {
    fn new() -> Self {
        Self {
            sum: T::ZERO,
            compensation: T::ZERO,
        }
    }

    /// `y = v - c; t = s + y; c = (t - s) - y; s = t`.
    fn add(&mut self, term: T) {
        let y = term - self.compensation;
        let total = self.sum + y;
        self.compensation = (total - self.sum) - y;
        self.sum = total;
    }
}

/// The four sums of the method, for a limit `b` (`early_time * sample_rate`).
struct Energies<T> {
    early: T,
    late: T,
    energy: T,
    moment: T,
}

/// Scales by the largest `|h|` and sums in sample order. `limit` is `b`.
fn energies<T: Float>(impulse: &[T], limit: T) -> Result<Energies<T>, Error> {
    let peak = impulse
        .iter()
        .fold(T::ZERO, |peak, sample| peak.max(sample.abs()));
    if peak <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the impulse is zero",
        });
    }
    let mut early = Acc::new();
    let mut late = Acc::new();
    let mut energy = Acc::new();
    let mut moment = Acc::new();
    let mut index = T::ZERO;
    for sample in impulse {
        let scaled = *sample / peak;
        let g = scaled * scaled;
        if index + T::HALF < limit {
            early.add(g);
        } else {
            late.add(g);
        }
        energy.add(g);
        moment.add(index * g);
        index = index + T::ONE;
    }
    Ok(Energies {
        early: early.sum,
        late: late.sum,
        energy: energy.sum,
        moment: moment.sum,
    })
}

/// The clarity `C = 10 log10(Ee / El)` of an impulse response, in decibels.
///
/// `Ee` is the energy of the early samples and `El` the energy of the late samples. Sample
/// `i` is early when `i + 1/2 < early_time * sample_rate`. C50 is this function with
/// `early_time = 0.05` and C80 with `early_time = 0.08`. The impulse is scaled by its largest
/// absolute sample before the sums, so a gain on the whole impulse does not change `C`.
///
/// `impulse` is not empty and every sample is finite. `sample_rate` and `early_time` are
/// finite and greater than 0. The checks run in that order, and nothing is summed before they
/// pass.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"impulse"`, `"sample_rate"` or `"early_time"` when that argument
/// fails its check. [`Error::NoValue`] when the impulse is zero, when `Ee` is zero or `El` is
/// zero, or when the result is not finite.
///
/// # Example
///
/// ```
/// // Sample 0 is early and sample 1 is late. The energies are equal, so C is exactly 0 dB.
/// let c = ricemath_acoustics::clarity::clarity(&[1.0_f64, 1.0], 1.0, 1.0).unwrap();
/// assert_eq!(c, 0.0);
/// ```
pub fn clarity<T: Float>(impulse: &[T], sample_rate: T, early_time: T) -> Result<T, Error> {
    check_slice("impulse", impulse)?;
    check_positive("sample_rate", sample_rate)?;
    check_positive("early_time", early_time)?;
    let sums = energies(impulse, early_time * sample_rate)?;
    if sums.early <= T::ZERO || sums.late <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the early energy or the late energy is zero",
        });
    }
    value(T::TEN * (sums.early / sums.late).log10())
}

/// The definition `D = Ee / (Ee + El)` of an impulse response, as a fraction in `[0, 1]`.
///
/// D50 is this function with `early_time = 0.05`. The value is a fraction, not a percentage.
/// The early and late samples are the same split as [`clarity`], and the same scaling by the
/// largest absolute sample leaves `D` unchanged.
///
/// `impulse` is not empty and every sample is finite. `sample_rate` and `early_time` are
/// finite and greater than 0. The checks run in that order.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"impulse"`, `"sample_rate"` or `"early_time"` when that argument
/// fails its check. [`Error::NoValue`] when the impulse is zero or the result is not finite.
///
/// # Example
///
/// ```
/// // Equal early and late energy: the definition is exactly 1/2.
/// let d = ricemath_acoustics::clarity::definition(&[1.0_f64, 1.0], 1.0, 1.0).unwrap();
/// assert_eq!(d, 0.5);
/// ```
pub fn definition<T: Float>(impulse: &[T], sample_rate: T, early_time: T) -> Result<T, Error> {
    check_slice("impulse", impulse)?;
    check_positive("sample_rate", sample_rate)?;
    check_positive("early_time", early_time)?;
    let sums = energies(impulse, early_time * sample_rate)?;
    value(sums.early / (sums.early + sums.late))
}

/// The centre time `Ts = sum (i h_i^2) / (sample_rate * sum h_i^2)`, in seconds.
///
/// The index `i` starts at 0 for the direct sound. The sums are the Kahan sums `s1` and `s0`
/// of the module method, and `Ts = s1 / (s0 * sample_rate)`. A gain on the whole impulse does
/// not change `Ts`.
///
/// `impulse` is not empty and every sample is finite. `sample_rate` is finite and greater
/// than 0. The checks run in that order.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"impulse"` or `"sample_rate"` when that argument fails its check.
/// [`Error::NoValue`] when the impulse is zero or the result is not finite.
///
/// # Example
///
/// ```
/// // Equal samples at index 0 and 1, at 1 Hz: the centre of energy is exactly 0.5 s.
/// let ts = ricemath_acoustics::clarity::centre_time(&[1.0_f64, 1.0], 1.0).unwrap();
/// assert_eq!(ts, 0.5);
/// ```
pub fn centre_time<T: Float>(impulse: &[T], sample_rate: T) -> Result<T, Error> {
    check_slice("impulse", impulse)?;
    check_positive("sample_rate", sample_rate)?;
    // The early split is not used. A limit of `sample_rate` is `early_time = 1`, which does
    // not change `s0` or `s1`.
    let sums = energies(impulse, sample_rate)?;
    value(sums.moment / (sums.energy * sample_rate))
}
