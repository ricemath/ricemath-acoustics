//! Air as an ideal gas: the speed of sound, the density and the characteristic impedance from
//! the temperature and the pressure, and the wavelength of a frequency.
//!
//! Row: seed. Spec: `spec/air.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the `_f32`
//! twin), the functions of this module.
//!
//! This module uses SI units: kelvin, pascal, kilogram per cubic metre, metre per second,
//! rayl (pascal second per metre). Dry air is an ideal gas with the ratio of specific heats
//! `gamma = 1.4`, the molar gas constant `R = 8.314462618 J/(mol K)` and the molar mass
//! `M = 0.0289645 kg/mol`:
//!
//! ```text
//! c   = sqrt(gamma R T / M)      computed as sqrt(K_C T),          K_C = gamma R / M
//! rho = p M / (R T)              computed as p K_RHO / T,          K_RHO = M / R
//! Z   = rho c = p sqrt(gamma M / (R T))   computed as p sqrt(K_Z / T),  K_Z = gamma M / R
//! ```
//!
//! The three constants `K_C`, `K_RHO` and `K_Z` are the `f64` values nearest to the exact
//! quotients; the `f32` functions round them to `f32`. The model has no humidity term and no
//! dispersion: at 293.15 K it gives 343.2 m/s.

use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, finish};

/// The molar mass of water vapour in kg/mol.
pub const MOLAR_MASS_WATER: f64 = 0.018_015_28;

/// The ratio of specific heats of dry air in this model.
pub const HEAT_CAPACITY_RATIO_AIR: f64 = 1.4;
/// The molar gas constant in J/(mol K) (exact in the SI).
pub const MOLAR_GAS_CONSTANT: f64 = 8.314_462_618;
/// The molar mass of dry air in kg/mol in this model.
pub const MOLAR_MASS_AIR: f64 = 0.028_964_5;

/// `gamma R / M` in m^2 / (s^2 K).
const K_C: f64 = 401.879_806_839_406_85;
/// `M / R` in kg K / J.
const K_RHO: f64 = 0.003_483_628_627_699_243_6;
/// `gamma M / R` in kg K / J.
const K_Z: f64 = 0.004_877_080_078_778_941;

/// Tells you how fast sound travels through dry air at a given temperature. Use it before you
/// compute a wavelength or a room echo time.
///
/// The speed of sound in dry air at the temperature `temperature` in kelvin, in m/s.
///
/// # Usage
///
/// Use this dry ideal-gas model to get sound speed in m/s from a finite temperature
/// strictly above 0 K. Convert Celsius to kelvin before calling; humidity is not modeled.
/// Use [`wavelength`] to turn a speed and frequency into a spatial wavelength.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `temperature` that is nonfinite or at most zero.
/// [`Error::NoValue`] if the calculation produces a nonfinite result, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::{speed_of_sound_air, air::{HEAT_CAPACITY_RATIO_AIR,
///     MOLAR_GAS_CONSTANT, MOLAR_MASS_AIR}};
/// let c = speed_of_sound_air(293.15_f64).unwrap();
/// let expected = (HEAT_CAPACITY_RATIO_AIR * MOLAR_GAS_CONSTANT * 293.15 / MOLAR_MASS_AIR).sqrt();
/// assert!((c - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Pass the result as the speed to [`wavelength`], to [`crate::room::sabine_reverberation_time`]
/// and to [`crate::critical_frequency`]. The method is the [ideal
/// gas](https://en.wikipedia.org/wiki/Ideal_gas_law) model of the [speed of
/// sound](https://en.wikipedia.org/wiki/Speed_of_sound). [`speed_of_sound_humid_air`] adds
/// humidity.
///
/// # See also
///
/// - [`wavelength`]: wavelength from sound speed and frequency.
/// - [`air_density`]: density at a temperature and pressure.
/// - [`characteristic_impedance_air`]: impedance rather than speed.
///
/// Citation: `spec/air.yaml` (ideal-gas relations; read: none, locator: missing).
/// Float policy (D45): evaluates in `f64` and rounds once to `T` (published `f64` constants).
///
/// # References
///
/// - published: the equation is in the method section.
/// - Method: `docs/methods/air.md#speed_of_sound_air`.
/// - Gap: no source read for the constants gamma = 1.4 and M = 0.0289645 kg/mol.
pub fn speed_of_sound_air<T: Float>(temperature: T) -> Result<T, Error> {
    check_positive("temperature", temperature)?;
    value(T::from_f64(libm::sqrt(K_C * temperature.to_f64())))
}

