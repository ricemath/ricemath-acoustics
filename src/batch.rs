//! Batch functions: slices in, slices out.
//!
//! Each `<name>_batch` function gives, for each lane, the value or the error of the scalar
//! function `<name>`, with the same bits. The lengths are checked first; on a length error
//! nothing is written. The chosen functions are the four air functions: their work is a fixed
//! sequence of multiply, divide and square root. The functions of decibels, weighting and
//! partitions are mostly `exp`, `log` and `pow`, and the sums and the searches of the other
//! modules stop early or are ordered sums, so they are not batch functions.
//!
//! With `simd` and `std`, AVX2 is selected when the processor supports it.
//! With `simd` on ARM64, NEON is selected in both `std` and `no_std` builds.
//! Otherwise [`batch_kernel`] returns `"scalar"`.

pub(crate) mod kernel;

use core::fmt;

#[cfg(all(feature = "simd", feature = "std"))]
#[doc(hidden)]
pub use crate::simd::force_scalar_for_current_thread;
pub use kernel::batch_kernel;

use crate::error::Error;
use crate::float::Float;

/// Why a batch function did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice and the output slice have different lengths.
    LengthMismatch {
        /// The length of the first input slice.
        expected: usize,
        /// The length of the slice that differs.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch { expected, found } = self;
        write!(f, "length mismatch: expected {expected}, found {found}")
    }
}

impl core::error::Error for BatchError {}

fn check1(n: usize, out: usize) -> Result<(), BatchError> {
    if n == out {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            expected: n,
            found: out,
        })
    }
}

fn check2(a: usize, b: usize, out: usize) -> Result<(), BatchError> {
    check1(a, b)?;
    check1(a, out)
}

/// Computes the speed of sound in air for a whole list of temperatures in one call. Use it when you
/// have many values and want one loop in the library.
///
/// [`crate::air::speed_of_sound_air`] for each temperature.
///
/// # Usage
///
/// Call it for many inputs in one step; each lane is the scalar result.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] if `out` is not as long as `temperature`; nothing is
/// written then. Each lane of `out` holds the result or the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::batch::speed_of_sound_air_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// speed_of_sound_air_batch(&[293.15, -1.0], &mut out).unwrap();
/// assert!(out[0].is_ok() && out[1].is_err());
/// ```
///
/// # How it fits
///
/// Each lane gives the same result as the scalar function [`crate::air::speed_of_sound_air`]. Use
/// that function for one value.
///
/// # See also
///
/// [`crate::air::speed_of_sound_air`]: the scalar function.
///
/// # References
///
/// Same as [`crate::air::speed_of_sound_air`]: see the references there.
pub fn speed_of_sound_air_batch<T: Float>(
    temperature: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check1(temperature.len(), out.len())?;
    kernel::lanes2(temperature, temperature, out, kernel::Operation::Speed);
    Ok(())
}

/// Computes the air density for a whole list of temperature and pressure pairs in one call. Use it
/// when you have many values and want one loop in the library.
///
/// [`crate::air::air_density`] for each pair of temperature and pressure.
///
/// # Usage
///
/// Call it for many inputs in one step; each lane is the scalar result.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] if the three slices differ in length; nothing is written
/// then. Each lane of `out` holds the result or the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::batch::air_density_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// air_density_batch(&[293.15], &[101_325.0], &mut out).unwrap();
/// assert!(out[0].is_ok());
/// ```
///
/// # How it fits
///
/// Each lane gives the same result as the scalar function [`crate::air::air_density`]. Use that
/// function for one value.
///
/// # See also
///
/// [`crate::air::air_density`]: the scalar function.
///
/// # References
///
/// Same as [`crate::air::air_density`]: see the references there.
pub fn air_density_batch<T: Float>(
    temperature: &[T],
    pressure: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check2(temperature.len(), pressure.len(), out.len())?;
    kernel::lanes2(temperature, pressure, out, kernel::Operation::Density);
    Ok(())
}

/// Computes the air impedance for a whole list of temperature and pressure pairs in one call. Use
/// it when you have many values and want one loop in the library.
///
/// [`crate::air::characteristic_impedance_air`] for each pair of temperature and pressure.
///
/// # Usage
///
/// Call it for many inputs in one step; each lane is the scalar result.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] if the three slices differ in length; nothing is written
/// then. Each lane of `out` holds the result or the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::batch::characteristic_impedance_air_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// characteristic_impedance_air_batch(&[293.15], &[101_325.0], &mut out).unwrap();
/// assert!(out[0].is_ok());
/// ```
///
/// # How it fits
///
/// Each lane gives the same result as the scalar function
/// [`crate::air::characteristic_impedance_air`]. Use that function for one value.
///
/// # See also
///
/// [`crate::air::characteristic_impedance_air`]: the scalar function.
///
/// # References
///
/// Same as [`crate::air::characteristic_impedance_air`]: see the references there.
pub fn characteristic_impedance_air_batch<T: Float>(
    temperature: &[T],
    pressure: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check2(temperature.len(), pressure.len(), out.len())?;
    kernel::lanes2(temperature, pressure, out, kernel::Operation::Impedance);
    Ok(())
}

/// Computes the wavelength for a whole list of speed and frequency pairs in one call. Use it when
/// you have many values and want one loop in the library.
///
/// [`crate::air::wavelength`] for each pair of speed and frequency.
///
/// # Usage
///
/// Call it for many inputs in one step; each lane is the scalar result.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] if the three slices differ in length; nothing is written
/// then. Each lane of `out` holds the result or the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::batch::wavelength_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// wavelength_batch(&[340.0], &[1000.0], &mut out).unwrap();
/// assert_eq!(out[0].unwrap().to_bits(), 0.34_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Each lane gives the same result as the scalar function [`crate::air::wavelength`]. Use that
/// function for one value.
///
/// # See also
///
/// [`crate::air::wavelength`]: the scalar function.
///
/// # References
///
/// Same as [`crate::air::wavelength`]: see the references there.
pub fn wavelength_batch<T: Float>(
    speed: &[T],
    frequency: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check2(speed.len(), frequency.len(), out.len())?;
    kernel::lanes2(speed, frequency, out, kernel::Operation::Wavelength);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
