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
//! Derivation of the poles (we derive them; a committee chose the curves). The design values are `fr = 1000` Hz,
//! `fL = 10^1.5` Hz, `fH = 10^3.9` Hz and `fA = 10^2.45` Hz (Owusu-Ansah 1976, pages 41, 45, 46; Hedegaard
//! 1997, page 16; read for the project on 2026-12-26). The C curve has half power (-3 dB) at the two corner
//! frequencies `fL` and `fH`; this fixes the two poles `f1` and `f4` as the roots of a quadratic in `f^2`.
//! The A curve adds a double pole pair at `fA`, giving `f2` and `f3`. The pole values 20.6, 107.7, 737.9
//! and 12194.2 Hz agree with Magrab (editor) 1976, NBS Technical Note 931, pages 102 and 105 (we use only
//! its pole values: its printed equation does not square the two double poles).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Evaluate in `f64` using the published poles, then
//! round the result once to the caller's type (D45). `k = 10 / ln(10)` and the private helper
//! `L(x) = 10 log10(1 + x^2)` without overflow:
//!
//! ```text
//! L(x) = k ln_1p(x x)                    when x <= 1
//! L(x) = 20 log10(x) + k ln_1p(y y),     y = 1 / x,   when x > 1
//! A(f) = (((2 - 2 L(f1 / f)) - L(f2 / f)) - L(f3 / f)) - 2 L(f / f4)
//! C(f) = (0.062 - 2 L(f1 / f)) - 2 L(f / f4)
//! ```
//!
//! The poles and normalization constants remain `f64` throughout evaluation.
//! The textbook form `20 log10` of the ratio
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
fn l_term(x: f64) -> f64 {
    let k = 10.0 / core::f64::consts::LN_10;
    if x <= 1.0 {
        k * Float::ln_1p(x * x)
    } else {
        let y = 1.0 / x;
        20.0 * Float::log10(x) + k * Float::ln_1p(y * y)
    }
}

/// Tells you the A-weighting correction in dB at one frequency. A is the common weighting for noise
/// at work and in the street.
///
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
/// # Usage
///
/// Use this to obtain the A correction to add to a level at one frequency.
/// Use [`c_weighting`] for C weighting or [`frequency_weighting`] to select A, C or Z.
/// `frequency` must be finite and greater than 0, in Hz, not radians per second.
/// The fixtures cover 1e-30 Hz to 1e30 Hz for both `f32` and `f64`.
/// A and C evaluate in `f64` with libm and round once to the result type (D45).
/// Do not assume exactly 0 dB at 1000 Hz: the normalization is rounded.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"frequency"` if `frequency` is zero, negative,
/// NaN or infinite. [`Error::NoValue`] if the computed result is not finite in `T`,
/// for example when a pole divided by an extremely small positive `f64` frequency overflows.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::a_weighting;
///
/// fn main() -> Result<(), ricemath_acoustics::Error> {
///     let a = a_weighting(1000.0_f64)?;
///     assert!((a - 0.000_344).abs() < 1e-6);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`frequency_weighting`] picks A, C or Z at run time. Add the correction to the level of a band,
/// then add the bands with [`crate::db::db_sum`]. [`c_weighting`] is the flatter curve. See
/// [A-weighting](https://en.wikipedia.org/wiki/A-weighting).
///
/// # See also
///
/// - [`c_weighting`]: the C correction at one frequency.
/// - [`frequency_weighting`]: select A, C or flat Z weighting.
///
/// Citation: `spec/weighting.yaml` (Owusu-Ansah 1976, pages 41, 45, 46; Hedegaard 1997, page 16; NBS Technical Note 931, pages 102 and 105; read for the project on 2026-12-26).
/// Float policy (D45): evaluates in `f64` and rounds once to `T` (published `f64` poles).
///
/// # References
///
/// - IEC , page 16 of hedegaard1997 (design values and poles); pages 41, 45 and 46 of owusu1976; pages 102 and 105 of magrab1976 (pole values only) (formula; read: via, via `hedegaard1997`).
/// - Method: `docs/methods/weighting.md#a_weighting`.
pub fn a_weighting<T: Float>(frequency: T) -> Result<T, Error> {
    check_positive("frequency", frequency)?;
    let frequency = frequency.to_f64();
    let l1 = l_term(F1 / frequency);
    let l2 = l_term(F2 / frequency);
    let l3 = l_term(F3 / frequency);
    let l4 = l_term(frequency / F4);
    value(T::from_f64((((2.0 - 2.0 * l1) - l2) - l3) - 2.0 * l4))
}