/// Tells you the mass of one cubic metre of dry air at a given temperature and absolute pressure.
/// Use it for impedance and for sound models.
///
/// The density of dry air in kg/m^3 at the temperature `temperature` in kelvin and the
/// pressure `pressure` in pascal.
///
/// # Usage
///
/// Use this dry ideal-gas model for density in kg/m³. `temperature` is in kelvin and
/// `pressure` is in pascal; both must be finite and strictly positive.
/// Use absolute pressure, not gauge pressure, and convert Celsius to kelvin.
/// Use [`characteristic_impedance_air`] when you need the product of density and sound speed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `temperature` or `pressure` that is nonfinite or at most zero.
/// [`Error::NoValue`] if the calculation produces a nonfinite result, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::{air_density, air::{MOLAR_GAS_CONSTANT, MOLAR_MASS_AIR}};
/// let rho = air_density(293.15_f64, 101_325.0).unwrap();
/// let expected = 101_325.0 * MOLAR_MASS_AIR / (MOLAR_GAS_CONSTANT * 293.15);
/// assert!((rho - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// [`characteristic_impedance_air`] multiplies this density by the sound speed from
/// [`speed_of_sound_air`]. The method is the [ideal gas
/// law](https://en.wikipedia.org/wiki/Ideal_gas_law). [`humid_air_density`] adds humidity.
///
/// # See also
///
/// - [`speed_of_sound_air`]: sound speed from temperature alone.
/// - [`characteristic_impedance_air`]: the product of density and sound speed.
///
/// Citation: `spec/air.yaml` (ideal-gas relations; read: none, locator: missing).
/// Float policy (D45): evaluates in `f64` and rounds once to `T` (published `f64` constants).
///
/// # References
///
/// - published: the equation is in the method section.
/// - Method: `docs/methods/air.md#air_density`.
/// - Gap: no source read for the constants gamma = 1.4 and M = 0.0289645 kg/mol.
pub fn air_density<T: Float>(temperature: T, pressure: T) -> Result<T, Error> {
    check_positive("temperature", temperature)?;
    check_positive("pressure", pressure)?;
    value(T::from_f64(
        pressure.to_f64() * K_RHO / temperature.to_f64(),
    ))
}

/// Tells you the average molar mass of air that holds some water vapour. Use it as a step towards
/// the speed of sound or the density of humid air.
///
/// Molar mass of humid air for water vapour mole fraction `vapour_fraction`.
///
/// # Usage
///
/// Use this to get the mixture molar mass in kg/mol. `vapour_fraction` is a mole fraction in
/// `[0, 1]`: 0 is dry air and 1 is pure water vapour.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"vapour_fraction"` when the fraction is not finite or outside
/// `[0, 1]`; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::molar_mass_humid_air;
/// assert!(molar_mass_humid_air(0.0_f64).is_ok());
/// ```
///
/// # How it fits
///
/// [`speed_of_sound_humid_air`] and [`humid_air_density`] use this value. A mixture of [ideal
/// gases](https://en.wikipedia.org/wiki/Ideal_gas) has a molar mass that is the mole-fraction
/// average of its parts.
///
/// # See also
///
/// - [`heat_capacity_ratio_humid_air`]: the other mixture property used for sound speed.
/// - [`speed_of_sound_humid_air`]: sound speed that uses this molar mass.
///
/// Citation: `spec/humid_air.yaml` (ideal-gas mixture definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/air.md#molar_mass_humid_air`.
pub fn molar_mass_humid_air<T: Float>(vapour_fraction: T) -> Result<T, Error> {
    check_fraction(vapour_fraction)?;
    value(
        T::from_f64(MOLAR_MASS_AIR)
            + vapour_fraction * T::from_f64(MOLAR_MASS_WATER - MOLAR_MASS_AIR),
    )
}

