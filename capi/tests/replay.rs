//! Replay of the fixture rows of the named functions through the exported C functions, and a thread test.
#![cfg(test)]

use ricemath_acoustics::*;
use ricemath_acoustics_capi::*;

const F64_ROWS: &str = include_str!("../../tests/fixtures/values.tsv");
const F32_ROWS: &str = include_str!("../../tests/fixtures/values_f32.tsv");
const MARK: f64 = -123.5;
const MARK_INT: u64 = 23130;
type Detail = RmAcousticsErrorDetail;

/// Position of each core error name in the C parameter list of each named function.
#[rustfmt::skip]
const POS: &[(&str, &[(&str, i32)])] = &[
    ("modal_density", &[("volume", 0), ("area", 1), ("edge_length", 2), ("frequency", 3), ("speed", 4)]),
    ("mean_free_path", &[("volume", 0), ("area", 1)]),
    ("fitzroy_reverberation_time", &[("volume", 0), ("areas", 1), ("coefficients", 3), ("speed", 5)]),
    ("weighting_filter", &[("weighting", 0), ("sample_rate", 1), ("sos", 2)]),
    ("sos_response_db", &[("sos", 0), ("frequency", 2), ("sample_rate", 3)]),
    ("sos_filter", &[("sos", 0), ("state", 2), ("input", 4), ("out", 6)]),
    ("weighted_band_levels", &[("weighting", 0), ("fraction", 1), ("band_levels", 3), ("out", 5)]),
    ("weighted_total_level", &[("weighting", 0), ("fraction", 1), ("band_levels", 3)]),
    ("allowed_duration", &[("level", 0), ("criterion_level", 1), ("criterion_duration", 2), ("exchange_rate", 3)]),
    ("dose_to_twa", &[("dose", 0), ("criterion_level", 1), ("exchange_rate", 2)]),
    ("sabine_absorption_area", &[("volume", 0), ("reverberation_time", 1), ("speed", 2), ("attenuation", 3)]),
    ("eyring_mean_coefficient", &[("volume", 0), ("surface_area", 1), ("reverberation_time", 2), ("speed", 3), ("attenuation", 4)]),
    ("room_constant", &[("absorption_area", 0), ("mean_coefficient", 1)]),
    ("critical_distance", &[("directivity", 0), ("room_constant", 1)]),
    ("direct_reverberant_level", &[("power_level", 0), ("directivity", 1), ("distance", 2), ("room_constant", 3)]),
    ("schroeder_frequency", &[("reverberation_time", 0), ("volume", 1), ("speed", 2)]),
    ("mode_count", &[("volume", 0), ("area", 1), ("edge_length", 2), ("frequency", 3), ("speed", 4)]),
    ("rectangular_mode_frequency", &[("lengths", 0), ("orders", 2), ("speed", 4)]),

    ("molar_mass_humid_air", &[("vapour_fraction", 0)]),
    ("heat_capacity_ratio_humid_air", &[("vapour_fraction", 0)]),
    ("speed_of_sound_humid_air", &[("temperature", 0), ("vapour_fraction", 1)]),
    ("humid_air_density", &[("temperature", 0), ("pressure", 1), ("vapour_fraction", 2)]),
    ("band_filter", &[("fraction", 0), ("index", 1), ("order", 2), ("sample_rate", 3), ("sos", 4)]),
    ("exponential_mean_squares", &[("pressures", 0), ("sample_rate", 2), ("time_constant", 3), ("out", 4)]),
    ("max_time_weighted_level", &[("pressures", 0), ("sample_rate", 2), ("time_constant", 3), ("reference", 4)]),
    ("peak_level", &[("pressures", 0), ("reference", 2)]),
    ("daily_exposure_level", &[("levels", 0), ("durations", 2), ("reference_duration", 4)]),
    ("noise_dose", &[("levels", 0), ("durations", 2), ("criterion_level", 4), ("criterion_duration", 5), ("exchange_rate", 6), ("threshold", 7)]),

    ("db_from_power_ratio", &[("ratio", 0)]),
    ("db_from_amplitude_ratio", &[("ratio", 0)]),
    ("power_ratio_from_db", &[("level", 0)]),
    ("amplitude_ratio_from_db", &[("level", 0)]),
    ("db_sum", &[("levels", 0)]),
    ("db_mean", &[("levels", 0)]),
    ("db_difference", &[("total", 0), ("background", 1)]),
    ("speed_of_sound_air", &[("temperature", 0)]),
    ("air_density", &[("temperature", 0), ("pressure", 1)]),
    ("characteristic_impedance_air", &[("temperature", 0), ("pressure", 1)]),
    ("wavelength", &[("speed", 0), ("frequency", 1)]),
    ("mass_law_normal", &[("surface_mass", 0), ("frequency", 1), ("impedance", 2)]),
    ("mass_law_diffuse", &[("surface_mass", 0), ("frequency", 1), ("impedance", 2), ("limit_angle", 3)]),
    ("critical_frequency", &[("speed", 0), ("thickness", 1), ("young_modulus", 2), ("density", 3), ("poisson_ratio", 4)]),
    ("exact_centre_frequency", &[("fraction", 0), ("index", 1)]),
    ("band_edges", &[("fraction", 0), ("index", 1)]),
    ("band_index", &[("fraction", 0), ("frequency", 1)]),
    ("a_weighting", &[("frequency", 0)]),
    ("c_weighting", &[("frequency", 0)]),
    ("frequency_weighting", &[("weighting", 0), ("frequency", 1)]),
    ("equivalent_level", &[("pressures", 0), ("reference", 2)]),
    ("exposure_level", &[("pressures", 0), ("sample_rate", 2), ("reference", 3)]),
    ("exposure_level_from_leq", &[("leq", 0), ("duration", 1)]),
    ("exceedance_level", &[("levels", 0), ("percent", 2)]),
    ("absorption_area", &[("areas", 0), ("coefficients", 2)]),
    ("mean_absorption_coefficient", &[("areas", 0), ("coefficients", 2)]),
    ("sabine_reverberation_time", &[("volume", 0), ("absorption_area", 1), ("speed", 2), ("attenuation", 3)]),
    ("eyring_reverberation_time", &[("volume", 0), ("surface_area", 1), ("mean_coefficient", 2), ("speed", 3), ("attenuation", 4)]),
    ("millington_reverberation_time", &[("volume", 0), ("areas", 1), ("coefficients", 3), ("speed", 5), ("attenuation", 6)]),
    ("schroeder_decay", &[("impulse", 0)]),
    ("decay_time", &[("impulse", 0), ("sample_rate", 2), ("range", 3), ("scratch", 4)]),
    ("decay_time_between", &[("impulse", 0), ("sample_rate", 2), ("start_db", 3), ("end_db", 4), ("scratch", 5)]),
    ("clarity", &[("impulse", 0), ("sample_rate", 2), ("early_time", 3)]),
    ("definition", &[("impulse", 0), ("sample_rate", 2), ("early_time", 3)]),
    ("centre_time", &[("impulse", 0), ("sample_rate", 2)]),
];

/// The result of one row: the core result, the C code and output bits, and the detail.
struct Out {
    core: Result<Vec<u64>, Error>,
    code: i32,
    bits: Vec<u64>,
    detail: Detail,
    code2: i32,
    mark: Option<u64>,
}

