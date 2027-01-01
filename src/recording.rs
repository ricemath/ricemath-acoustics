//! Band levels of a recording: from pressure samples and a sample rate to the equivalent level of
//! each octave or 1/b-octave band, the total A, C and Z levels, and level against time.
//!
//! The specification is in `spec/recording.yaml` and the tests are in `tests/recording.rs`.
//!
//! ```text
//! pub fn highest_band_index<T: Float>(fraction: u32, sample_rate: T) -> Result<i32, Error>
//! pub fn calibration_factor<T: Float>(samples: &[T], known_rms: T) -> Result<T, Error>
//! pub fn calibration_level_u<T: Float>(calibration: T, calibration_u: T) -> Result<T, Error>
//! pub fn band_bank_design<T: Float>(fraction: u32, first_index: i32, order: u32, sample_rate: T, sos: &mut [[T; 6]]) -> Result<usize, Error>
//! pub fn band_bank_accumulate<T: Float>(order: u32, sos: &[[T; 6]], state: &mut [[T; 2]], samples: &[T], calibration: T, energy: &mut [T]) -> Result<(), Error>
//! pub fn band_bank_levels<T: Float>(energy: &[T], count: usize, reference: T, out: &mut [T]) -> Result<(), Error>
//! pub fn recording_band_levels<T: Float>(fraction: u32, first_index: i32, order: u32, samples: &[T], setup: Setup<T>, sos: &mut [[T; 6]], state: &mut [[T; 2]], out: &mut [T]) -> Result<(), Error>
//! pub fn weighted_energy_accumulate<T: Float>(sos: &[[T; 6]], state: &mut [[T; 2]], samples: &[T], calibration: T, energy: &mut T) -> Result<(), Error>
//! pub fn recording_total_level<T: Float>(weighting: Weighting, samples: &[T], setup: Setup<T>, sos: &mut [[T; 6]], state: &mut [[T; 2]]) -> Result<T, Error>
//! pub fn recording_level_series<T: Float>(weighting: Weighting, samples: &[T], setup: Setup<T>, time_constant: T, sos: &mut [[T; 6]], state: &mut [[T; 2]], out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! Method (derived from the definitions): a band level is `10 log10(mean(y^2) / pref^2)` where
//! `y` is the calibrated recording (`c p`, in pascal) filtered by the band's Butterworth
//! band-pass of [`crate::bands::band_filter`]. A total level uses the filter of
//! [`crate::weighting::weighting_filter`] (none for Z). The level against time is
//! `10 log10(m_n / pref^2)` with `m_n` the exponentially weighted mean square of
//! [`crate::levels::exponential_mean_squares`] (state 0 before the first sample).
//! Energy sums add the squares in sample order, so the parts of a recording in any split give
//! the same bits as one call.
//!
//! Units: samples times `calibration` are in pascal; `reference` is in pascal (20e-6 usual);
//! `sample_rate` in hertz; `time_constant` in seconds; levels in decibels.
use crate::Weighting;
use crate::bands::{band_edges, band_filter};
use crate::error::{Error, check_finite, check_positive, check_slice, invalid, value};
use crate::float::Float;
use crate::weighting::{sos_filter, weighting_filter};

/// The three numbers that describe how a recording was made and how a level is read.
///
/// `sample_rate` in hertz, `calibration` the factor from samples to pascal (see
/// [`calibration_factor`]; 1 when the samples are in pascal) and `reference` the reference
/// pressure in pascal (20e-6 usual). Each must be finite and positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup<T> {
    /// Sample rate in hertz.
    pub sample_rate: T,
    /// Factor from samples to pascal.
    pub calibration: T,
    /// Reference pressure in pascal.
    pub reference: T,
}