/// Tells you the C-weighting correction in dB at one frequency. C changes loud, low sounds less
/// than A does.
///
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
/// # Usage
///
/// Use this to obtain the C correction to add to a level at one frequency.
/// Use [`a_weighting`] for A weighting or [`frequency_weighting`] to select A, C or Z.
/// `frequency` must be finite and greater than 0, in Hz, not radians per second.
/// The fixtures cover 1e-30 Hz to 1e30 Hz for both `f32` and `f64`.
/// A and C evaluate in `f64` with libm and round once to the result type (D45).
/// Do not assume exactly 0 dB at 1000 Hz: the normalization is rounded.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"frequency"` if `frequency` is zero, negative,
/// NaN or infinite. [`Error::NoValue`] if the computed result is not finite in `T`,
/// for example when a pole divided by an extremely small positive `f64` frequency overflows.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::c_weighting;
///
/// fn main() -> Result<(), ricemath_acoustics::Error> {
///     let c = c_weighting(1000.0_f64)?;
///     assert!((c - 0.000_098).abs() < 1e-6);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`a_weighting`] is the common curve for noise. [`frequency_weighting`] picks the curve at run
/// time. See [weighting filter](https://en.wikipedia.org/wiki/Weighting_filter).
///
/// # See also
///
/// - [`a_weighting`]: the A correction at one frequency.
/// - [`frequency_weighting`]: select A, C or flat Z weighting.
///
/// Citation: `spec/weighting.yaml` (Owusu-Ansah 1976, pages 41, 45, 46; Hedegaard 1997, page 16; NBS Technical Note 931, pages 102 and 105; read for the project on 2026-12-26).
/// Float policy (D45): evaluates in `f64` and rounds once to `T` (published `f64` poles).
///
/// # References
///
/// - IEC , page 16 of hedegaard1997 (design values and poles); pages 41, 45 and 46 of owusu1976; pages 102 and 105 of magrab1976 (pole values only) (formula; read: via, via `hedegaard1997`).
/// - Method: `docs/methods/weighting.md#c_weighting`.
pub fn c_weighting<T: Float>(frequency: T) -> Result<T, Error> {
    check_positive("frequency", frequency)?;
    let frequency = frequency.to_f64();
    let l1 = l_term(F1 / frequency);
    let l4 = l_term(frequency / F4);
    value(T::from_f64((0.062 - 2.0 * l1) - 2.0 * l4))
}

/// Gives you the A, C or Z correction in dB at one frequency, and you choose the weighting when you
/// call it.
///
/// The frequency weighting that `weighting` names, in decibels, at `frequency` in hertz.
///
/// [`Weighting::A`] is [`a_weighting`], [`Weighting::C`] is [`c_weighting`], and
/// [`Weighting::Z`] is exactly 0. `frequency` is finite and greater than 0.
///
/// # Usage
///
/// Use this when the caller selects [`Weighting::A`], [`Weighting::C`] or [`Weighting::Z`].
/// Use [`a_weighting`] or [`c_weighting`] when the curve is fixed.
/// `frequency` must be finite and greater than 0 Hz, even for Z weighting.
/// Supply Hz, not radians per second; the result is a correction in dB to add to a level.
/// The fixtures cover 1e-30 Hz to 1e30 Hz for both `f32` and `f64`.
/// A and C evaluate in `f64` with libm and round once to the result type (D45).
/// A and C use rounded normalization; only Z is exactly 0 dB at every valid frequency.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"frequency"` if `frequency` is zero, negative,
/// NaN or infinite, including for Z. For A or C, [`Error::NoValue`] if the computed
/// result is not finite in `T`, for example when a pole divided by an extremely
/// small positive `f64` frequency overflows. Z cannot return `Error::NoValue`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::{frequency_weighting, Weighting};
///
/// fn main() -> Result<(), ricemath_acoustics::Error> {
///     let z = frequency_weighting(Weighting::Z, 1000.0_f64)?;
///     assert_eq!(z.to_bits(), 0.0_f64.to_bits());
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It calls [`a_weighting`] or [`c_weighting`], or returns 0 for Z. [`weighted_band_levels`]
/// applies it to a whole spectrum. See [weighting
/// filter](https://en.wikipedia.org/wiki/Weighting_filter).
///
/// # See also
///
/// - [`a_weighting`]: use the A curve directly.
/// - [`c_weighting`]: use the C curve directly.
///
/// Citation: `spec/weighting.yaml` (Owusu-Ansah 1976, pages 41, 45, 46; Hedegaard 1997, page 16; NBS Technical Note 931, pages 102 and 105; read for the project on 2026-12-26).
/// Float policy (D45): A and C: evaluates in `f64` and rounds once to `T` (published `f64`
/// poles); Z is exactly zero.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/weighting.md#frequency_weighting`.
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