#[rustfmt::skip]
fn junk() -> Detail {
    Detail { code: 777, set: 99, expected: 5, found: 6, index: 7, expected_value: 1.5, found_value: 2.5, field: [7; 32], reason: [9; 128] }
}

#[rustfmt::skip]
fn zero() -> Detail {
    Detail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}

/// Fill the detail with other data, call with it, then call again with a null detail.
#[rustfmt::skip]
fn go(core: Result<Vec<u64>, Error>, mark: Option<u64>, call: impl Fn(*mut Detail) -> (i32, Vec<u64>)) -> Out {
    let mut detail = junk();
    let (rc, bits) = call(&raw mut detail);
    let (code2, _) = call(core::ptr::null_mut());
    Out { core, code: rc, bits, detail, code2, mark }
}

fn fb<T: Float>(x: T) -> u64 {
    x.to_f64().to_bits()
}

fn ib(x: i32) -> u64 {
    u64::from(u32::from_ne_bytes(x.to_ne_bytes()))
}

fn sc<T: Float>(core: Result<T, Error>, call: impl Fn(*mut T, *mut Detail) -> i32) -> Out {
    go(
        core.map(|x| vec![fb(x)]),
        Some(fb(T::from_f64(MARK))),
        |d| {
            let mut o = T::from_f64(MARK);
            let rc = call(&raw mut o, d);
            (rc, vec![fb(o)])
        },
    )
}

fn idx(core: Result<i32, Error>, call: impl Fn(*mut i32, *mut Detail) -> i32) -> Out {
    go(core.map(|x| vec![ib(x)]), Some(MARK_INT), |d| {
        let mut o = i32::try_from(MARK_INT).expect("marker");
        let rc = call(&raw mut o, d);
        (rc, vec![ib(o)])
    })
}

#[rustfmt::skip]
fn band<T: Float>(
    core: Result<Band<T>, Error>,
    call: impl Fn(*mut RmAcousticsBand<T>, *mut Detail) -> i32,
) -> Out {
    let m = T::from_f64(MARK);
    go(
        core.map(|b| vec![fb(b.lower), fb(b.centre), fb(b.upper)]),
        None,
        |d| {
            let mut o = RmAcousticsBand {
                lower: m,
                centre: m,
                upper: m,
            };
            let rc = call(&raw mut o, d);
            (rc, vec![fb(o.lower), fb(o.centre), fb(o.upper)])
        },
    )
}

#[rustfmt::skip]
fn arr<T: Float>(
    core: Result<Vec<T>, Error>,
    n: usize,
    call: impl Fn(*mut T, *mut Detail) -> i32,
) -> Out {
    go(core.map(|v| v.into_iter().map(fb).collect()), None, |d| {
        let mut o = vec![T::from_f64(MARK); n];
        let rc = call(o.as_mut_ptr(), d);
        (rc, o.into_iter().map(fb).collect())
    })
}

fn uint<T: Float>(v: T) -> u32 {
    format!("{}", v.to_f64())
        .parse()
        .unwrap_or_else(|e| panic!("not a u32: {v}: {e}"))
}

fn int<T: Float>(v: T) -> i32 {
    format!("{}", v.to_f64())
        .parse()
        .unwrap_or_else(|e| panic!("not an i32: {v}: {e}"))
}

/// The test impulse response of the decay and clarity rows from `[ma, mb, w, n]`.
fn signal<T: Float>(params: &[T]) -> Vec<T> {
    let p: Vec<f64> = params.iter().map(|v| v.to_f64()).collect();
    (0..uint(params[3]))
        .map(|i| {
            let x = f64::from(i);
            T::from_f64((10f64.powf(-6.0 * x / p[0]) + p[2] * 10f64.powf(-6.0 * x / p[1])).sqrt())
        })
        .collect()
}

fn weighting_of(v: &str) -> (Weighting, i32) {
    match v {
        "A" => (Weighting::A, 0),
        "C" => (Weighting::C, 1),
        "Z" => (Weighting::Z, 2),
        other => panic!("not a weighting: {other}"),
    }
}

fn range_of(v: &str) -> (DecayRange, i32) {
    match v {
        "EarlyDecay" => (DecayRange::EarlyDecay, 0),
        "T20" => (DecayRange::T20, 1),
        "T30" => (DecayRange::T30, 2),
        other => panic!("not a decay range: {other}"),
    }
}

macro_rules! c {
    ($f:ident, $($x:expr),+) => {
        // SAFETY: Every pointer is null-free, aligned and valid for its length; detail is null or a live struct.
        unsafe { $f($($x),+) }
    };
}

fn time_signal<T: Float>(a: &[T]) -> (Vec<T>, T, T, T) {
    let [fs, tau, reference, n, start, end, block @ ..] = a else {
        panic!("signal arguments")
    };
    let mut p = vec![T::ZERO; usize::try_from(uint(*n)).expect("length")];
    for (i, slot) in p
        .iter_mut()
        .enumerate()
        .take(usize::try_from(uint(*end)).expect("end"))
        .skip(usize::try_from(uint(*start)).expect("start"))
    {
        *slot = *block.get(i % block.len()).expect("sample");
    }
    (p, *fs, *tau, *reference)
}

fn intervals<T: Float>(a: &[T]) -> (&[T], &[T], &[T]) {
    let [nl, nd, tail @ ..] = a else {
        panic!("interval arguments")
    };
    let (l, tail) = tail.split_at(usize::try_from(uint(*nl)).expect("levels length"));
    let (d, tail) = tail.split_at(usize::try_from(uint(*nd)).expect("durations length"));
    (l, d, tail)
}

/// The table of the named functions: the core call and the C call of each are written once.
macro_rules! table {
    ($($name:literal, $c64:ident, $c32:ident, |$t:ident, $cf:ident, $a:ident, $v:ident| $body:expr;)*) => {
        const NAMED: &[&str] = &[$($name),*];
        fn run64(name: &str, v: &str, a: &[f64]) -> Option<Out> {
            Some(match name { $($name => { type $t = f64; let $cf = $c64; let $a: &[$t] = a; let $v = v; let _ = $v; $body })* _ => return None })
        }
        fn run32(name: &str, v: &str, a: &[f32]) -> Option<Out> {
            Some(match name { $($name => { type $t = f32; let $cf = $c32; let $a: &[$t] = a; let $v = v; let _ = $v; $body })* _ => return None })
        }
    };
}