/// A count as a float, exact up to 2^53 for `f64`.
fn count_of<T: Float>(n: usize) -> T {
    let n = u64::try_from(n).unwrap_or(u64::MAX);
    let hi = u32::try_from(n >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(n & 0xffff_ffff).unwrap_or(u32::MAX);
    T::from_u32(hi) * T::from_f64(4_294_967_296.0) + T::from_u32(lo)
}

/// The highest band index of the 1/`fraction`-octave bands that `sample_rate` can give.
///
/// Tells you which bands a recording cannot give: band index `i` is available when its upper edge
/// is below half the sample rate, so every index above the result is not available.
///
/// # Usage
/// Call it first; pass it as the last index of a bank. Bands below the first index you choose are
/// your choice (index 0 is 1000 Hz).
///
/// # Errors
/// `InvalidInput`: `fraction` is 0 or `sample_rate` is not finite and positive.
/// `NoValue`: no band is available (the sample rate is too low).
///
/// # See also
/// [`recording_band_levels`], [`band_bank_design`], [`crate::bands::band_edges`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::highest_band_index;
/// // Octave bands at 48 kHz: the 16 kHz band (index 4) has its upper edge below 24 kHz.
/// assert_eq!(highest_band_index(1, 48000.0_f64).unwrap(), 4);
/// ```
///
/// Citation: `spec/recording.yaml` (band edges from the definition; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/recording.md#highest_band_index`.
pub fn highest_band_index<T: Float>(fraction: u32, sample_rate: T) -> Result<i32, Error> {
    if fraction == 0 {
        return Err(invalid("fraction", "must be at least 1"));
    }
    check_positive("sample_rate", sample_rate)?;
    let nyquist = sample_rate * T::HALF;
    // Start from the band that holds the Nyquist frequency, then step down.
    let mut i = crate::bands::band_index(fraction, nyquist)?;
    loop {
        if band_edges::<T>(fraction, i)?.upper < nyquist {
            return Ok(i);
        }
        i = i.checked_sub(1).ok_or(Error::NoValue {
            reason: "no band below the Nyquist frequency",
        })?;
        if i < -200 {
            return Err(Error::NoValue {
                reason: "no band below the Nyquist frequency",
            });
        }
    }
}

/// The factor `c` from samples to pascal, from a recording of a calibrator of known rms pressure.
///
/// `c = known_rms / rms(samples)`; the samples are scaled by their largest magnitude before the
/// squares are added.
///
/// # Usage
/// Record the calibrator, pass those samples and its rms pressure in pascal (a 94 dB re 20 µPa
/// calibrator gives about 1.0 Pa). Pass `c` as `calibration` to the other functions.
///
/// # Errors
/// `InvalidInput`: empty or nonfinite `samples`, `known_rms` not finite and positive.
/// `NoValue`: all samples are zero, or the factor is not finite.
///
/// # See also
/// [`calibration_level_u`], [`recording_total_level`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::calibration_factor;
/// let c = calibration_factor(&[0.5_f64, -0.5, 0.5, -0.5], 1.0).unwrap();
/// assert!((c - 2.0).abs() < 1e-15);
/// ```
///
/// Citation: `spec/recording.yaml` (definition of rms; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/recording.md#calibration_factor`.
pub fn calibration_factor<T: Float>(samples: &[T], known_rms: T) -> Result<T, Error> {
    check_slice("samples", samples)?;
    check_positive("known_rms", known_rms)?;
    let m = samples.iter().fold(T::ZERO, |a, &s| a.max(s.abs()));
    if m == T::ZERO {
        return Err(Error::NoValue {
            reason: "all samples are zero",
        });
    }
    let mut sum = T::ZERO;
    for &s in samples {
        let r = s / m;
        sum = sum + r * r;
    }
    let n = count_of::<T>(samples.len());
    value(known_rms / (m * (sum / n).sqrt()))
}

/// The standard uncertainty in dB of every level of a recording that comes from the calibration
/// factor: `u_L = (20 / ln 10) u_c / c` (first order; a level goes with `20 log10 c`).
///
/// # Usage
/// Add it in quadrature to other uncertainties of a level that uses `calibration`.
///
/// # Errors
/// `InvalidInput`: `calibration` not finite and positive, or `calibration_u` not finite and
/// at least 0.
///
/// # See also
/// [`calibration_factor`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::calibration_level_u;
/// let u = calibration_level_u(1.0_f64, 0.01).unwrap();
/// assert!((u - 0.0868589).abs() < 1e-6);
/// ```
///
/// Citation: `spec/recording.yaml` (first-order propagation; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/recording.md#calibration_level_u`.
pub fn calibration_level_u<T: Float>(calibration: T, calibration_u: T) -> Result<T, Error> {
    check_positive("calibration", calibration)?;
    crate::error::check_non_negative("calibration_u", calibration_u)?;
    value(T::from_f64(20.0) / T::LN_10 * (calibration_u / calibration))
}

/// Designs the band-pass sections of consecutive bands, `order` sections for each band.
///
/// Band `k` has index `first_index + k`; the sections of band `k` are
/// `sos[k * order .. (k + 1) * order]`. Returns the number of bands that fit in `sos`.
///
/// # Usage
/// `sos` and the `state` of the other functions hold `bands * order` entries. Use
/// [`highest_band_index`] to get the last band that the sample rate gives.
///
/// # Errors
/// `InvalidInput`: `order` outside 1 to 4, `sos` shorter than `order` entries, a band above
/// the Nyquist limit (named `sample_rate`), or an invalid `fraction` or `sample_rate`.
///
/// # See also
/// [`band_bank_accumulate`], [`highest_band_index`], [`crate::bands::band_filter`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::band_bank_design;
/// let mut sos = [[0.0_f64; 6]; 6];
/// assert_eq!(band_bank_design(1, 0, 3, 48000.0, &mut sos).unwrap(), 2);
/// ```
///
/// Citation: `spec/recording.yaml` (uses `spec/band_filters.yaml`; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - algorithm: the equation is in the method section.
/// - Method: `docs/methods/recording.md#band_bank_design`.
/// - Gap: depends on `band_filter`, which has no source read.
pub fn band_bank_design<T: Float>(
    fraction: u32,
    first_index: i32,
    order: u32,
    sample_rate: T,
    sos: &mut [[T; 6]],
) -> Result<usize, Error> {
    let n = usize::try_from(order).map_err(|_| invalid("order", "must be 1 to 4"))?;
    if !(1..=4).contains(&n) {
        return Err(invalid("order", "must be 1 to 4"));
    }
    if sos.len() < n {
        return Err(invalid("sos", "must hold order sections"));
    }
    let bands = sos.len() / n;
    for (k, rows) in sos.chunks_exact_mut(n).enumerate() {
        let offset = i32::try_from(k).map_err(|_| Error::NoValue {
            reason: "band index overflow",
        })?;
        let index = first_index.checked_add(offset).ok_or(Error::NoValue {
            reason: "band index overflow",
        })?;
        band_filter(fraction, index, order, sample_rate, rows)?;
    }
    Ok(bands)
}

/// Adds the squares of the filtered, calibrated samples of every band to `energy`.
///
/// For band `k`: `energy[k] += sum((c y_n)^2)` in sample order, with `y` the output of the
/// sections `sos[k * order ..]`. `state` holds 2 numbers per section and is kept between calls.
///
/// # Usage
/// The stream form: call it for each part of a recording with the same `sos`, `state` and
/// `energy` (state and energy start at 0), count the samples, then call [`band_bank_levels`].
/// Any split into parts gives the same bits as one call.
///
/// # Errors
/// `InvalidInput`: `order` outside 1 to 4, `sos` not a multiple of `order`, `state` or `energy`
/// too short, nonfinite `samples`, `calibration` not finite and positive.
/// `NoValue`: a value overflows; `state` and `energy` may be partly written.
///
/// # See also
/// [`band_bank_design`], [`band_bank_levels`], [`weighted_energy_accumulate`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::{band_bank_accumulate, band_bank_design};
/// let mut sos = [[0.0_f64; 6]; 2];
/// band_bank_design(1, 0, 2, 48000.0, &mut sos).unwrap();
/// let (mut state, mut energy) = ([[0.0_f64; 2]; 2], [0.0_f64; 1]);
/// band_bank_accumulate(2, &sos, &mut state, &[0.0, 1.0, 0.0], 1.0, &mut energy).unwrap();
/// assert!(energy[0] > 0.0);
/// ```
///
/// Citation: `spec/recording.yaml` (definition of the band level; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/recording.md#band_bank_accumulate`.
pub fn band_bank_accumulate<T: Float>(
    order: u32,
    sos: &[[T; 6]],
    state: &mut [[T; 2]],
    samples: &[T],
    calibration: T,
    energy: &mut [T],
) -> Result<(), Error> {
    let n = usize::try_from(order).map_err(|_| invalid("order", "must be 1 to 4"))?;
    if !(1..=4).contains(&n) {
        return Err(invalid("order", "must be 1 to 4"));
    }
    if sos.len() % n != 0 {
        return Err(invalid("sos", "must hold a multiple of order sections"));
    }
    let bands = sos.len() / n;
    if state.len() < sos.len() {
        return Err(invalid("state", "must hold one entry for each section"));
    }
    if energy.len() < bands {
        return Err(invalid("energy", "must hold one value for each band"));
    }
    check_positive("calibration", calibration)?;
    for (rows, (st, e)) in sos
        .chunks_exact(n)
        .zip(state.chunks_exact_mut(n).zip(energy.iter_mut()))
    {
        weighted_energy_accumulate(rows, st, samples, calibration, e)?;
    }
    Ok(())
}

/// Turns the energies of a bank into band levels in dB: `10 log10(energy / count / pref^2)`.
///
/// # Usage
/// `count` is the total number of samples that went through [`band_bank_accumulate`].
/// Writes `energy.len()` levels to `out`.
///
/// # Errors
/// `InvalidInput`: empty `energy`, `count` 0, `reference` not finite and positive, `out` too
/// short. `NoValue`: a band has no energy (level of zero) or a result is not finite.
///
/// # See also
/// [`band_bank_accumulate`], [`recording_band_levels`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::band_bank_levels;
/// let mut out = [0.0_f64; 1];
/// band_bank_levels(&[4.0], 4, 1.0, &mut out).unwrap();
/// assert_eq!(out[0], 0.0);
/// ```
///
/// Citation: `spec/recording.yaml` (definition of the level; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/recording.md#band_bank_levels`.
pub fn band_bank_levels<T: Float>(
    energy: &[T],
    count: usize,
    reference: T,
    out: &mut [T],
) -> Result<(), Error> {
    check_slice("energy", energy)?;
    if count == 0 {
        return Err(invalid("count", "must be at least 1"));
    }
    check_positive("reference", reference)?;
    if out.len() < energy.len() {
        return Err(invalid("out", "must not be shorter than energy"));
    }
    let n = count_of::<T>(count);
    for (slot, &e) in out.iter_mut().zip(energy) {
        if e <= T::ZERO {
            return Err(Error::NoValue {
                reason: "a band has no energy",
            });
        }
        let q = (e / n) / (reference * reference);
        *slot = value(T::TEN * q.log10())?;
    }
    Ok(())
}

/// The equivalent level of each octave or 1/b-octave band of a recording, in one call.
///
/// Band `k` has index `first_index + k`; `out.len()` bands are computed (all of `out`).
/// `reference` is in pascal. See [`highest_band_index`] for the last band the rate gives.
///
/// # Usage
/// The plain call: `calibration` 1 when the samples are in pascal, `order` 3 or 4.
/// `sos` and `state` hold `out.len() * order` entries; `out` holds the energies while the
/// function runs. Use the stream functions for a recording in parts.
///
/// # Errors
/// `InvalidInput`: the first invalid argument by name (`fraction`, `order`, `samples`,
/// `sample_rate` also when a band is above the Nyquist limit, `calibration`, `reference`, `sos`,
/// `state`, `out`). `NoValue`: a band has no energy or a value overflows; `out` may be written.
///
/// # See also
/// [`recording_total_level`], [`recording_level_series`], [`band_bank_accumulate`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::{Setup, recording_band_levels};
/// let fs = 48000.0_f64;
/// let x: Vec<f64> = (0..48000)
///     .map(|n| (2.0 * core::f64::consts::PI * 1000.0 * n as f64 / fs).sin())
///     .collect();
/// let (mut sos, mut state, mut out) = ([[0.0; 6]; 3], [[0.0; 2]; 3], [0.0; 1]);
/// let setup = Setup { sample_rate: fs, calibration: 1.0, reference: 1.0 };
/// recording_band_levels(1, 0, 3, &x, setup, &mut sos, &mut state, &mut out).unwrap();
/// assert!((out[0] + 3.0103).abs() < 0.01); // unit sine: rms^2 = 1/2
/// ```
///
/// Citation: `spec/recording.yaml` (definition of the band level; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - algorithm: the equation is in the method section.
/// - Method: `docs/methods/recording.md#recording_band_levels`.
/// - Gap: depends on `band_filter`, which has no source read.
pub fn recording_band_levels<T: Float>(
    fraction: u32,
    first_index: i32,
    order: u32,
    samples: &[T],
    setup: Setup<T>,
    sos: &mut [[T; 6]],
    state: &mut [[T; 2]],
    out: &mut [T],
) -> Result<(), Error> {
    let Setup {
        sample_rate,
        calibration,
        reference,
    } = setup;
    check_slice("samples", samples)?;
    check_positive("calibration", calibration)?;
    check_positive("reference", reference)?;
    let n = usize::try_from(order).map_err(|_| invalid("order", "must be 1 to 4"))?;
    if !(1..=4).contains(&n) {
        return Err(invalid("order", "must be 1 to 4"));
    }
    let need = out
        .len()
        .checked_mul(n)
        .ok_or_else(|| invalid("out", "too long"))?;
    if out.is_empty() {
        return Err(invalid("out", "must hold at least one band"));
    }
    let sos = sos
        .get_mut(..need)
        .ok_or_else(|| invalid("sos", "must hold out.len() * order"))?;
    let state = state
        .get_mut(..need)
        .ok_or_else(|| invalid("state", "must hold out.len() * order"))?;
    band_bank_design(fraction, first_index, order, sample_rate, sos)?;
    for s in state.iter_mut() {
        *s = [T::ZERO; 2];
    }
    for e in out.iter_mut() {
        *e = T::ZERO;
    }
    band_bank_accumulate(order, sos, state, samples, calibration, out)?;
    let energy_len = out.len();
    for e in out.iter_mut().take(energy_len) {
        // Keep the energy in place: convert below, one band at a time.
        *e = *e / count_of::<T>(samples.len());
    }
    for e in out.iter_mut() {
        if *e <= T::ZERO {
            return Err(Error::NoValue {
                reason: "a band has no energy",
            });
        }
        *e = value(T::TEN * (*e / (reference * reference)).log10())?;
    }
    Ok(())
}

/// Adds the squares of a filtered, calibrated recording to one energy: the stream step of a
/// weighted total level. `sos` may be empty (Z weighting).
///
/// `energy += sum((c y_n)^2)` in sample order; `y` is the output of the sections `sos`.
///
/// # Usage
/// Zero `state` (2 numbers per section) and `energy` first; call for each part; then
/// `10 log10(energy / count / pref^2)`. Any split gives the same bits as one call.
///
/// # Errors
/// `InvalidInput`: `state` too short, nonfinite `samples`, `calibration` not finite and positive,
/// nonfinite `energy`, or invalid `sos`. `NoValue`: overflow.
///
/// # See also
/// [`recording_total_level`], [`band_bank_accumulate`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::recording::weighted_energy_accumulate;
/// let mut e = 0.0_f64;
/// weighted_energy_accumulate(&[], &mut [], &[3.0, 4.0], 1.0, &mut e).unwrap();
/// assert_eq!(e, 25.0);
/// ```
///
/// Citation: `spec/recording.yaml` (definition of the level; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/recording.md#weighted_energy_accumulate`.
pub fn weighted_energy_accumulate<T: Float>(
    sos: &[[T; 6]],
    state: &mut [[T; 2]],
    samples: &[T],
    calibration: T,
    energy: &mut T,
) -> Result<(), Error> {
    check_positive("calibration", calibration)?;
    check_finite("energy", *energy)?;
    let mut acc = *energy;
    for &x in samples {
        let mut y = [T::ZERO];
        sos_filter(sos, state, &[x], &mut y)?;
        let p = value(y[0] * calibration)?;
        acc = value(acc + p * p)?;
    }
    *energy = acc;
    Ok(())
}

/// The total equivalent level of a recording with A, C or Z frequency weighting, in one call.
///
/// `10 log10(mean((c y_n)^2) / pref^2)` with `y` the recording through the weighting filter
/// (Z: unfiltered). Sections needed: 3 (A), 2 (C), 0 (Z); `sos` and `state` hold at least that.
///
/// # Usage
/// The plain call. Samples are in the unit that `calibration` turns into pascal.
///
/// # Errors
/// `InvalidInput`: the first invalid argument by name; `sos` or `state` shorter than 3.
/// `NoValue`: all-zero result or overflow.
///
/// # See also
/// [`recording_band_levels`], [`weighted_energy_accumulate`], [`crate::levels::equivalent_level`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::{Weighting, recording::{Setup, recording_total_level}};
/// let (mut sos, mut state) = ([[0.0_f64; 6]; 3], [[0.0_f64; 2]; 3]);
/// let setup = Setup { sample_rate: 48000.0, calibration: 1.0, reference: 1.0 };
/// let l = recording_total_level(Weighting::Z, &[1.0; 8], setup, &mut sos, &mut state).unwrap();
/// assert_eq!(l, 0.0);
/// ```
///
/// # Accuracy
///
/// The digital filter for A at a sample rate of 48000 Hz is about 1.2 dB low at 10000 Hz and about
/// 6.2 dB low at 15800 Hz; [`crate::weighting::a_weighting`] is exact there.
///
/// Citation: `spec/recording.yaml` (uses `spec/weighting_filters.yaml`; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/recording.md#recording_total_level`.
pub fn recording_total_level<T: Float>(
    weighting: Weighting,
    samples: &[T],
    setup: Setup<T>,
    sos: &mut [[T; 6]],
    state: &mut [[T; 2]],
) -> Result<T, Error> {
    let Setup {
        sample_rate,
        calibration,
        reference,
    } = setup;
    check_slice("samples", samples)?;
    check_positive("reference", reference)?;
    let n = design(weighting, sample_rate, sos, state)?;
    let mut energy = T::ZERO;
    weighted_energy_accumulate(
        sos.get(..n).unwrap_or(&[]),
        state,
        samples,
        calibration,
        &mut energy,
    )?;
    if energy <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the recording has no energy",
        });
    }
    let mean = energy / count_of::<T>(samples.len());
    value(T::TEN * (mean / (reference * reference)).log10())
}

