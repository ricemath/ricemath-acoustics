//! Reverberation time of a room from its absorption: the absorption area, the mean absorption
//! coefficient, and the formulas of Sabine, Eyring and Millington (with an air attenuation
//! term).
//!
//! Row `ROOM-REVERBERATION-FORMULAS`. Spec: `spec/room.yaml`; replay and property
//! tests: `tests/room.rs`.
//!
//! Public signatures (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn absorption_area<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error>
//! pub fn mean_absorption_coefficient<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error>
//! pub fn sabine_reverberation_time<T: Float>(volume: T, absorption_area: T, speed: T, attenuation: T) -> Result<T, Error>
//! pub fn eyring_reverberation_time<T: Float>(volume: T, surface_area: T, mean_coefficient: T, speed: T, attenuation: T) -> Result<T, Error>
//! pub fn millington_reverberation_time<T: Float>(volume: T, areas: &[T], coefficients: &[T], speed: T, attenuation: T) -> Result<T, Error>
//! ```
//!
//! Units: any consistent set (for example cubic metres, square metres, metres per second and
//! 1/metre give seconds). `attenuation` is the power attenuation coefficient `m` of the air
//! (the air term is `4 m V`; 0 for none). `K = 24 ln 10` (the 60 dB decay of a diffuse field;
//! `K / c = 0.161` s/m at 343 m/s).
//!
//! ```text
//! A = sum S_i alpha_i                      mean coefficient = A / sum S_i
//! Sabine:      T = K V / (c (A + 4 m V))
//! Eyring:      T = K V / (c (-S ln(1 - alpha) + 4 m V))
//! Millington:  T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V))
//! ```
//!
//! Inputs, checked first in the order of the arguments: `areas` (`crate::error::check_slice`,
//! then each value at least 0, else `Error::InvalidInput` `"areas"`); `coefficients`
//! (`check_slice`, then the length of `areas`, then each value in `[0, 1]`, else
//! `Error::InvalidInput` `"coefficients"`); `volume`, `surface_area` and `speed` finite and
//! greater than 0 (`check_positive`); `absorption_area` and `attenuation` finite and at least 0
//! (`check_non_negative`); `mean_coefficient` finite in `[0, 1]`, else `Error::InvalidInput`
//! `"mean_coefficient"`. `Error::NoValue`: a sum of areas of 0 (mean coefficient), a
//! denominator of 0 (no absorption: an infinite time), a result that is not finite. A
//! coefficient of 1 gives an infinite equivalent area and a time of 0 (Eyring, Millington).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `K = T::from_f64(55.262_042_231_857_095)`; sums are plain
//! sums in slice order; the air term is `(4 m) V`; the Eyring and Millington areas use
//! `-S ln_1p(-alpha)` (the textbook `ln(1 - alpha)` loses all digits of a small coefficient);
//! the time is `(K V) / (c (A + air term))`.

use crate::error::{Error, check_non_negative, check_positive, check_slice, invalid, value};
use crate::float::Float;

fn check_coefficient<T: Float>(name: &'static str, coefficient: T) -> Result<(), Error> {
    if coefficient.is_finite() && coefficient >= T::ZERO && coefficient <= T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and in [0, 1]"))
    }
}

fn check_surfaces<T: Float>(areas: &[T], coefficients: &[T]) -> Result<(), Error> {
    check_slice("areas", areas)?;
    for &area in areas {
        check_non_negative("areas", area)?;
    }
    check_slice("coefficients", coefficients)?;
    if coefficients.len() != areas.len() {
        return Err(invalid("coefficients", "must have the length of areas"));
    }
    for &coefficient in coefficients {
        check_coefficient("coefficients", coefficient)?;
    }
    Ok(())
}

fn time<T: Float>(volume: T, area: T, speed: T, attenuation: T) -> Result<T, Error> {
    let denominator = speed * (area + (T::from_f64(4.0) * attenuation) * volume);
    if denominator <= T::ZERO {
        return Err(Error::NoValue {
            reason: "no absorption gives an infinite reverberation time",
        });
    }
    value((T::from_f64(55.262_042_231_857_095) * volume) / denominator)
}