#[rustfmt::skip]
table! {
    "modal_density", rm_acoustics_modal_density, rm_acoustics_modal_density_f32, |F, cf, a, v| { let [volume, area, edge, frequency, speed] = a else { panic!("modal arguments") }; sc(room::modal_density(*volume, *area, *edge, *frequency, *speed), |o, d| c!(cf, *volume, *area, *edge, *frequency, *speed, o, d)) };
    "mean_free_path", rm_acoustics_mean_free_path, rm_acoustics_mean_free_path_f32, |F, cf, a, v| { let [volume, area] = a else { panic!("path arguments") }; sc(room::mean_free_path(*volume, *area), |o, d| c!(cf, *volume, *area, o, d)) };
    "fitzroy_reverberation_time", rm_acoustics_fitzroy_reverberation_time, rm_acoustics_fitzroy_reverberation_time_f32, |F, cf, a, v| { let [volume, x, y, z, ax, ay, az, speed] = a else { panic!("Fitzroy arguments") }; let areas = [*x, *y, *z]; let coefficients = [*ax, *ay, *az]; sc(room::fitzroy_reverberation_time(*volume, areas, coefficients, *speed), |o, d| c!(cf, *volume, areas.as_ptr(), 3, coefficients.as_ptr(), 3, *speed, o, d)) };
    "weighting_filter", rm_acoustics_weighting_filter, rm_acoustics_weighting_filter_f32, |F, cf, a, v| {
        let [fs, _, _, capacity] = a else { panic!("design arguments") };
        let n = usize::try_from(uint(*capacity)).expect("capacity"); let (w, code) = weighting_of(v);
        let mut sos = vec![[F::ZERO; 6]; n];
        let result = weighting::weighting_filter(w, *fs, &mut sos).map(|written| { let mut bits: Vec<_> = sos.iter().flatten().copied().map(fb).collect(); bits.push(u64::try_from(written).expect("count")); bits });
        go(result, None, |d| { let mut out = vec![[F::ZERO; 6]; n]; let mut written = usize::MAX; let rc = c!(cf, code, *fs, out.as_mut_ptr().cast(), n, &raw mut written, d); let mut bits: Vec<_> = out.into_iter().flatten().map(fb).collect(); bits.push(u64::try_from(written).expect("count")); (rc, bits) })
    };
    "sos_response_db", rm_acoustics_sos_response_db, rm_acoustics_sos_response_db_f32, |F, cf, a, v| {
        if v == "fresh" {
            let [frequency, fs, coefficients @ ..] = a else { panic!("fresh response arguments") };
            let sos: [F; 6] = coefficients.try_into().expect("one section");
            return Some(sc(weighting::sos_response_db(&[sos], *frequency, *fs), |o, d| c!(cf, sos.as_ptr(), 1, *frequency, *fs, o, d)));
        }
        let [fs, frequency, _, _] = a else { panic!("response arguments") }; let (w, _) = weighting_of(if v == "zero" { "A" } else { v });
        let mut sos = [[F::ZERO; 6]; 3]; let n = weighting::weighting_filter(w, *fs, &mut sos).unwrap();
        if v == "zero" { sos.first_mut().unwrap().get_mut(..3).unwrap().fill(F::ZERO); }
        sc(weighting::sos_response_db(sos.get(..n).unwrap(), *frequency, *fs), |o, d| c!(cf, sos.as_ptr().cast(), n, *frequency, *fs, o, d))
    };
    "sos_filter", rm_acoustics_sos_filter, rm_acoustics_sos_filter_f32, |F, cf, a, v| {
        if v == "fresh" {
            let (coefficients, input) = a.split_at(6); let sos: [F; 6] = coefficients.try_into().expect("one section");
            let mut state = [[F::ZERO; 2]; 1]; let mut out = vec![F::ZERO; input.len()];
            let result = weighting::sos_filter(&[sos], &mut state, input, &mut out).map(|()| out.into_iter().chain(state.into_iter().flatten()).map(fb).collect());
            return Some(go(result, None, |d| { let mut state = [[F::ZERO; 2]; 1]; let mut out = vec![F::ZERO; input.len()]; let rc = c!(cf, sos.as_ptr(), 1, state.as_mut_ptr().cast(), 1, input.as_ptr(), input.len(), out.as_mut_ptr(), input.len(), d); (rc, out.into_iter().chain(state.into_iter().flatten()).map(fb).collect()) }));
        }
        let [fs, _, _, _] = a else { panic!("filter arguments") }; let v = v.strip_prefix("short:").unwrap_or(v);
        let mut sos = [[F::ZERO; 6]; 3]; weighting::weighting_filter(Weighting::A, *fs, &mut sos).unwrap();
        let mut input = [F::ONE; 2]; let first = sos.first_mut().unwrap();
        match v { "sos" => *first.get_mut(3).unwrap() = F::TWO, "input" => *input.first_mut().unwrap() = F::NAN, "overflow" => { *first.first_mut().unwrap() = F::MAX; *input.first_mut().unwrap() = F::MAX; }, _ => {} }
        let n = if v == "state" { 2 } else { 3 }; let len = if v == "out" { 1 } else { 2 };
        let mut state = vec![[F::ZERO; 2]; n]; let mut out = vec![F::ZERO; len];
        let result = weighting::sos_filter(&sos, &mut state, &input, &mut out).map(|()| out.into_iter().chain(state.into_iter().flatten()).map(fb).collect());
        go(result, None, |d| { let mut state = vec![[F::ZERO; 2]; n]; let mut out = vec![F::ZERO; len]; let rc = c!(cf, sos.as_ptr().cast(), 3, state.as_mut_ptr().cast(), n, input.as_ptr(), 2, out.as_mut_ptr(), len, d); (rc, out.into_iter().chain(state.into_iter().flatten()).map(fb).collect()) })
    };
    "weighted_band_levels", rm_acoustics_weighted_band_levels, rm_acoustics_weighted_band_levels_f32, |F, cf, a, v| {
        let [fraction, first, count, levels @ ..] = a else { panic!("spectrum arguments") }; assert_eq!(usize::try_from(uint(*count)).unwrap(), levels.len());
        let (w, code) = weighting_of(v); let mut out = vec![F::ZERO; levels.len()]; let result = weighting::weighted_band_levels(w, uint(*fraction), int(*first), levels, &mut out).map(|()| out);
        arr(result, levels.len(), |o, d| c!(cf, code, uint(*fraction), int(*first), levels.as_ptr(), levels.len(), o, levels.len(), d))
    };
    "weighted_total_level", rm_acoustics_weighted_total_level, rm_acoustics_weighted_total_level_f32, |F, cf, a, v| {
        let [fraction, first, count, levels @ ..] = a else { panic!("spectrum arguments") }; assert_eq!(usize::try_from(uint(*count)).unwrap(), levels.len());
        let (w, code) = weighting_of(v); sc(weighting::weighted_total_level(w, uint(*fraction), int(*first), levels), |o, d| c!(cf, code, uint(*fraction), int(*first), levels.as_ptr(), levels.len(), o, d))
    };
    "allowed_duration", rm_acoustics_allowed_duration, rm_acoustics_allowed_duration_f32, |F, cf, a, v| { let [level, criterion_level, criterion_duration, exchange_rate] = a else { panic!("scalar arguments") }; sc(levels::allowed_duration(*level, *criterion_level, *criterion_duration, *exchange_rate), |o, d| c!(cf, *level, *criterion_level, *criterion_duration, *exchange_rate, o, d)) };
    "dose_to_twa", rm_acoustics_dose_to_twa, rm_acoustics_dose_to_twa_f32, |F, cf, a, v| { let [dose, criterion_level, exchange_rate] = a else { panic!("scalar arguments") }; sc(levels::dose_to_twa(*dose, *criterion_level, *exchange_rate), |o, d| c!(cf, *dose, *criterion_level, *exchange_rate, o, d)) };
    "sabine_absorption_area", rm_acoustics_sabine_absorption_area, rm_acoustics_sabine_absorption_area_f32, |F, cf, a, v| { let [volume, reverberation_time, speed, attenuation] = a else { panic!("scalar arguments") }; sc(room::sabine_absorption_area(*volume, *reverberation_time, *speed, *attenuation), |o, d| c!(cf, *volume, *reverberation_time, *speed, *attenuation, o, d)) };
    "eyring_mean_coefficient", rm_acoustics_eyring_mean_coefficient, rm_acoustics_eyring_mean_coefficient_f32, |F, cf, a, v| { let [volume, surface_area, reverberation_time, speed, attenuation] = a else { panic!("scalar arguments") }; sc(room::eyring_mean_coefficient(*volume, *surface_area, *reverberation_time, *speed, *attenuation), |o, d| c!(cf, *volume, *surface_area, *reverberation_time, *speed, *attenuation, o, d)) };
    "room_constant", rm_acoustics_room_constant, rm_acoustics_room_constant_f32, |F, cf, a, v| { let [absorption_area, mean_coefficient] = a else { panic!("scalar arguments") }; sc(room::room_constant(*absorption_area, *mean_coefficient), |o, d| c!(cf, *absorption_area, *mean_coefficient, o, d)) };
    "critical_distance", rm_acoustics_critical_distance, rm_acoustics_critical_distance_f32, |F, cf, a, v| { let [directivity, room_constant] = a else { panic!("scalar arguments") }; sc(room::critical_distance(*directivity, *room_constant), |o, d| c!(cf, *directivity, *room_constant, o, d)) };
    "direct_reverberant_level", rm_acoustics_direct_reverberant_level, rm_acoustics_direct_reverberant_level_f32, |F, cf, a, v| { let [power_level, directivity, distance, room_constant] = a else { panic!("scalar arguments") }; sc(room::direct_reverberant_level(*power_level, *directivity, *distance, *room_constant), |o, d| c!(cf, *power_level, *directivity, *distance, *room_constant, o, d)) };
    "schroeder_frequency", rm_acoustics_schroeder_frequency, rm_acoustics_schroeder_frequency_f32, |F, cf, a, v| { let [reverberation_time, volume, speed] = a else { panic!("scalar arguments") }; sc(room::schroeder_frequency(*reverberation_time, *volume, *speed), |o, d| c!(cf, *reverberation_time, *volume, *speed, o, d)) };
    "mode_count", rm_acoustics_mode_count, rm_acoustics_mode_count_f32, |F, cf, a, v| { let [volume, area, edge_length, frequency, speed] = a else { panic!("scalar arguments") }; sc(room::mode_count(*volume, *area, *edge_length, *frequency, *speed), |o, d| c!(cf, *volume, *area, *edge_length, *frequency, *speed, o, d)) };
    "rectangular_mode_frequency", rm_acoustics_rectangular_mode_frequency, rm_acoustics_rectangular_mode_frequency_f32, |F, cf, a, v| { let [x, y, z, nx, ny, nz, speed] = a else { panic!("mode arguments") }; let lengths = [*x, *y, *z]; let orders = [*nx, *ny, *nz].map(uint); sc(room::rectangular_mode_frequency(lengths, orders, *speed), |o, d| c!(cf, lengths.as_ptr(), 3, orders.as_ptr(), 3, *speed, o, d)) };

    "molar_mass_humid_air", rm_acoustics_molar_mass_humid_air, rm_acoustics_molar_mass_humid_air_f32, |F, cf, a, v| { let [x] = a else { panic!("air arguments") }; sc(air::molar_mass_humid_air(*x), |o, d| c!(cf, *x, o, d)) };
    "heat_capacity_ratio_humid_air", rm_acoustics_heat_capacity_ratio_humid_air, rm_acoustics_heat_capacity_ratio_humid_air_f32, |F, cf, a, v| { let [x] = a else { panic!("air arguments") }; sc(air::heat_capacity_ratio_humid_air(*x), |o, d| c!(cf, *x, o, d)) };
    "speed_of_sound_humid_air", rm_acoustics_speed_of_sound_humid_air, rm_acoustics_speed_of_sound_humid_air_f32, |F, cf, a, v| { let [x, y] = a else { panic!("air arguments") }; sc(air::speed_of_sound_humid_air(*x, *y), |o, d| c!(cf, *x, *y, o, d)) };
    "humid_air_density", rm_acoustics_humid_air_density, rm_acoustics_humid_air_density_f32, |F, cf, a, v| { let [x, y, z] = a else { panic!("air arguments") }; sc(air::humid_air_density(*x, *y, *z), |o, d| c!(cf, *x, *y, *z, o, d)) };
    "band_filter", rm_acoustics_band_filter, rm_acoustics_band_filter_f32, |F, cf, a, v| { let [b, i, order, fs, _, capacity] = a else { panic!("filter arguments") }; let n = usize::try_from(uint(*capacity)).expect("capacity"); let mut sos = vec![[F::ZERO; 6]; n]; let core = bands::band_filter(uint(*b), int(*i), uint(*order), *fs, &mut sos).map(|written| { let mut bits: Vec<_> = sos.into_iter().flatten().map(fb).collect(); bits.push(u64::try_from(written).expect("count")); bits }); go(core, None, |d| { let mut sos = vec![[F::ZERO; 6]; n]; let mut written = 99; let status = c!(cf, uint(*b), int(*i), uint(*order), *fs, sos.as_mut_ptr().cast(), n, &raw mut written, d); let mut bits: Vec<_> = sos.into_iter().flatten().map(fb).collect(); bits.push(u64::try_from(written).expect("count")); (status, bits) }) };
    "exponential_mean_squares", rm_acoustics_exponential_mean_squares, rm_acoustics_exponential_mean_squares_f32, |F, cf, a, v| { let (p, fs, tau, _) = time_signal(a); let n = if v.starts_with("short:") { v.trim_start_matches("short:").parse().expect("length") } else { p.len() }; let mut out = vec![F::ZERO; n]; let core = levels::exponential_mean_squares(&p, fs, tau, &mut out).map(|()| out); arr(core, n, |o, d| c!(cf, p.as_ptr(), p.len(), fs, tau, o, n, d)) };
    "max_time_weighted_level", rm_acoustics_max_time_weighted_level, rm_acoustics_max_time_weighted_level_f32, |F, cf, a, v| { let (p, fs, tau, r) = time_signal(a); sc(levels::max_time_weighted_level(&p, fs, tau, r), |o, d| c!(cf, p.as_ptr(), p.len(), fs, tau, r, o, d)) };
    "peak_level", rm_acoustics_peak_level, rm_acoustics_peak_level_f32, |F, cf, a, v| { let (p, _, _, r) = time_signal(a); sc(levels::peak_level(&p, r), |o, d| c!(cf, p.as_ptr(), p.len(), r, o, d)) };
    "daily_exposure_level", rm_acoustics_daily_exposure_level, rm_acoustics_daily_exposure_level_f32, |F, cf, a, v| { let (l, d, tail) = intervals(a); let [r] = tail else { panic!("exposure arguments") }; sc(levels::daily_exposure_level(l, d, *r), |o, detail| c!(cf, l.as_ptr(), l.len(), d.as_ptr(), d.len(), *r, o, detail)) };
    "noise_dose", rm_acoustics_noise_dose, rm_acoustics_noise_dose_f32, |F, cf, a, v| { let (l, d, tail) = intervals(a); let [lc, tc, q, threshold] = tail else { panic!("dose arguments") }; sc(levels::noise_dose(l, d, *lc, *tc, *q, *threshold), |o, detail| c!(cf, l.as_ptr(), l.len(), d.as_ptr(), d.len(), *lc, *tc, *q, *threshold, o, detail)) };
    "db_from_power_ratio", rm_acoustics_db_from_power_ratio, rm_acoustics_db_from_power_ratio_f32, |F, cf, a, v| sc(db_from_power_ratio(a[0]), |o, d| c!(cf, a[0], o, d)); "db_from_amplitude_ratio", rm_acoustics_db_from_amplitude_ratio, rm_acoustics_db_from_amplitude_ratio_f32, |F, cf, a, v| sc(db_from_amplitude_ratio(a[0]), |o, d| c!(cf, a[0], o, d)); "power_ratio_from_db", rm_acoustics_power_ratio_from_db, rm_acoustics_power_ratio_from_db_f32, |F, cf, a, v| sc(power_ratio_from_db(a[0]), |o, d| c!(cf, a[0], o, d)); "amplitude_ratio_from_db", rm_acoustics_amplitude_ratio_from_db, rm_acoustics_amplitude_ratio_from_db_f32, |F, cf, a, v| sc(amplitude_ratio_from_db(a[0]), |o, d| c!(cf, a[0], o, d)); "db_sum", rm_acoustics_db_sum, rm_acoustics_db_sum_f32, |F, cf, a, v| sc(db_sum(a), |o, d| c!(cf, a.as_ptr(), a.len(), o, d)); "db_mean", rm_acoustics_db_mean, rm_acoustics_db_mean_f32, |F, cf, a, v| sc(db_mean(a), |o, d| c!(cf, a.as_ptr(), a.len(), o, d)); "db_difference", rm_acoustics_db_difference, rm_acoustics_db_difference_f32, |F, cf, a, v| sc(db_difference(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d)); "speed_of_sound_air", rm_acoustics_speed_of_sound_air, rm_acoustics_speed_of_sound_air_f32, |F, cf, a, v| sc(speed_of_sound_air(a[0]), |o, d| c!(cf, a[0], o, d)); "air_density", rm_acoustics_air_density, rm_acoustics_air_density_f32, |F, cf, a, v| sc(air_density(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d)); "characteristic_impedance_air", rm_acoustics_characteristic_impedance_air, rm_acoustics_characteristic_impedance_air_f32, |F, cf, a, v| sc(characteristic_impedance_air(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d)); "wavelength", rm_acoustics_wavelength, rm_acoustics_wavelength_f32, |F, cf, a, v| sc(wavelength(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d)); "mass_law_normal", rm_acoustics_mass_law_normal, rm_acoustics_mass_law_normal_f32, |F, cf, a, v| sc(mass_law_normal(a[0], a[1], a[2]), |o, d| c!(cf, a[0], a[1], a[2], o, d)); "mass_law_diffuse", rm_acoustics_mass_law_diffuse, rm_acoustics_mass_law_diffuse_f32, |F, cf, a, v| sc(mass_law_diffuse(a[0], a[1], a[2], a[3]), |o, d| c!(cf, a[0], a[1], a[2], a[3], o, d)); "critical_frequency", rm_acoustics_critical_frequency, rm_acoustics_critical_frequency_f32, |F, cf, a, v| sc(critical_frequency(a[0], a[1], a[2], a[3], a[4]), |o, d| c!(cf, a[0], a[1], a[2], a[3], a[4], o, d)); "exact_centre_frequency", rm_acoustics_exact_centre_frequency, rm_acoustics_exact_centre_frequency_f32, |F, cf, a, v| sc(exact_centre_frequency::<F>(uint(a[0]), int(a[1])), |o, d| c!(cf, uint(a[0]), int(a[1]), o, d)); "band_edges", rm_acoustics_band_edges, rm_acoustics_band_edges_f32, |F, cf, a, v| band(band_edges::<F>(uint(a[0]), int(a[1])), |o, d| c!(cf, uint(a[0]), int(a[1]), o, d)); "band_index", rm_acoustics_band_index, rm_acoustics_band_index_f32, |F, cf, a, v| idx(band_index(uint(a[0]), a[1]), |o, d| c!(cf, uint(a[0]), a[1], o, d)); "a_weighting", rm_acoustics_a_weighting, rm_acoustics_a_weighting_f32, |F, cf, a, v| sc(a_weighting(a[0]), |o, d| c!(cf, a[0], o, d)); "c_weighting", rm_acoustics_c_weighting, rm_acoustics_c_weighting_f32, |F, cf, a, v| sc(c_weighting(a[0]), |o, d| c!(cf, a[0], o, d)); "frequency_weighting", rm_acoustics_frequency_weighting, rm_acoustics_frequency_weighting_f32, |F, cf, a, v| { let (w, wc) = weighting_of(v); sc(frequency_weighting(w, a[0]), |o, d| c!(cf, wc, a[0], o, d)) };
    "equivalent_level", rm_acoustics_equivalent_level, rm_acoustics_equivalent_level_f32, |F, cf, a, v| { let (p, r) = a.split_at(a.len() - 1); sc(equivalent_level(p, r[0]), |o, d| c!(cf, p.as_ptr(), p.len(), r[0], o, d)) };
    "exposure_level", rm_acoustics_exposure_level, rm_acoustics_exposure_level_f32, |F, cf, a, v| { let (p, r) = a.split_at(a.len() - 2); sc(exposure_level(p, r[0], r[1]), |o, d| c!(cf, p.as_ptr(), p.len(), r[0], r[1], o, d)) };
    "exposure_level_from_leq", rm_acoustics_exposure_level_from_leq, rm_acoustics_exposure_level_from_leq_f32, |F, cf, a, v| sc(exposure_level_from_leq(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d));
    "exceedance_level", rm_acoustics_exceedance_level, rm_acoustics_exceedance_level_f32, |F, cf, a, v| { let (l, p) = a.split_at(a.len() - 1); let mut sorted = l.to_vec(); let res = exceedance_level(&mut sorted, p[0]); let core = res.map(|x| core::iter::once(fb(x)).chain(sorted.iter().map(|y| fb(*y))).collect()); go(core, Some(fb(F::from_f64(MARK))), |d| { let mut copy = l.to_vec(); let mut o = F::from_f64(MARK); let rc = c!(cf, copy.as_mut_ptr(), copy.len(), p[0], &raw mut o, d); (rc,core::iter::once(fb(o)).chain(copy.iter().map(|y| fb(*y))).collect()) }) };
    "absorption_area", rm_acoustics_absorption_area, rm_acoustics_absorption_area_f32, |F, cf, a, v| { let (x, y) = a.split_at(a.len() / 2); sc(absorption_area(x, y), |o, d| c!(cf, x.as_ptr(), x.len(), y.as_ptr(), y.len(), o, d)) };
    "mean_absorption_coefficient", rm_acoustics_mean_absorption_coefficient, rm_acoustics_mean_absorption_coefficient_f32, |F, cf, a, v| { let (x, y) = a.split_at(a.len() / 2); sc(mean_absorption_coefficient(x, y), |o, d| c!(cf, x.as_ptr(), x.len(), y.as_ptr(), y.len(), o, d)) };
    "sabine_reverberation_time", rm_acoustics_sabine_reverberation_time, rm_acoustics_sabine_reverberation_time_f32, |F, cf, a, v| sc(sabine_reverberation_time(a[0], a[1], a[2], a[3]), |o, d| c!(cf, a[0], a[1], a[2], a[3], o, d));
    "eyring_reverberation_time", rm_acoustics_eyring_reverberation_time, rm_acoustics_eyring_reverberation_time_f32, |F, cf, a, v| sc(eyring_reverberation_time(a[0], a[1], a[2], a[3], a[4]), |o, d| c!(cf, a[0], a[1], a[2], a[3], a[4], o, d));
    "millington_reverberation_time", rm_acoustics_millington_reverberation_time, rm_acoustics_millington_reverberation_time_f32, |F, cf, a, v| { let m = &a[1..a.len() - 2]; let (x, y) = m.split_at(m.len() / 2); let (s, t) = (a[a.len() - 2], a[a.len() - 1]); sc(millington_reverberation_time(a[0], x, y, s, t), |o, d| c!(cf, a[0], x.as_ptr(), x.len(), y.as_ptr(), y.len(), s, t, o, d)) };
    "schroeder_decay", rm_acoustics_schroeder_decay, rm_acoustics_schroeder_decay_f32, |F, cf, a, v| { let h = signal(&a[..4]); let mut s = vec![F::ZERO; h.len()]; let core = schroeder_decay(&h, &mut s).map(|()| s); arr(core, h.len(), |o, d| c!(cf, h.as_ptr(), h.len(), o, h.len(), d)) };
    "decay_time", rm_acoustics_decay_time, rm_acoustics_decay_time_f32, |F, cf, a, v| { let (h, (r, rc)) = (signal(&a[..4]), range_of(v)); let core = decay_time(&h, a[4], r, &mut vec![F::ZERO; h.len()]); sc(core, |o, d| c!(cf, h.as_ptr(), h.len(), a[4], rc, vec![F::ZERO; h.len()].as_mut_ptr(), h.len(), o, d)) };
    "decay_time_between", rm_acoustics_decay_time_between, rm_acoustics_decay_time_between_f32, |F, cf, a, v| { let h = signal(&a[..4]); let core = decay_time_between(&h, a[4], a[5], a[6], &mut vec![F::ZERO; h.len()]); sc(core, |o, d| c!(cf, h.as_ptr(), h.len(), a[4], a[5], a[6], vec![F::ZERO; h.len()].as_mut_ptr(), h.len(), o, d)) };
    "clarity", rm_acoustics_clarity, rm_acoustics_clarity_f32, |F, cf, a, v| { let h = signal(&a[..4]); sc(clarity(&h, a[4], a[5]), |o, d| c!(cf, h.as_ptr(), h.len(), a[4], a[5], o, d)) };
    "definition", rm_acoustics_definition, rm_acoustics_definition_f32, |F, cf, a, v| { let h = signal(&a[..4]); sc(definition(&h, a[4], a[5]), |o, d| c!(cf, h.as_ptr(), h.len(), a[4], a[5], o, d)) };
    "centre_time", rm_acoustics_centre_time, rm_acoustics_centre_time_f32, |F, cf, a, v| { let h = signal(&a[..4]); sc(centre_time(&h, a[4]), |o, d| c!(cf, h.as_ptr(), h.len(), a[4], o, d)) };
}

