//! The lane kernels of the batch functions. This kernel is scalar: each lane calls the scalar
//! function, so each result has the bits of the scalar function.

use crate::error::Error;
use crate::float::Float;

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel that the batch functions use.
///
/// # Usage
///
/// Call it to learn which kernel runs. Today it is always `"scalar"`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_acoustics::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`crate::batch`]: the batch functions.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Applies `f` to each lane of `a`, in chunks of at most [`CHUNK`] lanes.
pub(crate) fn lanes1<T: Float>(
    a: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T) -> Result<T, Error>,
) {
    for (ca, co) in a.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
        for (x, o) in ca.iter().zip(co.iter_mut()) {
            *o = f(*x);
        }
    }
}

/// Applies `f` to each lane of `a` and `b`, in chunks of at most [`CHUNK`] lanes.
pub(crate) fn lanes2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    for ((ca, cb), co) in a
        .chunks(CHUNK)
        .zip(b.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK))
    {
        for ((x, y), o) in ca.iter().zip(cb.iter()).zip(co.iter_mut()) {
            *o = f(*x, *y);
        }
    }
}
