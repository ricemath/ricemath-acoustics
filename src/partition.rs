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
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/partition.md#mass_law_normal`.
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
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/partition.md#mass_law_diffuse`.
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
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/partition.md#critical_frequency`.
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

// ---- Uncertain forms (`_u`, `_propagate`) ----

use crate::uncertain::{
    Limit, Measured, Propagated, Uncertain, UncertainError, corner_or_jump, finish, u_forms,
};

const K10: f64 = 10.0 / core::f64::consts::LN_10;

fn mass_law_normal_core<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let value = mass_law_normal(values[0], values[1], values[2])?;
    let [m, f, z] = values.map(Float::to_f64);
    let a = core::f64::consts::PI * f * m / z;
    let aa = a * a;
    // w = a^2 / (1 + a^2), without overflow.
    let w = if a <= 1.0 {
        aa / (1.0 + aa)
    } else {
        1.0 / (1.0 + 1.0 / aa)
    };
    let g = 2.0 * K10 * w;
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("surface_mass", Some(0.0), None),
            Limit::new("frequency", Some(0.0), None),
            Limit::new("impedance", Some(0.0), None),
        ],
        [g / m, g / f, -g / z],
        None,
    )
}

u_forms!(
    "partition",
    mass_law_normal,
    mass_law_normal_u,
    mass_law_normal_propagate,
    mass_law_normal_core,
    3,
    [surface_mass, frequency, impedance],
    "The mass-law transmission loss at normal incidence",
    "Measured::new(10.0_f64, 0.5).unwrap(), Measured::new(500.0, 5.0).unwrap(), Measured::new(413.0, 4.0).unwrap()",
    "10.0_f64, 500.0, 413.0",
    "[10.0_f64, 500.0, 413.0]",
    "[0.5, 5.0, 4.0]"
);

/// Returns `tau` of the diffuse field, its derivative with respect to `A = a^2` and its
/// derivative with respect to the limit angle.
fn diffuse_tau(a2: f64, theta: f64) -> (f64, f64, f64) {
    let (s, c) = (libm::sin(theta), libm::cos(theta));
    let cc = c * c;
    if a2 < 1e-3 {
        // Series in A: tau = sum (-1)^(n+1) A^(n-1) S_n / n, S_n = sum_{j<n} C^j.
        let (mut tau, mut d_a, mut d_c) = (0.0, 0.0, 0.0);
        let mut power = 1.0; // A^(n-1)
        let mut prev = 0.0; // A^(n-2)
        let mut sign = 1.0;
        for n in 1..=14_u32 {
            let nf = f64::from(n);
            let (mut sn, mut dsn, mut cj) = (0.0, 0.0, 1.0);
            for j in 0..n {
                sn += cj;
                if j + 1 < n {
                    dsn += f64::from(j + 1) * cj;
                }
                cj *= cc;
            }
            tau += sign * power * sn / nf;
            d_c += sign * power * dsn / nf;
            if n >= 2 {
                d_a += sign * (nf - 1.0) * prev * sn / nf;
            }
            prev = power;
            power *= a2;
            sign = -sign;
        }
        return (tau, d_a, d_c * (-2.0 * s * c));
    }
    let big = libm::log1p(a2 * (s * s) / (1.0 + a2 * cc));
    let tau = big / (a2 * s * s);
    let d_a = 1.0 / (a2 * (1.0 + a2) * (1.0 + a2 * cc)) - tau / a2;
    let d_theta = (2.0 * c / s) * (1.0 / (1.0 + a2 * cc) - tau);
    (tau, d_a, d_theta)
}