/// The rows of a fixture file as (function, variant, args).
fn rows(text: &str) -> Vec<(&str, &str, &str, bool)> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().expect("column line").split('\t').collect();
    assert_eq!(cols[..3], ["function", "variant", "args"]);
    lines
        .filter(|l| !l.is_empty() && !l.starts_with("function\t"))
        .flat_map(|l| {
            let mut cells = l.split('\t');
            let function = cells.next().expect("function");
            if cells.clone().next().is_some_and(|cell| cell.contains('|')) {
                return cells
                    .map(|cell| {
                        let mut parts = cell.split('|');
                        let variant = parts.next().expect("variant");
                        let args = parts.next().expect("args");
                        let error = parts.next().expect("error");
                        (function, variant, args, error == "InvalidInput:out")
                    })
                    .collect::<Vec<_>>();
            }
            let f: Vec<&str> = l.split('\t').collect();
            let [function, variant, args, error, ..] = f.as_slice() else {
                panic!("fixture columns")
            };
            vec![(*function, *variant, *args, *error == "InvalidInput:out")]
        })
        .collect()
}

const WITHDRAWN: &str = include_str!("../../docs/withdrawn.txt");

/// True when docs/withdrawn.txt closes the function; the weighting Z rows of the filter and
/// recording functions have no weighting curve and stay.
fn closed(name: &str, variant: &str) -> bool {
    let listed = WITHDRAWN
        .lines()
        .any(|l| !l.starts_with('#') && l.split('\t').next() == Some(name));
    let z_stays = matches!(
        name,
        "weighting_filter" | "recording_total_level" | "recording_level_series"
    ) && variant == "Z";
    listed && !z_stays
}

