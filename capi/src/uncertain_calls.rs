//! Measured (`_u`) and linked-input (`_propagate`) C calls for every in-scope function.
//!
//! Each function has four exports: `<name>_u` and `<name>_f32_u` take one `rm_measured` for each
//! real input, in the plain order, and write one `rm_measured_out`; `<name>_propagate` and
//! `<name>_f32_propagate` take value and `std_dev` arrays, an optional row-major correlation matrix
//! and an optional gradient array. Non-real parameters keep their place; the error detail is last.
//! Errors leave every output unchanged. The calls use the core `_propagate` functions, so the
//! nominal value has the bits of the plain result.
#![expect(
    clippy::indexing_slicing,
    clippy::too_many_arguments,
    reason = "fixed-size parameter tables sliced by a checked length; C signatures follow the plain calls"
)]

use crate::uncertain::{
    RM_ACOUSTICS_ALL_UNAVAILABLE, RM_ACOUSTICS_BAD_CORRELATION, RM_ACOUSTICS_BAD_STD_DEV,
    RM_ACOUSTICS_NOTE_NEAR_LIMIT, RmMeasured, RmMeasuredOut,
};
use crate::{
    Fault, RM_ACOUSTICS_NULL_POINTER, RM_ACOUSTICS_UNKNOWN_ERROR, RmAcousticsErrorDetail, at,
    fault_of, finish, weighting_of,
};
use ricemath_acoustics::uncertain::{Propagated, UncertainError, WarningKind};
use ricemath_acoustics::{Float, Weighting, air, db, levels, partition, room, weighting};

const MAX_PARAMS: usize = 12;

