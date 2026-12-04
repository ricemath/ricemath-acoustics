//! Native results of every fixture row, through the numbered `call` of the adapter.
//!
//! Stdout: one `R` line per row (tab separated: `R`, type, function number, case, arguments,
//! results, status, detail field; the numbers are 16 hex digits of `to_bits`, `-` for none),
//! last line `END <count>`. A row without an error must give `Ok`; a row with an error must
//! give the error of its column; a `BadCall` is a failure (stderr, exit 1).
//! The rows whose error is a too small output buffer of the core call cannot be put through
//! `call`, which owns its buffers: they are listed with the status that `call` gives.
use ricemath_acoustics::weighting::weighting_filter;
use ricemath_acoustics::{Float, Weighting};
use ricemath_acoustics_wasm::{FUNCTION_NAMES, Fault, call};

struct Row {
    function: String,
    variant: String,
    args: String,
    error: String,
    case: String,
}

const FILES: [(&str, &str, bool); 20] = [
    (
        "values",
        include_str!("../../tests/fixtures/values.tsv"),
        false,
    ),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        true,
    ),
    (
        "band_filters",
        include_str!("../../tests/data/band_filters.tsv"),
        false,
    ),
    (
        "band_filters_f32",
        include_str!("../../tests/data/band_filters.tsv"),
        true,
    ),
    (
        "humid_air",
        include_str!("../../tests/data/humid_air.tsv"),
        false,
    ),
    (
        "humid_air_f32",
        include_str!("../../tests/data/humid_air_f32.tsv"),
        true,
    ),
    (
        "noise_dose",
        include_str!("../../tests/data/noise_dose.tsv"),
        false,
    ),
    (
        "noise_dose_f32",
        include_str!("../../tests/data/noise_dose_f32.tsv"),
        true,
    ),
    (
        "room_field",
        include_str!("../../tests/data/room_field.tsv"),
        false,
    ),
    (
        "room_field_f32",
        include_str!("../../tests/data/room_field_f32.tsv"),
        true,
    ),
    (
        "room_inverse",
        include_str!("../../tests/data/room_inverse.tsv"),
        false,
    ),
    (
        "room_inverse_f32",
        include_str!("../../tests/data/room_inverse_f32.tsv"),
        true,
    ),
    (
        "room_modes",
        include_str!("../../tests/data/room_modes.tsv"),
        false,
    ),
    (
        "room_modes_f32",
        include_str!("../../tests/data/room_modes_f32.tsv"),
        true,
    ),
    (
        "time_weighting",
        include_str!("../../tests/data/time_weighting.tsv"),
        false,
    ),
    (
        "time_weighting_f32",
        include_str!("../../tests/data/time_weighting_f32.tsv"),
        true,
    ),
    (
        "weighted_bands",
        include_str!("../../tests/data/weighted_bands.tsv"),
        false,
    ),
    (
        "weighted_bands_f32",
        include_str!("../../tests/data/weighted_bands_f32.tsv"),
        true,
    ),
    (
        "weighting_filters",
        include_str!("../../tests/data/weighting_filters.tsv"),
        false,
    ),
    (
        "weighting_filters_f32",
        include_str!("../../tests/data/weighting_filters_f32.tsv"),
        true,
    ),
];

fn rows(name: &str, text: &str) -> Vec<Row> {
    let mut out = Vec::new();
    for (n, line) in text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .enumerate()
    {
        let f: Vec<&str> = line.split('\t').collect();
        let case = |k: usize| format!("{name}:{}", n * 1000 + k);
        if f[1].contains('|') || f[0] == "room_constant" || name.starts_with("room_") {
            for (k, c) in f[1..].iter().enumerate() {
                let r: Vec<&str> = c.split('|').collect();
                out.push(Row {
                    function: f[0].into(),
                    variant: r[0].into(),
                    args: r[1].into(),
                    error: r[2].into(),
                    case: case(k),
                });
            }
        } else {
            out.push(Row {
                function: f[0].into(),
                variant: f[1].into(),
                args: f[2].into(),
                error: f[3].into(),
                case: case(0),
            });
        }
    }
    out
}

fn num(s: &str) -> f64 {
    s.parse()
        .unwrap_or_else(|e| panic!("bad number {s:?}: {e}"))
}

