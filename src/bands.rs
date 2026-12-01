//! Fractional-octave bands with the base-10 octave ratio: exact mid-band frequencies, band
//! edges, and the band that holds a frequency.
//!
//! Row `FRACTIONAL-OCTAVE-BANDS`; spec `spec/bands.yaml`; tests `tests/bands.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn exact_centre_frequency<T: Float>(fraction: u32, index: i32) -> Result<T, Error>
//! pub fn band_edges<T: Float>(fraction: u32, index: i32) -> Result<Band<T>, Error>
//! pub fn band_index<T: Float>(fraction: u32, frequency: T) -> Result<i32, Error>
//! ```
//!
//! `fraction` is `b` of a `1/b`-octave band (1 for octaves, 3 for third octaves); `index` is
//! the band number `x`, with band 0 at the reference frequency 1000 (hertz). The octave ratio
//! is `G = 10^(3/10)`. The exact mid-band frequency is `1000 G^(x/b)` for an odd `b` and
//! `1000 G^((2x + 1)/(2b))` for an even `b`; the band edges are the mid-band frequency times
//! `G^(-1/(2b))` and `G^(1/(2b))`. `Band` is `crate::Band` (`src/types.rs`).
//!
//! Inputs, checked first in the order of the arguments: `fraction` at least 1, else
//! `Error::InvalidInput` `"fraction"`; `frequency` finite and greater than 0, else
//! `Error::InvalidInput` `"frequency"` (`crate::error::check_positive`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `bf = T::from_u32(fraction)`, `xf = T::from_i32(index)`:
//!
//! ```text
//! odd b:   p = (3 xf) / (10 bf)
//! even b:  p = (3 (2 xf + 1)) / (20 bf)
//! h = 3 / (20 bf)
//! centre = 1000 exp10(p);   lower = 1000 exp10(p - h);   upper = 1000 exp10(p + h)
//! ```
//!
//! A result that is not finite or is below `T::MIN_POSITIVE` gives `Error::NoValue` (for
//! `band_edges`: any of the three fields). `band_index`: `t = ((10 bf) / 3) log10(frequency /
//! 1000)`; `x0 = floor(t + 1/2)` for an odd `b`, `x0 = floor(t)` for an even `b`, with
//! `Float::floor_to_i32` (`None` gives `Error::NoValue`); then the edges of bands `x0` and
//! `x0 + 1` by the method above: `frequency < lower(x0)` gives `x0 - 1`,
//! `frequency >= lower(x0 + 1)` gives `x0 + 1`, else `x0` (an overflow of the `i32`, or no
//! value for the edges of either band, gives `Error::NoValue`). A band holds its own lower
//! edge; the upper edge is not used, because the rounded upper edge of a band and the rounded
//! lower edge of the next band can overlap or leave a gap.

use crate::error::{Error, check_positive, invalid, value};
use crate::{Band, Float};

fn check_fraction(fraction: u32) -> Result<(), Error> {
    if fraction == 0 {
        Err(invalid("fraction", "must be at least 1"))
    } else {
        Ok(())
    }
}

fn exponent<T: Float>(fraction: u32, index: i32) -> T {
    let bf = T::from_u32(fraction);
    let xf = T::from_i32(index);
    let three = T::from_u32(3);
    if fraction % 2 == 1 {
        (three * xf) / (T::TEN * bf)
    } else {
        (three * (T::TWO * xf + T::ONE)) / (T::from_u32(20) * bf)
    }
}

fn normal_frequency<T: Float>(frequency: T) -> Result<T, Error> {
    let frequency = value(frequency)?;
    if frequency < T::MIN_POSITIVE {
        Err(Error::NoValue {
            reason: "the frequency is below the smallest normal value of the type",
        })
    } else {
        Ok(frequency)
    }
}

/// The exact mid-band frequency in hertz of band `index` of a `1/fraction` octave.
///
/// # Usage
///
/// Use this for an exact band centre in Hz; use [`band_edges`] for all three frequencies.
/// `fraction` is at least 1 (1 for octaves, 3 for third octaves); `index` is any `i32`.
/// The base-10 octave ratio is `G = 10^(3/10)`, with a 1000 Hz reference.
/// Odd fractions use `1000 G^(index/fraction)`; even fractions use
/// `1000 G^((2 index + 1)/(2 fraction))`, so index 0 is not always 1000 Hz.
/// These are exact centres, not nominal preferred frequencies; `f32` has a smaller normal range
/// than `f64`, so use `f64` when extreme indices exceed the `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `fraction`. [`Error::NoValue`] if the frequency is
/// nonfinite or below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::exact_centre_frequency;
/// let f = exact_centre_frequency::<f64>(3, 0).unwrap();
/// assert_eq!(f.to_bits(), 1000.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`band_edges`]: lower edge, centre and upper edge together.
/// - [`band_index`]: find the index from a frequency.
pub fn exact_centre_frequency<T: Float>(fraction: u32, index: i32) -> Result<T, Error> {
    check_fraction(fraction)?;
    normal_frequency(T::from_u32(1000) * exponent::<T>(fraction, index).exp10())
}

