//! The validation report: replays every fixture row of the 35 functions through the crate root
//! and prints one JSON object (sorted keys, fixed formatting). A row outside its bound makes
//! the example print the row and exit with code 1. The optional argument is a folder with
//! `values.tsv` and `values_f32.tsv` (default: `tests/fixtures`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::process::ExitCode;

use ricemath_acoustics::{
    a_weighting, absorption_area, air_density, amplitude_ratio_from_db, band_edges, band_index,
    c_weighting, centre_time, characteristic_impedance_air, clarity, critical_frequency,
    db_difference, db_from_amplitude_ratio, db_from_power_ratio, db_mean, db_sum, decay_time,
    decay_time_between, definition, equivalent_level, exact_centre_frequency, exceedance_level,
    exposure_level, exposure_level_from_leq, eyring_reverberation_time, frequency_weighting,
    mass_law_diffuse, mass_law_normal, mean_absorption_coefficient,
    millington_reverberation_time, power_ratio_from_db, sabine_reverberation_time,
    schroeder_decay, speed_of_sound_air, wavelength, Band, DecayRange, Error, Float, Weighting,
};

fn uint<T: Float>(v: T) -> u32 {
    format!("{}", v.to_f64()).parse().expect("a u32")
}

fn int<T: Float>(v: T) -> i32 {
    format!("{}", v.to_f64()).parse().expect("an i32")
}

fn signal<T: Float>(p: &[T]) -> Vec<T> {
    let p: Vec<f64> = p.iter().map(|v| v.to_f64()).collect();
    let n: u32 = format!("{}", p[3]).parse().expect("a u32");
    (0..n)
        .map(|i| {
            let x = f64::from(i);
            let g = 10f64.powf(-6.0 * x / p[0]) + p[2] * 10f64.powf(-6.0 * x / p[1]);
            T::from_f64(g.sqrt())
        })
        .collect()
}

fn halves<T: Float>(a: &[T]) -> (&[T], &[T]) {
    a.split_at(a.len() / 2)
}

fn field<T: Float>(variant: &str, b: Band<T>) -> T {
    match variant {
        "lower" => b.lower,
        "centre" => b.centre,
        _ => b.upper,
    }
}

fn call<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Result<T, Error>> {
    let n = a.len();
    Some(match name {
        "db_from_power_ratio" => db_from_power_ratio(a[0]),
        "db_from_amplitude_ratio" => db_from_amplitude_ratio(a[0]),
        "power_ratio_from_db" => power_ratio_from_db(a[0]),
        "amplitude_ratio_from_db" => amplitude_ratio_from_db(a[0]),
        "db_sum" => db_sum(a),
        "db_mean" => db_mean(a),
        "db_difference" => db_difference(a[0], a[1]),
        "speed_of_sound_air" => speed_of_sound_air(a[0]),
        "air_density" => air_density(a[0], a[1]),
        "characteristic_impedance_air" => characteristic_impedance_air(a[0], a[1]),
        "wavelength" => wavelength(a[0], a[1]),
        "exact_centre_frequency" => exact_centre_frequency(uint(a[0]), int(a[1])),
        "band_edges" => band_edges(uint(a[0]), int(a[1])).map(|b| field(v, b)),
        "band_index" => band_index(uint(a[0]), a[1]).map(T::from_i32),
        "a_weighting" => a_weighting(a[0]),
        "c_weighting" => c_weighting(a[0]),
        "frequency_weighting" => {
            let w = match v {
                "A" => Weighting::A,
                "C" => Weighting::C,
                _ => Weighting::Z,
            };
            frequency_weighting(w, a[0])
        }
        "equivalent_level" => equivalent_level(&a[..n - 1], a[n - 1]),
        "exposure_level" => exposure_level(&a[..n - 2], a[n - 2], a[n - 1]),
        "exposure_level_from_leq" => exposure_level_from_leq(a[0], a[1]),
        "exceedance_level" => exceedance_level(&mut a[..n - 1].to_vec(), a[n - 1]),
        "absorption_area" => {
            let (s, c) = halves(a);
            absorption_area(s, c)
        }
        "mean_absorption_coefficient" => {
            let (s, c) = halves(a);
            mean_absorption_coefficient(s, c)
        }
        "sabine_reverberation_time" => sabine_reverberation_time(a[0], a[1], a[2], a[3]),
        "eyring_reverberation_time" => eyring_reverberation_time(a[0], a[1], a[2], a[3], a[4]),
        "millington_reverberation_time" => {
            let (s, c) = halves(&a[1..n - 2]);
            millington_reverberation_time(a[0], s, c, a[n - 2], a[n - 1])
        }
        "schroeder_decay" => {
            let h = signal(&a[..4]);
            let mut s = vec![T::ZERO; h.len()];
            schroeder_decay(&h, &mut s).map(|()| s[uint(a[4]) as usize])
        }
        "decay_time" => {
            let h = signal(&a[..4]);
            let mut s = vec![T::ZERO; h.len()];
            let r = match v {
                "EarlyDecay" => DecayRange::EarlyDecay,
                "T20" => DecayRange::T20,
                _ => DecayRange::T30,
            };
            decay_time(&h, a[4], r, &mut s)
        }
        "decay_time_between" => {
            let h = signal(&a[..4]);
            let mut s = vec![T::ZERO; h.len()];
            decay_time_between(&h, a[4], a[5], a[6], &mut s)
        }
        "clarity" => clarity(&signal(&a[..4]), a[4], a[5]),
        "definition" => definition(&signal(&a[..4]), a[4], a[5]),
        "centre_time" => centre_time(&signal(&a[..4]), a[4]),
        "mass_law_normal" => mass_law_normal(a[0], a[1], a[2]),
        "mass_law_diffuse" => mass_law_diffuse(a[0], a[1], a[2], a[3]),
        "critical_frequency" => critical_frequency(a[0], a[1], a[2], a[3], a[4]),
        _ => return None,
    })
}