/// The absorption area `sum S_i alpha_i`, summed in slice order.
///
/// # Usage
///
/// Use to combine surface areas and absorption coefficients into an equivalent
/// absorption area for [`sabine_reverberation_time`]; use
/// [`mean_absorption_coefficient`] for a dimensionless average instead.
/// `areas` must be finite and nonnegative (m² for an output in m²); `coefficients`
/// must be finite in `[0, 1]`. Both slices must be nonempty with equal lengths.
/// Pair each area with its own coefficient; do not pass percentages as coefficients.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonfinite slices, negative `areas`,
/// unequal slice lengths, or `coefficients` outside `[0, 1]`. [`Error::NoValue`]
/// if the summed absorption area is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::absorption_area;
/// let area = absorption_area(&[8.0_f64, 4.0], &[0.5, 0.25]).unwrap();
/// assert_eq!(area.to_bits(), 5.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`mean_absorption_coefficient`] divides by total surface area;
/// [`sabine_reverberation_time`] uses this absorption area to predict decay time.
pub fn absorption_area<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error> {
    check_surfaces(areas, coefficients)?;
    let mut area = T::ZERO;
    for (&s, &alpha) in areas.iter().zip(coefficients) {
        area = area + s * alpha;
    }
    value(area)
}

/// The mean absorption coefficient `(sum S_i alpha_i) / (sum S_i)`.
///
/// # Usage
///
/// Use for the area-weighted, dimensionless coefficient needed by
/// [`eyring_reverberation_time`]; use [`absorption_area`] for an area instead.
/// `areas` must be finite, nonnegative and in one area unit (for example m²);
/// `coefficients` must be finite in `[0, 1]`. Both slices must be nonempty with equal
/// lengths, and total area must be positive. Do not average coefficients without
/// area weights or pass percentages as coefficients.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or nonfinite slices, negative `areas`,
/// unequal slice lengths, or `coefficients` outside `[0, 1]`.
/// [`Error::NoValue`] if total area is zero or the mean is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::mean_absorption_coefficient;
/// let mean = mean_absorption_coefficient(&[8.0_f64, 8.0], &[0.5, 0.25]).unwrap();
/// assert_eq!(mean.to_bits(), 0.375_f64.to_bits());
/// ```
///
/// # See also
///
/// [`absorption_area`] returns an area; [`eyring_reverberation_time`] uses the mean;
/// [`millington_reverberation_time`] treats the individual coefficients separately.
pub fn mean_absorption_coefficient<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error> {
    check_surfaces(areas, coefficients)?;
    let (mut absorption, mut total) = (T::ZERO, T::ZERO);
    for (&s, &alpha) in areas.iter().zip(coefficients) {
        absorption = absorption + s * alpha;
        total = total + s;
    }
    if total <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the total surface area is zero",
        });
    }
    value(absorption / total)
}

/// Sabine time `(24 ln 10 V) / (c (A + (4 m) V))` in consistent units.
///
/// # Usage
///
/// Use for a diffuse-room time in seconds from equivalent `absorption_area` (m²);
/// use [`eyring_reverberation_time`] for the logarithmic mean-coefficient model.
/// `volume` (m³) and `speed` (m/s) must be finite and positive; `absorption_area`
/// and air power `attenuation` (1/m) must be finite and nonnegative.
/// Use [`absorption_area`] to combine surfaces: total surface area is not absorption
/// area. Set attenuation to zero to omit air absorption, not to omit surface absorption.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `volume` or `speed`,
/// or negative `absorption_area` or `attenuation`. [`Error::NoValue`] if the
/// denominator is zero (no absorption) or the time is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::sabine_reverberation_time;
/// let t = sabine_reverberation_time(100.0_f64, 20.0, 343.0, 0.0).unwrap();
/// let expected = 55.262_042_231_857_095 * 100.0 / (343.0 * 20.0);
/// assert!((t - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// [`absorption_area`] combines surfaces; [`eyring_reverberation_time`] uses a mean coefficient;
/// [`millington_reverberation_time`] applies the logarithmic model per surface.
pub fn sabine_reverberation_time<T: Float>(
    volume: T,
    absorption_area: T,
    speed: T,
    attenuation: T,
) -> Result<T, Error> {
    check_positive("volume", volume)?;
    check_non_negative("absorption_area", absorption_area)?;
    check_positive("speed", speed)?;
    check_non_negative("attenuation", attenuation)?;
    time(volume, absorption_area, speed, attenuation)
}

