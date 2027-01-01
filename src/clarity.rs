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

/// Tells you how clear a room sounds, as the ratio of early to late sound energy in dB. Use an
/// early time of 0.05 s for speech (C50) and 0.08 s for music (C80).
///
/// The clarity `C = 10 log10(Ee / El)` of an impulse response, in decibels.
///
/// # Usage
///
/// Use this for an early-to-late energy ratio in dB; use [`definition`] for an early fraction.
/// `impulse` must be nonempty and finite, with its first sample at the direct sound.
/// `sample_rate` in Hz and `early_time` in seconds must be finite and strictly positive.
/// Use `early_time = 0.05` for C50 or `0.08` for C80; do not supply milliseconds.
/// Sample `i` is early when `i + 1/2 < early_time * sample_rate`.
/// Scaling the whole impulse leaves the ratio unchanged; a split with no early or late
/// energy has no finite clarity. Remove samples before the direct sound first.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `impulse`, or nonfinite or nonpositive
/// `sample_rate` or `early_time`. [`Error::NoValue`] for an all-zero impulse, zero early
/// or late energy, or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::clarity;
/// // Equal arrivals at 0 and 0.1 s: equal early and late energy for C50.
/// let mut impulse = [0.0_f64; 101];
/// impulse[0] = 1.0;
/// impulse[100] = 1.0;
/// let c50 = clarity(&impulse, 1000.0, 0.05).unwrap();
/// assert_eq!(c50.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`definition`] gives the early part as a fraction. [`centre_time`] needs no early time. See
/// [architectural acoustics](https://en.wikipedia.org/wiki/Architectural_acoustics) and [impulse
/// response](https://en.wikipedia.org/wiki/Impulse_response).
///
/// # See also
///
/// - [`definition`]: early energy as a fraction of total energy.
/// - [`centre_time`]: mean arrival time weighted by energy.
///
/// Citation: `spec/clarity.yaml` (ISO 3382-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - Hak and others 2012, Table I, p. 909 (formula; read: direct).
/// - Goswami 2026, eq. 9 to 11 (formula; read: direct).
/// - Method: `docs/methods/clarity.md#clarity`.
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

/// Tells you what fraction of the sound energy of a room arrives early. Use an early time of 0.05 s
/// for D50.
///
/// The definition `D = Ee / (Ee + El)` of an impulse response, as a fraction in `[0, 1]`.
///
/// # Usage
///
/// Use this for the early fraction of total energy; use [`clarity`] for a dB ratio instead.
/// `impulse` must be nonempty and finite, starting at the direct sound.
/// `sample_rate` in Hz and `early_time` in seconds must be finite and strictly positive.
/// Use `early_time = 0.05` for D50; the result is in `[0, 1]`, not a percentage.
/// Sample `i` is early when `i + 1/2 < early_time * sample_rate`.
/// Scaling the whole impulse leaves the fraction unchanged. Unlike clarity, a split with
/// no early or no late energy is valid, provided the impulse is not all zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `impulse`, or nonfinite or nonpositive
/// `sample_rate` or `early_time`. [`Error::NoValue`] for an all-zero impulse or nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::definition;
/// // Equal arrivals at 0 and 0.1 s: half the energy arrives before 0.05 s.
/// let mut impulse = [0.0_f64; 101];
/// impulse[0] = 1.0;
/// impulse[100] = 1.0;
/// let d50 = definition(&impulse, 1000.0, 0.05).unwrap();
/// assert_eq!(d50.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`clarity`] gives the same split in dB. [`centre_time`] needs no early time. See [impulse
/// response](https://en.wikipedia.org/wiki/Impulse_response).
///
/// # See also
///
/// - [`clarity`]: early-to-late energy ratio in decibels.
/// - [`centre_time`]: energy-weighted arrival time without an early split.
///
/// Citation: `spec/clarity.yaml` (ISO 3382-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - Hak and others 2012, Table I, p. 909 (formula; read: direct).
/// - Goswami 2026, eq. 9 to 11 (formula; read: direct).
/// - Method: `docs/methods/clarity.md#definition`.
pub fn definition<T: Float>(impulse: &[T], sample_rate: T, early_time: T) -> Result<T, Error> {
    check_slice("impulse", impulse)?;
    check_positive("sample_rate", sample_rate)?;
    check_positive("early_time", early_time)?;
    let sums = energies(impulse, early_time * sample_rate)?;
    value(sums.early / (sums.early + sums.late))
}

