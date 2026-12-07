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
///
/// Citation: `spec/room.yaml` (Sabine, Eyring and Millington formulas; read: none, locator:
/// missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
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
///
/// Citation: `spec/room.yaml` (Sabine, Eyring and Millington formulas; read: none, locator:
/// missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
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
///
/// Citation: `spec/room.yaml` (Sabine, Eyring and Millington formulas; read: none, locator:
/// missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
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
///
/// Citation: `spec/room.yaml` (Sabine, Eyring and Millington formulas; read: none, locator:
/// missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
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

/// Absorption area required for a target Sabine reverberation time.
///
/// # Usage
///
/// Use with positive volume, target time and sound speed in consistent units. Set attenuation
/// to zero to omit air absorption.
///
/// # Errors
/// [`Error::InvalidInput`] for nonpositive or nonfinite volume, reverberation time, or speed,
/// or negative/nonfinite attenuation. [`Error::NoValue`] if air absorption alone exceeds the
/// target decay, or the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_acoustics::room::sabine_absorption_area;
/// let area = sabine_absorption_area(100.0_f64, 1.0, 343.0, 0.0).unwrap();
/// assert!(area > 0.0);
/// ```
///
/// # See also
///
/// [`sabine_reverberation_time`] computes time from this area.
///
/// Citation: `spec/room_inverse.yaml` (supplied formula; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn sabine_absorption_area<T: Float>(
    volume: T,
    reverberation_time: T,
    speed: T,
    attenuation: T,
) -> Result<T, Error> {
    check_positive("volume", volume)?;
    check_positive("reverberation_time", reverberation_time)?;
    check_positive("speed", speed)?;
    check_non_negative("attenuation", attenuation)?;
    let q = (T::from_f64(55.262_042_231_857_095) * volume) / (speed * reverberation_time)
        - (T::from_f64(4.0) * attenuation) * volume;
    if q < T::ZERO {
        return Err(Error::NoValue {
            reason: "air absorption alone gives a shorter reverberation time than the target",
        });
    }
    value(q)
}

/// Mean Eyring absorption coefficient required for a target reverberation time.
///
/// # Usage
///
/// Use positive volume, total surface area, target time and sound speed in consistent units.
/// Set attenuation to zero to omit air absorption.
///
/// # Errors
/// [`Error::InvalidInput`] for nonpositive or nonfinite volume, surface area, reverberation
/// time, or speed, or negative/nonfinite attenuation. [`Error::NoValue`] if air absorption
/// alone exceeds the target decay, or the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_acoustics::room::eyring_mean_coefficient;
/// let coefficient = eyring_mean_coefficient(100.0_f64, 300.0, 1.0, 343.0, 0.0).unwrap();
/// assert!(coefficient > 0.0 && coefficient < 1.0);
/// ```
///
/// # See also
///
/// [`eyring_reverberation_time`] computes time from this coefficient.
///
/// Citation: `spec/room_inverse.yaml` (supplied formula; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn eyring_mean_coefficient<T: Float>(
    volume: T,
    surface_area: T,
    reverberation_time: T,
    speed: T,
    attenuation: T,
) -> Result<T, Error> {
    check_positive("volume", volume)?;
    check_positive("surface_area", surface_area)?;
    check_positive("reverberation_time", reverberation_time)?;
    check_positive("speed", speed)?;
    check_non_negative("attenuation", attenuation)?;
    let q = (T::from_f64(55.262_042_231_857_095) * volume) / (speed * reverberation_time)
        - (T::from_f64(4.0) * attenuation) * volume;
    if q < T::ZERO {
        return Err(Error::NoValue {
            reason: "air absorption alone gives a shorter reverberation time than the target",
        });
    }
    value(-(-q / surface_area).exp_m1())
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
///
/// Citation: `spec/room.yaml` (Sabine, Eyring and Millington formulas; read: none, locator:
/// missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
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

/// Room constant `A / (1 - alpha)` in square metres for SI inputs.
///
/// # Usage
///
/// Use this to get `R` for the critical distance and the direct plus reverberant level.
/// `absorption_area` is in m² and `mean_coefficient` is the mean absorption in `[0, 1)`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonpositive or nonfinite area, or a
/// coefficient outside `[0, 1)`. Returns [`Error::NoValue`] for overflow.
///
/// # Examples
/// ```
/// use ricemath_acoustics::room::room_constant;
/// assert!((room_constant(40.0_f64, 0.5).unwrap() - 80.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`critical_distance`]: uses the room constant.
/// - [`direct_reverberant_level`]: uses the room constant.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker relation and Schroeder frequency; read: none,
/// locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn room_constant<T: Float>(absorption_area: T, mean_coefficient: T) -> Result<T, Error> {
    check_positive("absorption_area", absorption_area)?;
    check_coefficient("mean_coefficient", mean_coefficient)?;
    if mean_coefficient >= T::ONE {
        return Err(invalid("mean_coefficient", "must be less than 1"));
    }
    value(absorption_area / (T::ONE - mean_coefficient))
}