/// Squared size of `d0 + d1 z + d2 z^2` on the unit circle, with `s = sin^2(pi f / fs)`.
fn quad_power(d: [f64; 3], s: f64) -> f64 {
    let (p, m) = (d[0] + d[1] + d[2], d[0] - d[1] + d[2]);
    p * p * (1.0 - s) + m * m * s - 16.0 * d[0] * d[2] * s * (1.0 - s)
}

/// Designs the sections in `f64`: poles `exp(-2 pi F / fs)`, zeros at `z = 1` for the low
/// sections and a three-point fitted numerator for the last section.
fn design_rows(a: bool, fs: f64) -> [[f64; 6]; 3] {
    let pole = |f: f64| libm::exp(-2.0 * core::f64::consts::PI * f / fs);
    let (p1, p2, p3, p4) = (pole(F1), pole(F2), pole(F3), pole(F4));
    let low = [1.0, -2.0, 1.0];
    let d1 = [1.0, -2.0 * p1, p1 * p1];
    let d2 = [1.0, -(p2 + p3), p2 * p3];
    let d4 = [1.0, -2.0 * p4, p4 * p4];
    let mut lows: [([f64; 3], [f64; 3]); 2] = [(low, d1), (low, d2)];
    let nlow = if a { 2 } else { 1 };
    if !a {
        lows[1] = (low, d1);
    }
    let m = fs.min(48000.0);
    let sq = |x: f64| x * x;
    let y = |f: f64| -> f64 {
        let s = sq(libm::sin(core::f64::consts::PI * f / fs));
        let h = |c: f64| f * f / (f * f + c * c);
        let mut c = sq(h(F1)) / sq(1.0 + sq(f / F4));
        if a {
            c *= h(F2) * h(F3);
        }
        let mut l = 1.0;
        for (num, den) in lows.iter().take(nlow) {
            l *= quad_power(*num, s) / quad_power(*den, s);
        }
        c / l * quad_power(d4, s)
    };
    let y0 = {
        let mut lim = sq(fs * fs * sq(1.0 - p1) / (4.0 * sq(core::f64::consts::PI) * F1 * F1));
        if a {
            lim *=
                sq(fs * fs * (1.0 - p2) * (1.0 - p3) / (4.0 * sq(core::f64::consts::PI) * F2 * F3));
        }
        lim * sq(sq(1.0 - p4))
    };
    let (fa, fb) = (0.32 * m, 0.45 * m);
    let sn = |f: f64| sq(libm::sin(core::f64::consts::PI * f / fs));
    let (sa, sb) = (sn(fa), sn(fb));
    let ra = (y(fa) - y0 * (1.0 - sa)) / sa;
    let rb = (y(fb) - y0 * (1.0 - sb)) / sb;
    let b2c = (ra - rb) / (4.0 * (sb - sa));
    let b1c = (ra - 4.0 * b2c * (1.0 - sa)).max(0.0);
    let w = f64::midpoint(libm::sqrt(y0), libm::sqrt(b1c));
    let b0 = f64::midpoint(w, libm::sqrt((w * w + b2c).max(0.0)));
    let b1 = (libm::sqrt(y0) - libm::sqrt(b1c)) / 2.0;
    let b2 = -b2c / (4.0 * b0);
    let row = |n: [f64; 3], d: [f64; 3]| [n[0], n[1], n[2], d[0], d[1], d[2]];
    let last = row([b0, b1, b2], d4);
    if a {
        [row(low, d1), row(low, d2), last]
    } else {
        [row(low, d1), last, last]
    }
}

