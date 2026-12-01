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
/// Areas must be finite and nonnegative; coefficients must be finite in `[0, 1]`.
/// Both slices must be nonempty and have equal lengths.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// indicates a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::room::absorption_area;
/// let a = absorption_area(&[8.0_f64, 4.0], &[0.5, 0.25]).unwrap();
/// assert!((a - 5.0).abs() < 1e-14);
/// ```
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
/// Areas must be finite and nonnegative; coefficients must be finite in `[0, 1]`.
/// Both slices must be nonempty and have equal lengths. Sums follow slice order.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// indicates zero total area or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::room::mean_absorption_coefficient;
/// let a = mean_absorption_coefficient(&[8.0_f64], &[0.5]).unwrap();
/// assert!((a - 0.5).abs() < 1e-14);
/// ```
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
/// Volume and speed must be finite and positive; absorption area and air attenuation
/// must be finite and nonnegative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// indicates no absorption or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::room::sabine_reverberation_time;
/// let t = sabine_reverberation_time(100.0_f64, 20.0, 343.0, 0.0).unwrap();
/// assert!((t - 0.806).abs() < 0.001);
/// ```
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
/// Volume, surface area and speed must be finite and positive; the mean coefficient
/// must be finite in `[0, 1]` and attenuation finite and nonnegative.
/// A coefficient of one gives zero time.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// indicates no absorption or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::room::eyring_reverberation_time;
/// let t = eyring_reverberation_time(100.0_f64, 100.0, 0.2, 343.0, 0.0).unwrap();
/// assert!((t - 0.722).abs() < 0.001);
/// ```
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
/// Volume and speed must be finite and positive, attenuation finite and nonnegative.
/// Areas must be finite and nonnegative, coefficients finite in `[0, 1]`, and the
/// slices nonempty with equal lengths. The equivalent areas are summed in slice order.
/// A positive area with coefficient one gives infinite equivalent area and zero time.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// indicates no absorption or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_acoustics::room::millington_reverberation_time;
/// let t = millington_reverberation_time(100.0_f64, &[100.0], &[0.2], 343.0, 0.0).unwrap();
/// assert!((t - 0.722).abs() < 0.001);
/// ```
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
