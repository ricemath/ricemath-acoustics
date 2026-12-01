//! The A, C and Z frequency weightings of a sound level meter, in decibels, from the pole
//! frequencies of the weighting equations.
//!
//! Status: planned. Row `FREQUENCY-WEIGHTING` writes this module and its test file
//! `tests/weighting.rs`, and sets `status: implemented` in `spec/weighting.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn a_weighting<T: Float>(frequency: T) -> Result<T, Error>
//! pub fn c_weighting<T: Float>(frequency: T) -> Result<T, Error>
//! pub fn frequency_weighting<T: Float>(weighting: Weighting, frequency: T) -> Result<T, Error>
//! ```
//!
//! `Weighting` is `crate::Weighting` (`src/types.rs`); `Weighting::Z` gives 0 at every valid
//! frequency. Input: `frequency` (hertz) finite and greater than 0, else `Error::InvalidInput`
//! `"frequency"` (`crate::error::check_positive`).
//!
//! The pole frequencies follow from `fr = 1000`, `fL = 10^1.5`, `fH = 10^3.9`, `D = sqrt(1/2)`
//! and `fA = 10^2.45`: `b = (fr^2 + fL^2 fH^2 / fr^2 - D (fL^2 + fH^2)) / (1 - D)`,
//! `c = fL^2 fH^2`, `f1 = sqrt((-b - sqrt(b^2 - 4c)) / 2)`, `f4 = sqrt((-b + sqrt(b^2 - 4c)) / 2)`,
//! `f2 = (3 - sqrt 5) fA / 2`, `f3 = (3 + sqrt 5) fA / 2`. Use these `f64` constants (nearest
//! values, checked against mpmath in the seed session): `f1 = 20.598_997_057_568_145`,
//! `f2 = 107.652_648_643_046_28`, `f3 = 737.862_230_736_289_9`, `f4 = 12_194.217_147_998_01`.
//! The normalization constants are `A1000 = -2.000` dB and `C1000 = -0.062` dB (the values
//! that the weighting equations state, rounded to 0.001 dB; so the A weighting at 1000 Hz is
//! `0.000_344` dB, not exactly 0).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::TEN / T::LN_10` and the private helper
//! `L(x) = 10 log10(1 + x^2)` without overflow:
//!
//! ```text
//! L(x) = k ln_1p(x x)                    when x <= 1
//! L(x) = 20 log10(x) + k ln_1p(y y),     y = 1 / x,   when x > 1
//! A(f) = (((2 - 2 L(f1 / f)) - L(f2 / f)) - L(f3 / f)) - 2 L(f / f4)
//! C(f) = (0.062 - 2 L(f1 / f)) - 2 L(f / f4)
//! ```
//!
//! (`f1 .. f4`, 2 and 0.062 through `T::from_f64`.) The textbook form `20 log10` of the ratio
//! of polynomials overflows for a large frequency and loses accuracy near 1000 Hz in `f32`.