/// Designs a digital A or C weighting filter as second-order sections. Use it to weight a sampled
/// signal in the time domain.
///
/// Apply frequency weighting to a fractional-octave spectrum and calculate its energy total.
///
/// The spectrum functions are `weighted_band_levels` and `weighted_total_level`.
///
/// Sections `[b0,b1,b2,1,a1,a2]` with matched poles `exp(-2 pi F / fs)`, double zeros at DC in
/// the low sections and a numerator of the last section fitted at 0, 0.32 m and 0.45 m, with
/// `m = min(fs, 48000)`. Z returns zero rows.
/// # Accuracy
///
/// The matched-pole design uses a three-point fitted last numerator and gain set at 1000 Hz.
///
/// From 10 Hz to the smaller of 20 kHz and 0.45 fs, the sampled maximum absolute
/// error against the A or C curve is shown below, rounded to 0.001 dB. These are
/// `f64` measurements from `tests/weighting_documentation.rs::measured_curve_error_table`
/// using 20001 logarithmically spaced frequencies per rate and curve.
///
/// | Sample rate (Hz) | A error (dB) | C error (dB) |
/// | --- | --- | --- |
/// | 8000 | 0.069 | 0.081 |
/// | 16000 | 0.130 | 0.131 |
/// | 22050 | 0.156 | 0.156 |
/// | 32000 | 0.181 | 0.181 |
/// | 44100 | 0.196 | 0.196 |
/// | 48000 | 0.199 | 0.199 |
/// | 96000 | <0.001 | <0.001 |
/// | 192000 | <0.001 | <0.001 |
///
/// Tests bound the error by 0.21 dB at the listed rates through 48000 Hz and by
/// 0.001 dB at 96000 and 192000 Hz. Between 0.45 fs and Nyquist, a separate sweep
/// of 1000 frequencies below Nyquist stays within 0.75 dB at the listed rates
/// of 32000 Hz and less. The filter is not claimed to meet a class of IEC 61672-1.
///
/// # Usage
/// Supply three rows (A) or two (C), rate >2000 Hz. Only returned prefix is written.
/// # Errors
/// `InvalidInput`: invalid `sample_rate` or short `sos`. Z accepts any positive finite rate.
/// `NoValue`: unrepresentable design.
/// # Examples
/// ```
/// use ricemath_acoustics::{weighting::weighting_filter, Weighting};
/// let mut sos = [[0.0_f64; 6]; 3];
/// assert_eq!(weighting_filter(Weighting::A, 48000.0, &mut sos).unwrap(), 3);
/// ```
///
/// # How it fits
///
/// Check the design with [`sos_response_db`] and apply it with [`sos_filter`]. [`a_weighting`]
/// gives the ideal curve that the design follows. See [weighting
/// filter](https://en.wikipedia.org/wiki/Weighting_filter).
///
/// # See also
/// [`sos_response_db`], [`sos_filter`].
///
/// Citation: `spec/weighting_filters.yaml` (pole values of the A and C curves; Magrab 1976, NBS Technical Note 931, pages 102 and 105; read for the project on 2026-12-26).
/// Float policy (D45): evaluates in `f64` and rounds once to `T` for each coefficient, after design and normalization through `libm`.
///
/// # References
///
/// - algorithm: the equation is in the method section.
/// - Method: `docs/methods/weighting.md#weighting_filter`.
/// - Gap: digital A and C filter design derived in this repository (matched poles, fitted last numerator, gain match at 1000 Hz); no external algorithm source used.
pub fn weighting_filter<T: Float>(
    weighting: Weighting,
    sample_rate: T,
    sos: &mut [[T; 6]],
) -> Result<usize, Error> {
    check_positive("sample_rate", sample_rate)?;
    let n = match weighting {
        Weighting::A => 3,
        Weighting::C => 2,
        Weighting::Z => return Ok(0),
    };
    if sample_rate <= T::from_f64(2000.0) {
        return Err(crate::error::invalid("sample_rate", "must exceed 2000 Hz"));
    }
    if sos.len() < n {
        return Err(crate::error::invalid("sos", "too short"));
    }
    let fs = sample_rate.to_f64();
    let mut rows64 = design_rows(weighting == Weighting::A, fs);
    let reference = 1000.0_f64;
    let head = rows64
        .get(..n)
        .ok_or_else(|| crate::error::invalid("sos", "too short"))?;
    // Generated nonfinite coefficients are arithmetic failure, not invalid caller SOS.
    for coefficient in head.iter().flatten() {
        value(*coefficient)?;
    }
    let db = frequency_weighting(weighting, reference)? - sos_response_db(head, reference, fs)?;
    let gain = value((db / 20.0).exp10())?;
    for b in &mut rows64[0][..3] {
        *b = value(*b * gain)?;
    }
    for (dest, src) in sos.iter_mut().zip(rows64.iter()).take(n) {
        for (d, s) in dest.iter_mut().zip(src) {
            *d = value(T::from_f64(*s))?;
        }
    }
    Ok(n)
}

