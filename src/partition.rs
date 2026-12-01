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

/// Normal-incidence transmission loss of a limp wall, in decibels.
///
/// With surface mass `m` in kg/m², frequency `f` in Hz and fluid impedance `Z` in
/// rayl, returns `10 log10(1 + a²)`, where `a = pi f m / Z`, using stable `ln_1p`
/// forms. All three inputs must be finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] if `a` or the result is not finite.
///
/// # Example
///
/// ```
/// let loss = ricemath_acoustics::partition::mass_law_normal(
///     1.0_f64, 1.0, core::f64::consts::PI,
/// ).unwrap();
/// assert!((loss - 3.010_299_956_639_812).abs() < 1e-12);
/// ```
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

/// Diffuse-field transmission loss of a limp wall, in decibels.
///
/// With `a = pi f m / Z`, returns `-10 log10(tau)` for
/// `tau = ln((1 + a²) / (1 + a² cos²(theta))) / (a² sin²(theta))`.
/// The angular average has weight `sin(theta) cos(theta)`; stable `ln_1p` forms
/// evaluate it, with zero loss when `a² sin²(theta)` is below the smallest normal
/// value. Surface mass (kg/m²), frequency (Hz) and impedance (rayl) must be finite
/// and positive. The limit angle in radians must be finite and in `(0, pi/2]`,
/// with the upper bound rounded to the input type.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] if `a`, `a² sin²(theta)` or the result is not finite.
///
/// # Example
///
/// ```
/// let loss = ricemath_acoustics::partition::mass_law_diffuse(
///     1.0_f64, 1.0, core::f64::consts::PI, core::f64::consts::FRAC_PI_2,
/// ).unwrap();
/// assert!((loss - 1.591_745_389_548_616).abs() < 1e-12);
/// ```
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

/// Critical (coincidence) frequency of a plate, in Hz for SI inputs.
///
/// Returns `(c² / (2 pi h)) sqrt(12 rho (1 - nu²) / E)` for sound speed `c`
/// (m/s), thickness `h` (m), Young's modulus `E` (Pa), density `rho` (kg/m³)
/// and Poisson's ratio `nu`. The first four inputs must be finite and positive;
/// Poisson's ratio must be finite and in `[0, 1)`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// let fc = ricemath_acoustics::partition::critical_frequency(
///     1.0_f64, 1.0, 12.0, 1.0, 0.0,
/// ).unwrap();
/// assert!((fc - core::f64::consts::FRAC_1_PI * 0.5).abs() < 1e-15);
/// ```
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
