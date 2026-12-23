//! Sound insulation of a single partition: the mass law at normal incidence and in a diffuse
//! field with a limit angle, and the critical (coincidence) frequency of a plate.
//!
//! Implements row `MASS-LAW-AND-CRITICAL-FREQUENCY`; see `spec/partition.yaml` and
//! the fixture replays and properties in `tests/partition.rs`.
//!
//! Public signatures (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn mass_law_normal<T: Float>(surface_mass: T, frequency: T, impedance: T) -> Result<T, Error>
//! pub fn mass_law_diffuse<T: Float>(surface_mass: T, frequency: T, impedance: T, limit_angle: T) -> Result<T, Error>
//! pub fn critical_frequency<T: Float>(speed: T, thickness: T, young_modulus: T, density: T, poisson_ratio: T) -> Result<T, Error>
//! ```
//!
//! A limp wall of surface mass `m` (kg/m^2) between two fluids of characteristic impedance
//! `Z` (rayl) at the frequency `f` (Hz): with `a = pi f m / Z`, the transmission coefficient at
//! the angle of incidence `theta` is `1 / (1 + (a cos theta)^2)`. The normal-incidence
//! transmission loss is `TL0 = 10 log10(1 + a^2)` dB. The diffuse-field transmission loss is
//! `-10 log10(tau)` with tau the average over incidence angles from 0 to `limit_angle`
//! (radians, weight `sin theta cos theta`), in closed form
//! `tau = ln((1 + a^2) / (1 + a^2 cos^2 theta_l)) / (a^2 sin^2 theta_l)`. The critical
//! frequency of a plate of thickness `h`, Young's modulus `E`, density `rho` and Poisson's
//! ratio `nu` in a fluid of sound speed `c` is `fc = (c^2 / (2 pi h)) sqrt(12 rho (1 - nu^2) / E)`.
//!
//! Inputs, checked first in the order of the arguments: `surface_mass`, `frequency`,
//! `impedance`, `speed`, `thickness`, `young_modulus`, `density` finite and greater than 0
//! (`crate::error::check_positive`); `limit_angle` finite, greater than 0 and at most
//! `T::PI * T::HALF`, else `Error::InvalidInput` `"limit_angle"`; `poisson_ratio` finite, at
//! least 0 and less than 1, else `Error::InvalidInput` `"poisson_ratio"`. `Error::NoValue`: a
//! value of `a`, `q` (below) or of the result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::TEN / T::LN_10`:
//!
//! ```text
//! a = ((pi f) m) / Z
//! TL0 = k ln_1p(a a)                         when a <= 1
//! TL0 = 20 log10(a) + k ln_1p(y y), y = 1/a,  when a > 1
//! diffuse: x = a sin(theta_l); y = a cos(theta_l); q = x x
//!   q < T::MIN_POSITIVE: 0;   else u = q / (1 + y y); tau = ln_1p(u) / q; TL = -10 log10(tau)
//! fc: w = (12 rho ((1 - nu) (1 + nu))) / E;   fc = ((c c) / ((2 pi) h)) sqrt(w)
//! ```
//!
//! The `ln_1p` forms keep a small transmission loss accurate (the textbook `log10(1 + a^2)`
//! cancels for a small `a`).

use crate::error::{Error, check_non_negative, check_positive, invalid, value};
use crate::float::Float;

/// Tells you how much sound a limp wall stops when the sound hits it straight on, in dB. A heavier
/// wall and a higher frequency give more loss.
///
/// Normal-incidence transmission loss of a limp wall, in decibels.
///
/// # Usage
///
/// Use for the normal-incidence mass-law loss of a limp wall; use
/// [`mass_law_diffuse`] for an angular average instead. `surface_mass` (kg/m²),
/// `frequency` (Hz) and fluid `impedance` (rayl) must all be finite and positive.
/// Use mass per area, not total wall mass. This model omits plate coincidence;
/// [`critical_frequency`] estimates where coincidence occurs.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `surface_mass`,
/// `frequency` or `impedance`, checked in that order. [`Error::NoValue`] if
/// `a = pi * frequency * surface_mass / impedance` or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::mass_law_normal;
/// let loss = mass_law_normal(10.0_f64, 1000.0, 413.0).unwrap();
/// let a = core::f64::consts::PI * 1000.0 * 10.0 / 413.0;
/// let expected = 10.0 * (1.0 + a * a).log10();
/// assert!((loss - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// [`mass_law_diffuse`] is the version for sound from all directions. Take the impedance from
/// [`crate::air::characteristic_impedance_air`]. [`critical_frequency`] shows where a real plate
/// does worse. See [soundproofing](https://en.wikipedia.org/wiki/Soundproofing).
///
/// # See also
///
/// [`mass_law_diffuse`] averages incidence angles; [`critical_frequency`] estimates plate coincidence;
/// [`crate::characteristic_impedance_air`] supplies dry-air impedance.
///
/// Citation: `spec/partition.yaml` (mass law, coincidence; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn mass_law_normal<T: Float>(surface_mass: T, frequency: T, impedance: T) -> Result<T, Error> {
    check_positive("surface_mass", surface_mass)?;
    check_positive("frequency", frequency)?;
    check_positive("impedance", impedance)?;
    let a = value(((T::PI * frequency) * surface_mass) / impedance)?;
    let k = T::TEN / T::LN_10;
    let loss = if a <= T::ONE {
        k * (a * a).ln_1p()
    } else {
        let y = T::ONE / a;
        T::from_f64(20.0) * a.log10() + k * (y * y).ln_1p()
    };
    value(loss)
}