/// Tells you the average arrival time of the sound energy of a room, in seconds. Use it when you do
/// not want to pick an early time.
///
/// The centre time `Ts = sum (i h_i^2) / (sample_rate * sum h_i^2)`, in seconds.
///
/// # Usage
///
/// Use this for the energy-weighted mean arrival time in seconds, without choosing an early split.
/// `impulse` must be nonempty and finite; `sample_rate` in Hz must be finite and strictly positive.
/// Index 0 must be the direct sound: remove preceding samples to avoid shifting the result.
/// Scaling the whole impulse leaves the time unchanged; an all-zero response has no centre time.
/// Use [`clarity`] or [`definition`] when you need energy before a chosen time instead.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `impulse`, or nonfinite or nonpositive
/// `sample_rate`. [`Error::NoValue`] for an all-zero impulse or nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::centre_time;
/// // Equal arrivals at 0 and 0.1 s have their energy centre at 0.05 s.
/// let mut impulse = [0.0_f64; 101];
/// impulse[0] = 1.0;
/// impulse[100] = 1.0;
/// let ts = centre_time(&impulse, 1000.0).unwrap();
/// assert!((ts - 0.05).abs() <= 16.0 * f64::EPSILON * 0.05);
/// ```
///
/// # How it fits
///
/// [`clarity`] and [`definition`] split the energy at a time that you choose. The inputs are the
/// same impulse response as for [`crate::decay::schroeder_decay`]. See [impulse
/// response](https://en.wikipedia.org/wiki/Impulse_response).
///
/// # See also
///
/// - [`clarity`]: early-to-late energy ratio for a chosen split.
/// - [`definition`]: early energy as a fraction of total energy.
///
/// Citation: `spec/clarity.yaml` (ISO 3382-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - Hak and others 2012, Table I, p. 909 (formula; read: direct).
/// - Masovic 2021, eq. 6.22 (formula; read: direct).
/// - Method: `docs/methods/clarity.md#centre_time`.
pub fn centre_time<T: Float>(impulse: &[T], sample_rate: T) -> Result<T, Error> {
    check_slice("impulse", impulse)?;
    check_positive("sample_rate", sample_rate)?;
    // The early split is not used. A limit of `sample_rate` is `early_time = 1`, which does
    // not change `s0` or `s1`.
    let sums = energies(impulse, sample_rate)?;
    value(sums.moment / (sums.energy * sample_rate))
}

#[rustfmt::skip]
#[path = "generated/clarity.rs"]
mod forms;
pub use forms::*;

use crate::uncertain::{
    Measured, Uncertain, UncertainError, add_independent, copy_values, independent_result,
};
/// [`centre_time`] for independent measured inputs.
///
/// # Usage
/// Pass an impulse response in measured amplitudes and a sample rate in Hz.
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
/// let r = ricemath_acoustics::clarity::centre_time_u(&[Measured::new(1.0_f64, 0.01).unwrap(); 2], Measured::new(1000.0, 1.0).unwrap(), &mut [0.0; 2]).unwrap();
/// assert!(r.std_dev() > 0.0);
/// ```
///
/// # See also
/// [`centre_time`] supplies the value and its units.
///
/// # References
///
/// Same as [`centre_time`]: see the references there.
pub fn centre_time_u<T: Float>(
    impulse: &[Measured<T>],
    sample_rate: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let values = copy_values(impulse, work, "impulse")?;
    let value = centre_time(values, sample_rate.value())?;
    let scale = values.iter().fold(0.0_f64, |a, v| a.max(v.to_f64().abs()));
    let sum = values
        .iter()
        .map(|v| {
            let q = v.to_f64() / scale;
            q * q
        })
        .sum::<f64>();
    let mut sd = 0.0;
    let mut index = 0.0;
    for input in impulse {
        let slope = (2.0 * (input.value().to_f64() / scale) / sum / scale)
            * (index / sample_rate.value().to_f64() - value.to_f64());
        add_independent(&mut sd, *input, "impulse", slope)?;
        index += 1.0;
    }
    add_independent(
        &mut sd,
        sample_rate,
        "sample_rate",
        -value.to_f64() / sample_rate.value().to_f64(),
    )?;
    independent_result(value, sd)
}
