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
        // SAFETY: the caller supplies room for one gradient value for each input.
        let room = unsafe { core::slice::from_raw_parts_mut(grad, N) };
        room.copy_from_slice(&p.gradient);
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
    // SAFETY: the caller supplies `N` readable values.
    a.copy_from_slice(unsafe { core::slice::from_raw_parts(p, N) });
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
    // SAFETY: the caller supplies `N * N` readable values.
    let flat = unsafe { core::slice::from_raw_parts(p, N * N) };
    for (row, chunk) in m.iter_mut().zip(flat.chunks_exact(N)) {
        row.copy_from_slice(chunk);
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
            const N: usize = [$(stringify!($a)),+].len();
            const PRE: usize = PLAIN.len() - N;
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
mexport!(
    "Measured and linked-input calls of `air_density`.",
    rm_acoustics_air_density_u,
    rm_acoustics_air_density_f32_u,
    rm_acoustics_air_density_propagate,
    rm_acoustics_air_density_f32_propagate,
    air::air_density_propagate,
    [],
    (temperature, pressure)
);
mexport!(
    "Measured and linked-input calls of `characteristic_impedance_air`.",
    rm_acoustics_characteristic_impedance_air_u,
    rm_acoustics_characteristic_impedance_air_f32_u,
    rm_acoustics_characteristic_impedance_air_propagate,
    rm_acoustics_characteristic_impedance_air_f32_propagate,
    air::characteristic_impedance_air_propagate,
    [],
    (temperature, pressure)
);
mexport!(
    "Measured and linked-input calls of `heat_capacity_ratio_humid_air`.",
    rm_acoustics_heat_capacity_ratio_humid_air_u,
    rm_acoustics_heat_capacity_ratio_humid_air_f32_u,
    rm_acoustics_heat_capacity_ratio_humid_air_propagate,
    rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate,
    air::heat_capacity_ratio_humid_air_propagate,
    [],
    (vapour_fraction)
);
mexport!(
    "Measured and linked-input calls of `humid_air_density`.",
    rm_acoustics_humid_air_density_u,
    rm_acoustics_humid_air_density_f32_u,
    rm_acoustics_humid_air_density_propagate,
    rm_acoustics_humid_air_density_f32_propagate,
    air::humid_air_density_propagate,
    [],
    (temperature, pressure, vapour_fraction)
);
mexport!(
    "Measured and linked-input calls of `molar_mass_humid_air`.",
    rm_acoustics_molar_mass_humid_air_u,
    rm_acoustics_molar_mass_humid_air_f32_u,
    rm_acoustics_molar_mass_humid_air_propagate,
    rm_acoustics_molar_mass_humid_air_f32_propagate,
    air::molar_mass_humid_air_propagate,
    [],
    (vapour_fraction)
);
mexport!(
    "Measured and linked-input calls of `speed_of_sound_air`.",
    rm_acoustics_speed_of_sound_air_u,
    rm_acoustics_speed_of_sound_air_f32_u,
    rm_acoustics_speed_of_sound_air_propagate,
    rm_acoustics_speed_of_sound_air_f32_propagate,
    air::speed_of_sound_air_propagate,
    [],
    (temperature)
);
mexport!(
    "Measured and linked-input calls of `speed_of_sound_humid_air`.",
    rm_acoustics_speed_of_sound_humid_air_u,
    rm_acoustics_speed_of_sound_humid_air_f32_u,
    rm_acoustics_speed_of_sound_humid_air_propagate,
    rm_acoustics_speed_of_sound_humid_air_f32_propagate,
    air::speed_of_sound_humid_air_propagate,
    [],
    (temperature, vapour_fraction)
);
mexport!(
    "Measured and linked-input calls of `wavelength`.",
    rm_acoustics_wavelength_u,
    rm_acoustics_wavelength_f32_u,
    rm_acoustics_wavelength_propagate,
    rm_acoustics_wavelength_f32_propagate,
    air::wavelength_propagate,
    [],
    (speed, frequency)
);
mexport!(
    "Measured and linked-input calls of `amplitude_ratio_from_db`.",
    rm_acoustics_amplitude_ratio_from_db_u,
    rm_acoustics_amplitude_ratio_from_db_f32_u,
    rm_acoustics_amplitude_ratio_from_db_propagate,
    rm_acoustics_amplitude_ratio_from_db_f32_propagate,
    db::amplitude_ratio_from_db_propagate,
    [],
    (level)
);
mexport!(
    "Measured and linked-input calls of `db_difference`.",
    rm_acoustics_db_difference_u,
    rm_acoustics_db_difference_f32_u,
    rm_acoustics_db_difference_propagate,
    rm_acoustics_db_difference_f32_propagate,
    db::db_difference_propagate,
    [],
    (total, background)
);
mexport!(
    "Measured and linked-input calls of `db_from_amplitude_ratio`.",
    rm_acoustics_db_from_amplitude_ratio_u,
    rm_acoustics_db_from_amplitude_ratio_f32_u,
    rm_acoustics_db_from_amplitude_ratio_propagate,
    rm_acoustics_db_from_amplitude_ratio_f32_propagate,
    db::db_from_amplitude_ratio_propagate,
    [],
    (ratio)
);
mexport!(
    "Measured and linked-input calls of `db_from_power_ratio`.",
    rm_acoustics_db_from_power_ratio_u,
    rm_acoustics_db_from_power_ratio_f32_u,
    rm_acoustics_db_from_power_ratio_propagate,
    rm_acoustics_db_from_power_ratio_f32_propagate,
    db::db_from_power_ratio_propagate,
    [],
    (ratio)
);
mexport!(
    "Measured and linked-input calls of `power_ratio_from_db`.",
    rm_acoustics_power_ratio_from_db_u,
    rm_acoustics_power_ratio_from_db_f32_u,
    rm_acoustics_power_ratio_from_db_propagate,
    rm_acoustics_power_ratio_from_db_f32_propagate,
    db::power_ratio_from_db_propagate,
    [],
    (level)
);
mexport!(
    "Measured and linked-input calls of `allowed_duration`.",
    rm_acoustics_allowed_duration_u,
    rm_acoustics_allowed_duration_f32_u,
    rm_acoustics_allowed_duration_propagate,
    rm_acoustics_allowed_duration_f32_propagate,
    levels::allowed_duration_propagate,
    [],
    (level, criterion_level, criterion_duration, exchange_rate)
);
mexport!(
    "Measured and linked-input calls of `dose_to_twa`.",
    rm_acoustics_dose_to_twa_u,
    rm_acoustics_dose_to_twa_f32_u,
    rm_acoustics_dose_to_twa_propagate,
    rm_acoustics_dose_to_twa_f32_propagate,
    levels::dose_to_twa_propagate,
    [],
    (dose, criterion_level, exchange_rate)
);
mexport!(
    "Measured and linked-input calls of `exposure_level_from_leq`.",
    rm_acoustics_exposure_level_from_leq_u,
    rm_acoustics_exposure_level_from_leq_f32_u,
    rm_acoustics_exposure_level_from_leq_propagate,
    rm_acoustics_exposure_level_from_leq_f32_propagate,
    levels::exposure_level_from_leq_propagate,
    [],
    (leq, duration)
);
mexport!(
    "Measured and linked-input calls of `critical_frequency`.",
    rm_acoustics_critical_frequency_u,
    rm_acoustics_critical_frequency_f32_u,
    rm_acoustics_critical_frequency_propagate,
    rm_acoustics_critical_frequency_f32_propagate,
    partition::critical_frequency_propagate,
    [],
    (speed, thickness, young_modulus, density, poisson_ratio)
);
mexport!(
    "Measured and linked-input calls of `mass_law_diffuse`.",
    rm_acoustics_mass_law_diffuse_u,
    rm_acoustics_mass_law_diffuse_f32_u,
    rm_acoustics_mass_law_diffuse_propagate,
    rm_acoustics_mass_law_diffuse_f32_propagate,
    partition::mass_law_diffuse_propagate,
    [],
    (surface_mass, frequency, impedance, limit_angle)
);
mexport!(
    "Measured and linked-input calls of `mass_law_normal`.",
    rm_acoustics_mass_law_normal_u,
    rm_acoustics_mass_law_normal_f32_u,
    rm_acoustics_mass_law_normal_propagate,
    rm_acoustics_mass_law_normal_f32_propagate,
    partition::mass_law_normal_propagate,
    [],
    (surface_mass, frequency, impedance)
);
mexport!(
    "Measured and linked-input calls of `critical_distance`.",
    rm_acoustics_critical_distance_u,
    rm_acoustics_critical_distance_f32_u,
    rm_acoustics_critical_distance_propagate,
    rm_acoustics_critical_distance_f32_propagate,
    room::critical_distance_propagate,
    [],
    (directivity, room_constant)
);
mexport!(
    "Measured and linked-input calls of `direct_reverberant_level`.",
    rm_acoustics_direct_reverberant_level_u,
    rm_acoustics_direct_reverberant_level_f32_u,
    rm_acoustics_direct_reverberant_level_propagate,
    rm_acoustics_direct_reverberant_level_f32_propagate,
    room::direct_reverberant_level_propagate,
    [],
    (power_level, directivity, distance, room_constant)
);
mexport!(
    "Measured and linked-input calls of `eyring_mean_coefficient`.",
    rm_acoustics_eyring_mean_coefficient_u,
    rm_acoustics_eyring_mean_coefficient_f32_u,
    rm_acoustics_eyring_mean_coefficient_propagate,
    rm_acoustics_eyring_mean_coefficient_f32_propagate,
    room::eyring_mean_coefficient_propagate,
    [],
    (volume, surface_area, reverberation_time, speed, attenuation)
);
mexport!(
    "Measured and linked-input calls of `eyring_reverberation_time`.",
    rm_acoustics_eyring_reverberation_time_u,
    rm_acoustics_eyring_reverberation_time_f32_u,
    rm_acoustics_eyring_reverberation_time_propagate,
    rm_acoustics_eyring_reverberation_time_f32_propagate,
    room::eyring_reverberation_time_propagate,
    [],
    (volume, surface_area, mean_coefficient, speed, attenuation)
);
mexport!(
    "Measured and linked-input calls of `mean_free_path`.",
    rm_acoustics_mean_free_path_u,
    rm_acoustics_mean_free_path_f32_u,
    rm_acoustics_mean_free_path_propagate,
    rm_acoustics_mean_free_path_f32_propagate,
    room::mean_free_path_propagate,
    [],
    (volume, area)
);
mexport!(
    "Measured and linked-input calls of `modal_density`.",
    rm_acoustics_modal_density_u,
    rm_acoustics_modal_density_f32_u,
    rm_acoustics_modal_density_propagate,
    rm_acoustics_modal_density_f32_propagate,
    room::modal_density_propagate,
    [],
    (volume, area, edge_length, frequency, speed)
);
mexport!(
    "Measured and linked-input calls of `mode_count`.",
    rm_acoustics_mode_count_u,
    rm_acoustics_mode_count_f32_u,
    rm_acoustics_mode_count_propagate,
    rm_acoustics_mode_count_f32_propagate,
    room::mode_count_propagate,
    [],
    (volume, area, edge_length, frequency, speed)
);
mexport!(
    "Measured and linked-input calls of `room_constant`.",
    rm_acoustics_room_constant_u,
    rm_acoustics_room_constant_f32_u,
    rm_acoustics_room_constant_propagate,
    rm_acoustics_room_constant_f32_propagate,
    room::room_constant_propagate,
    [],
    (absorption_area, mean_coefficient)
);
mexport!(
    "Measured and linked-input calls of `sabine_absorption_area`.",
    rm_acoustics_sabine_absorption_area_u,
    rm_acoustics_sabine_absorption_area_f32_u,
    rm_acoustics_sabine_absorption_area_propagate,
    rm_acoustics_sabine_absorption_area_f32_propagate,
    room::sabine_absorption_area_propagate,
    [],
    (volume, reverberation_time, speed, attenuation)
);
mexport!(
    "Measured and linked-input calls of `sabine_reverberation_time`.",
    rm_acoustics_sabine_reverberation_time_u,
    rm_acoustics_sabine_reverberation_time_f32_u,
    rm_acoustics_sabine_reverberation_time_propagate,
    rm_acoustics_sabine_reverberation_time_f32_propagate,
    room::sabine_reverberation_time_propagate,
    [],
    (volume, absorption_area, speed, attenuation)
);
mexport!(
    "Measured and linked-input calls of `schroeder_frequency`.",
    rm_acoustics_schroeder_frequency_u,
    rm_acoustics_schroeder_frequency_f32_u,
    rm_acoustics_schroeder_frequency_propagate,
    rm_acoustics_schroeder_frequency_f32_propagate,
    room::schroeder_frequency_propagate,
    [],
    (reverberation_time, volume, speed)
);
mexport!(
    "Measured and linked-input calls of `a_weighting`.",
    rm_acoustics_a_weighting_u,
    rm_acoustics_a_weighting_f32_u,
    rm_acoustics_a_weighting_propagate,
    rm_acoustics_a_weighting_f32_propagate,
    weighting::a_weighting_propagate,
    [],
    (frequency)
);
mexport!(
    "Measured and linked-input calls of `c_weighting`.",
    rm_acoustics_c_weighting_u,
    rm_acoustics_c_weighting_f32_u,
    rm_acoustics_c_weighting_propagate,
    rm_acoustics_c_weighting_f32_propagate,
    weighting::c_weighting_propagate,
    [],
    (frequency)
);
mexport!("Measured and linked-input calls of `frequency_weighting`.", rm_acoustics_frequency_weighting_u, rm_acoustics_frequency_weighting_f32_u, rm_acoustics_frequency_weighting_propagate, rm_acoustics_frequency_weighting_f32_propagate, frequency_weighting_propagate_code, [weighting: i32], (frequency));
// END MEASURED EXPORTS