/// Tells you the ratio of specific heats of air that holds some water vapour. Use it as a step
/// towards the speed of sound in humid air.
///
/// Heat capacity ratio of the ideal humid air mixture.
///
/// # Usage
///
/// Use this to get the dimensionless ratio of specific heats for humid air.
/// `vapour_fraction` is a mole fraction in `[0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"vapour_fraction"` when the fraction is not finite or outside
/// `[0, 1]`; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::heat_capacity_ratio_humid_air;
/// assert!(heat_capacity_ratio_humid_air(0.0_f64).is_ok());
/// ```
///
/// # How it fits
///
/// [`speed_of_sound_humid_air`] uses this ratio with [`molar_mass_humid_air`]. See [heat capacity
/// ratio](https://en.wikipedia.org/wiki/Heat_capacity_ratio) for the meaning of the ratio.
///
/// # See also
///
/// - [`molar_mass_humid_air`]: the mixture molar mass.
/// - [`speed_of_sound_humid_air`]: sound speed that uses this ratio.
///
/// Citation: `spec/humid_air.yaml` (ideal-gas mixture definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/air.md#heat_capacity_ratio_humid_air`.
pub fn heat_capacity_ratio_humid_air<T: Float>(vapour_fraction: T) -> Result<T, Error> {
    check_fraction(vapour_fraction)?;
    value(T::ONE + T::TWO / (T::from_f64(5.0) + vapour_fraction))
}

/// Tells you how fast sound travels in air that holds some water vapour. Use it instead of
/// [`speed_of_sound_air`] when humidity matters.
///
/// Speed of sound in humid air at `temperature` kelvin and vapour mole fraction.
///
/// # Usage
///
/// Use this for sound speed in m/s when humidity matters. `temperature` is in kelvin and
/// must be positive; `vapour_fraction` is a mole fraction in `[0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid temperature or vapour fraction; [`Error::NoValue`]
/// when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::speed_of_sound_humid_air;
/// assert!(speed_of_sound_humid_air(293.15_f64, 0.01).is_ok());
/// ```
///
/// # How it fits
///
/// It uses [`molar_mass_humid_air`] and [`heat_capacity_ratio_humid_air`]. With a vapour fraction
/// of 0 it matches the dry-air model of [`speed_of_sound_air`] for the same gas constants. See
/// [speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound).
///
/// # See also
///
/// - [`speed_of_sound_air`]: the dry-air speed from temperature alone.
/// - [`humid_air_density`]: humid air density.
///
/// Citation: `spec/humid_air.yaml` (ideal-gas mixture definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/air.md#speed_of_sound_humid_air`.
pub fn speed_of_sound_humid_air<T: Float>(temperature: T, vapour_fraction: T) -> Result<T, Error> {
    check_positive("temperature", temperature)?;
    check_fraction(vapour_fraction)?;
    let gamma = T::ONE + T::TWO / (T::from_f64(5.0) + vapour_fraction);
    let mass = T::from_f64(MOLAR_MASS_AIR)
        + vapour_fraction * T::from_f64(MOLAR_MASS_WATER - MOLAR_MASS_AIR);
    value((gamma * T::from_f64(MOLAR_GAS_CONSTANT) * temperature / mass).sqrt())
}

/// Tells you the mass of one cubic metre of humid air at a given temperature, absolute pressure and
/// vapour fraction. Use it instead of [`air_density`] when humidity matters.
///
/// Density of humid air at `temperature` kelvin, `pressure` pascal and vapour mole fraction.
///
/// # Usage
///
/// Use this for density in kg/m³ when humidity matters. `temperature` is in kelvin,
/// `pressure` is absolute pressure in pascal, and `vapour_fraction` is in `[0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid temperature, pressure or vapour fraction;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::humid_air_density;
/// assert!(humid_air_density(293.15_f64, 101_325.0, 0.01).is_ok());
/// ```
///
/// # How it fits
///
/// It uses [`molar_mass_humid_air`] and the [ideal gas
/// law](https://en.wikipedia.org/wiki/Ideal_gas_law). [`speed_of_sound_humid_air`] is the matching
/// sound speed.
///
/// # See also
///
/// - [`air_density`]: the dry-air density.
/// - [`speed_of_sound_humid_air`]: humid air sound speed.
///
/// Citation: `spec/humid_air.yaml` (ideal-gas mixture definitions; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/air.md#humid_air_density`.
pub fn humid_air_density<T: Float>(
    temperature: T,
    pressure: T,
    vapour_fraction: T,
) -> Result<T, Error> {
    check_positive("temperature", temperature)?;
    check_positive("pressure", pressure)?;
    check_fraction(vapour_fraction)?;
    let mass = T::from_f64(MOLAR_MASS_AIR)
        + vapour_fraction * T::from_f64(MOLAR_MASS_WATER - MOLAR_MASS_AIR);
    value(pressure * mass / (T::from_f64(MOLAR_GAS_CONSTANT) * temperature))
}

