//! Shared C propagation and error handling for the measured-number calls.
//!
//! The module works in `f64`; `f32` calls widen their inputs exactly and narrow the results.
//! Output variance is the full sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`; a missing
//! correlation is the identity; `r` is row-major. A call checks the nominal inputs with the plain
//! function first, so the plain error is kept, then calls [`propagate`].

use core::cmp::Ordering;
use core::ffi::c_char;
use ricemath_acoustics::Float;
use ricemath_acoustics::uncertain::Measured;

/// Error kind: a `std_dev` is negative, infinite or NaN.
pub const RM_ACOUSTICS_BAD_STD_DEV: i32 = 16;
/// Error kind: the correlation matrix is not valid.
pub const RM_ACOUSTICS_BAD_CORRELATION: i32 = 17;
/// Error kind: every output is unavailable, so nothing is written.
pub const RM_ACOUSTICS_ALL_UNAVAILABLE: i32 = 18;
/// Note kind: an input interval or a seam is near a limit.
pub const RM_ACOUSTICS_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable and its value and `std_dev` are NaN.
pub const RM_ACOUSTICS_NOTE_UNAVAILABLE: i32 = 2;

/// A measured number in C layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A measured output in C layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Makes a code or note: `kind`, plus 256 * (position + 1) when a position is named.
#[must_use]
pub fn code(kind: i32, position: Option<usize>) -> i32 {
    position.map_or(kind, |p| {
        let p = i32::try_from(p).unwrap_or(i32::MAX);
        kind + 256_i32.saturating_mul(p.saturating_add(1))
    })
}

/// Exact `a != b` for floats, written without `!=` (a NaN is unequal to everything).
fn differs(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) != Some(Ordering::Equal)
}

/// Static text for a note; the input position is not part of the text.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_acoustics_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"nothing to report".as_ptr();
    }
    match note & 255 {
        RM_ACOUSTICS_NOTE_NEAR_LIMIT => c"near_limit".as_ptr(),
        RM_ACOUSTICS_NOTE_UNAVAILABLE => c"unavailable".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}

/// A valid range of one input. An open end excludes its bound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limit {
    /// Lower bound.
    pub lo: Option<f64>,
    /// Upper bound.
    pub hi: Option<f64>,
    /// The lower bound is excluded.
    pub lo_open: bool,
    /// The upper bound is excluded.
    pub hi_open: bool,
}

impl Limit {
    /// No limit.
    pub const NONE: Self = Self {
        lo: None,
        hi: None,
        lo_open: false,
        hi_open: false,
    };

    fn contains(&self, v: f64) -> bool {
        let lo = self
            .lo
            .is_none_or(|b| if self.lo_open { v > b } else { v >= b });
        let hi = self
            .hi
            .is_none_or(|b| if self.hi_open { v < b } else { v <= b });
        lo && hi
    }
}

/// The inputs of a propagation, in `f64`.
#[derive(Clone, Copy, Debug)]
pub struct Spec<'a, const N: usize> {
    /// Nominal values.
    pub values: [f64; N],
    /// Standard deviations, in the units of the values (a temperature one is a difference).
    pub std_devs: [f64; N],
    /// Row-major correlation matrix; `None` is the identity.
    pub correlation: Option<&'a [[f64; N]; N]>,
    /// Valid ranges, for the `near_limit` note.
    pub limits: [Limit; N],
    /// Zero-based C parameter position of each input, used in codes and notes.
    pub positions: [usize; N],
}

/// A seam: a branch quantity that selects between formulas at `threshold`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seam {
    /// The input (index into the spec) that the seam belongs to, or `None` for a kind alone.
    pub input: Option<usize>,
    /// The branch quantity at the nominal point.
    pub quantity: f64,
    /// The value of the quantity where the formula changes.
    pub threshold: f64,
    /// The standard deviation of the quantity.
    pub quantity_std_dev: f64,
}

/// The value at the seam and the full gradient of one whole side (or side combination).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side<const N: usize> {
    /// The output value of this side.
    pub value: f64,
    /// The full gradient, exact inputs included.
    pub gradient: [f64; N],
}

/// A propagated output.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome<const N: usize> {
    /// The standard deviation.
    pub std_dev: f64,
    /// The selected full gradient, scaled with the corner rule.
    pub gradient: [f64; N],
    /// The note.
    pub note: i32,
}

/// Why a propagation gave no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The call fails with this full error code.
    Error(i32),
    /// This output is unavailable; the note says why.
    Unavailable(i32),
}

const MAX_SEAMS: usize = 8;

/// Checks the nominal values against the limits. Returns the plain `invalid_input` code of the first
/// input outside its range.
#[must_use]
pub fn nominal_error<const N: usize>(spec: &Spec<'_, N>) -> Option<i32> {
    spec.limits
        .iter()
        .zip(&spec.values)
        .zip(&spec.positions)
        .find(|((limit, v), _)| !limit.contains(**v))
        .map(|(_, &position)| code(1, Some(position)))
}