/// Eyring time `(24 ln 10 V) / (c (-S ln_1p(-alpha) + (4 m) V))`.
///
/// # Usage
///
/// Use for a diffuse-room time in seconds from total `surface_area` (m²) and
/// `mean_coefficient`; use [`millington_reverberation_time`] for individual surfaces.
/// `volume` (m³), `surface_area` and `speed` (m/s) must be finite and positive;
/// `mean_coefficient` must be finite in `[0, 1]`. Air power `attenuation` (1/m)
/// must be finite and nonnegative (zero omits air absorption).
/// Use total surface area, not absorption area. A coefficient of one gives zero time;
/// zero surface and air absorption has no finite time.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `volume`,
/// `surface_area` or `speed`, a `mean_coefficient` outside `[0, 1]`, or negative
/// `attenuation`. [`Error::NoValue`] for no absorption or a nonfinite time.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::eyring_reverberation_time;
/// let t = eyring_reverberation_time(100.0_f64, 100.0, 0.2, 343.0, 0.0).unwrap();
/// let expected = 55.262_042_231_857_095 * 100.0 / (343.0 * -100.0 * (-0.2_f64).ln_1p());
/// assert!((t - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// [`mean_absorption_coefficient`] weights coefficients by area;
/// [`sabine_reverberation_time`] uses absorption area without a logarithmic correction;
/// [`millington_reverberation_time`] applies the correction per surface.
pub fn eyring_reverberation_time<T: Float>(
    volume: T,
    surface_area: T,
    mean_coefficient: T,
    speed: T,
    attenuation: T,
) -> Result<T, Error> {
    check_positive("volume", volume)?;
    check_positive("surface_area", surface_area)?;
    check_coefficient("mean_coefficient", mean_coefficient)?;
    check_positive("speed", speed)?;
    check_non_negative("attenuation", attenuation)?;
    time(
        volume,
        -surface_area * (-mean_coefficient).ln_1p(),
        speed,
        attenuation,
    )
}

/// Millington time `(24 ln 10 V) / (c (sum -S_i ln_1p(-alpha_i) + (4 m) V))`.
///
/// # Usage
///
/// Use for a diffuse-room time in seconds with separate logarithmic absorption
/// terms for each surface; use [`eyring_reverberation_time`] for one mean coefficient.
/// `volume` (m³) and `speed` (m/s) must be finite and positive; air power `attenuation`
/// (1/m) must be finite and nonnegative (zero omits air absorption). `areas` (m²)
/// must be finite and nonnegative; `coefficients` must be finite in `[0, 1]`.
/// Both slices must be nonempty with equal lengths. A positive area with coefficient
/// one gives zero time; a zero area paired with coefficient one yields a nonfinite term.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `volume` or `speed`,
/// negative `areas` or `attenuation`, empty or unequal slices, or `coefficients`
/// outside `[0, 1]`. [`Error::NoValue`] for no absorption or a nonfinite time,
/// including a zero area paired with coefficient one.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::millington_reverberation_time;
/// let t = millington_reverberation_time(100.0_f64, &[100.0], &[0.2], 343.0, 0.0).unwrap();
/// let expected = 55.262_042_231_857_095 * 100.0 / (343.0 * -100.0 * (-0.2_f64).ln_1p());
/// assert!((t - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// [`eyring_reverberation_time`] uses one mean coefficient;
/// [`sabine_reverberation_time`] uses linear absorption areas.
pub fn millington_reverberation_time<T: Float>(
    volume: T,
    areas: &[T],
    coefficients: &[T],
    speed: T,
    attenuation: T,
) -> Result<T, Error> {
    check_positive("volume", volume)?;
    check_surfaces(areas, coefficients)?;
    check_positive("speed", speed)?;
    check_non_negative("attenuation", attenuation)?;
    let mut area = T::ZERO;
    for (&s, &alpha) in areas.iter().zip(coefficients) {
        area = area + -s * (-alpha).ln_1p();
    }
    time(volume, area, speed, attenuation)
}
