//! Levels of a sampled sound pressure and of a set of levels: the equivalent continuous level
//! (Leq), the sound exposure level (SEL), and the exceedance level (Ln).
//!
//! Status: planned. Row `EQUIVALENT-AND-EXCEEDANCE-LEVELS` writes this module and its test
//! file `tests/levels.rs`, and sets `status: implemented` in `spec/levels.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn equivalent_level<T: Float>(pressures: &[T], reference: T) -> Result<T, Error>
//! pub fn exposure_level<T: Float>(pressures: &[T], sample_rate: T, reference: T) -> Result<T, Error>
//! pub fn exposure_level_from_leq<T: Float>(leq: T, duration: T) -> Result<T, Error>
//! pub fn exceedance_level<T: Float>(levels: &mut [T], percent: T) -> Result<T, Error>
//! ```
//!
//! Definitions: `Leq = 10 log10((1/n) sum p_i^2 / reference^2)`; `SEL = 10 log10((sum p_i^2 /
//! sample_rate) / (reference^2 T0))` with `T0 = 1` second (the sample rate in hertz);
//! `exposure_level_from_leq = leq + 10 log10(duration / T0)` (duration in seconds); the
//! exceedance level `Ln` (`n = percent`) is the level that `percent` per cent of the levels
//! reach or pass, by the nearest-rank rule below. `exceedance_level` reorders the slice (it
//! sorts it, largest first); it allocates nothing.
//!
//! Inputs, checked first in the order of the arguments: `pressures` and `levels`
//! (`crate::error::check_slice`: not empty, each value finite); `reference`, `sample_rate`
//! and `duration` finite and greater than 0 (`crate::error::check_positive`); `leq` finite
//! (`crate::error::check_finite`); `percent` finite, at least 0 and at most 100, else
//! `Error::InvalidInput` `"percent"`. Pressures that are all 0 give `Error::NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! m = max |p_i|;  s = sum of (p_i / m) (p_i / m), plain sum in slice order;  n = count (sum of 1)
//! Leq = 20 log10(m / reference) + 10 log10(s / n)
//! SEL = 20 log10(m / reference) + 10 log10(s / sample_rate)
//! exposure_level_from_leq = leq + 10 log10(duration)
//! Ln: sort the levels largest first (sort_unstable_by with partial_cmp, Equal for none);
//!     r = the smallest integer r >= 1 with 100 r >= percent n (count r up from 1, in T);
//!     the level at rank r (1-based)
//! ```
//!
//! Scaling by `m` keeps every square finite: a pressure of 1e20 in `f32` has a square above
//! the largest `f32`. Each result goes through `crate::error::value`.