/// Tells you the magnitude response in dB of a filter that is given as second-order sections, at
/// one frequency. Use it to check a filter design.
///
/// Magnitude response of a normalized SOS cascade in decibels.
/// # Usage
/// Frequency and sample rate are in Hz; an empty cascade gives 0 dB.
/// # Errors
/// `InvalidInput`: invalid `sos`, nonpositive/nonfinite `frequency` or `sample_rate`,
/// or frequency at/above Nyquist. `NoValue`: zero or nonfinite response.
/// # Examples
/// ```
/// use ricemath_acoustics::weighting::sos_response_db;
/// assert!(sos_response_db::<f64>(&[], 1000.0, 48000.0).unwrap().abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// It checks the rows of [`weighting_filter`] and of [`crate::bands::band_filter`]. [`sos_filter`]
/// applies the same rows to a signal. See [frequency
/// response](https://en.wikipedia.org/wiki/Frequency_response).
///
/// # See also
/// [`weighting_filter`], [`sos_filter`].
///
/// Citation: `spec/weighting_filters.yaml` (pole values of the A and C curves; Magrab 1976, NBS Technical Note 931, pages 102 and 105; read for the project on 2026-12-26).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/weighting.md#sos_response_db`.
pub fn sos_response_db<T: Float>(sos: &[[T; 6]], frequency: T, sample_rate: T) -> Result<T, Error> {
    for r in sos {
        for &v in r {
            crate::error::check_finite("sos", v)?;
        }
        if (r[3] - T::ONE).abs() > T::ZERO {
            return Err(crate::error::invalid("sos", "a0 must be 1"));
        }
    }
    check_positive("frequency", frequency)?;
    check_positive("sample_rate", sample_rate)?;
    if frequency >= sample_rate * T::HALF {
        return Err(crate::error::invalid("frequency", "must be below Nyquist"));
    }
    let w = T::TWO * T::PI * (frequency / sample_rate);
    let (c, s) = (w.cos(), w.sin());
    let norm = |b0: T, b1: T, b2: T| {
        let (re, im) = ((b0 + b2) * c + b1, (b0 - b2) * s);
        re * re + im * im
    };
    let mut db = T::ZERO;
    for r in sos {
        db = db + T::TEN * (norm(r[0], r[1], r[2]).log10() - norm(r[3], r[4], r[5]).log10());
    }
    value(db)
}

