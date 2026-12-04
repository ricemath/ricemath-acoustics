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
const POS: &[(&str, &[(&str, i32)])] = &[
    ("db_from_power_ratio", &[("ratio", 0)]),
    ("db_from_amplitude_ratio", &[("ratio", 0)]),
    ("power_ratio_from_db", &[("level", 0)]),
    ("amplitude_ratio_from_db", &[("level", 0)]),
    ("db_sum", &[("levels", 0)]),
    ("db_mean", &[("levels", 0)]),
    ("db_difference", &[("total", 0), ("background", 1)]),
    ("speed_of_sound_air", &[("temperature", 0)]),
    ("air_density", &[("temperature", 0), ("pressure", 1)]),
    (
        "characteristic_impedance_air",
        &[("temperature", 0), ("pressure", 1)],
    ),
    ("wavelength", &[("speed", 0), ("frequency", 1)]),
    (
        "mass_law_normal",
        &[("surface_mass", 0), ("frequency", 1), ("impedance", 2)],
    ),
    (
        "mass_law_diffuse",
        &[
            ("surface_mass", 0),
            ("frequency", 1),
            ("impedance", 2),
            ("limit_angle", 3),
        ],
    ),
    (
        "critical_frequency",
        &[
            ("speed", 0),
            ("thickness", 1),
            ("young_modulus", 2),
            ("density", 3),
            ("poisson_ratio", 4),
        ],
    ),
    ("exact_centre_frequency", &[("fraction", 0), ("index", 1)]),
    ("band_edges", &[("fraction", 0), ("index", 1)]),
    ("band_index", &[("fraction", 0), ("frequency", 1)]),
    ("a_weighting", &[("frequency", 0)]),
    ("c_weighting", &[("frequency", 0)]),
    ("frequency_weighting", &[("weighting", 0), ("frequency", 1)]),
    ("equivalent_level", &[("pressures", 0), ("reference", 2)]),
    (
        "exposure_level",
        &[("pressures", 0), ("sample_rate", 2), ("reference", 3)],
    ),
    ("exposure_level_from_leq", &[("leq", 0), ("duration", 1)]),
    ("exceedance_level", &[("levels", 0), ("percent", 2)]),
    ("absorption_area", &[("areas", 0), ("coefficients", 2)]),
    (
        "mean_absorption_coefficient",
        &[("areas", 0), ("coefficients", 2)],
    ),
    (
        "sabine_reverberation_time",
        &[
            ("volume", 0),
            ("absorption_area", 1),
            ("speed", 2),
            ("attenuation", 3),
        ],
    ),
    (
        "eyring_reverberation_time",
        &[
            ("volume", 0),
            ("surface_area", 1),
            ("mean_coefficient", 2),
            ("speed", 3),
            ("attenuation", 4),
        ],
    ),
    (
        "millington_reverberation_time",
        &[
            ("volume", 0),
            ("areas", 1),
            ("coefficients", 3),
            ("speed", 5),
            ("attenuation", 6),
        ],
    ),
    ("schroeder_decay", &[("impulse", 0)]),
    (
        "decay_time",
        &[
            ("impulse", 0),
            ("sample_rate", 2),
            ("range", 3),
            ("scratch", 4),
        ],
    ),
    (
        "decay_time_between",
        &[
            ("impulse", 0),
            ("sample_rate", 2),
            ("start_db", 3),
            ("end_db", 4),
            ("scratch", 5),
        ],
    ),
    (
        "clarity",
        &[("impulse", 0), ("sample_rate", 2), ("early_time", 3)],
    ),
    (
        "definition",
        &[("impulse", 0), ("sample_rate", 2), ("early_time", 3)],
    ),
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

fn junk() -> Detail {
    Detail {
        code: 777,
        set: 99,
        expected: 5,
        found: 6,
        index: 7,
        expected_value: 1.5,
        found_value: 2.5,
        field: [7; 32],
        reason: [9; 128],
    }
}

fn zero() -> Detail {
    Detail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

/// Fill the detail with other data, call with it, then call again with a null detail.
fn go(
    core: Result<Vec<u64>, Error>,
    mark: Option<u64>,
    call: impl Fn(*mut Detail) -> (i32, Vec<u64>),
) -> Out {
    let mut detail = junk();
    let (code, bits) = call(&mut detail);
    let (code2, _) = call(core::ptr::null_mut());
    Out {
        core,
        code,
        bits,
        detail,
        code2,
        mark,
    }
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
            let code = call(&mut o, d);
            (code, vec![fb(o)])
        },
    )
}