#[derive(Default)]
struct Stat {
    rows: usize,
    error_rows: usize,
    x_rows: usize,
    worst: f64,
    k: f64,
}

fn num(s: &str) -> f64 {
    s.parse().unwrap_or_else(|e| panic!("bad number {s:?}: {e}"))
}

/// Replays one fixture file; returns the statistics by function and the failed rows.
fn replay<T: Float>(path: &str) -> (BTreeMap<String, Stat>, Vec<String>) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().expect("column line").split('\t').collect();
    let at = |c: &str| cols.iter().position(|x| *x == c).expect("column");
    let (cf, cv, ca, ce) = (at("function"), at("variant"), at("args"), at("error"));
    let (co, cs, ck, cx) = (at("o"), at("scale"), at("k"), at("x"));
    let eps = T::EPSILON.to_f64();
    let mut stats: BTreeMap<String, Stat> = BTreeMap::new();
    let mut failures = Vec::new();
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        let args: Vec<T> = if r[ca] == "-" {
            Vec::new()
        } else {
            r[ca].split(';').map(|v| T::from_f64(num(v))).collect()
        };
        let Some(got) = call::<T>(r[cf], r[cv], &args) else {
            continue;
        };
        let st = stats.entry(r[cf].to_string()).or_default();
        st.rows += 1;
        let place = format!("{} variant={} args={}", r[cf], r[cv], r[ca]);
        if r[ce] != "-" {
            st.error_rows += 1;
            let ok = match r[ce].strip_prefix("InvalidInput:") {
                Some(w) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == w),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{place}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        let o = num(r[co]);
        let Ok(y) = got else {
            failures.push(format!("{place}: expected {o:e}, got an error"));
            continue;
        };
        let y = y.to_f64();
        let unit = eps * num(r[cs]);
        let bound = num(r[ck]) * unit;
        st.k = st.k.max(num(r[ck]));
        if unit > 0.0 {
            st.worst = st.worst.max((y - o).abs() / unit);
        }
        if (y - o).is_nan() || (y - o).abs() > bound {
            failures.push(format!(
                "{place}: route O: got {y:e}, oracle {o:e}, bound {bound:e}"
            ));
        }
        if r[cx] != "-" {
            st.x_rows += 1;
            let x = num(r[cx]);
            if (y - x).is_nan() || (y - x).abs() > bound + (x - o).abs() {
                failures.push(format!("{place}: route X: got {y:e}, x {x:e}"));
            }
        }
    }
    (stats, failures)
}

fn main() -> ExitCode {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| format!("{}/tests/fixtures", env!("CARGO_MANIFEST_DIR")));
    let (s64, mut failures) = replay::<f64>(&format!("{dir}/values.tsv"));
    let (s32, f32_failures) = replay::<f32>(&format!("{dir}/values_f32.tsv"));
    failures.extend(f32_failures);
    for f in &failures {
        eprintln!("FAILED {f}");
    }
    let mut out = String::from("{\n");
    for (i, (ty, stats)) in [("f32", &s32), ("f64", &s64)].into_iter().enumerate() {
        let _ = writeln!(out, "  \"{ty}\": {{");
        for (j, (name, s)) in stats.iter().enumerate() {
            let comma = if j + 1 < stats.len() { "," } else { "" };
            let _ = writeln!(
                out,
                "    \"{name}\": {{\"bound_k\": {:.3}, \"error_rows\": {}, \"rows\": {}, \"worst_error\": {:.3}, \"x_rows\": {}}}{comma}",
                s.k, s.error_rows, s.rows, s.worst, s.x_rows
            );
        }
        out.push_str(if i == 0 { "  },\n" } else { "  }\n" });
    }
    out.push_str("}\n");
    print!("{out}");
    if failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
