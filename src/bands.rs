//! Withdrawn: the fractional-octave band functions.
//!
//! The owner decided on 2026-12-25 that a function stays usable only when its method and each
//! of its numbers come from free public works. No free source was found for the band rule with
//! an even fraction and for the rule that a band holds its lower edge. Each function of this
//! module returns `Error::NoValue` for every input. The names and signatures stay. This is
//! caution; it is no statement that the code infringed a right. See
//! [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

use crate::error::{Error, withdrawn};
use crate::{Band, Float};

/// Withdrawn: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you nothing now: the function is withdrawn and returns an error for every input.
///
/// # Usage
///
/// Do not call it. Give the band centre as an input of your own.
///
/// # Errors
///
/// Always [`Error::NoValue`] with a reason that starts with `withdrawn`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::exact_centre_frequency;
/// assert!(exact_centre_frequency::<f64>(3, 0).is_err());
/// ```
///
/// # How it fits
///
/// See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// # See also
///
/// - [`band_edges`]: withdrawn too.
pub fn exact_centre_frequency<T: Float>(_fraction: u32, _index: i32) -> Result<T, Error> {
    withdrawn()
}

/// Withdrawn: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you nothing now: the function is withdrawn and returns an error for every input.
///
/// # Usage
///
/// Do not call it. Give the band edges as an input of your own.
///
/// # Errors
///
/// Always [`Error::NoValue`] with a reason that starts with `withdrawn`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::band_edges;
/// assert!(band_edges::<f64>(3, 0).is_err());
/// ```
///
/// # How it fits
///
/// See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// # See also
///
/// - [`exact_centre_frequency`]: withdrawn too.
pub fn band_edges<T: Float>(_fraction: u32, _index: i32) -> Result<Band<T>, Error> {
    withdrawn()
}

/// Withdrawn: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you nothing now: the function is withdrawn and returns an error for every input.
///
/// # Usage
///
/// Do not call it. Choose the band of a frequency with a rule of your own.
///
/// # Errors
///
/// Always [`Error::NoValue`] with a reason that starts with `withdrawn`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::band_index;
/// assert!(band_index(3, 1000.0_f64).is_err());
/// ```
///
/// # How it fits
///
/// See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// # See also
///
/// - [`band_edges`]: withdrawn too.
pub fn band_index<T: Float>(_fraction: u32, _frequency: T) -> Result<i32, Error> {
    withdrawn()
}

/// Withdrawn: depends on the withdrawn band functions. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you nothing now: the function is withdrawn and returns an error for every input.
///
/// # Usage
///
/// Do not call it. Design your own band-pass filter.
///
/// # Errors
///
/// Always [`Error::NoValue`] with a reason that starts with `withdrawn`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::bands::band_filter;
/// let mut sos = [[0.0_f64; 6]; 2];
/// assert!(band_filter(3, 0, 2, 48000.0, &mut sos).is_err());
/// ```
///
/// # How it fits
///
/// See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// # See also
///
/// - [`band_edges`]: withdrawn too.
pub fn band_filter<T: Float>(
    _fraction: u32,
    _index: i32,
    _order: u32,
    _sample_rate: T,
    _sos: &mut [[T; 6]],
) -> Result<usize, Error> {
    withdrawn()
}