fn list(s: &str) -> Vec<f64> {
    if s == "-" || s == "_" {
        Vec::new()
    } else {
        s.split(',').map(|v| num(&v.replace('_', "-"))).collect()
    }
}

fn code(variant: &str) -> f64 {
    match variant {
        "A" | "EarlyDecay" => 0.0,
        "C" | "T20" => 1.0,
        _ => 2.0,
    }
}

fn filter<T: Float>(w: Weighting, rate: f64) -> Vec<f64> {
    let mut sos = [[T::ZERO; 6]; 3];
    let n = weighting_filter(w, T::from_f64(rate), &mut sos).expect("weighting filter");
    sos[..n].iter().flatten().map(|v| v.to_f64()).collect()
}

/// The numbered function and the flat arguments of one row; `true` when only a too small
/// output buffer of the core call gives the error of the column.
fn flat(row: &Row, single: bool) -> (String, Vec<f64>, bool) {
    let a: Vec<f64> = if row.function == "daily_exposure_level" || row.function == "noise_dose" {
        Vec::new()
    } else if row.args == "-" {
        // A fixture row without arguments: the vapour fraction is not a number.
        let arity = match row.function.as_str() {
            "humid_air_density" => 3,
            "speed_of_sound_humid_air" => 2,
            _ => 1,
        };
        let mut a = vec![293.15, 101_325.0][..arity - 1].to_vec();
        a.push(f64::NAN);
        a
    } else {
        row.args.split(';').map(num).collect()
    };
    let (v, e) = (row.variant.as_str(), row.error.as_str());
    let mut name = row.function.clone();
    let mut cap = false;
    let tail = |from: usize, to: usize| a[from..a.len() - to].to_vec();
    let flatv: Vec<f64> = match row.function.as_str() {
        "equivalent_level" => [vec![a[a.len() - 1]], tail(0, 1)].concat(),
        "exposure_level" => [a[a.len() - 2..].to_vec(), tail(0, 2)].concat(),
        "exceedance_level" => [vec![a[a.len() - 1]], tail(0, 1)].concat(),
        "frequency_weighting" => vec![code(v), a[0]],
        "absorption_area" | "mean_absorption_coefficient" => {
            [vec![(a.len() / 2) as f64], a.clone()].concat()
        }
        "millington_reverberation_time" => {
            let n = a.len();
            [
                vec![a[0], a[n - 2], a[n - 1], ((n - 3) / 2) as f64],
                a[1..n - 2].to_vec(),
            ]
            .concat()
        }
        "schroeder_decay" | "decay_time" | "decay_time_between" | "clarity" | "definition"
        | "centre_time" => {
            let h = signal(&a[..4], single);
            match row.function.as_str() {
                "schroeder_decay" => h,
                "decay_time" => [vec![a[4], code(v)], h].concat(),
                "decay_time_between" => [vec![a[4], a[5], a[6]], h].concat(),
                "centre_time" => [vec![a[4]], h].concat(),
                _ => [vec![a[4], a[5]], h].concat(),
            }
        }
        "band_filter" => {
            cap = e == "InvalidInput:sos";
            a[..4].to_vec()
        }
        "rectangular_mode_frequency" => vec![a[6], a[0], a[1], a[2], a[3], a[4], a[5]],
        "fitzroy_reverberation_time" => vec![a[0], a[7], a[1], a[2], a[3], a[4], a[5], a[6]],
        "exponential_mean_squares" | "max_time_weighted_level" | "peak_level" => {
            let n = a[3] as usize;
            let block = &a[6..];
            let mut p = vec![0.0; n];
            for i in a[4] as usize..a[5] as usize {
                p[i] = block[i % block.len()];
            }
            cap = e == "InvalidInput:out";
            match row.function.as_str() {
                "exponential_mean_squares" => [vec![a[0], a[1]], p].concat(),
                "max_time_weighted_level" => [vec![a[0], a[1], a[2]], p].concat(),
                _ => [vec![a[2]], p].concat(),
            }
        }
        "weighted_band_levels" | "weighted_total_level" => {
            let k = a[2] as usize;
            [vec![code(v), a[0], a[1]], a[3..3 + k].to_vec()].concat()
        }
        "weighting_filter" => {
            cap = e == "InvalidInput:sos";
            vec![code(v), a[0]]
        }
        "sos_response_db" => {
            let mut s = if single {
                filter::<f32>(w(v), a[0])
            } else {
                filter::<f64>(w(v), a[0])
            };
            if v == "zero" {
                s[..3].fill(0.0);
            }
            [vec![a[1], a[0]], s].concat()
        }
        "sos_filter" => {
            let mut s = if single {
                filter::<f32>(Weighting::A, a[0])
            } else {
                filter::<f64>(Weighting::A, a[0])
            };
            let max = if single {
                f64::from(f32::MAX)
            } else {
                f64::MAX
            };
            let mut input = vec![1.0, 1.0];
            match v {
                "sos" => s[3] = 2.0,
                "input" => input[0] = f64::NAN,
                "overflow" => {
                    s[0] = max;
                    input[0] = max;
                }
                _ => cap = e == "InvalidInput:out" || e == "InvalidInput:state",
            }
            [vec![3.0], s, vec![0.0; 6], input].concat()
        }
        "daily_exposure_level" | "noise_dose" => {
            let g: Vec<Vec<f64>> = row.args.split(';').map(list).collect();
            if row.function == "noise_dose" {
                name = "noise_dose".into();
                [
                    vec![g[2][0], g[3][0], g[4][0], g[5][0], g[0].len() as f64],
                    g[0].clone(),
                    g[1].clone(),
                ]
                .concat()
            } else {
                [vec![g[2][0], g[0].len() as f64], g[0].clone(), g[1].clone()].concat()
            }
        }
        _ => a.clone(),
    };
    (name, flatv, cap)
}