/// Distance where direct and diffuse reverberant energies are equal:
/// `sqrt(Q R / (16 pi))`, in metres for SI inputs.
///
/// # Usage
///
/// Use this to find how far from a source the reverberant field equals the direct field.
/// `directivity` is the factor `Q` and `room_constant` is `R` in m².
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first nonfinite or nonpositive input;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_acoustics::room::critical_distance;
/// assert!(critical_distance(2.0_f64, 80.0).unwrap() > 1.0);
/// ```
///
/// # See also
///
/// - [`room_constant`]: computes the `R` input.
/// - [`direct_reverberant_level`]: the level at a given distance.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker relation and Schroeder frequency; read: none,
/// locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn critical_distance<T: Float>(directivity: T, room_constant: T) -> Result<T, Error> {
    check_positive("directivity", directivity)?;
    check_positive("room_constant", room_constant)?;
    value((directivity.sqrt() / (T::from_f64(4.0) * T::PI.sqrt())) * room_constant.sqrt())
}

/// Hopkins-Stryker level `Lw + 10 log10(Q / (4 pi r²) + 4 / R)` in dB.
/// The two energy terms are added in logarithmic form to avoid overflow.
///
/// # Usage
///
/// Use this for the sound pressure level at `distance` metres from a source of sound power
/// level `power_level` in a room. `directivity` is `Q` and `room_constant` is `R` in m².
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first nonfinite or nonpositive input
/// (including `power_level`); [`Error::NoValue`] if the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_acoustics::room::direct_reverberant_level;
/// assert!(direct_reverberant_level(90.0_f64, 2.0, 2.0, 80.0).unwrap().is_finite());
/// ```
///
/// # See also
///
/// - [`room_constant`]: computes the `R` input.
/// - [`critical_distance`]: where the two terms are equal.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker relation and Schroeder frequency; read: none,
/// locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn direct_reverberant_level<T: Float>(
    power_level: T,
    directivity: T,
    distance: T,
    room_constant: T,
) -> Result<T, Error> {
    check_positive("power_level", power_level)?;
    check_positive("directivity", directivity)?;
    check_positive("distance", distance)?;
    check_positive("room_constant", room_constant)?;
    let four = T::from_f64(4.0);
    let direct = directivity.ln() - four.ln() - T::PI.ln() - T::TWO * distance.ln();
    let diffuse = four.ln() - room_constant.ln();
    let high = direct.max(diffuse);
    let energy_log = high + (direct.min(diffuse) - high).exp().ln_1p();
    value(power_level + (T::TEN / T::LN_10) * energy_log)
}