fn check_fraction<T: Float>(vapour_fraction: T) -> Result<(), Error> {
    if vapour_fraction.is_finite() && vapour_fraction >= T::ZERO && vapour_fraction <= T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "vapour_fraction",
            reason: "must be finite and in [0, 1]",
        })
    }
}

/// Tells you how strongly dry air resists a sound wave, as the product of its density and the speed
/// of sound. Use it to compare sound in air with sound in a wall or a device.
///
/// The characteristic impedance `rho c` of dry air in rayl (Pa s/m) at the temperature
/// `temperature` in kelvin and the pressure `pressure` in pascal.
///
/// # Usage
///
/// Use this dry ideal-gas model for impedance in rayl (Pa s/m), rather than density alone.
/// `temperature` in kelvin and absolute `pressure` in pascal must be finite and strictly positive.
/// Convert Celsius to kelvin; gauge pressure is not the required absolute pressure.
/// Use [`air_density`] when you need mass per unit volume instead.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `temperature` or `pressure` that is nonfinite or at most zero.
/// [`Error::NoValue`] if the calculation produces a nonfinite result, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::{characteristic_impedance_air, air_density, speed_of_sound_air};
/// let z = characteristic_impedance_air(293.15_f64, 101_325.0).unwrap();
/// let expected = air_density(293.15_f64, 101_325.0).unwrap()
///     * speed_of_sound_air(293.15_f64).unwrap();
/// assert!((z - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Pass the result as the impedance to [`crate::partition::mass_law_normal`] and
/// [`crate::partition::mass_law_diffuse`]. It combines [`air_density`] and [`speed_of_sound_air`].
/// See [acoustic impedance](https://en.wikipedia.org/wiki/Acoustic_impedance).
///
/// # See also
///
/// - [`air_density`]: the density factor in impedance.
/// - [`speed_of_sound_air`]: the sound-speed factor in impedance.
///
/// Citation: `spec/air.yaml` (ideal-gas relations; read: none, locator: missing).
/// Float policy (D45): evaluates in `f64` and rounds once to `T` (published `f64` constants).
///
/// # References
///
/// - published: the equation is in the method section.
/// - Method: `docs/methods/air.md#characteristic_impedance_air`.
/// - Gap: no source read for the constants gamma = 1.4 and M = 0.0289645 kg/mol.
pub fn characteristic_impedance_air<T: Float>(temperature: T, pressure: T) -> Result<T, Error> {
    check_positive("temperature", temperature)?;
    check_positive("pressure", pressure)?;
    value(T::from_f64(
        pressure.to_f64() * libm::sqrt(K_Z / temperature.to_f64()),
    ))
}

/// Tells you the length of one sound wave from its speed and its frequency. Use it to size
/// absorbers and to see which room effects start where.
///
/// The wavelength `speed / frequency` of a frequency at a speed of sound (any consistent
/// units, for example m/s and Hz give metres).
///
/// # Usage
///
/// Use this to convert sound speed and frequency to wavelength: m/s and Hz give metres.
/// Both `speed` and `frequency` must be finite and strictly positive.
/// Use frequency in cycles per second, not angular frequency; zero frequency is invalid.
/// Use [`speed_of_sound_air`] first when you have air temperature rather than sound speed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `speed` or `frequency` that is nonfinite or at most zero.
/// [`Error::NoValue`] if the quotient is nonfinite, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::wavelength;
/// let lambda = wavelength(340.0_f64, 1000.0).unwrap();
/// assert_eq!(lambda.to_bits(), 0.34_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Take the speed from [`speed_of_sound_air`]. The relation is the one of the
/// [wavelength](https://en.wikipedia.org/wiki/Wavelength): speed divided by frequency.
///
/// # See also
///
/// - [`speed_of_sound_air`]: sound speed for the dry-air model.
///
/// Citation: `spec/air.yaml` (ideal-gas relations; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/air.md#wavelength`.
pub fn wavelength<T: Float>(speed: T, frequency: T) -> Result<T, Error> {
    check_positive("speed", speed)?;
    check_positive("frequency", frequency)?;
    value(speed / frequency)
}