/// Filters a block of samples with second-order sections and keeps the filter state between calls.
/// Use it to process a signal in blocks.
///
/// Filters a block with transposed direct form II sections, retaining state across calls.
/// # Usage
/// Zero-initialize state; provide `input.len()` output slots. Extra slots stay; empty SOS copies input.
/// # Errors
/// `InvalidInput`: invalid `sos`, short/nonfinite `state`, nonfinite `input`, short `out`.
/// `NoValue`: overflow; earlier output and state may already have been written.
/// # Examples
/// ```
/// use ricemath_acoustics::weighting::sos_filter;
/// let mut out = [0.0_f32; 2];
/// sos_filter(&[], &mut [], &[1.0, -1.0], &mut out).unwrap();
/// ```
///
/// # How it fits
///
/// Get the rows from [`weighting_filter`] or [`crate::bands::band_filter`]. Check them with
/// [`sos_response_db`]. See [digital filter](https://en.wikipedia.org/wiki/Digital_filter).
///
/// # See also
/// [`weighting_filter`], [`sos_response_db`].
///
/// Citation: `spec/weighting_filters.yaml` (pole values of the A and C curves; Magrab 1976, NBS Technical Note 931, pages 102 and 105; read for the project on 2026-12-26).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/weighting.md#sos_filter`.
pub fn sos_filter<T: Float>(
    sos: &[[T; 6]],
    state: &mut [[T; 2]],
    input: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    for r in sos {
        for &v in r {
            crate::error::check_finite("sos", v)?;
        }
        if (r[3] - T::ONE).abs() > T::ZERO {
            return Err(crate::error::invalid("sos", "a0 must be 1"));
        }
    }
    let active = state.get(..sos.len());
    if active.is_none_or(|st| st.iter().flatten().any(|v| !v.is_finite())) {
        return Err(crate::error::invalid("state", "too short or nonfinite"));
    }
    input
        .iter()
        .try_for_each(|&v| crate::error::check_finite("input", v))?;
    if out.len() < input.len() {
        return Err(crate::error::invalid("out", "too short"));
    }
    for (&v, dest) in input.iter().zip(out) {
        let mut x = v;
        for (r, st) in sos.iter().zip(state.iter_mut()) {
            let y = value(r[0] * x + st[0])?;
            let s0 = value(r[1] * x - r[4] * y + st[1])?;
            let s1 = value(r[2] * x - r[5] * y)?;
            *st = [s0, s1];
            x = y;
        }
        *dest = x;
    }
    Ok(())
}

/// Adds the A, C or Z correction to each band level of an octave or fractional-octave spectrum. Use
/// it to weight a spectrum.
///
/// Add the selected frequency weighting to each fractional-octave band level.
///
/// `out` receives `band_levels[i] + frequency_weighting(weighting, exact_centre_frequency(...))`.
///
/// # Errors
/// Checks `fraction`, `band_levels`, then the length of `out`; unrepresentable centres or
/// results return `Error::NoValue`.
///
/// # Usage
///
/// Supply levels in ascending band-index order and provide an output slice with enough space.
///
/// # How it fits
///
/// Combine the weighted bands with [`weighted_total_level`]. The corrections come from
/// [`frequency_weighting`] at the centre of each band. See [weighting
/// filter](https://en.wikipedia.org/wiki/Weighting_filter).
///
/// # See also
///
/// Use [`weighted_total_level`] to combine the weighted bands into one level.
///
/// # Examples
/// ```
/// use ricemath_acoustics::{weighting::weighted_band_levels, Weighting};
/// let mut out = [0.0_f64; 1];
/// weighted_band_levels(Weighting::Z, 1, 0, &[42.0], &mut out).unwrap();
/// assert_eq!(out[0], 42.0);
/// ```
///
/// Citation: `spec/weighted_bands.yaml` (weighting on band levels; Bennett and Pearsons 1981, NASA CR-3406, pages 19 to 21; read for the project on 2026-12-26).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/weighting.md#weighted_band_levels`.
pub fn weighted_band_levels<T: Float>(
    weighting: Weighting,
    fraction: u32,
    first_index: i32,
    band_levels: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    if fraction == 0 {
        return Err(crate::error::invalid("fraction", "must be at least 1"));
    }
    crate::error::check_slice("band_levels", band_levels)?;
    if out.len() < band_levels.len() {
        return Err(crate::error::invalid(
            "out",
            "must be at least as long as band_levels",
        ));
    }
    for (i, level) in band_levels.iter().enumerate() {
        let slot = out.get_mut(i).ok_or_else(|| {
            crate::error::invalid("out", "must be at least as long as band_levels")
        })?;
        let offset = i32::try_from(i).map_err(|_| Error::NoValue {
            reason: "band index overflow",
        })?;
        let index = first_index.checked_add(offset).ok_or(Error::NoValue {
            reason: "band index overflow",
        })?;
        let frequency = crate::bands::exact_centre_frequency(fraction, index)?;
        *slot = value(*level + frequency_weighting(weighting, frequency)?)?;
    }
    Ok(())
}

