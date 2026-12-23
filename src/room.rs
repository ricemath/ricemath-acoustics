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

/// Tells you how much sound all the surfaces of a room take in, as one area. You need it for the
/// Sabine reverberation time.
///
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
/// # How it fits
///
/// Pass the result to [`sabine_reverberation_time`]. [`mean_absorption_coefficient`] divides it by
/// the total area. See [absorption](https://en.wikipedia.org/wiki/Absorption_(acoustics)).
///
/// # See also
///
/// [`mean_absorption_coefficient`] divides by total surface area;
/// [`sabine_reverberation_time`] uses this absorption area to predict decay time.
///
/// Citation: `spec/room.yaml` (Sabine, Eyring, Millington; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn absorption_area<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error> {
    check_surfaces(areas, coefficients)?;
    let mut area = T::ZERO;
    for (&s, &alpha) in areas.iter().zip(coefficients) {
        area = area + s * alpha;
    }
    value(area)
}

/// Tells you the average absorption of a room, where large surfaces count more than small ones. You
/// need it for the Eyring reverberation time.
///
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
/// # How it fits
///
/// Pass the result to [`eyring_reverberation_time`]. It builds on [`absorption_area`]. See
/// [absorption](https://en.wikipedia.org/wiki/Absorption_(acoustics)).
///
/// # See also
///
/// [`absorption_area`] returns an area; [`eyring_reverberation_time`] uses the mean;
/// [`millington_reverberation_time`] treats the individual coefficients separately.
///
/// Citation: `spec/room.yaml` (Sabine, Eyring, Millington; read: none, locator: missing).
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

/// Tells you how long sound rings in a room, from its volume and its absorption area. It works best
/// in a room with little absorption.
///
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
/// # How it fits
///
/// Get the absorption area from [`absorption_area`]. For a room with much absorption use
/// [`eyring_reverberation_time`]; for very different surfaces use
/// [`millington_reverberation_time`]. See
/// [reverberation](https://en.wikipedia.org/wiki/Reverberation) and [Wallace Clement
/// Sabine](https://en.wikipedia.org/wiki/Wallace_Clement_Sabine).
///
/// # See also
///
/// [`absorption_area`] combines surfaces; [`eyring_reverberation_time`] uses a mean coefficient;
/// [`millington_reverberation_time`] applies the logarithmic model per surface.
///
/// Citation: `spec/room.yaml` (Sabine, Eyring, Millington; read: none, locator: missing).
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

/// Tells you how long sound rings in a room, from its volume, its surface area and its mean
/// absorption. It is better than Sabine for a room with much absorption.
///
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
/// # How it fits
///
/// Get the mean coefficient from [`mean_absorption_coefficient`]. [`sabine_reverberation_time`] is
/// the simpler formula. See [reverberation](https://en.wikipedia.org/wiki/Reverberation).
///
/// # See also
///
/// [`mean_absorption_coefficient`] weights coefficients by area;
/// [`sabine_reverberation_time`] uses absorption area without a logarithmic correction;
/// [`millington_reverberation_time`] applies the correction per surface.
///
/// Citation: `spec/room.yaml` (Sabine, Eyring, Millington; read: none, locator: missing).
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

/// Tells you how much absorption area a room needs for a target Sabine reverberation time. Use it
/// to plan the treatment of a room.
///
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
/// # How it fits
///
/// [`sabine_reverberation_time`] is the forward calculation. [`absorption_area`] adds up the area
/// of the surfaces that you have. See [reverberation](https://en.wikipedia.org/wiki/Reverberation).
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

/// Tells you what mean absorption coefficient a room needs for a target Eyring reverberation time.
/// Use it to plan the treatment of a room.
///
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
/// # How it fits
///
/// [`eyring_reverberation_time`] is the forward calculation. [`mean_absorption_coefficient`] gives
/// the value of the surfaces that you have. See
/// [reverberation](https://en.wikipedia.org/wiki/Reverberation).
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

/// Tells you how long sound rings in a room when the absorption of each surface is counted on its
/// own. Use it when the surfaces are very different.
///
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
/// # How it fits
///
/// It takes the same lists as [`absorption_area`]. With equal coefficients it matches
/// [`eyring_reverberation_time`]. Compare it with [`sabine_reverberation_time`]. See
/// [reverberation](https://en.wikipedia.org/wiki/Reverberation).
///
/// # See also
///
/// [`eyring_reverberation_time`] uses one mean coefficient;
/// [`sabine_reverberation_time`] uses linear absorption areas.
///
/// Citation: `spec/room.yaml` (Sabine, Eyring, Millington; read: none, locator: missing).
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

/// Tells you the room constant, a measure of how much a room absorbs sound in the diffuse field.
/// Use it with the critical distance.
///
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
/// # How it fits
///
/// [`critical_distance`] and [`direct_reverberant_level`] use this value. Get the absorption area
/// from [`absorption_area`]. See [room acoustics](https://en.wikipedia.org/wiki/Room_acoustics).
///
/// # See also
///
/// - [`critical_distance`]: uses the room constant.
/// - [`direct_reverberant_level`]: uses the room constant.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker, Schroeder; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn room_constant<T: Float>(absorption_area: T, mean_coefficient: T) -> Result<T, Error> {
    check_positive("absorption_area", absorption_area)?;
    check_coefficient("mean_coefficient", mean_coefficient)?;
    if mean_coefficient >= T::ONE {
        return Err(invalid("mean_coefficient", "must be less than 1"));
    }
    value(absorption_area / (T::ONE - mean_coefficient))
}