/// The speed of sound in dry air with the uncertainty of the temperature.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`speed_of_sound_air`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`speed_of_sound_air_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`speed_of_sound_air`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{speed_of_sound_air, speed_of_sound_air_u};
/// let r = speed_of_sound_air_u(Measured::new(293.15_f64, 0.5).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), speed_of_sound_air(293.15_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`speed_of_sound_air`]: the plain function.
/// - [`speed_of_sound_air_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`speed_of_sound_air`]: see the references there.
pub fn speed_of_sound_air_u<T: Float>(
    temperature: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    speed_of_sound_air_propagate([temperature.value()], [temperature.std_dev()], None)
        .map(|p| p.output)
}

/// The speed of sound in dry air with the uncertainty of the temperature. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`speed_of_sound_air`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`speed_of_sound_air`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::speed_of_sound_air_propagate;
/// let p = speed_of_sound_air_propagate([293.15_f64], [0.5], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`speed_of_sound_air_u`]: one measured number for each input.
/// - [`speed_of_sound_air`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`speed_of_sound_air`]: see the references there.
pub fn speed_of_sound_air_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = speed_of_sound_air(values[0])?;
    let [temperature] = values.map(Float::to_f64);
    let gradient = {
        let c = libm::sqrt(K_C * temperature);
        [c / (2.0 * temperature)]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [Limit::new("temperature", Some(0.0), None)],
        gradient,
        extra,
    )
}

/// The density of dry air with the uncertainty of the inputs.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`air_density`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`air_density_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`air_density`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{air_density, air_density_u};
/// let r = air_density_u(Measured::new(293.15_f64, 0.5).unwrap(), Measured::new(101_325.0_f64, 200.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), air_density(293.15_f64, 101_325.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`air_density`]: the plain function.
/// - [`air_density_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`air_density`]: see the references there.
pub fn air_density_u<T: Float>(
    temperature: Measured<T>,
    pressure: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    air_density_propagate(
        [temperature.value(), pressure.value()],
        [temperature.std_dev(), pressure.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The density of dry air with the uncertainty of the inputs. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`air_density`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`air_density`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::air_density_propagate;
/// let p = air_density_propagate([293.15_f64, 101_325.0_f64], [0.5, 200.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`air_density_u`]: one measured number for each input.
/// - [`air_density`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`air_density`]: see the references there.
pub fn air_density_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let value = air_density(values[0], values[1])?;
    let [temperature, pressure] = values.map(Float::to_f64);
    let gradient = {
        let rho = pressure * K_RHO / temperature;
        [-rho / temperature, K_RHO / temperature]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("temperature", Some(0.0), None),
            Limit::new("pressure", Some(0.0), None),
        ],
        gradient,
        extra,
    )
}

/// The molar mass of humid air with the uncertainty of the vapour fraction.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`molar_mass_humid_air`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`molar_mass_humid_air_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`molar_mass_humid_air`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{molar_mass_humid_air, molar_mass_humid_air_u};
/// let r = molar_mass_humid_air_u(Measured::new(0.01_f64, 0.002).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), molar_mass_humid_air(0.01_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`molar_mass_humid_air`]: the plain function.
/// - [`molar_mass_humid_air_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`molar_mass_humid_air`]: see the references there.
pub fn molar_mass_humid_air_u<T: Float>(
    vapour_fraction: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    molar_mass_humid_air_propagate([vapour_fraction.value()], [vapour_fraction.std_dev()], None)
        .map(|p| p.output)
}

/// The molar mass of humid air with the uncertainty of the vapour fraction. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`molar_mass_humid_air`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`molar_mass_humid_air`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::molar_mass_humid_air_propagate;
/// let p = molar_mass_humid_air_propagate([0.01_f64], [0.002], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`molar_mass_humid_air_u`]: one measured number for each input.
/// - [`molar_mass_humid_air`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`molar_mass_humid_air`]: see the references there.
pub fn molar_mass_humid_air_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = molar_mass_humid_air(values[0])?;
    let [_vapour_fraction] = values.map(Float::to_f64);
    let gradient = { [MOLAR_MASS_WATER - MOLAR_MASS_AIR] };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [Limit::new("vapour_fraction", Some(0.0), Some(1.0))],
        gradient,
        extra,
    )
}

