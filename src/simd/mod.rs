//! SIMD dispatch. Kernels are called only after the processor check.

#[cfg(target_arch = "x86_64")]
pub(crate) mod x86_64;

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        // Process test hook: the gate runs the batch tests again with scalar dispatch.
        std::env::var_os("RICEMATH_ACOUSTICS_FORCE_SCALAR").is_none()
            && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    false
}
