//! The A, C and Z frequency weightings of a sound level meter, in decibels, from the pole
//! frequencies of the weighting equations.
//!
//! Row: `FREQUENCY-WEIGHTING`. Spec: `spec/weighting.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of this module.
//!
//! Signatures (kept exactly; the spec file holds the formula, the input rules, the citations
//! and the routes):
//!
//! ```text
//! pub fn a_weighting<T: Float>(frequency: T) -> Result<T, Error>
//! pub fn c_weighting<T: Float>(frequency: T) -> Result<T, Error>
//! pub fn frequency_weighting<T: Float>(weighting: Weighting, frequency: T) -> Result<T, Error>
//! ```
//!
//! `Weighting` is `crate::Weighting` (`src/types.rs`); `Weighting::Z` gives 0 at every valid
//! frequency. Input: `frequency` (hertz) finite and greater than 0, else `Error::InvalidInput`
//! `"frequency"` (`crate::error::check_positive`).
//!
//! The pole frequencies follow from `fr = 1000`, `fL = 10^1.5`, `fH = 10^3.9`, `D = sqrt(1/2)`
//! and `fA = 10^2.45`: `b = (fr^2 + fL^2 fH^2 / fr^2 - D (fL^2 + fH^2)) / (1 - D)`,
//! `c = fL^2 fH^2`, `f1 = sqrt((-b - sqrt(b^2 - 4c)) / 2)`, `f4 = sqrt((-b + sqrt(b^2 - 4c)) / 2)`,
//! `f2 = (3 - sqrt 5) fA / 2`, `f3 = (3 + sqrt 5) fA / 2`. Use these `f64` constants (nearest
//! values, checked against mpmath in the seed session): `f1 = 20.598_997_057_568_145`,
//! `f2 = 107.652_648_643_046_28`, `f3 = 737.862_230_736_289_9`, `f4 = 12_194.217_147_998_01`.
//! The normalization constants are `A1000 = -2.000` dB and `C1000 = -0.062` dB (the values
//! that the weighting equations state, rounded to 0.001 dB; so the A weighting at 1000 Hz is
//! `0.000_344` dB, not exactly 0).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::TEN / T::LN_10` and the private helper
//! `L(x) = 10 log10(1 + x^2)` without overflow:
//!
//! ```text
//! L(x) = k ln_1p(x x)                    when x <= 1
//! L(x) = 20 log10(x) + k ln_1p(y y),     y = 1 / x,   when x > 1
//! A(f) = (((2 - 2 L(f1 / f)) - L(f2 / f)) - L(f3 / f)) - 2 L(f / f4)
//! C(f) = (0.062 - 2 L(f1 / f)) - 2 L(f / f4)
//! ```
//!
//! (`f1 .. f4`, 2 and 0.062 through `T::from_f64`.) The textbook form `20 log10` of the ratio
//! of polynomials overflows for a large frequency and loses accuracy near 1000 Hz in `f32`.

use crate::Weighting;
use crate::error::{Error, check_positive, value};
use crate::float::Float;

/// Pole `f1` in hertz: the `f64` value nearest to the exact pole.
const F1: f64 = 20.598_997_057_568_145;
/// Pole `f2` in hertz: the `f64` value nearest to the exact pole.
const F2: f64 = 107.652_648_643_046_28;
/// Pole `f3` in hertz: the `f64` value nearest to the exact pole.
const F3: f64 = 737.862_230_736_289_9;
/// Pole `f4` in hertz: the `f64` value nearest to the exact pole.
const F4: f64 = 12_194.217_147_998_01;

// `L(x) = 10 log10(1 + x^2)` without overflow. Keep this branch and this order: the fixture
// tolerances were measured for it (`tools/oracle/mirror.py`).
fn l_term<T: Float>(x: T) -> T {
    let k = T::TEN / T::LN_10;
    if x <= T::ONE {
        k * (x * x).ln_1p()
    } else {
        let y = T::ONE / x;
        T::from_f64(20.0) * x.log10() + k * (y * y).ln_1p()
    }
}

/// The A frequency weighting in decibels at `frequency` in hertz.
///
/// ```text
/// A(f) = (((2.000 - 2 L(f1 / f)) - L(f2 / f)) - L(f3 / f)) - 2 L(f / f4)
/// L(x) = 10 log10(1 + x^2)
/// ```
///
/// The poles are `f1 = 20.598997057568145`, `f2 = 107.65264864304628`,
/// `f3 = 737.8622307362899` and `f4 = 12194.21714799801` hertz. The constant `2.000` is the
/// negation of the stated normalization `A1000 = -2.000` dB, so the value at 1000 Hz is
/// `0.000_344` dB. `frequency` is finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"frequency"` when the frequency is not finite and greater than 0.
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// let a = ricemath_acoustics::weighting::a_weighting(1000.0_f64).unwrap();
/// assert!((a - 0.000_344).abs() < 1e-6);
/// ```
pub fn a_weighting<T: Float>(frequency: T) -> Result<T, Error> {
    check_positive("frequency", frequency)?;
    let two = T::from_f64(2.0);
    let l1 = l_term(T::from_f64(F1) / frequency);
    let l2 = l_term(T::from_f64(F2) / frequency);
    let l3 = l_term(T::from_f64(F3) / frequency);
    let l4 = l_term(frequency / T::from_f64(F4));
    value((((two - two * l1) - l2) - l3) - two * l4)
}

/// The C frequency weighting in decibels at `frequency` in hertz.
///
/// ```text
/// C(f) = (0.062 - 2 L(f1 / f)) - 2 L(f / f4)
/// L(x) = 10 log10(1 + x^2)
/// ```
///
/// The poles `f1` and `f4` are the same as for [`a_weighting`]. The constant `0.062` is the
/// negation of the stated normalization `C1000 = -0.062` dB, so the value at 1000 Hz is
/// `0.000_098` dB. `frequency` is finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"frequency"` when the frequency is not finite and greater than 0.
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// let c = ricemath_acoustics::weighting::c_weighting(1000.0_f64).unwrap();
/// assert!((c - 0.000_098).abs() < 1e-6);
/// ```
pub fn c_weighting<T: Float>(frequency: T) -> Result<T, Error> {
    check_positive("frequency", frequency)?;
    let two = T::from_f64(2.0);
    let l1 = l_term(T::from_f64(F1) / frequency);
    let l4 = l_term(frequency / T::from_f64(F4));
    value((T::from_f64(0.062) - two * l1) - two * l4)
}

/// The frequency weighting that `weighting` names, in decibels, at `frequency` in hertz.
///
/// [`Weighting::A`] is [`a_weighting`], [`Weighting::C`] is [`c_weighting`], and
/// [`Weighting::Z`] is exactly 0. `frequency` is finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"frequency"` when the frequency is not finite and greater than 0.
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Example
///
/// ```
/// let z = ricemath_acoustics::weighting::frequency_weighting(
///     ricemath_acoustics::Weighting::Z,
///     1000.0_f64,
/// )
/// .unwrap();
/// assert_eq!(z.to_bits(), 0.0_f64.to_bits());
/// ```
pub fn frequency_weighting<T: Float>(weighting: Weighting, frequency: T) -> Result<T, Error> {
    match weighting {
        Weighting::A => a_weighting(frequency),
        Weighting::C => c_weighting(frequency),
        Weighting::Z => {
            check_positive("frequency", frequency)?;
            Ok(T::ZERO)
        }
    }
}