/// Tells you how far from a source the reverberant sound is as strong as the direct sound, in
/// metres. Use it to see where a listener hears mostly the room.
///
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
/// # How it fits
///
/// Get the room constant from [`room_constant`]. [`direct_reverberant_level`] gives the level at
/// any distance. See [architectural
/// acoustics](https://en.wikipedia.org/wiki/Architectural_acoustics).
///
/// # See also
///
/// - [`room_constant`]: computes the `R` input.
/// - [`direct_reverberant_level`]: the level at a given distance.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker, Schroeder; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn critical_distance<T: Float>(directivity: T, room_constant: T) -> Result<T, Error> {
    check_positive("directivity", directivity)?;
    check_positive("room_constant", room_constant)?;
    value((directivity.sqrt() / (T::from_f64(4.0) * T::PI.sqrt())) * room_constant.sqrt())
}

/// Tells you the sound pressure level at a distance from a source in a room, from direct and
/// reverberant sound together. Use it to predict the level at a listener.
///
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
/// # How it fits
///
/// Get the room constant from [`room_constant`]. [`critical_distance`] is where the two parts are
/// equal. See [sound power](https://en.wikipedia.org/wiki/Sound_power).
///
/// # See also
///
/// - [`room_constant`]: computes the `R` input.
/// - [`critical_distance`]: where the two terms are equal.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker, Schroeder; read: none, locator: missing).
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

/// Tells you the frequency above which a room acts as a diffuse sound field, in Hz. Use it to know
/// where the room formulas fit.
///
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
/// # How it fits
///
/// Use the reverberation time from [`sabine_reverberation_time`] or from
/// [`crate::decay::decay_time`]. [`mode_count`] shows how many modes the room has by a frequency.
/// See [room modes](https://en.wikipedia.org/wiki/Room_modes).
///
/// # See also
///
/// - [`critical_distance`]: another room-acoustics boundary.
/// - [`room_constant`]: the room constant of the same room.
///
/// Citation: `spec/room_field.yaml` (Hopkins-Stryker, Schroeder; read: none, locator: missing).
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

/// Tells you the frequency of one standing-wave mode of a box-shaped room, in Hz. Use it to find
/// the low-frequency problems of a room.
///
/// Rectangular mode frequency `(c/2) sqrt(sum (n_i/L_i)^2)`.
/// # Usage
/// Pass positive lengths in metres, unsigned orders and speed in m/s for hertz.
/// # Errors
/// [`Error::InvalidInput`] for lengths/speed; [`Error::NoValue`] for zero orders/nonfinite output.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::room::rectangular_mode_frequency([5.0_f64; 3], [1,0,0], 340.0).unwrap()-34.0).abs()<1e-12);
/// ```
///
/// # How it fits
///
/// [`mode_count`] counts the modes up to a frequency, and [`modal_density`] gives how close they
/// are. See [room modes](https://en.wikipedia.org/wiki/Room_modes).
///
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
/// Tells you the estimated number of room modes up to a frequency. Use it to see how crowded the
/// spectrum of a room is.
///
/// Weyl mode count `4 pi V (f/c)^3/3 + pi S (f/c)^2/4 + L f/(8c)`.
/// # Usage
/// Use volume in m³, surface area in m², total edge length in m and frequency in Hz.
/// # Errors
/// [`Error::InvalidInput`] for inputs outside the domain; [`Error::NoValue`] for nonfinite output.
/// # Examples
/// ```
/// assert!(ricemath_acoustics::room::mode_count(105.0_f64, 142.0, 60.0, 500.0, 343.0).unwrap()>1000.0);
/// ```
///
/// # How it fits
///
/// [`modal_density`] is its derivative. [`rectangular_mode_frequency`] gives single modes of a box.
/// See [room modes](https://en.wikipedia.org/wiki/Room_modes).
///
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
/// Tells you the estimated number of room modes for each hertz at a frequency. Use it to see how
/// close the modes lie.
///
/// Weyl modal density `4 pi V f²/c³ + pi S f/(2c²) + L/(8c)`.
/// # Usage
/// Use the same geometry as [`mode_count`]; the result is modes per hertz.
/// # Errors
/// [`Error::InvalidInput`] for inputs outside the domain; [`Error::NoValue`] for nonfinite output.
/// # Examples
/// ```
/// assert!(ricemath_acoustics::room::modal_density(105.0_f64, 142.0, 60.0, 500.0, 343.0).unwrap()>0.0);
/// ```
///
/// # How it fits
///
/// [`mode_count`] is its integral. [`schroeder_frequency`] marks where the modes overlap. See [room
/// modes](https://en.wikipedia.org/wiki/Room_modes).
///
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
/// Tells you the average distance that a sound ray travels between two wall reflections, in metres.
/// Use it for a rough picture of a room.
///
/// Mean free path `4 V/S` between wall reflections.
/// # Usage
/// Pass positive volume in m³ and total area in m² for a path in metres.
/// # Errors
/// [`Error::InvalidInput`] for nonpositive/nonfinite inputs; [`Error::NoValue`] for nonfinite output.
/// # Examples
/// ```
/// assert!((ricemath_acoustics::room::mean_free_path(100.0_f64, 80.0).unwrap()-5.0).abs()<1e-12);
/// ```
///
/// # How it fits
///
/// Use [`fitzroy_reverberation_time`] to predict the decay of a room whose walls absorb differently
/// in each direction. See [mean free path](https://en.wikipedia.org/wiki/Mean_free_path).
///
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
/// Tells you how long sound rings in a box-shaped room where the pairs of opposite walls differ in
/// absorption. Use it when the three directions of the room differ.
///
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
///
/// # How it fits
///
/// [`eyring_reverberation_time`] gives the same time when all coefficients are equal.
/// [`mean_free_path`] describes the same room. See
/// [reverberation](https://en.wikipedia.org/wiki/Reverberation).
///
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