/// Tells you the total level in dB of a weighted octave or fractional-octave spectrum. Use it to
/// get one number from a spectrum.
///
/// Energy sum of a frequency-weighted fractional-octave spectrum, in decibels.
///
/// Uses the maximum weighted band level as the reference in a two-pass sum.
///
/// # Errors
/// Checks `fraction` then `band_levels`; returns `Error::NoValue` for an unrepresentable
/// centre frequency or nonfinite result.
///
/// # Usage
///
/// Use this to combine a spectrum into one weighted level in decibels.
///
/// # How it fits
///
/// [`weighted_band_levels`] gives the weighted level of each band. The sum is the energy sum of
/// [`crate::db::db_sum`]. See [A-weighting](https://en.wikipedia.org/wiki/A-weighting).
///
/// # See also
///
/// Use [`weighted_band_levels`] when the weighted level of each band is needed.
///
/// # Examples
/// ```
/// use ricemath_acoustics::{weighting::weighted_total_level, Weighting};
/// let level = weighted_total_level(Weighting::Z, 1, 0, &[42.0_f64]).unwrap();
/// assert_eq!(level, 42.0);
/// ```
///
/// Citation: `spec/weighted_bands.yaml` (weighting on band levels; Bennett and Pearsons 1981, NASA CR-3406, pages 19 to 21; read for the project on 2026-12-26).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/weighting.md#weighted_total_level`.
pub fn weighted_total_level<T: Float>(
    weighting: Weighting,
    fraction: u32,
    first_index: i32,
    band_levels: &[T],
) -> Result<T, Error> {
    if fraction == 0 {
        return Err(crate::error::invalid("fraction", "must be at least 1"));
    }
    crate::error::check_slice("band_levels", band_levels)?;
    let mut maximum = T::NEG_INFINITY;
    for (i, level) in band_levels.iter().enumerate() {
        let offset = i32::try_from(i).map_err(|_| Error::NoValue {
            reason: "band index overflow",
        })?;
        let index = first_index.checked_add(offset).ok_or(Error::NoValue {
            reason: "band index overflow",
        })?;
        let frequency = crate::bands::exact_centre_frequency(fraction, index)?;
        maximum = maximum.max(*level + frequency_weighting(weighting, frequency)?);
    }
    let mut sum = T::ZERO;
    for (i, level) in band_levels.iter().enumerate() {
        let offset = i32::try_from(i).map_err(|_| Error::NoValue {
            reason: "band index overflow",
        })?;
        let index = first_index.checked_add(offset).ok_or(Error::NoValue {
            reason: "band index overflow",
        })?;
        let frequency = crate::bands::exact_centre_frequency(fraction, index)?;
        let value = *level + frequency_weighting(weighting, frequency)?;
        sum = sum + ((value - maximum) / T::TEN).exp10();
    }
    value(maximum + T::TEN * sum.log10())
}

// ---- Uncertain forms (`_u`, `_propagate`) ----

use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, finish, u_forms};

/// `x^2 / (1 + x^2)` without overflow: the weight of one pole in the slope of the curve.
fn pole_weight(x: f64) -> f64 {
    let xx = x * x;
    if x <= 1.0 {
        xx / (1.0 + xx)
    } else {
        1.0 / (1.0 + 1.0 / xx)
    }
}

