//! Sound insulation of a single partition: the mass law at normal incidence and in a diffuse
//! field with a limit angle, and the critical (coincidence) frequency of a plate.
//!
//! Status: planned. Row `MASS-LAW-AND-CRITICAL-FREQUENCY` writes this module and its test file
//! `tests/partition.rs`, and sets `status: implemented` in `spec/partition.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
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