fn mass_law_diffuse_core<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let value = mass_law_diffuse(values[0], values[1], values[2], values[3])?;
    let [m, f, z, theta] = values.map(Float::to_f64);
    let a = core::f64::consts::PI * f * m / z;
    let a2 = a * a;
    let (tau, d_a2, d_theta) = diffuse_tau(a2, theta);
    let dl_da2 = -K10 / tau * d_a2;
    let dl_dtheta = -K10 / tau * d_theta;
    let gradient = [
        dl_da2 * 2.0 * a2 / m,
        dl_da2 * 2.0 * a2 / f,
        -dl_da2 * 2.0 * a2 / z,
        dl_dtheta,
    ];
    let p = finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("surface_mass", Some(0.0), None),
            Limit::new("frequency", Some(0.0), None),
            Limit::new("impedance", Some(0.0), None),
            Limit::new("limit_angle", Some(0.0), Some(core::f64::consts::FRAC_PI_2)),
        ],
        gradient,
        None,
    )?;
    if p.output.std_dev <= T::ZERO {
        return Ok(p);
    }
    // Seam: the plain function returns 0 when q = (a sin(theta))^2 is below the smallest positive
    // number. q is near that seam when it is clamped or within 2 standard deviations of it.
    let s = libm::sin(theta);
    let q = a2 * s * s;
    let q_gradient = [
        2.0 * q / m,
        2.0 * q / f,
        -2.0 * q / z,
        2.0 * a2 * s * libm::cos(theta),
    ];
    let mut u = [0.0_f64; 4];
    for (dest, src) in u.iter_mut().zip(std_devs) {
        *dest = src.to_f64();
    }
    let r = correlation.map(|c| c.map(|row| row.map(Float::to_f64)));
    let sd_q = crate::uncertain::combine(&q_gradient, &u, r.as_ref()).unwrap_or(f64::INFINITY);
    let clamped = q < T::MIN_POSITIVE.to_f64();
    if !clamped && q > 2.0 * sd_q {
        return Ok(p);
    }
    // At the seam the loss of the formula is the loss for theta -> 0: 10 log10(1 + y^2).
    let y = a * libm::cos(theta);
    let step = K10 * libm::log1p(y * y);
    corner_or_jump(
        p,
        step,
        "limit_angle",
        "the formula clamps the loss to 0 for a tiny angle and the real loss is not 0 there",
    )
}

u_forms!(
    "partition",
    mass_law_diffuse,
    mass_law_diffuse_u,
    mass_law_diffuse_propagate,
    mass_law_diffuse_core,
    4,
    [surface_mass, frequency, impedance, limit_angle],
    "The mass-law transmission loss in a diffuse field",
    "Measured::new(10.0_f64, 0.5).unwrap(), Measured::new(500.0, 5.0).unwrap(), Measured::new(413.0, 4.0).unwrap(), Measured::new(1.3, 0.02).unwrap()",
    "10.0_f64, 500.0, 413.0, 1.3",
    "[10.0_f64, 500.0, 413.0, 1.3]",
    "[0.5, 5.0, 4.0, 0.02]"
);

fn critical_frequency_core<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let value = critical_frequency(values[0], values[1], values[2], values[3], values[4])?;
    let [c, h, e, rho, nu] = values.map(Float::to_f64);
    let fc = c * c / (2.0 * core::f64::consts::PI * h)
        * libm::sqrt(12.0 * rho * (1.0 - nu) * (1.0 + nu) / e);
    finish(
        value,
        values,
        std_devs,
        correlation,
        [
            Limit::new("speed", Some(0.0), None),
            Limit::new("thickness", Some(0.0), None),
            Limit::new("young_modulus", Some(0.0), None),
            Limit::new("density", Some(0.0), None),
            Limit::new("poisson_ratio", Some(0.0), Some(1.0)),
        ],
        [
            2.0 * fc / c,
            -fc / h,
            -0.5 * fc / e,
            0.5 * fc / rho,
            -fc * nu / ((1.0 - nu) * (1.0 + nu)),
        ],
        None,
    )
}

u_forms!(
    "partition",
    critical_frequency,
    critical_frequency_u,
    critical_frequency_propagate,
    critical_frequency_core,
    5,
    [speed, thickness, young_modulus, density, poisson_ratio],
    "The critical frequency of a plate",
    "Measured::new(343.0_f64, 1.0).unwrap(), Measured::new(0.012, 0.0005).unwrap(), Measured::new(7.0e10, 1.0e9).unwrap(), Measured::new(2500.0, 50.0).unwrap(), Measured::new(0.22, 0.01).unwrap()",
    "343.0_f64, 0.012, 7.0e10, 2500.0, 0.22",
    "[343.0_f64, 0.012, 7.0e10, 2500.0, 0.22]",
    "[1.0, 0.0005, 1.0e9, 50.0, 0.01]"
);

#[rustfmt::skip]
#[path = "generated/partition.rs"]
mod forms;
pub use forms::*;