fn idx(core: Result<i32, Error>, call: impl Fn(*mut i32, *mut Detail) -> i32) -> Out {
    go(core.map(|x| vec![ib(x)]), Some(MARK_INT), |d| {
        let mut o = i32::try_from(MARK_INT).expect("marker");
        let code = call(&mut o, d);
        (code, vec![ib(o)])
    })
}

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
            let code = call(&mut o, d);
            (code, vec![fb(o.lower), fb(o.centre), fb(o.upper)])
        },
    )
}

fn arr<T: Float>(
    core: Result<Vec<T>, Error>,
    n: usize,
    call: impl Fn(*mut T, *mut Detail) -> i32,
) -> Out {
    go(core.map(|v| v.into_iter().map(fb).collect()), None, |d| {
        let mut o = vec![T::from_f64(MARK); n];
        let code = call(o.as_mut_ptr(), d);
        (code, o.into_iter().map(fb).collect())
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

table! {
    "db_from_power_ratio", rm_acoustics_db_from_power_ratio, rm_acoustics_db_from_power_ratio_f32, |F, cf, a, v| sc(db_from_power_ratio(a[0]), |o, d| c!(cf, a[0], o, d));
    "db_from_amplitude_ratio", rm_acoustics_db_from_amplitude_ratio, rm_acoustics_db_from_amplitude_ratio_f32, |F, cf, a, v| sc(db_from_amplitude_ratio(a[0]), |o, d| c!(cf, a[0], o, d));
    "power_ratio_from_db", rm_acoustics_power_ratio_from_db, rm_acoustics_power_ratio_from_db_f32, |F, cf, a, v| sc(power_ratio_from_db(a[0]), |o, d| c!(cf, a[0], o, d));
    "amplitude_ratio_from_db", rm_acoustics_amplitude_ratio_from_db, rm_acoustics_amplitude_ratio_from_db_f32, |F, cf, a, v| sc(amplitude_ratio_from_db(a[0]), |o, d| c!(cf, a[0], o, d));
    "db_sum", rm_acoustics_db_sum, rm_acoustics_db_sum_f32, |F, cf, a, v| sc(db_sum(a), |o, d| c!(cf, a.as_ptr(), a.len(), o, d));
    "db_mean", rm_acoustics_db_mean, rm_acoustics_db_mean_f32, |F, cf, a, v| sc(db_mean(a), |o, d| c!(cf, a.as_ptr(), a.len(), o, d));
    "db_difference", rm_acoustics_db_difference, rm_acoustics_db_difference_f32, |F, cf, a, v| sc(db_difference(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d));
    "speed_of_sound_air", rm_acoustics_speed_of_sound_air, rm_acoustics_speed_of_sound_air_f32, |F, cf, a, v| sc(speed_of_sound_air(a[0]), |o, d| c!(cf, a[0], o, d));
    "air_density", rm_acoustics_air_density, rm_acoustics_air_density_f32, |F, cf, a, v| sc(air_density(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d));
    "characteristic_impedance_air", rm_acoustics_characteristic_impedance_air, rm_acoustics_characteristic_impedance_air_f32, |F, cf, a, v| sc(characteristic_impedance_air(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d));
    "wavelength", rm_acoustics_wavelength, rm_acoustics_wavelength_f32, |F, cf, a, v| sc(wavelength(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d));
    "mass_law_normal", rm_acoustics_mass_law_normal, rm_acoustics_mass_law_normal_f32, |F, cf, a, v| sc(mass_law_normal(a[0], a[1], a[2]), |o, d| c!(cf, a[0], a[1], a[2], o, d));
    "mass_law_diffuse", rm_acoustics_mass_law_diffuse, rm_acoustics_mass_law_diffuse_f32, |F, cf, a, v| sc(mass_law_diffuse(a[0], a[1], a[2], a[3]), |o, d| c!(cf, a[0], a[1], a[2], a[3], o, d));
    "critical_frequency", rm_acoustics_critical_frequency, rm_acoustics_critical_frequency_f32, |F, cf, a, v| sc(critical_frequency(a[0], a[1], a[2], a[3], a[4]), |o, d| c!(cf, a[0], a[1], a[2], a[3], a[4], o, d));
    "exact_centre_frequency", rm_acoustics_exact_centre_frequency, rm_acoustics_exact_centre_frequency_f32, |F, cf, a, v| sc(exact_centre_frequency::<F>(uint(a[0]), int(a[1])), |o, d| c!(cf, uint(a[0]), int(a[1]), o, d));
    "band_edges", rm_acoustics_band_edges, rm_acoustics_band_edges_f32, |F, cf, a, v| band(band_edges::<F>(uint(a[0]), int(a[1])), |o, d| c!(cf, uint(a[0]), int(a[1]), o, d));
    "band_index", rm_acoustics_band_index, rm_acoustics_band_index_f32, |F, cf, a, v| idx(band_index(uint(a[0]), a[1]), |o, d| c!(cf, uint(a[0]), a[1], o, d));
    "a_weighting", rm_acoustics_a_weighting, rm_acoustics_a_weighting_f32, |F, cf, a, v| sc(a_weighting(a[0]), |o, d| c!(cf, a[0], o, d));
    "c_weighting", rm_acoustics_c_weighting, rm_acoustics_c_weighting_f32, |F, cf, a, v| sc(c_weighting(a[0]), |o, d| c!(cf, a[0], o, d));
    "frequency_weighting", rm_acoustics_frequency_weighting, rm_acoustics_frequency_weighting_f32, |F, cf, a, v| {
        let (w, wc) = weighting_of(v);
        sc(frequency_weighting(w, a[0]), |o, d| c!(cf, wc, a[0], o, d))
    };
    "equivalent_level", rm_acoustics_equivalent_level, rm_acoustics_equivalent_level_f32, |F, cf, a, v| {
        let (p, r) = a.split_at(a.len() - 1);
        sc(equivalent_level(p, r[0]), |o, d| c!(cf, p.as_ptr(), p.len(), r[0], o, d))
    };
    "exposure_level", rm_acoustics_exposure_level, rm_acoustics_exposure_level_f32, |F, cf, a, v| {
        let (p, r) = a.split_at(a.len() - 2);
        sc(exposure_level(p, r[0], r[1]), |o, d| c!(cf, p.as_ptr(), p.len(), r[0], r[1], o, d))
    };
    "exposure_level_from_leq", rm_acoustics_exposure_level_from_leq, rm_acoustics_exposure_level_from_leq_f32, |F, cf, a, v| sc(exposure_level_from_leq(a[0], a[1]), |o, d| c!(cf, a[0], a[1], o, d));
    "exceedance_level", rm_acoustics_exceedance_level, rm_acoustics_exceedance_level_f32, |F, cf, a, v| {
        let (l, p) = a.split_at(a.len() - 1);
        let mut sorted = l.to_vec();
        let res = exceedance_level(&mut sorted, p[0]);
        let core = res.map(|x| std::iter::once(fb(x)).chain(sorted.iter().map(|y| fb(*y))).collect());
        go(core, Some(fb(F::from_f64(MARK))), |d| {
            let mut copy = l.to_vec();
            let mut o = F::from_f64(MARK);
            let code = c!(cf, copy.as_mut_ptr(), copy.len(), p[0], &mut o, d);
            (code, std::iter::once(fb(o)).chain(copy.iter().map(|y| fb(*y))).collect())
        })
    };
    "absorption_area", rm_acoustics_absorption_area, rm_acoustics_absorption_area_f32, |F, cf, a, v| {
        let (x, y) = a.split_at(a.len() / 2);
        sc(absorption_area(x, y), |o, d| c!(cf, x.as_ptr(), x.len(), y.as_ptr(), y.len(), o, d))
    };
    "mean_absorption_coefficient", rm_acoustics_mean_absorption_coefficient, rm_acoustics_mean_absorption_coefficient_f32, |F, cf, a, v| {
        let (x, y) = a.split_at(a.len() / 2);
        sc(mean_absorption_coefficient(x, y), |o, d| c!(cf, x.as_ptr(), x.len(), y.as_ptr(), y.len(), o, d))
    };
    "sabine_reverberation_time", rm_acoustics_sabine_reverberation_time, rm_acoustics_sabine_reverberation_time_f32, |F, cf, a, v| sc(sabine_reverberation_time(a[0], a[1], a[2], a[3]), |o, d| c!(cf, a[0], a[1], a[2], a[3], o, d));
    "eyring_reverberation_time", rm_acoustics_eyring_reverberation_time, rm_acoustics_eyring_reverberation_time_f32, |F, cf, a, v| sc(eyring_reverberation_time(a[0], a[1], a[2], a[3], a[4]), |o, d| c!(cf, a[0], a[1], a[2], a[3], a[4], o, d));
    "millington_reverberation_time", rm_acoustics_millington_reverberation_time, rm_acoustics_millington_reverberation_time_f32, |F, cf, a, v| {
        let m = &a[1..a.len() - 2];
        let (x, y) = m.split_at(m.len() / 2);
        let (s, t) = (a[a.len() - 2], a[a.len() - 1]);
        sc(millington_reverberation_time(a[0], x, y, s, t), |o, d| c!(cf, a[0], x.as_ptr(), x.len(), y.as_ptr(), y.len(), s, t, o, d))
    };
    "schroeder_decay", rm_acoustics_schroeder_decay, rm_acoustics_schroeder_decay_f32, |F, cf, a, v| {
        let h = signal(&a[..4]);
        let mut s = vec![F::ZERO; h.len()];
        let core = schroeder_decay(&h, &mut s).map(|()| s);
        arr(core, h.len(), |o, d| c!(cf, h.as_ptr(), h.len(), o, h.len(), d))
    };
    "decay_time", rm_acoustics_decay_time, rm_acoustics_decay_time_f32, |F, cf, a, v| {
        let (h, (r, rc)) = (signal(&a[..4]), range_of(v));
        let core = decay_time(&h, a[4], r, &mut vec![F::ZERO; h.len()]);
        sc(core, |o, d| c!(cf, h.as_ptr(), h.len(), a[4], rc, vec![F::ZERO; h.len()].as_mut_ptr(), h.len(), o, d))
    };
    "decay_time_between", rm_acoustics_decay_time_between, rm_acoustics_decay_time_between_f32, |F, cf, a, v| {
        let h = signal(&a[..4]);
        let core = decay_time_between(&h, a[4], a[5], a[6], &mut vec![F::ZERO; h.len()]);
        sc(core, |o, d| c!(cf, h.as_ptr(), h.len(), a[4], a[5], a[6], vec![F::ZERO; h.len()].as_mut_ptr(), h.len(), o, d))
    };
    "clarity", rm_acoustics_clarity, rm_acoustics_clarity_f32, |F, cf, a, v| {
        let h = signal(&a[..4]);
        sc(clarity(&h, a[4], a[5]), |o, d| c!(cf, h.as_ptr(), h.len(), a[4], a[5], o, d))
    };
    "definition", rm_acoustics_definition, rm_acoustics_definition_f32, |F, cf, a, v| {
        let h = signal(&a[..4]);
        sc(definition(&h, a[4], a[5]), |o, d| c!(cf, h.as_ptr(), h.len(), a[4], a[5], o, d))
    };
    "centre_time", rm_acoustics_centre_time, rm_acoustics_centre_time_f32, |F, cf, a, v| {
        let h = signal(&a[..4]);
        sc(centre_time(&h, a[4]), |o, d| c!(cf, h.as_ptr(), h.len(), a[4], o, d))
    };
}

/// The rows of a fixture file as (function, variant, args).
fn rows(text: &str) -> Vec<(&str, &str, &str)> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().expect("column line").split('\t').collect();
    assert_eq!(cols[..3], ["function", "variant", "args"]);
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f[0], f[1], f[2])
        })
        .collect()
}