#[rustfmt::skip]
fn run(is32: bool, row: (&str, &str, &str, bool)) -> Option<Out> {
    if !NAMED.contains(&row.0) || closed(row.0, row.1) { return None; }
    let raw = if matches!(row.0, "daily_exposure_level" | "noise_dose") {
        let groups: Vec<Vec<&str>> = row.2.split(';').map(|g| g.split(',').filter(|s| !s.is_empty() && *s != "-" && *s != "_").collect()).collect();
        let [l, d, tail @ ..] = groups.as_slice() else { panic!("interval row") };
        format!("{};{};{}", l.len(), d.len(), l.iter().chain(d).chain(tail.iter().flatten()).copied().collect::<Vec<_>>().join(";"))
    } else if row.2 == "-" && row.0.ends_with("humid_air") {
        match row.0 { "speed_of_sound_humid_air" => "200;-0.01", _ => "-0.01" }.to_owned()
    } else if row.2 == "-" && row.0 == "humid_air_density" {
        "200;50000;-0.01".to_owned()
    } else { row.2.to_owned() }.replace('_', "-");
    let a: Vec<f64> = if raw == "-" {
        Vec::new()
    } else {
        raw
            .split(';')
            .map(|v| v.parse().unwrap_or_else(|e| panic!("{} {v}: {e}", row.0)))
            .collect()
    };
    let variant = if row.3 { format!("short:{}", row.1) } else { row.1.to_owned() };
    if is32 {
        let b: Vec<f32> = a.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
        run32(row.0, &variant, &b)
    } else {
        run64(row.0, &variant, &a)
    }
}

