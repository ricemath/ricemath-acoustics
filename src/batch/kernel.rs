//! Scalar reference kernels and optional run-time dispatch.

use crate::{Error, Float, air};

#[derive(Clone, Copy)]
pub(crate) enum Operation {
    Speed,
    Density,
    Impedance,
    Wavelength,
}

impl Operation {
    pub(crate) fn scalar<T: Float>(self, a: T, b: T) -> Result<T, Error> {
        match self {
            Self::Speed => air::speed_of_sound_air(a),
            Self::Density => air::air_density(a, b),
            Self::Impedance => air::characteristic_impedance_air(a, b),
            Self::Wavelength => air::wavelength(a, b),
        }
    }
}

/// The name of the kernel that the batch functions use.
///
/// # Usage
///
/// Returns `"neon"` with `simd` on ARM64, or `"avx2"` with `simd`, `std` and
/// AVX2 support. Otherwise returns `"scalar"`.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_acoustics::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// [`crate::batch`]: the batch functions.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/batch.md#batch_kernel`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

pub(crate) fn lanes2<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>], op: Operation) {
    let done = 0;
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    let done = if crate::simd::available() {
        crate::simd::x86_64::run(a, b, out, op)
    } else {
        done
    };
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let done = if crate::simd::available() {
        crate::simd::aarch64::run(a, b, out, op)
    } else {
        done
    };
    for ((x, y), o) in a.iter().zip(b).zip(out).skip(done) {
        *o = op.scalar(*x, *y);
    }
}