fn run(is32: bool, row: (&str, &str, &str)) -> Option<Out> {
    let a: Vec<f64> = if row.2 == "-" {
        Vec::new()
    } else {
        row.2
            .split(';')
            .map(|v| v.parse().expect("number"))
            .collect()
    };
    if is32 {
        let b: Vec<f32> = a.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
        run32(row.0, row.1, &b)
    } else {
        run64(row.0, row.1, &a)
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
    for (file, text, is32) in [
        ("values.tsv", F64_ROWS, false),
        ("values_f32.tsv", F32_ROWS, true),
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
            assert!(seen.contains(name), "{file}: no row of {name}");
        }
    }
    failures.truncate(20);
    assert!(failures.is_empty(), "failed rows:\n{}", failures.join("\n"));
}

#[test]
fn threads_match_one_thread() {
    let all = rows(F64_ROWS);
    let picked: Vec<(&str, &str, &str)> = all
        .into_iter()
        .filter(|r| {
            [
                "db_sum",
                "band_edges",
                "exceedance_level",
                "clarity",
                "decay_time",
            ]
            .contains(&r.0)
        })
        .collect();
    let single: Vec<Out> = picked
        .iter()
        .map(|r| run(false, *r).expect("named"))
        .collect();
    assert!(
        single
            .iter()
            .any(|o| matches!(o.core, Err(Error::InvalidInput { .. })))
    );
    assert!(
        single
            .iter()
            .any(|o| matches!(o.core, Err(Error::NoValue { .. })))
    );
    let sig = |o: &Out| {
        (
            o.code,
            if o.code == 0 {
                o.bits.clone()
            } else {
                Vec::new()
            },
            o.detail,
        )
    };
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
