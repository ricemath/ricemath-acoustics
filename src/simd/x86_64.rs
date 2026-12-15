//! AVX2 lane arithmetic. Air formulas retain their scalar f64 evaluation policy.

use crate::batch::kernel::Operation;
use crate::error::value;
use crate::{Error, Float};
use core::arch::x86_64::{
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd, _mm256_set1_pd,
    _mm256_sqrt_pd, _mm256_storeu_pd, _mm256_storeu_ps,
};

// All callers pass complete arrays and have checked AVX2 support.
#[target_feature(enable = "avx2")]
unsafe fn calculate(a: &[f64; 4], b: &[f64; 4], op: Operation) -> [f64; 4] {
    // SAFETY: a contains four readable f64 values; unaligned loads are permitted.
    let x = unsafe { _mm256_loadu_pd(a.as_ptr()) };
    // SAFETY: b contains four readable f64 values; unaligned loads are permitted.
    let y = unsafe { _mm256_loadu_pd(b.as_ptr()) };
    let z = match op {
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
    };
    let mut result = [0.0; 4];
    // SAFETY: result contains space for four f64 values; unaligned stores are permitted.
    unsafe { _mm256_storeu_pd(result.as_mut_ptr(), z) };
    result
}

// Wavelength alone evaluates directly in f32, with eight native lanes.
#[target_feature(enable = "avx2")]
unsafe fn wavelength32(a: &[f32; 8], b: &[f32; 8]) -> [f32; 8] {
    // SAFETY: a holds eight readable f32 values.
    let x = unsafe { _mm256_loadu_ps(a.as_ptr()) };
    // SAFETY: b holds eight readable f32 values.
    let y = unsafe { _mm256_loadu_ps(b.as_ptr()) };
    let z = _mm256_div_ps(x, y);
    let mut result = [0.0; 8];
    // SAFETY: result holds space for eight f32 values.
    unsafe { _mm256_storeu_ps(result.as_mut_ptr(), z) };
    result
}

fn run_wavelength32<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>]) -> usize {
    for ((ca, cb), co) in a
        .chunks_exact(8)
        .zip(b.chunks_exact(8))
        .zip(out.chunks_exact_mut(8))
    {
        let mut x = [0.0_f32; 8];
        let mut y = [0.0_f32; 8];
        for ((v, input), (w, other)) in x.iter_mut().zip(ca).zip(y.iter_mut().zip(cb)) {
            *v = f32::from_f64(input.to_f64());
            *w = f32::from_f64(other.to_f64());
        }
        // SAFETY: dispatch checked AVX2; arguments are complete eight-lane arrays.
        let results = unsafe { wavelength32(&x, &y) };
        for (((&input, &other), dest), result) in ca.iter().zip(cb).zip(co).zip(results) {
            *dest = finish(input, other, f64::from(result), Operation::Wavelength);
        }
    }
    a.len() / 8 * 8
}

fn finish<T: Float>(input: T, other: T, result: f64, op: Operation) -> Result<T, Error> {
    if input.is_finite() && input > T::ZERO && other.is_finite() && other > T::ZERO {
        value(T::from_f64(result))
    } else {
        op.scalar(input, other)
    }
}

pub(crate) fn run<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    op: Operation,
) -> usize {
    if T::MANTISSA_DIGITS == 24 && matches!(op, Operation::Wavelength) {
        return run_wavelength32(a, b, out);
    }
    // f32 air functions widen to f64. Two vectors form an eight-input chunk.
    let width = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    let done = a.len() / width * width;
    for ((ca, cb), co) in a
        .chunks_exact(4)
        .zip(b.chunks_exact(4))
        .zip(out.chunks_exact_mut(4))
        .take(done / 4)
    {
        let mut x = [0.0; 4];
        let mut y = [0.0; 4];
        for ((v, input), (w, other)) in x.iter_mut().zip(ca).zip(y.iter_mut().zip(cb)) {
            *v = input.to_f64();
            *w = other.to_f64();
        }
        // SAFETY: dispatch checked AVX2; the arguments are complete four-lane arrays.
        let results = unsafe { calculate(&x, &y, op) };
        for (((&input, &other), dest), result) in ca.iter().zip(cb).zip(co).zip(results) {
            *dest = finish(input, other, result, op);
        }
    }
    done
}
