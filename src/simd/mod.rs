//! SIMD dispatch. AVX2 needs a processor check; NEON is part of ARM64.

#[cfg(target_arch = "aarch64")]
pub(crate) mod aarch64;

#[cfg(target_arch = "x86_64")]
pub(crate) mod x86_64;

#[cfg(feature = "std")]
std::thread_local! {
    static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Forces scalar dispatch on this thread for tests.
///
/// # Usage
///
/// Pass true before checking scalar dispatch and false to restore detection.
///
/// # Examples
///
/// ```
/// # #[cfg(all(feature = "simd", feature = "std"))] {
/// ricemath_acoustics::batch::force_scalar_for_current_thread(true);
/// assert_eq!(ricemath_acoustics::batch::batch_kernel(), "scalar");
/// ricemath_acoustics::batch::force_scalar_for_current_thread(false);
/// # }
/// ```
///
/// # See also
///
/// [`crate::batch::batch_kernel`]: the selected kernel.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/batch.md#force_scalar_for_current_thread`.
#[cfg(feature = "std")]
#[doc(hidden)]
pub fn force_scalar_for_current_thread(force: bool) {
    FORCE_SCALAR.set(force);
}

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        !FORCE_SCALAR.get() && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(target_arch = "aarch64")]
    {
        #[cfg(feature = "std")]
        {
            !FORCE_SCALAR.get()
        }
        #[cfg(not(feature = "std"))]
        {
            true
        }
    }
    #[cfg(not(any(target_arch = "aarch64", all(feature = "std", target_arch = "x86_64"))))]
    false
}