/// The expected C code of a core error, from the explicit table.
fn expected(name: &str, e: &Error) -> Result<i32, String> {
    match e {
        Error::NoValue { .. } => Ok(2),
        Error::InvalidInput { name: n, .. } => POS
            .iter()
            .find(|(f, _)| *f == name)
            .and_then(|(_, ps)| ps.iter().find(|(p, _)| p == n))
            .map(|(_, p)| 1 + 256 * (p + 1))
            .ok_or_else(|| format!("error name {n} is not in the table")),
        other => Err(format!("unexpected error {other:?}")),
    }
}

#[rustfmt::skip]
fn check(name: &str, o: &Out) -> Result<(), String> {
    match &o.core {
        Ok(bits) if o.code == 0 && o.code2 == 0 && *bits == o.bits && o.detail == zero() => Ok(()),
        Ok(bits) => Err(format!(
            "ok: code {} code2 {} core {bits:?} c {:?} detail {:?}",
            o.code, o.code2, o.bits, o.detail
        )),
        Err(e) => {
            let want = expected(name, e)?;
            let mut detail = fault_of(e, &[]).detail();
            detail.code = want;
            let marked = o.mark.is_none_or(|m| o.bits.first() == Some(&m));
            if o.code == want && o.code2 == want && marked && o.detail == detail {
                Ok(())
            } else {
                Err(format!(
                    "error {e:?}: want {want} got {} / {}, marker kept {marked}, detail {:?}",
                    o.code, o.code2, o.detail
                ))
            }
        }
    }
}