/// Runs one call: checks the required pointers (the first null wins), catches a panic and writes
/// the detail. `plain` names the parameters that name inputs in codes, `base` is the C position of
/// the first checked pointer.
fn guarded(
    plain: &[&'static str],
    base: usize,
    nulls: &[(&'static str, bool)],
    detail: *mut RmAcousticsErrorDetail,
    f: impl FnOnce(&[&[&'static str]]) -> Result<(), Fault>,
) -> i32 {
    let mut singles = [[""]; MAX_PARAMS];
    for (slot, name) in singles.iter_mut().zip(plain) {
        *slot = [name];
    }
    let mut refs: [&[&'static str]; MAX_PARAMS] = [&[]; MAX_PARAMS];
    for (r, s) in refs.iter_mut().zip(singles.iter()).take(plain.len()) {
        *r = s;
    }
    let params = &refs[..plain.len().min(MAX_PARAMS)];
    if let Some(k) = nulls.iter().position(|n| n.1) {
        let fault = Fault {
            code: at(RM_ACOUSTICS_NULL_POINTER, Some(base + k)),
            field: nulls.get(k).map_or("", |n| n.0),
            reason: "the pointer is null",
        };
        return finish(Err(fault), detail);
    }
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| f(params))).unwrap_or(
        Err(Fault {
            code: crate::RM_ACOUSTICS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
    );
    #[cfg(not(feature = "std"))]
    let result = f(params);
    finish(result, detail)
}

fn fault_u(e: &UncertainError, params: &[&[&'static str]]) -> Fault {
    let position = |name: &str| params.iter().position(|n| n.contains(&name));
    match e {
        UncertainError::Plain(p) => fault_of(p, params),
        UncertainError::BadStdDev { input } => Fault {
            code: at(RM_ACOUSTICS_BAD_STD_DEV, position(input)),
            field: input,
            reason: "the standard deviation is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_ACOUSTICS_BAD_CORRELATION,
            field: "correlation",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_ACOUSTICS_ALL_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        _ => Fault {
            code: RM_ACOUSTICS_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// Writes the output and the optional gradient, only when the result is usable.
///
/// # Safety
///
/// `out` is writable; `grad` is null or has room for `N` values.
unsafe fn write_result<T: Float, const N: usize>(
    result: Result<Propagated<T, N>, UncertainError>,
    params: &[&[&'static str]],
    out: *mut RmMeasuredOut<T>,
    grad: *mut T,
) -> Result<(), Fault> {
    let p = result.map_err(|e| fault_u(&e, params))?;
    let note = p.output.warning.map_or(0, |w| match w.kind {
        WarningKind::NearLimit => at(
            RM_ACOUSTICS_NOTE_NEAR_LIMIT,
            params.iter().position(|n| n.contains(&w.input)),
        ),
        _ => 0,
    });
    // SAFETY: the boundary checked `out`; the caller supplies an aligned writable output.
    unsafe {
        out.write(RmMeasuredOut {
            value: p.output.value,
            std_dev: p.output.std_dev,
            note,
        });
    }
    if !grad.is_null() {
        for (i, g) in p.gradient.iter().enumerate() {
            // SAFETY: the caller supplies room for one gradient value for each input.
            unsafe { grad.add(i).write(*g) };
        }
    }
    Ok(())
}

/// Reads `N` values from a C array.
///
/// # Safety
///
/// `p` has `N` readable values.
unsafe fn read_array<T: Float, const N: usize>(p: *const T) -> [T; N] {
    let mut a = [T::ZERO; N];
    for (i, slot) in a.iter_mut().enumerate() {
        // SAFETY: the caller supplies `N` readable values.
        *slot = unsafe { p.add(i).read() };
    }
    a
}

/// Reads an `N` by `N` row-major matrix, or `None` for a null pointer.
///
/// # Safety
///
/// `p` is null or has `N * N` readable values.
unsafe fn read_matrix<T: Float, const N: usize>(p: *const T) -> Option<[[T; N]; N]> {
    if p.is_null() {
        return None;
    }
    let mut m = [[T::ZERO; N]; N];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            // SAFETY: the caller supplies `N * N` readable values.
            *slot = unsafe { p.add(i * N + j).read() };
        }
    }
    Some(m)
}

fn frequency_weighting_propagate_code<T: Float>(
    code: i32,
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let w: Weighting = weighting_of(code).map_err(UncertainError::Plain)?;
    weighting::frequency_weighting_propagate(w, values, std_devs, correlation)
}

macro_rules! mexport {
    (
        @form $doc:literal, $t:ty, $m:ty, $mo:ty, $u:ident, $p:ident, $core:path,
        [$($pn:ident: $pt:ty),*], ($($a:ident),+)
    ) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// `out` is writable; `detail` is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u($($pn: $pt,)* $($a: $m,)+ out: *mut $mo,
            detail: *mut RmAcousticsErrorDetail) -> i32 {
            const PLAIN: &[&str] = &[$(stringify!($pn),)* $(stringify!($a)),+];
            guarded(PLAIN, PLAIN.len(), &[("out", out.is_null())], detail, |params| {
                let args = [$($a),+];
                let values = args.map(|m| m.value);
                let std_devs = args.map(|m| m.std_dev);
                // SAFETY: `out` is checked and the caller supplies writable memory.
                unsafe {
                    write_result($core($($pn,)* values, std_devs, None), params, out,
                        core::ptr::null_mut())
                }
            })
        }

        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// `values` and `std_devs` have one entry for each real input; `correlation` is null or
        /// has that count squared, row-major; `out` is writable; `out_grad` is null or has one
        /// entry for each real input; `detail` is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p($($pn: $pt,)* values: *const $t, std_devs: *const $t,
            correlation: *const $t, out: *mut $mo, out_grad: *mut $t,
            detail: *mut RmAcousticsErrorDetail) -> i32 {
            const PLAIN: &[&str] = &[$(stringify!($pn),)* $(stringify!($a)),+];
            const PRE: usize = [$(stringify!($pn)),*].len();
            const N: usize = [$(stringify!($a)),+].len();
            guarded(PLAIN, PRE, &[("values", values.is_null()), ("std_devs", std_devs.is_null()),
                ("correlation", false), ("out", out.is_null())], detail, |params| {
                // SAFETY: the pointers are checked and the caller supplies the lengths above.
                unsafe {
                    let v: [$t; N] = read_array(values);
                    let s: [$t; N] = read_array(std_devs);
                    let r = read_matrix::<$t, N>(correlation);
                    write_result($core($($pn,)* v, s, r.as_ref()), params, out, out_grad)
                }
            })
        }
    };
    (
        $doc:literal, $u:ident, $u32:ident, $p:ident, $p32:ident, $core:path,
        [$($pn:ident: $pt:ty),*], ($($a:ident),+)
    ) => {
        mexport!(@form $doc, f64, RmMeasured<f64>, RmMeasuredOut<f64>, $u, $p, $core,
            [$($pn: $pt),*], ($($a),+));
        mexport!(@form $doc, f32, RmMeasured<f32>, RmMeasuredOut<f32>, $u32, $p32, $core,
            [$($pn: $pt),*], ($($a),+));
    };
}

// BEGIN MEASURED EXPORTS (read by tools/gen_capi.py)
