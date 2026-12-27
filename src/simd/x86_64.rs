//! AVX2 lane arithmetic. Air formulas retain their scalar f64 evaluation policy.

use crate::batch::kernel::Operation;
use crate::error::value;
use crate::{Error, Float};
use core::arch::x86_64::{
    __m256d, _CMP_GT_OQ, _CMP_LT_OQ, _mm_loadu_ps, _mm256_and_pd, _mm256_cmp_pd, _mm256_cvtps_pd,
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_movemask_pd,
    _mm256_mul_pd, _mm256_set1_pd, _mm256_setzero_pd, _mm256_sqrt_pd, _mm256_storeu_pd,
    _mm256_storeu_ps,
};

/// One group of four f64 lanes. Callers have AVX2 and the call is inlined into a kernel.
#[inline]
#[target_feature(enable = "avx2")]
fn calculate(x: __m256d, y: __m256d, op: Operation) -> __m256d {
    match op {
        Operation::Speed => {
            _mm256_sqrt_pd(_mm256_mul_pd(_mm256_set1_pd(401.879_806_839_406_85), x))
        }
        Operation::Density => _mm256_div_pd(
            _mm256_mul_pd(y, _mm256_set1_pd(0.003_483_628_627_699_243_6)),
            x,
        ),
        Operation::Impedance => _mm256_mul_pd(
            y,
            _mm256_sqrt_pd(_mm256_div_pd(_mm256_set1_pd(0.004_877_080_078_778_941), x)),
        ),
        Operation::Wavelength => _mm256_div_pd(x, y),
    }
}

/// True when all four lanes are finite and greater than zero.
#[inline]
#[target_feature(enable = "avx2")]
fn all_valid(x: __m256d) -> bool {
    let positive = _mm256_cmp_pd::<_CMP_GT_OQ>(x, _mm256_setzero_pd());
    let finite = _mm256_cmp_pd::<_CMP_LT_OQ>(x, _mm256_set1_pd(f64::INFINITY));
    _mm256_movemask_pd(_mm256_and_pd(positive, finite)) == 0xF
}

/// Group results into `out`. A group with an invalid lane uses the scalar function.
#[inline]
#[target_feature(enable = "avx2")]
fn finish_group<T: Float>(
    x: __m256d,
    y: __m256d,
    op: Operation,
    ca: &[T],
    cb: &[T],
    co: &mut [Result<T, Error>],
) {
    let mut result = [0.0_f64; 4];
    if all_valid(x) && (matches!(op, Operation::Speed) || all_valid(y)) {
        let z = calculate(x, y, op);
        // SAFETY: result holds space for four f64 values; unaligned stores are permitted.
        unsafe { _mm256_storeu_pd(result.as_mut_ptr(), z) };
        for (dest, r) in co.iter_mut().zip(result) {
            *dest = value(T::from_f64(r));
        }
    } else {
        for ((dest, &p), &q) in co.iter_mut().zip(ca).zip(cb) {
            *dest = op.scalar(p, q);
        }
    }
}

#[target_feature(enable = "avx2")]
fn kernel64<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>], op: Operation) {
    for ((ca, cb), co) in a
        .chunks_exact(4)
        .zip(b.chunks_exact(4))
        .zip(out.chunks_exact_mut(4))
    {
        // SAFETY: the caller selects this kernel only when T is f64, so each chunk holds
        // four readable f64 values; unaligned loads are permitted.
        let x = unsafe { _mm256_loadu_pd(ca.as_ptr().cast::<f64>()) };
        // SAFETY: as above, for the second input chunk.
        let y = unsafe { _mm256_loadu_pd(cb.as_ptr().cast::<f64>()) };
        finish_group(x, y, op, ca, cb, co);
    }
}

#[target_feature(enable = "avx2")]
fn kernel32<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>], op: Operation) {
    for ((ca, cb), co) in a
        .chunks_exact(4)
        .zip(b.chunks_exact(4))
        .zip(out.chunks_exact_mut(4))
    {
        // SAFETY: the caller selects this kernel only when T is f32, so each chunk holds
        // four readable f32 values; unaligned loads are permitted.
        let x = _mm256_cvtps_pd(unsafe { _mm_loadu_ps(ca.as_ptr().cast::<f32>()) });
        // SAFETY: as above, for the second input chunk.
        let y = _mm256_cvtps_pd(unsafe { _mm_loadu_ps(cb.as_ptr().cast::<f32>()) });
        finish_group(x, y, op, ca, cb, co);
    }
}

// Wavelength alone evaluates directly in f32, with eight native lanes.
#[target_feature(enable = "avx2")]
fn wavelength32<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>]) {
    for ((ca, cb), co) in a
        .chunks_exact(8)
        .zip(b.chunks_exact(8))
        .zip(out.chunks_exact_mut(8))
    {
        // SAFETY: T is f32 here, so each chunk holds eight readable f32 values.
        let x = unsafe { _mm256_loadu_ps(ca.as_ptr().cast::<f32>()) };
        // SAFETY: as above, for the second input chunk.
        let y = unsafe { _mm256_loadu_ps(cb.as_ptr().cast::<f32>()) };
        let mut r = [0.0_f32; 8];
        let z = _mm256_div_ps(x, y);
        // SAFETY: r holds space for eight f32 values.
        unsafe { _mm256_storeu_ps(r.as_mut_ptr(), z) };
        for (((&p, &q), dest), lane) in ca.iter().zip(cb).zip(co).zip(r) {
            *dest = if p.is_finite() && p > T::ZERO && q.is_finite() && q > T::ZERO {
                value(T::from_f64(f64::from(lane)))
            } else {
                Operation::Wavelength.scalar(p, q)
            };
        }
    }
}

pub(crate) fn run<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    op: Operation,
) -> usize {
    let narrow = T::MANTISSA_DIGITS == 24;
    let width = if narrow && matches!(op, Operation::Wavelength) {
        8
    } else {
        4
    };
    let done = a.len().min(b.len()).min(out.len()) / width * width;
    if narrow && width == 8 {
        // SAFETY: dispatch checked AVX2; T is f32 and the slices hold whole groups.
        unsafe { wavelength32(a, b, out) };
    } else if narrow {
        // SAFETY: dispatch checked AVX2; T is f32 and the slices hold whole groups.
        unsafe { kernel32(a, b, out, op) };
    } else {
        // SAFETY: dispatch checked AVX2; T is f64 and the slices hold whole groups.
        unsafe { kernel64(a, b, out, op) };
    }
    done
}