/// Schroeder frequency `sqrt(c³ T60 / (4 ln(10) V))` in hertz for SI inputs.
/// Square root factors avoid cubing the speed. A logarithmic fallback handles
/// intermediate overflow or underflow.
///
/// # Usage
///
/// Use this to find the frequency above which a room acts as a diffuse field.
/// `reverberation_time` is in s, `volume` in m³ and `speed` in m/s.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first nonfinite or nonpositive input;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_acoustics::room::schroeder_frequency;
/// assert!(schroeder_frequency(1.0_f64, 100.0, 343.0).unwrap() > 200.0);
/// ```
///
/// # See also
///
/// - [`critical_distance`]: another room-acoustics boundary.
/// - [`room_constant`]: the room constant of the same room.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker relation and Schroeder frequency; read: none,
/// locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn schroeder_frequency<T: Float>(
    reverberation_time: T,
    volume: T,
    speed: T,
) -> Result<T, Error> {
    check_positive("reverberation_time", reverberation_time)?;
    check_positive("volume", volume)?;
    check_positive("speed", speed)?;
    let result = speed * speed.sqrt() * reverberation_time.sqrt()
        / volume.sqrt()
        / (T::TWO * T::LN_10.sqrt());
    if result.is_finite() && result > T::ZERO {
        return Ok(result);
    }
    value(
        ((T::from_f64(3.0) * speed.ln() + reverberation_time.ln()
            - volume.ln()
            - (T::from_f64(4.0) * T::LN_10).ln())
            * T::HALF)
            .exp(),
    )
}