/// Tells you how much sound a limp wall stops when the sound comes from all directions, as in a
/// room, in dB. The angle limit is in radians.
///
/// Diffuse-field transmission loss of a limp wall, in decibels.
///
/// # Usage
///
/// Use for the mass-law loss of a limp wall in a diffuse field up to `limit_angle`;
/// use [`mass_law_normal`] for normal incidence. `surface_mass` (kg/m²), `frequency`
/// (Hz) and fluid `impedance` (rayl) must be finite and positive. `limit_angle` is
/// finite in `(0, pi/2]`, with the upper bound rounded to `T`; pass radians, not degrees.
/// Use mass per area, not total mass. If `a² sin²(limit_angle)` is below the smallest
/// normal value of `T`, the returned loss is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `surface_mass`,
/// `frequency`, `impedance` or `limit_angle`, or an angle above `pi/2`.
/// [`Error::NoValue`] if `a = pi * frequency * surface_mass / impedance`,
/// `a² sin²(limit_angle)` or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::mass_law_diffuse;
/// let loss = mass_law_diffuse(10.0_f64, 1000.0, 413.0, core::f64::consts::FRAC_PI_2).unwrap();
/// let a = core::f64::consts::PI * 1000.0 * 10.0 / 413.0;
/// let expected = -10.0 * ((1.0 + a * a).ln() / (a * a)).log10();
/// assert!((loss - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// [`mass_law_normal`] is the straight-on case. Take the impedance from
/// [`crate::air::characteristic_impedance_air`]. See
/// [soundproofing](https://en.wikipedia.org/wiki/Soundproofing).
///
/// # See also
///
/// [`mass_law_normal`] uses normal incidence; [`critical_frequency`] estimates plate coincidence;
/// [`crate::characteristic_impedance_air`] supplies dry-air impedance.
///
/// Citation: `spec/partition.yaml` (mass law, coincidence; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn mass_law_diffuse<T: Float>(
    surface_mass: T,
    frequency: T,
    impedance: T,
    limit_angle: T,
) -> Result<T, Error> {
    check_positive("surface_mass", surface_mass)?;
    check_positive("frequency", frequency)?;
    check_positive("impedance", impedance)?;
    check_positive("limit_angle", limit_angle)?;
    if limit_angle > T::PI * T::HALF {
        return Err(invalid("limit_angle", "must be at most pi / 2"));
    }
    let a = value(((T::PI * frequency) * surface_mass) / impedance)?;
    let x = a * limit_angle.sin();
    let y = a * limit_angle.cos();
    let q = value(x * x)?;
    if q < T::MIN_POSITIVE {
        return Ok(T::ZERO);
    }
    let u = q / (T::ONE + y * y);
    let tau = u.ln_1p() / q;
    value(-T::TEN * tau.log10())
}

/// Tells you the frequency at which a thin plate lets much more sound through, in Hz. Use it to
/// avoid weak spots in a wall.
///
/// Critical (coincidence) frequency of a plate, in Hz for SI inputs.
///
/// # Usage
///
/// Use to estimate the coincidence frequency of a plate; use [`mass_law_normal`]
/// or [`mass_law_diffuse`] for limp-wall transmission loss instead.
/// `speed` (m/s), `thickness` (m), `young_modulus` (Pa) and `density` (kg/m³)
/// must be finite and positive; dimensionless `poisson_ratio` must be finite in `[0, 1)`.
/// Convert thickness to metres, not millimetres; density is volume density,
/// not surface mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `speed`, `thickness`,
/// `young_modulus` or `density`, or nonfinite `poisson_ratio` or one outside `[0, 1)`.
/// [`Error::NoValue`] if the computed frequency is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::critical_frequency;
/// let fc = critical_frequency(343.0_f64, 0.01, 2.0e11, 7800.0, 0.3).unwrap();
/// let expected = 343.0_f64.powi(2) / (2.0 * core::f64::consts::PI * 0.01)
///     * (12.0_f64 * 7800.0 * (1.0 - 0.3 * 0.3) / 2.0e11).sqrt();
/// assert!((fc - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Take the speed from [`crate::air::speed_of_sound_air`]. The mass-law functions
/// [`mass_law_normal`] and [`mass_law_diffuse`] do not show this weak spot. The method is [plate
/// theory](https://en.wikipedia.org/wiki/Plate_theory) with [Young's
/// modulus](https://en.wikipedia.org/wiki/Young%27s_modulus) and [Poisson's
/// ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio).
///
/// # See also
///
/// [`mass_law_normal`] and [`mass_law_diffuse`] estimate limp-wall loss;
/// [`crate::speed_of_sound_air`] supplies dry-air sound speed.
///
/// Citation: `spec/partition.yaml` (mass law, coincidence; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn critical_frequency<T: Float>(
    speed: T,
    thickness: T,
    young_modulus: T,
    density: T,
    poisson_ratio: T,
) -> Result<T, Error> {
    check_positive("speed", speed)?;
    check_positive("thickness", thickness)?;
    check_positive("young_modulus", young_modulus)?;
    check_positive("density", density)?;
    check_non_negative("poisson_ratio", poisson_ratio)?;
    if poisson_ratio >= T::ONE {
        return Err(invalid("poisson_ratio", "must be less than 1"));
    }
    let w = (T::from_f64(12.0) * density * ((T::ONE - poisson_ratio) * (T::ONE + poisson_ratio)))
        / young_modulus;
    value(((speed * speed) / ((T::TWO * T::PI) * thickness)) * w.sqrt())
}
