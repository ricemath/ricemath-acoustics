//! NEON lane arithmetic. Air formulas retain their scalar f64 evaluation policy.

use crate::batch::kernel::Operation;
use crate::error::value;
use crate::{Error, Float};
use core::arch::aarch64::{
    vdivq_f32, vdivq_f64, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f64, vsqrtq_f64, vst1q_f32,
    vst1q_f64,
};

// NEON is part of the ARM64 baseline. Callers pass complete arrays.
#[target_feature(enable = "neon")]
unsafe fn calculate(a: &[f64; 2], b: &[f64; 2], op: Operation) -> [f64; 2] {
    // SAFETY: a contains two readable f64 values; unaligned loads are permitted.
    let x = unsafe { vld1q_f64(a.as_ptr()) };
    // SAFETY: b contains two readable f64 values; unaligned loads are permitted.
    let y = unsafe { vld1q_f64(b.as_ptr()) };
    let z = match op {
        Operation::Speed => vsqrtq_f64(vmulq_f64(vdupq_n_f64(401.879_806_839_406_85), x)),
        Operation::Density => vdivq_f64(vmulq_f64(y, vdupq_n_f64(0.003_483_628_627_699_243_6)), x),
        Operation::Impedance => vmulq_f64(
            y,
            vsqrtq_f64(vdivq_f64(vdupq_n_f64(0.004_877_080_078_778_941), x)),
        ),
        Operation::Wavelength => vdivq_f64(x, y),
    };
    let mut result = [0.0; 2];
    // SAFETY: result contains space for two f64 values; unaligned stores are permitted.
    unsafe { vst1q_f64(result.as_mut_ptr(), z) };
    result
}

// Wavelength alone evaluates directly in f32, with four native lanes.
#[target_feature(enable = "neon")]
unsafe fn wavelength32(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    // SAFETY: a holds four readable f32 values.
    let x = unsafe { vld1q_f32(a.as_ptr()) };
    // SAFETY: b holds four readable f32 values.
    let y = unsafe { vld1q_f32(b.as_ptr()) };
    let z = vdivq_f32(x, y);
    let mut result = [0.0; 4];
    // SAFETY: result holds space for four f32 values.
    unsafe { vst1q_f32(result.as_mut_ptr(), z) };
    result
}

fn run_wavelength32<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>]) -> usize {
    for ((ca, cb), co) in a
        .chunks_exact(4)
        .zip(b.chunks_exact(4))
        .zip(out.chunks_exact_mut(4))
    {
        let mut x = [0.0_f32; 4];
        let mut y = [0.0_f32; 4];
        for ((v, input), (w, other)) in x.iter_mut().zip(ca).zip(y.iter_mut().zip(cb)) {
            *v = f32::from_f64(input.to_f64());
            *w = f32::from_f64(other.to_f64());
        }
        // SAFETY: NEON is part of the ARM64 baseline; arguments are complete four-lane arrays.
        let results = unsafe { wavelength32(&x, &y) };
        for (((&input, &other), dest), result) in ca.iter().zip(cb).zip(co).zip(results) {
            *dest = finish(input, other, f64::from(result), Operation::Wavelength);
        }
    }
    a.len() / 4 * 4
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
    // f32 air functions widen to f64. Two vectors form an four-input chunk.
    let width = if T::MANTISSA_DIGITS == 24 { 4 } else { 2 };
    let done = a.len() / width * width;
    for ((ca, cb), co) in a
        .chunks_exact(2)
        .zip(b.chunks_exact(2))
        .zip(out.chunks_exact_mut(2))
        .take(done / 2)
    {
        let mut x = [0.0; 2];
        let mut y = [0.0; 2];
        for ((v, input), (w, other)) in x.iter_mut().zip(ca).zip(y.iter_mut().zip(cb)) {
            *v = input.to_f64();
            *w = other.to_f64();
        }
        // SAFETY: NEON is part of the ARM64 baseline; the arguments are complete two-lane arrays.
        let results = unsafe { calculate(&x, &y, op) };
        for (((&input, &other), dest), result) in ca.iter().zip(cb).zip(co).zip(results) {
            *dest = finish(input, other, result, op);
        }
    }
    done
}