/// The heat capacity ratio of humid air with the uncertainty of the vapour fraction.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`heat_capacity_ratio_humid_air`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`heat_capacity_ratio_humid_air_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`heat_capacity_ratio_humid_air`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{heat_capacity_ratio_humid_air, heat_capacity_ratio_humid_air_u};
/// let r = heat_capacity_ratio_humid_air_u(Measured::new(0.01_f64, 0.002).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), heat_capacity_ratio_humid_air(0.01_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`heat_capacity_ratio_humid_air`]: the plain function.
/// - [`heat_capacity_ratio_humid_air_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`heat_capacity_ratio_humid_air`]: see the references there.
pub fn heat_capacity_ratio_humid_air_u<T: Float>(
    vapour_fraction: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    heat_capacity_ratio_humid_air_propagate(
        [vapour_fraction.value()],
        [vapour_fraction.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The heat capacity ratio of humid air with the uncertainty of the vapour fraction. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`heat_capacity_ratio_humid_air`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`heat_capacity_ratio_humid_air`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::heat_capacity_ratio_humid_air_propagate;
/// let p = heat_capacity_ratio_humid_air_propagate([0.01_f64], [0.002], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`heat_capacity_ratio_humid_air_u`]: one measured number for each input.
/// - [`heat_capacity_ratio_humid_air`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`heat_capacity_ratio_humid_air`]: see the references there.
pub fn heat_capacity_ratio_humid_air_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let value = heat_capacity_ratio_humid_air(values[0])?;
    let [vapour_fraction] = values.map(Float::to_f64);
    let gradient = { [-2.0 / ((5.0 + vapour_fraction) * (5.0 + vapour_fraction))] };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [Limit::new("vapour_fraction", Some(0.0), Some(1.0))],
        gradient,
        extra,
    )
}

/// The speed of sound in humid air with the uncertainty of the inputs.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`speed_of_sound_humid_air`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`speed_of_sound_humid_air_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`speed_of_sound_humid_air`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{speed_of_sound_humid_air, speed_of_sound_humid_air_u};
/// let r = speed_of_sound_humid_air_u(Measured::new(293.15_f64, 0.5).unwrap(), Measured::new(0.01_f64, 0.002).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), speed_of_sound_humid_air(293.15_f64, 0.01_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`speed_of_sound_humid_air`]: the plain function.
/// - [`speed_of_sound_humid_air_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`speed_of_sound_humid_air`]: see the references there.
pub fn speed_of_sound_humid_air_u<T: Float>(
    temperature: Measured<T>,
    vapour_fraction: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    speed_of_sound_humid_air_propagate(
        [temperature.value(), vapour_fraction.value()],
        [temperature.std_dev(), vapour_fraction.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The speed of sound in humid air with the uncertainty of the inputs. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`speed_of_sound_humid_air`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`speed_of_sound_humid_air`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::speed_of_sound_humid_air_propagate;
/// let p = speed_of_sound_humid_air_propagate([293.15_f64, 0.01_f64], [0.5, 0.002], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`speed_of_sound_humid_air_u`]: one measured number for each input.
/// - [`speed_of_sound_humid_air`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`speed_of_sound_humid_air`]: see the references there.
pub fn speed_of_sound_humid_air_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let value = speed_of_sound_humid_air(values[0], values[1])?;
    let [temperature, vapour_fraction] = values.map(Float::to_f64);
    let gradient = {
        let gamma = 1.0 + 2.0 / (5.0 + vapour_fraction);
        let dm = MOLAR_MASS_WATER - MOLAR_MASS_AIR;
        let mass = MOLAR_MASS_AIR + vapour_fraction * dm;
        let c = libm::sqrt(gamma * MOLAR_GAS_CONSTANT * temperature / mass);
        let dgamma = -2.0 / ((5.0 + vapour_fraction) * (5.0 + vapour_fraction));
        [
            c / (2.0 * temperature),
            0.5 * c * (dgamma / gamma - dm / mass),
        ]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("temperature", Some(0.0), None),
            Limit::new("vapour_fraction", Some(0.0), Some(1.0)),
        ],
        gradient,
        extra,
    )
}

/// The density of humid air with the uncertainty of the inputs.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`humid_air_density`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`humid_air_density_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`humid_air_density`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{humid_air_density, humid_air_density_u};
/// let r = humid_air_density_u(Measured::new(293.15_f64, 0.5).unwrap(), Measured::new(101_325.0_f64, 200.0).unwrap(), Measured::new(0.01_f64, 0.002).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), humid_air_density(293.15_f64, 101_325.0_f64, 0.01_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`humid_air_density`]: the plain function.
/// - [`humid_air_density_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`humid_air_density`]: see the references there.
pub fn humid_air_density_u<T: Float>(
    temperature: Measured<T>,
    pressure: Measured<T>,
    vapour_fraction: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    humid_air_density_propagate(
        [
            temperature.value(),
            pressure.value(),
            vapour_fraction.value(),
        ],
        [
            temperature.std_dev(),
            pressure.std_dev(),
            vapour_fraction.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The density of humid air with the uncertainty of the inputs. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`humid_air_density`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`humid_air_density`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::humid_air_density_propagate;
/// let p = humid_air_density_propagate([293.15_f64, 101_325.0_f64, 0.01_f64], [0.5, 200.0, 0.002], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`humid_air_density_u`]: one measured number for each input.
/// - [`humid_air_density`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`humid_air_density`]: see the references there.
pub fn humid_air_density_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let value = humid_air_density(values[0], values[1], values[2])?;
    let [temperature, pressure, vapour_fraction] = values.map(Float::to_f64);
    let gradient = {
        let dm = MOLAR_MASS_WATER - MOLAR_MASS_AIR;
        let mass = MOLAR_MASS_AIR + vapour_fraction * dm;
        let rt = MOLAR_GAS_CONSTANT * temperature;
        [
            -pressure * mass / (rt * temperature),
            mass / rt,
            pressure * dm / rt,
        ]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("temperature", Some(0.0), None),
            Limit::new("pressure", Some(0.0), None),
            Limit::new("vapour_fraction", Some(0.0), Some(1.0)),
        ],
        gradient,
        extra,
    )
}

/// The characteristic impedance of dry air with the uncertainty of the inputs.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`characteristic_impedance_air`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`characteristic_impedance_air_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`characteristic_impedance_air`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{characteristic_impedance_air, characteristic_impedance_air_u};
/// let r = characteristic_impedance_air_u(Measured::new(293.15_f64, 0.5).unwrap(), Measured::new(101_325.0_f64, 200.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), characteristic_impedance_air(293.15_f64, 101_325.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`characteristic_impedance_air`]: the plain function.
/// - [`characteristic_impedance_air_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`characteristic_impedance_air`]: see the references there.
pub fn characteristic_impedance_air_u<T: Float>(
    temperature: Measured<T>,
    pressure: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    characteristic_impedance_air_propagate(
        [temperature.value(), pressure.value()],
        [temperature.std_dev(), pressure.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The characteristic impedance of dry air with the uncertainty of the inputs. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`characteristic_impedance_air`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`characteristic_impedance_air`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::characteristic_impedance_air_propagate;
/// let p = characteristic_impedance_air_propagate([293.15_f64, 101_325.0_f64], [0.5, 200.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`characteristic_impedance_air_u`]: one measured number for each input.
/// - [`characteristic_impedance_air`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`characteristic_impedance_air`]: see the references there.
pub fn characteristic_impedance_air_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let value = characteristic_impedance_air(values[0], values[1])?;
    let [temperature, pressure] = values.map(Float::to_f64);
    let gradient = {
        let k = libm::sqrt(K_Z / temperature);
        [-pressure * k / (2.0 * temperature), k]
    };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("temperature", Some(0.0), None),
            Limit::new("pressure", Some(0.0), None),
        ],
        gradient,
        extra,
    )
}

/// The wavelength of a sound with the uncertainty of the speed and the frequency.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input of [`wavelength`], in the same order. The value has the
/// same bits as the plain result. Inputs are independent; use [`wavelength_propagate`] for linked
/// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
/// leaves its range.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`wavelength`] fails; [`UncertainError::Unavailable`] when the
/// derivative or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::air::{wavelength, wavelength_u};
/// let r = wavelength_u(Measured::new(343.0_f64, 2.0).unwrap(), Measured::new(1000.0_f64, 5.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), wavelength(343.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`wavelength`]: the plain function.
/// - [`wavelength_propagate`]: arrays and a correlation matrix.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`wavelength`]: see the references there.
pub fn wavelength_u<T: Float>(
    speed: Measured<T>,
    frequency: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    wavelength_propagate(
        [speed.value(), frequency.value()],
        [speed.std_dev(), frequency.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The wavelength of a sound with the uncertainty of the speed and the frequency. Arrays form, with the full gradient and an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` are in the order of the arguments of [`wavelength`]. `correlation` is
/// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
/// gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::Plain`] when [`wavelength`] fails; [`UncertainError::BadStdDev`] for a negative,
/// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
/// valid; [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::air::wavelength_propagate;
/// let p = wavelength_propagate([343.0_f64, 1000.0_f64], [2.0, 5.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`wavelength_u`]: one measured number for each input.
/// - [`wavelength`]: the plain function.
///
/// Citation: `spec/air.yaml` (derivatives of the formula of the plain function; read: none, locator: missing).
/// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
///
/// # References
///
/// Same as [`wavelength`]: see the references there.
pub fn wavelength_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let value = wavelength(values[0], values[1])?;
    let [speed, frequency] = values.map(Float::to_f64);
    let gradient = { [1.0 / frequency, -speed / (frequency * frequency)] };
    let extra = None;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("speed", Some(0.0), None),
            Limit::new("frequency", Some(0.0), None),
        ],
        gradient,
        extra,
    )
}

#[cfg(test)]
mod tests {
    use super::{
        HEAT_CAPACITY_RATIO_AIR, K_C, K_RHO, K_Z, MOLAR_GAS_CONSTANT, MOLAR_MASS_AIR, air_density,
        characteristic_impedance_air, speed_of_sound_air, wavelength,
    };
    use crate::error::Error;
    use crate::float::Float;

    fn close(a: f64, b: f64) -> bool {
        Float::abs(a - b) <= 4.0 * f64::EPSILON * Float::abs(b)
    }

    #[test]
    fn constants_follow_from_the_model() {
        let (g, r, m) = (HEAT_CAPACITY_RATIO_AIR, MOLAR_GAS_CONSTANT, MOLAR_MASS_AIR);
        assert!(close(K_C, g * r / m));
        assert!(close(K_RHO, m / r));
        assert!(close(K_Z, g * m / r));
    }

    #[test]
    fn impedance_is_density_times_speed() {
        for t in [200.0_f64, 293.15, 400.0] {
            let z = characteristic_impedance_air(t, 101_325.0).unwrap();
            let rc = air_density(t, 101_325.0).unwrap() * speed_of_sound_air(t).unwrap();
            assert!(Float::abs(z - rc) <= 8.0 * f64::EPSILON * z);
        }
    }

    #[test]
    fn errors() {
        assert!(matches!(
            speed_of_sound_air(0.0_f64),
            Err(Error::InvalidInput {
                name: "temperature",
                ..
            })
        ));
        assert!(matches!(
            air_density(300.0_f32, f32::NAN),
            Err(Error::InvalidInput {
                name: "pressure",
                ..
            })
        ));
        assert!(matches!(
            wavelength(f64::MAX, 1e-300),
            Err(Error::NoValue { .. })
        ));
    }
}