const SLOPE_K: f64 = 2.0 * 10.0 / core::f64::consts::LN_10;
const FREQUENCY: Limit = Limit::new("frequency", Some(0.0), None);

fn a_weighting_core<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = a_weighting(values[0])?;
    let [f] = values.map(Float::to_f64);
    // The two forms of `l_term` are the same real function: no seam at the poles.
    let slope = (SLOPE_K / f)
        * (2.0 * pole_weight(F1 / f) + pole_weight(F2 / f) + pole_weight(F3 / f)
            - 2.0 * pole_weight(f / F4));
    finish(
        value,
        values,
        std_devs,
        correlation,
        [FREQUENCY],
        [slope],
        None,
    )
}

u_forms!(
    "weighting",
    a_weighting,
    a_weighting_u,
    a_weighting_propagate,
    a_weighting_core,
    1,
    [frequency],
    "The A weighting",
    "Measured::new(1000.0_f64, 10.0).unwrap()",
    "1000.0_f64",
    "[1000.0_f64]",
    "[10.0]"
);

fn c_weighting_core<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = c_weighting(values[0])?;
    let [f] = values.map(Float::to_f64);
    let slope = (SLOPE_K / f) * (2.0 * pole_weight(F1 / f) - 2.0 * pole_weight(f / F4));
    finish(
        value,
        values,
        std_devs,
        correlation,
        [FREQUENCY],
        [slope],
        None,
    )
}

u_forms!(
    "weighting",
    c_weighting,
    c_weighting_u,
    c_weighting_propagate,
    c_weighting_core,
    1,
    [frequency],
    "The C weighting",
    "Measured::new(1000.0_f64, 10.0).unwrap()",
    "1000.0_f64",
    "[1000.0_f64]",
    "[10.0]"
);

/// The weighting selected by `weighting`, in decibels, with the uncertainty of the frequency.
///
/// # Usage
///
/// The selection `weighting` stays plain. The value has the same bits as the result of
/// [`frequency_weighting`]. The Z weighting is 0 dB with standard deviation 0. A warning
/// `near_limit` names `frequency` when its value minus 2 standard deviations is not above 0.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`frequency_weighting`] fails.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::Weighting;
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::weighting::{frequency_weighting, frequency_weighting_u};
/// let f = Measured::new(1000.0_f64, 10.0).unwrap();
/// let r = frequency_weighting_u(Weighting::A, f).unwrap();
/// assert_eq!(r.value.to_bits(), frequency_weighting(Weighting::A, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`frequency_weighting`]: the plain function.
/// - [`frequency_weighting_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/weighting.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`frequency_weighting`]: see the references there.
pub fn frequency_weighting_u<T: Float>(
    weighting: Weighting,
    frequency: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    frequency_weighting_propagate(weighting, [frequency.value()], [frequency.std_dev()], None)
        .map(|p| p.output)
}

/// The selected weighting with the uncertainty of the frequency. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` hold the frequency. `correlation` is symmetric with a diagonal of 1 and
/// positive semidefinite; `None` means independent inputs. The gradient holds the partial
/// derivative of the frequency.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`frequency_weighting`] fails; [`UncertainError::BadStdDev`] for a
/// negative, infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix
/// that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::Weighting;
/// use ricemath_acoustics::weighting::frequency_weighting_propagate;
/// let p = frequency_weighting_propagate(Weighting::C, [1000.0_f64], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`frequency_weighting_u`]: one measured number for the frequency.
/// - [`frequency_weighting`]: the plain function.
///
/// Citation: `spec/weighting.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`frequency_weighting`]: see the references there.
pub fn frequency_weighting_propagate<T: Float>(
    weighting: Weighting,
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    match weighting {
        Weighting::A => a_weighting_core(values, std_devs, correlation),
        Weighting::C => c_weighting_core(values, std_devs, correlation),
        Weighting::Z => {
            let value = frequency_weighting(Weighting::Z, values[0])?;
            finish(
                value,
                values,
                std_devs,
                correlation,
                [FREQUENCY],
                [0.0],
                None,
            )
        }
    }
}

#[rustfmt::skip]
#[path = "generated/weighting.rs"]
mod forms;
pub use forms::*;