/// The lower edge, centre and upper edge in hertz of a `1/fraction`-octave band.
///
/// # Usage
///
/// Use this for the lower edge, centre and upper edge in Hz; use [`exact_centre_frequency`]
/// when you only need the centre. `fraction` is at least 1; `index` is any `i32`.
/// For centre exponent `p` and `h = 3/(20 fraction)`, the fields are
/// `1000 exp10(p - h)`, `1000 exp10(p)` and `1000 exp10(p + h)`.
/// These are base-10 bands, not base-2 bands or nominal preferred frequencies.
/// Use [`band_index`] for membership: a rounded upper edge may differ from the next lower edge.
/// Use `f64` if a field falls outside the finite normal range of `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `fraction`. [`Error::NoValue`] if any field is
/// nonfinite or below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::band_edges;
/// let band = band_edges::<f64>(3, 0).unwrap();
/// assert!(band.lower < band.centre && band.centre < band.upper);
/// assert_eq!(band.centre.to_bits(), 1000.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`exact_centre_frequency`]: just the exact mid-band frequency.
/// - [`band_index`]: determine membership using adjacent lower edges.
pub fn band_edges<T: Float>(fraction: u32, index: i32) -> Result<Band<T>, Error> {
    check_fraction(fraction)?;
    let p = exponent::<T>(fraction, index);
    let h = T::from_u32(3) / (T::from_u32(20) * T::from_u32(fraction));
    let reference = T::from_u32(1000);
    Ok(Band {
        lower: normal_frequency(reference * (p - h).exp10())?,
        centre: normal_frequency(reference * p.exp10())?,
        upper: normal_frequency(reference * (p + h).exp10())?,
    })
}

/// The index of the `1/fraction`-octave band holding `frequency` in hertz.
///
/// # Usage
///
/// Use this to find the base-10 band containing a frequency; use [`band_edges`] for its limits.
/// `fraction` is at least 1; `frequency` is in Hz, finite and strictly positive.
/// Band `x` holds `lower(x) <= frequency < lower(x + 1)`, using [`band_edges`].
/// A shared lower boundary belongs to the higher band; do not classify using rounded upper edges.
/// The logarithmic estimate is corrected once against adjacent lower edges.
/// Use `f64` when needed edges fall outside the finite normal range of `f32`;
/// values close to a boundary can select different bands after rounding to `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `fraction` or a nonfinite or nonpositive `frequency`.
/// [`Error::NoValue`] if the estimate or a corrected index is outside `i32`, or any field
/// of either band needed for correction is nonfinite or below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::band_index;
/// let index = band_index(3, 1000.0_f64).unwrap();
/// assert_eq!(index, 0);
/// ```
///
/// # See also
///
/// - [`band_edges`]: frequencies of the selected band.
/// - [`exact_centre_frequency`]: centre frequency from an index.
pub fn band_index<T: Float>(fraction: u32, frequency: T) -> Result<i32, Error> {
    check_fraction(fraction)?;
    check_positive("frequency", frequency)?;
    let t = ((T::TEN * T::from_u32(fraction)) / T::from_u32(3))
        * (frequency / T::from_u32(1000)).log10();
    let estimate = if fraction % 2 == 1 { t + T::HALF } else { t };
    let out_of_range = Error::NoValue {
        reason: "the band index is outside the range of i32",
    };
    let index = estimate.floor_to_i32().ok_or(out_of_range)?;
    let above = index.checked_add(1).ok_or(out_of_range)?;
    let lower = band_edges::<T>(fraction, index)?.lower;
    let next_lower = band_edges::<T>(fraction, above)?.lower;
    if frequency < lower {
        index.checked_sub(1).ok_or(out_of_range)
    } else if frequency >= next_lower {
        Ok(above)
    } else {
        Ok(index)
    }
}