#[test]
fn replay_fixture_rows_through_c() {
    let mut failures = Vec::new();
    let all64 = [
        F64_ROWS,
        include_str!("../../tests/data/weighting_filters.tsv"),
        include_str!("../../tests/data/weighted_bands.tsv"),
        include_str!("../../tests/data/humid_air.tsv"),
        include_str!("../../tests/data/time_weighting.tsv"),
        include_str!("../../tests/data/noise_dose.tsv"),
        include_str!("../../tests/data/room_inverse.tsv"),
        include_str!("../../tests/data/room_field.tsv"),
        include_str!("../../tests/data/room_modes.tsv"),
        include_str!("../../tests/data/band_filters.tsv"),
    ]
    .join("\n");
    let all32 = [
        F32_ROWS,
        include_str!("../../tests/data/weighting_filters_f32.tsv"),
        include_str!("../../tests/data/weighted_bands_f32.tsv"),
        include_str!("../../tests/data/humid_air_f32.tsv"),
        include_str!("../../tests/data/time_weighting_f32.tsv"),
        include_str!("../../tests/data/noise_dose_f32.tsv"),
        include_str!("../../tests/data/room_inverse_f32.tsv"),
        include_str!("../../tests/data/room_field_f32.tsv"),
        include_str!("../../tests/data/room_modes_f32.tsv"),
        include_str!("../../tests/data/band_filters.tsv"),
    ]
    .join("\n");
    for (file, text, is32) in [
        ("f64 fixtures", all64.as_str(), false),
        ("f32 fixtures", all32.as_str(), true),
    ] {
        let (mut n, mut invalid, mut none, mut skipped) = (0, 0, 0, 0);
        let mut seen = std::collections::BTreeSet::new();
        for (i, row) in rows(text).into_iter().enumerate() {
            let Some(out) = run(is32, row) else {
                skipped += 1;
                continue;
            };
            n += 1;
            seen.insert(row.0);
            match &out.core {
                Err(Error::NoValue { .. }) => none += 1,
                Err(_) => invalid += 1,
                Ok(_) => {}
            }
            if let Err(why) = check(row.0, &out) {
                failures.push(format!("{file} {} row {i}: {why}", row.0));
            }
        }
        println!(
            "{file}: {n} rows ({} errors: {invalid} InvalidInput, {none} NoValue), {skipped} rows skipped",
            invalid + none
        );
        for name in NAMED {
            let listed = WITHDRAWN
                .lines()
                .any(|l| l.split('\t').next() == Some(*name));
            assert!(listed || seen.contains(name), "{file}: no row of {name}");
        }
    }
    failures.truncate(20);
    assert!(failures.is_empty(), "failed rows:\n{}", failures.join("\n"));
}

#[test]
#[rustfmt::skip]
fn threads_match_one_thread() {
    let names = ["db_sum", "decay_time_between", "exceedance_level", "clarity", "centre_time"];
    let picked: Vec<_> = rows(F64_ROWS).into_iter().filter(|r| names.contains(&r.0)).collect();
    let single: Vec<Out> = picked.iter().map(|r| run(false, *r).expect("named")).collect();
    assert!(single.iter().any(|o| matches!(o.core, Err(Error::InvalidInput { .. }))));
    assert!(single.iter().any(|o| matches!(o.core, Err(Error::NoValue { .. }))));
    let sig = |o: &Out| (o.code, if o.code == 0 { o.bits.clone() } else { Vec::new() }, o.detail);
    let want: Vec<_> = single.iter().map(sig).collect();
    std::thread::scope(|s| {
        for t in 0..4 {
            let (picked, want) = (&picked, &want);
            s.spawn(move || {
                for round in 0..3 {
                    for k in 0..picked.len() {
                        let i = (k + t * picked.len() / 4 + round * 7) % picked.len();
                        let out = run(false, picked[i]).expect("named");
                        assert_eq!(sig(&out), want[i], "thread {t} round {round} row {i}");
                    }
                }
            });
        }
    });
}

const FRESH: &str = include_str!("../../tests/sverif/generated/fresh_points.tsv");

/// The positions of the real arguments of a fresh row, which the neighbours and the NaN bad
/// inputs change. The integer-only band functions have none; the signal parameters are skipped.
fn real_positions(name: &str, n: usize) -> Vec<usize> {
    match name {
        "exact_centre_frequency" | "band_edges" => Vec::new(),
        "band_index" | "weighting_filter" => vec![1],
        "band_filter" => vec![3],
        "weighted_band_levels" | "weighted_total_level" => (3..n).collect(),
        "rectangular_mode_frequency" => vec![0, 1, 2, 6],
        "schroeder_decay" | "decay_time" | "decay_time_between" | "clarity" | "definition"
        | "centre_time" => (4..n).collect(),
        _ => (0..n).collect(),
    }
}

/// Move the real arguments of `a` one representable value of the row type towards `up`; for
/// the integer-only band functions move the band index by one.
fn step_args(name: &str, a: &[f64], is32: bool, up: bool) -> Vec<f64> {
    let mut b = a.to_vec();
    let pos = real_positions(name, a.len());
    if pos.is_empty() {
        b[1] += if up { 1.0 } else { -1.0 };
        return b;
    }
    for i in pos {
        b[i] = if is32 {
            let x = <f32 as Float>::from_f64(b[i]);
            f64::from(if up { x.next_up() } else { x.next_down() })
        } else if up {
            b[i].next_up()
        } else {
            b[i].next_down()
        };
    }
    b
}

/// The bad input number `n` of a fresh point: NaN in a real argument, an empty impulse
/// response for `schroeder_decay`, or fraction 0 and extreme indices for the band functions.
fn bad_args(name: &str, a: &[f64], n: usize) -> Vec<f64> {
    let mut b = a.to_vec();
    if name == "schroeder_decay" {
        b[3] = 0.0;
        return b;
    }
    let pos = real_positions(name, a.len());
    if pos.is_empty() {
        let (i, v) = [
            (0, 0.0),
            (1, 1_048_576.0),
            (1, -1_048_576.0),
            (1, 1_073_741_824.0),
            (1, -1_073_741_824.0),
        ][n % 5];
        b[i] = v;
        return b;
    }
    b[pos[n % pos.len()]] = f64::NAN;
    b
}