fn w(v: &str) -> Weighting {
    match v {
        "C" => Weighting::C,
        "Z" => Weighting::Z,
        _ => Weighting::A,
    }
}

/// The test impulse response of the decay rows, rounded the way of the fixture header.
fn signal(p: &[f64], single: bool) -> Vec<f64> {
    (0..p[3] as u32)
        .map(|i| {
            let x = f64::from(i);
            let g = 10f64.powf(-6.0 * x / p[0]) + p[2] * 10f64.powf(-6.0 * x / p[1]);
            if single {
                f64::from(g.sqrt() as f32)
            } else {
                g.sqrt()
            }
        })
        .collect()
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        "-".into()
    } else {
        v.iter()
            .map(|x| format!("{:016x}", x.to_bits()))
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn main() {
    let (mut count, mut failures) = (0_usize, 0_usize);
    for (name, text, single) in FILES.iter().filter(|f| !f.0.is_empty()) {
        let ty = if *single { "f32" } else { "f64" };
        for row in rows(name, text) {
            let (function, args, cap) = flat(&row, *single);
            let id = FUNCTION_NAMES
                .iter()
                .position(|n| n.to_str() == Ok(function.as_str()))
                .unwrap_or_else(|| panic!("no function {function}"));
            let mut out = Vec::new();
            let result = if *single {
                call::<f32>(id as u32, &args, &mut out)
            } else {
                call::<f64>(id as u32, &args, &mut out)
            };
            let (status, detail) = match &result {
                Ok(()) => (0, "-".to_string()),
                Err(Fault::BadCall(why)) => {
                    eprintln!("{}: BadCall {why}", row.case);
                    failures += 1;
                    (100, "-".to_string())
                }
                Err(Fault::Core(f)) => {
                    let d = f.detail();
                    let field: Vec<u8> = d
                        .field
                        .iter()
                        .take_while(|c| **c != 0)
                        .map(|c| *c as u8)
                        .collect();
                    (d.code, String::from_utf8_lossy(&field).into_owned())
                }
            };
            let kind = status & 0xff;
            let ok = match row.error.as_str() {
                _ if cap => true,
                "-" => status == 0,
                "NoValue" => kind == 2,
                e => kind == 1 && e.strip_prefix("InvalidInput:") == Some(detail.as_str()),
            };
            if !ok {
                eprintln!(
                    "{}: {function} {} expected {} got status {status} {detail}",
                    row.case, row.args, row.error
                );
                failures += 1;
            }
            let detail = if detail.is_empty() {
                "-".to_string()
            } else {
                detail
            };
            println!(
                "R\t{ty}\t{id}\t{}\t{}\t{}\t{status}\t{detail}",
                row.case,
                hex(&args),
                hex(&out)
            );
            count += 1;
        }
    }
    println!("END {count}");
    if failures > 0 {
        eprintln!("{failures} failing rows");
        std::process::exit(1);
    }
}