/// Reads a `std_dev` array of any precision. Uses the core check; the error names the input.
///
/// # Errors
///
/// `RM_ACOUSTICS_BAD_STD_DEV` with the position of the first bad input.
pub fn read_std_devs<T: Float, const N: usize>(
    std_devs: [T; N],
    positions: [usize; N],
) -> Result<[f64; N], i32> {
    let mut out = [0.0; N];
    for ((slot, &sd), &position) in out.iter_mut().zip(&std_devs).zip(&positions) {
        if Measured::new(T::ZERO, sd).is_err() {
            return Err(code(RM_ACOUSTICS_BAD_STD_DEV, Some(position)));
        }
        *slot = sd.to_f64();
    }
    Ok(out)
}

fn correlation_ok<const N: usize>(r: &[[f64; N]; N]) -> bool {
    for (i, row) in r.iter().enumerate() {
        if !row.iter().all(|v| v.is_finite()) || row.get(i).is_none_or(|&d| differs(d, 1.0)) {
            return false;
        }
        for (j, &rij) in row.iter().enumerate().take(i) {
            if cell(r, j, i).is_nan() || differs(rij, cell(r, j, i)) {
                return false;
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for (i, row) in r.iter().enumerate() {
        for (j, &rij) in row.iter().enumerate().take(i + 1) {
            let mut s = rij;
            for k in 0..j {
                s -= cell(&l, i, k) * cell(&l, j, k);
            }
            if i == j {
                if s < -1e-10 {
                    return false;
                }
                set_cell(
                    &mut l,
                    i,
                    i,
                    if s > 0.0 {
                        <f64 as Float>::sqrt(s)
                    } else {
                        0.0
                    },
                );
            } else if cell(&l, j, j) > 1e-8 {
                let q = s / cell(&l, j, j);
                set_cell(&mut l, i, j, q);
            } else if <f64 as Float>::abs(s) > 1e-8 {
                return false;
            }
        }
    }
    true
}

/// Reads `m[i][j]`; an index outside the matrix reads NaN (never reached for loop indices).
fn cell<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

fn set_cell<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(c) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *c = v;
    }
}

/// The standard deviation for a gradient: sqrt of the full covariance sum. `None` when not finite.
#[must_use]
pub fn std_dev_of<const N: usize>(
    gradient: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
) -> Option<f64> {
    let mut var = 0.0_f64;
    for (i, (&gi, &ui)) in gradient.iter().zip(std_devs).enumerate() {
        for (j, (&gj, &uj)) in gradient.iter().zip(std_devs).enumerate() {
            let r = match correlation {
                Some(m) => cell(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            if differs(r, 0.0) {
                var += gi * gj * ui * uj * r;
            }
        }
    }
    let sd = <f64 as Float>::sqrt(if var < 0.0 { 0.0 } else { var });
    sd.is_finite().then_some(sd)
}

fn interval_note<const N: usize>(spec: &Spec<'_, N>) -> i32 {
    for (((&v, &u), &l), &position) in spec
        .values
        .iter()
        .zip(&spec.std_devs)
        .zip(&spec.limits)
        .zip(&spec.positions)
    {
        let low = l.lo.is_some_and(|b| v - 2.0 * u < b);
        let high = l.hi.is_some_and(|b| v + 2.0 * u > b);
        if u > 0.0 && (low || high) {
            return code(RM_ACOUSTICS_NOTE_NEAR_LIMIT, Some(position));
        }
    }
    0
}

fn validate<const N: usize>(spec: &Spec<'_, N>) -> Result<(), Failure> {
    for (&s, &position) in spec.std_devs.iter().zip(&spec.positions) {
        if !(s.is_finite() && s >= 0.0) {
            return Err(Failure::Error(code(
                RM_ACOUSTICS_BAD_STD_DEV,
                Some(position),
            )));
        }
    }
    if let Some(r) = spec.correlation {
        if !correlation_ok(r) {
            return Err(Failure::Error(code(RM_ACOUSTICS_BAD_CORRELATION, None)));
        }
    }
    Ok(())
}

/// Propagates the uncertainty of one output.
///
/// `side(mask)` gives the value and full gradient for a side combination: bit k of `mask` is 1 when
/// seam k is taken on the side with `quantity >= threshold`. Seams farther than two standard
/// deviations from their threshold keep their nominal side. All side combinations of the nearby
/// seams are compared; `u` is the largest whole-side standard deviation and `s` the spread of the
/// values at the seams. With `s <= 0.01 u` the result is `u + s`, the gradient of the largest
/// whole side scaled by `(u + s) / u` (no scale when `u` is 0), and the note is `near_limit`; with
/// larger `s` the output is unavailable. At most 8 seams are used.
///
/// # Errors
///
/// [`Failure::Error`] for a bad `std_dev` or correlation; [`Failure::Unavailable`] for a jump or a
/// gradient that is not finite.
pub fn propagate<const N: usize>(
    spec: &Spec<'_, N>,
    seams: &[Seam],
    side: impl Fn(u32) -> Side<N>,
) -> Result<Outcome<N>, Failure> {
    validate(spec)?;
    let seams = seams.get(..MAX_SEAMS).unwrap_or(seams);
    let mut base = 0_u32;
    let mut nearby = [0_usize; MAX_SEAMS];
    let mut k = 0;
    for (n, s) in seams.iter().enumerate() {
        if <f64 as Float>::abs(s.quantity - s.threshold) <= 2.0 * s.quantity_std_dev {
            if let Some(slot) = nearby.get_mut(k) {
                *slot = n;
            }
            k += 1;
        } else if s.quantity >= s.threshold {
            base |= 1 << n;
        }
    }
    let nearby = nearby.get(..k).unwrap_or(&[]);
    let named = nearby
        .iter()
        .find_map(|&n| seams.get(n).and_then(|s| s.input))
        .and_then(|i| spec.positions.get(i).copied());
    let seam_note = |kind| code(kind, named);
    let mut best: Option<(f64, [f64; N])> = None;
    let (mut vmin, mut vmax) = (f64::INFINITY, f64::NEG_INFINITY);
    for combo in 0..(1_u32 << k) {
        let mut mask = base;
        for (b, &n) in nearby.iter().enumerate() {
            if (combo >> b) & 1 == 1 {
                mask |= 1 << n;
            }
        }
        let sd = side(mask);
        let finite = sd.value.is_finite() && sd.gradient.iter().all(|g| g.is_finite());
        let u = std_dev_of(&sd.gradient, &spec.std_devs, spec.correlation)
            .filter(|_| finite)
            .ok_or(Failure::Unavailable(seam_note(
                RM_ACOUSTICS_NOTE_UNAVAILABLE,
            )))?;
        vmin = vmin.min(sd.value);
        vmax = vmax.max(sd.value);
        if best.is_none_or(|(bu, _)| u > bu) {
            best = Some((u, sd.gradient));
        }
    }
    let (u, mut gradient) = best.ok_or(Failure::Unavailable(code(
        RM_ACOUSTICS_NOTE_UNAVAILABLE,
        None,
    )))?;
    let mut std_dev = u;
    let mut note = 0;
    if k > 0 {
        let step = vmax - vmin;
        if step > 0.01 * u {
            return Err(Failure::Unavailable(seam_note(
                RM_ACOUSTICS_NOTE_UNAVAILABLE,
            )));
        }
        std_dev = u + step;
        if u > 0.0 {
            let scale = std_dev / u;
            gradient = gradient.map(|g| g * scale);
        }
        note = seam_note(RM_ACOUSTICS_NOTE_NEAR_LIMIT);
    }
    if note == 0 {
        note = interval_note(spec);
    }
    Ok(Outcome {
        std_dev,
        gradient,
        note,
    })
}

/// Makes the C output of one result: the nominal `value` with the propagated `std_dev` and note,
/// or NaN value and `std_dev` with the unavailable note.
///
/// # Errors
///
/// The error code of a [`Failure::Error`].
pub fn measured_out<T: Float, const N: usize>(
    value: T,
    result: Result<Outcome<N>, Failure>,
) -> Result<RmMeasuredOut<T>, i32> {
    match result {
        Ok(o) => Ok(RmMeasuredOut {
            value,
            std_dev: T::from_f64(o.std_dev),
            note: o.note,
        }),
        Err(Failure::Unavailable(note)) => Ok(RmMeasuredOut {
            value: T::from_f64(f64::NAN),
            std_dev: T::from_f64(f64::NAN),
            note,
        }),
        Err(Failure::Error(c)) => Err(c),
    }
}

/// Stages all outputs of a call. A call error from any output fails the call. When every output is
/// unavailable the call fails with `RM_ACOUSTICS_ALL_UNAVAILABLE`. Nothing is written here: the
/// caller copies the staged array to its output memory only on `Ok`.
///
/// # Errors
///
/// The first error code, or the all-unavailable code naming the first note's input.
pub fn stage<T: Float, const M: usize>(
    outs: [Result<RmMeasuredOut<T>, i32>; M],
) -> Result<[RmMeasuredOut<T>; M], i32> {
    let mut staged = [RmMeasuredOut {
        value: T::ZERO,
        std_dev: T::ZERO,
        note: 0,
    }; M];
    for (slot, o) in staged.iter_mut().zip(outs) {
        *slot = o?;
    }
    if M > 0
        && staged
            .iter()
            .all(|o| o.note & 255 == RM_ACOUSTICS_NOTE_UNAVAILABLE)
    {
        let position = staged
            .first()
            .and_then(|o| (o.note >> 8).checked_sub(1))
            .and_then(|p| usize::try_from(p).ok());
        return Err(code(RM_ACOUSTICS_ALL_UNAVAILABLE, position));
    }
    Ok(staged)
}