fn args_text(a: &[f64]) -> String {
    a.iter()
        .map(|x| format!("{x:?}"))
        .collect::<Vec<_>>()
        .join(";")
}

/// The extension functions of the fresh table (tests/sverif.rs `EXTENSION_FRESH`). Their rows
/// use the argument order of the crate call, not the fixture order of `run`.
const EXTENSION: [&str; 28] = [
    "molar_mass_humid_air",
    "heat_capacity_ratio_humid_air",
    "speed_of_sound_humid_air",
    "humid_air_density",
    "daily_exposure_level",
    "noise_dose",
    "allowed_duration",
    "dose_to_twa",
    "peak_level",
    "max_time_weighted_level",
    "exponential_mean_squares",
    "room_constant",
    "critical_distance",
    "direct_reverberant_level",
    "schroeder_frequency",
    "sabine_absorption_area",
    "eyring_mean_coefficient",
    "rectangular_mode_frequency",
    "mode_count",
    "modal_density",
    "mean_free_path",
    "fitzroy_reverberation_time",
    "band_filter",
    "weighting_filter",
    "sos_response_db",
    "sos_filter",
    "weighted_band_levels",
    "weighted_total_level",
];

/// The argument text of `run` for the fresh arguments `a`: the interval functions write
/// `levels;durations;tail` with comma-separated groups, and the time functions write
/// `fs;tau;reference;length;start;end;samples`. The other functions use `a` as it is.
fn c_text(name: &str, a: &[f64]) -> String {
    let join = |v: &[f64], sep: &str| {
        v.iter()
            .map(|x| format!("{x:?}"))
            .collect::<Vec<_>>()
            .join(sep)
    };
    let n = a.len();
    let interval = |tail: usize| {
        let (pairs, rest) = a.split_at(n - tail);
        let (l, d) = pairs.split_at(pairs.len() / 2);
        format!("{};{};{}", join(l, ","), join(d, ","), join(rest, ";"))
    };
    let signal = |p: &[f64], fs: f64, tau: f64, r: f64| {
        let len = f64::from(u32::try_from(p.len()).expect("signal length"));
        let mut v = vec![fs, tau, r, len, 0.0, len];
        v.extend_from_slice(p);
        args_text(&v)
    };
    match name {
        "band_filter" => args_text(&[a[0], a[1], a[2], a[3], 0.0, a[2]]),
        "weighting_filter" => args_text(&[a[1], 0.0, 0.0, 3.0]),
        "weighted_band_levels" | "weighted_total_level" => {
            let mut values = vec![a[1], a[2], f64::from(u32::try_from(n - 3).unwrap())];
            values.extend_from_slice(&a[3..]);
            args_text(&values)
        }
        "daily_exposure_level" => interval(1),
        "noise_dose" => interval(4),
        "peak_level" => signal(&a[..n - 1], 0.0, 0.0, a[n - 1]),
        "max_time_weighted_level" => signal(&a[..n - 3], a[n - 3], a[n - 2], a[n - 1]),
        "exponential_mean_squares" => signal(&a[..n - 2], a[n - 2], a[n - 1], 0.0),
        _ => args_text(a),
    }
}

/// The variant encodes selector arguments for the canonical C replay layouts.
fn fresh_variant<'a>(name: &str, variant: &'a str, base: &[f64]) -> &'a str {
    match name {
        "weighting_filter" | "weighted_band_levels" | "weighted_total_level" => match base[0] {
            v if v.abs() <= 0.0 => "A",
            v if (v - 1.0).abs() <= 0.0 => "C",
            _ => "Z",
        },
        "sos_response_db" | "sos_filter" => "fresh",
        _ => variant,
    }
}

/// Given the fresh points table, when each point, its neighbours and five bad inputs per
/// function go through the exported C functions, then the results have the bits of the Rust
/// crate and each error has the status and the argument position of the Rust error name.
#[test]
fn replay_fresh_points_through_c() {
    let mut failures = Vec::new();
    let mut lines = FRESH.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().expect("column line").split('\t').collect();
    assert_eq!(cols[..4], ["type", "function", "variant", "args"]);
    let mut counts: std::collections::BTreeMap<(bool, &str), (usize, usize)> =
        std::collections::BTreeMap::new();
    let mut points = std::collections::BTreeSet::new();
    for line in lines.filter(|l| !l.is_empty()) {
        let [typ, name, variant, args, ..] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("fresh columns")
        };
        if name.starts_with("prop_") {
            continue; // property rows of the D4 grids (tests/sverif.rs), not C function points
        }
        if closed(name, variant) {
            continue; // withdrawn function (docs/WITHDRAWN.md): no value is read
        }
        let is32 = typ == "float32";
        let base: Vec<f64> = args
            .split(';')
            .map(|v| v.parse().unwrap_or_else(|e| panic!("{name} {v}: {e}")))
            .collect();
        let variant = fresh_variant(name, variant, &base);
        let entry = counts.entry((is32, name)).or_default();
        let set = [
            base.clone(),
            step_args(name, &base, is32, true),
            step_args(name, &base, is32, false),
        ];
        for a in set {
            let text = c_text(name, &a);
            if !points.insert((is32, name, variant, text.clone())) {
                continue;
            }
            let out = run(is32, (name, variant, &text, false))
                .unwrap_or_else(|| panic!("{name} is not a C function"));
            entry.0 += 1;
            if let Err(why) = check(name, &out) {
                failures.push(format!("{typ} {name} {text}: {why}"));
            }
        }
        if entry.1 < 5 {
            let text = c_text(name, &bad_args(name, &base, entry.1));
            let out = run(is32, (name, variant, &text, false)).expect("C function");
            entry.1 += 1;
            if !matches!(
                out.core,
                Err(Error::InvalidInput { .. } | Error::NoValue { .. })
            ) {
                failures.push(format!("{typ} {name} bad {text}: the crate gives no error"));
            }
            if let Err(why) = check(name, &out) {
                failures.push(format!("{typ} {name} bad {text}: {why}"));
            }
        }
    }
    let ext = counts.keys().filter(|(_, n)| EXTENSION.contains(n)).count();
    assert_eq!(counts.len() - ext, 68, "34 functions in two types");
    assert_eq!(ext, 56, "28 extension functions in two types");
    for ((is32, name), (p, b)) in &counts {
        // All active functions have at least 20 source rows per type (D5.16).
        let want = 20;
        if *p < want || *b < 5 {
            failures.push(format!(
                "{name} f32 {is32}: {p} fresh points and {b} bad inputs, want at least {want} and 5"
            ));
        }
    }
    println!(
        "fresh C replay: {} points in {} function and type pairs",
        points.len(),
        counts.len()
    );
    failures.truncate(20);
    assert!(
        failures.is_empty(),
        "failed fresh rows:\n{}",
        failures.join("\n")
    );
}