/// Designs the weighting filter into `sos`, zeroes `state`, returns the number of sections.
fn design<T: Float>(
    weighting: Weighting,
    sample_rate: T,
    sos: &mut [[T; 6]],
    state: &mut [[T; 2]],
) -> Result<usize, Error> {
    if sos.len() < 3 {
        return Err(invalid("sos", "must hold 3 sections"));
    }
    if state.len() < 3 {
        return Err(invalid("state", "must hold 3 entries"));
    }
    let n = weighting_filter(weighting, sample_rate, sos)?;
    for s in state.iter_mut() {
        *s = [T::ZERO; 2];
    }
    Ok(n)
}

/// The level against time of a recording with A, C or Z weighting and Fast or Slow time weighting.
///
/// `out[n] = 10 log10(m_n / pref^2)` in dB, with `m_n = m_(n-1) + g ((c y_n)^2 - m_(n-1))`,
/// `g = 1 - exp(-1 / (fs tau))`, `m_(-1) = 0`. A mean square of exactly 0 gives negative
/// infinity (silence at the start).
///
/// # Usage
/// Pass [`crate::levels::TIME_CONSTANT_FAST`] (0.125 s) or
/// [`crate::levels::TIME_CONSTANT_SLOW`] (1 s). `sos` and `state` hold at least 3 entries;
/// `out` holds one level for each sample.
///
/// # Errors
/// `InvalidInput`: the first invalid argument by name. `NoValue`: overflow or a result that is
/// NaN; `out` may be partly written.
///
/// # See also
/// [`recording_total_level`], [`crate::levels::exponential_mean_squares`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::{Weighting, levels::TIME_CONSTANT_FAST};
/// use ricemath_acoustics::recording::{Setup, recording_level_series};
/// let (mut sos, mut state, mut out) = ([[0.0_f64; 6]; 3], [[0.0_f64; 2]; 3], [0.0_f64; 4]);
/// let setup = Setup { sample_rate: 8000.0, calibration: 1.0, reference: 1.0 };
/// recording_level_series(Weighting::Z, &[1.0; 4], setup, TIME_CONSTANT_FAST, &mut sos, &mut state,
///     &mut out).unwrap();
/// assert!(out[3] > out[0] && out[3] < 0.0);
/// ```
///
/// # Accuracy
///
/// The digital filter for A at a sample rate of 48000 Hz is about 1.2 dB low at 10000 Hz and about
/// 6.2 dB low at 15800 Hz; [`crate::weighting::a_weighting`] is exact there.
///
/// Citation: `spec/recording.yaml` (definition of time weighting; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/recording.md#recording_level_series`.
pub fn recording_level_series<T: Float>(
    weighting: Weighting,
    samples: &[T],
    setup: Setup<T>,
    time_constant: T,
    sos: &mut [[T; 6]],
    state: &mut [[T; 2]],
    out: &mut [T],
) -> Result<(), Error> {
    let Setup {
        sample_rate,
        calibration,
        reference,
    } = setup;
    check_slice("samples", samples)?;
    check_positive("calibration", calibration)?;
    check_positive("time_constant", time_constant)?;
    check_positive("reference", reference)?;
    if out.len() < samples.len() {
        return Err(invalid("out", "must not be shorter than samples"));
    }
    let n = design(weighting, sample_rate, sos, state)?;
    let g = -(-T::ONE / (sample_rate * time_constant)).exp_m1();
    let r2 = reference * reference;
    let mut m = T::ZERO;
    for (slot, &x) in out.iter_mut().zip(samples) {
        let mut y = [T::ZERO];
        sos_filter(sos.get(..n).unwrap_or(&[]), state, &[x], &mut y)?;
        let p = value(y[0] * calibration)?;
        m = value(m + g * (p * p - m))?;
        *slot = if m == T::ZERO {
            T::NEG_INFINITY
        } else {
            value(T::TEN * (m / r2).log10())?
        };
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/recording.rs"]
mod forms;
pub use forms::*;

use crate::uncertain::{
    Measured, Uncertain, UncertainError, add_independent, copy_values, independent_result,
};
/// [`calibration_factor`] for independent measured inputs.
///
/// # Usage
/// Pass measured calibrator samples and the measured known RMS pressure.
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
/// let r = ricemath_acoustics::recording::calibration_factor_u(&[Measured::new(0.5_f64, 0.01).unwrap(); 2], Measured::new(1.0, 0.0).unwrap(), &mut [0.0; 2]).unwrap();
/// assert!(r.std_dev() > 0.0);
/// ```
///
/// # See also
/// [`calibration_factor`] supplies the value and its units.
///
/// # References
///
/// Same as [`calibration_factor`]: see the references there.
pub fn calibration_factor_u<T: Float>(
    samples: &[Measured<T>],
    known_rms: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let values = copy_values(samples, work, "samples")?;
    let value = calibration_factor(values, known_rms.value())?;
    let scale = values.iter().fold(0.0_f64, |a, v| a.max(v.to_f64().abs()));
    let sum = values
        .iter()
        .map(|v| {
            let q = v.to_f64() / scale;
            q * q
        })
        .sum::<f64>();
    let mut sd = 0.0;
    for input in samples {
        add_independent(
            &mut sd,
            *input,
            "samples",
            -value.to_f64() * (input.value().to_f64() / scale) / sum / scale,
        )?;
    }
    add_independent(
        &mut sd,
        known_rms,
        "known_rms",
        value.to_f64() / known_rms.value().to_f64(),
    )?;
    independent_result(value, sd)
}