/// Rectangular mode frequency `(c/2) sqrt(sum (n_i/L_i)^2)`.
/// # Usage
/// Pass positive lengths in metres, unsigned orders and speed in m/s for hertz.
/// # Errors
/// [`Error::InvalidInput`] for lengths/speed; [`Error::NoValue`] for zero orders/nonfinite output.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::room::rectangular_mode_frequency([5.0_f64; 3], [1,0,0], 340.0).unwrap()-34.0).abs()<1e-12);
/// ```
/// # See also
/// [`mode_count`] estimates the cumulative number of modes.
///
/// Citation: `spec/room_modes.yaml` (Weyl and Fitzroy relations; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn rectangular_mode_frequency<T: Float>(
    lengths: [T; 3],
    orders: [u32; 3],
    speed: T,
) -> Result<T, Error> {
    for length in lengths {
        check_positive("lengths", length)?;
    }
    check_positive("speed", speed)?;
    if orders == [0; 3] {
        return Err(Error::NoValue {
            reason: "the zero order is not a mode",
        });
    }
    let mut components = [T::ZERO; 3];
    for ((component, length), order) in components.iter_mut().zip(lengths).zip(orders) {
        if order > 0 {
            *component = (speed / length) * (T::from_u32(order) * T::HALF);
            if !component.is_finite() || *component <= T::ZERO {
                *component =
                    (speed.ln() - length.ln() + T::from_u32(order).ln() - T::TWO.ln()).exp();
            }
        }
    }
    let scale = components.iter().fold(T::ZERO, |a, &b| a.max(b));
    if scale <= T::ZERO {
        return Ok(T::ZERO);
    }
    let sum = components
        .iter()
        .fold(T::ZERO, |a, &b| a + (b / scale) * (b / scale));
    value(scale * sum.sqrt())
}
fn check_modal<T: Float>(v: T, s: T, edge: T, f: T, c: T) -> Result<(), Error> {
    check_positive("volume", v)?;
    check_positive("area", s)?;
    check_positive("edge_length", edge)?;
    check_non_negative("frequency", f)?;
    check_positive("speed", c)
}
/// Weyl mode count `4 pi V (f/c)^3/3 + pi S (f/c)^2/4 + L f/(8c)`.
/// # Usage
/// Use volume in m³, surface area in m², total edge length in m and frequency in Hz.
/// # Errors
/// [`Error::InvalidInput`] for inputs outside the domain; [`Error::NoValue`] for nonfinite output.
/// # Examples
/// ```
/// assert!(ricemath_acoustics::room::mode_count(105.0_f64, 142.0, 60.0, 500.0, 343.0).unwrap()>1000.0);
/// ```
/// # See also
/// [`modal_density`] is its frequency derivative.
///
/// Citation: `spec/room_modes.yaml` (Weyl and Fitzroy relations; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn mode_count<T: Float>(
    volume: T,
    area: T,
    edge_length: T,
    frequency: T,
    speed: T,
) -> Result<T, Error> {
    check_modal(volume, area, edge_length, frequency, speed)?;
    let q = frequency / speed;
    value(
        q * ((T::from_f64(4.0 / 3.0) * T::PI * volume * q + T::PI * area / T::from_f64(4.0)) * q
            + edge_length / T::from_f64(8.0)),
    )
}
/// Weyl modal density `4 pi V f²/c³ + pi S f/(2c²) + L/(8c)`.
/// # Usage
/// Use the same geometry as [`mode_count`]; the result is modes per hertz.
/// # Errors
/// [`Error::InvalidInput`] for inputs outside the domain; [`Error::NoValue`] for nonfinite output.
/// # Examples
/// ```
/// assert!(ricemath_acoustics::room::modal_density(105.0_f64, 142.0, 60.0, 500.0, 343.0).unwrap()>0.0);
/// ```
/// # See also
/// [`mode_count`] integrates this density.
///
/// Citation: `spec/room_modes.yaml` (Weyl and Fitzroy relations; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn modal_density<T: Float>(
    volume: T,
    area: T,
    edge_length: T,
    frequency: T,
    speed: T,
) -> Result<T, Error> {
    check_modal(volume, area, edge_length, frequency, speed)?;
    let q = frequency / speed;
    value(
        ((T::from_f64(4.0) * T::PI * volume * q + T::PI * area * T::HALF) * q
            + edge_length / T::from_f64(8.0))
            / speed,
    )
}
/// Mean free path `4 V/S` between wall reflections.
/// # Usage
/// Pass positive volume in m³ and total area in m² for a path in metres.
/// # Errors
/// [`Error::InvalidInput`] for nonpositive/nonfinite inputs; [`Error::NoValue`] for nonfinite output.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::room::mean_free_path(100.0_f64, 80.0).unwrap()-5.0).abs()<1e-12);
/// ```
/// # See also
/// [`fitzroy_reverberation_time`] predicts decay with directional absorption.
///
/// Citation: `spec/room_modes.yaml` (Weyl and Fitzroy relations; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn mean_free_path<T: Float>(volume: T, area: T) -> Result<T, Error> {
    check_positive("volume", volume)?;
    check_positive("area", area)?;
    value((volume / area) * T::from_f64(4.0))
}
/// Fitzroy time `(24 ln 10 V/(c S²)) sum S_i/(-ln(1-a_i))`.
/// # Usage
/// Each positive `areas` entry is the pair of walls normal to one axis, in m².
/// Coefficients lie in `(0,1]`; one contributes zero. Volume is m³, speed m/s.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid input; [`Error::NoValue`] for nonfinite output.
/// # Examples
/// ```
/// assert!(ricemath_acoustics::room::fitzroy_reverberation_time(100.0_f64, [40.0;3], [0.2;3], 343.0).unwrap()>0.0);
/// ```
/// # See also
/// [`eyring_reverberation_time`] agrees when all coefficients are equal.
///
/// Citation: `spec/room_modes.yaml` (Weyl and Fitzroy relations; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn fitzroy_reverberation_time<T: Float>(
    volume: T,
    areas: [T; 3],
    coefficients: [T; 3],
    speed: T,
) -> Result<T, Error> {
    check_positive("volume", volume)?;
    for area in areas {
        check_positive("areas", area)?;
    }
    for coefficient in coefficients {
        check_coefficient("coefficients", coefficient)?;
        check_positive("coefficients", coefficient)?;
    }
    check_positive("speed", speed)?;
    let total = value(areas.iter().fold(T::ZERO, |a, &b| a + b))?;
    let mut sum = T::ZERO;
    for (area, alpha) in areas.into_iter().zip(coefficients) {
        if alpha < T::ONE {
            sum = sum + (area / total) / -(-alpha).ln_1p();
        }
    }
    value((T::from_f64(24.0) * T::LN_10 / speed) * (volume / total) * sum)
}
