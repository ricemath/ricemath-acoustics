//! Native results of every fixture row, through the numbered `call` of the adapter.
//!
//! Stdout: one `R` line per row (tab separated: `R`, type, function number, case, arguments,
//! results, status, detail field; the numbers are 16 hex digits of `to_bits`, `-` for none),
//! last line `END <count>`. A row without an error must give `Ok`; a row with an error must
//! give the error of its column; a `BadCall` is a failure (stderr, exit 1).
use ricemath_acoustics::weighting::weighting_filter;
use ricemath_acoustics::{Float, Weighting};
use ricemath_acoustics_wasm::{FUNCTION_NAMES, Fault, call_with_buffers};
use std::io::Write;

struct Row {
    function: String,
    variant: String,
    args: String,
    error: String,
    case: String,
}

#[rustfmt::skip]
const FILES: [(&str, &str, bool); 20] = [
    ("values", include_str!("../../tests/fixtures/values.tsv"), false),
    ("values_f32", include_str!("../../tests/fixtures/values_f32.tsv"), true),
    ("band_filters", include_str!("../../tests/data/band_filters.tsv"), false),
    ("band_filters_f32", include_str!("../../tests/data/band_filters.tsv"), true),
    ("humid_air", include_str!("../../tests/data/humid_air.tsv"), false),
    ("humid_air_f32", include_str!("../../tests/data/humid_air_f32.tsv"), true),
    ("noise_dose", include_str!("../../tests/data/noise_dose.tsv"), false),
    ("noise_dose_f32", include_str!("../../tests/data/noise_dose_f32.tsv"), true),
    ("room_field", include_str!("../../tests/data/room_field.tsv"), false),
    ("room_field_f32", include_str!("../../tests/data/room_field_f32.tsv"), true),
    ("room_inverse", include_str!("../../tests/data/room_inverse.tsv"), false),
    ("room_inverse_f32", include_str!("../../tests/data/room_inverse_f32.tsv"), true),
    ("room_modes", include_str!("../../tests/data/room_modes.tsv"), false),
    ("room_modes_f32", include_str!("../../tests/data/room_modes_f32.tsv"), true),
    ("time_weighting", include_str!("../../tests/data/time_weighting.tsv"), false),
    ("time_weighting_f32", include_str!("../../tests/data/time_weighting_f32.tsv"), true),
    ("weighted_bands", include_str!("../../tests/data/weighted_bands.tsv"), false),
    ("weighted_bands_f32", include_str!("../../tests/data/weighted_bands_f32.tsv"), true),
    ("weighting_filters", include_str!("../../tests/data/weighting_filters.tsv"), false),
    ("weighting_filters_f32", include_str!("../../tests/data/weighting_filters_f32.tsv"), true),
];

#[rustfmt::skip]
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
        if at(&f, 1).contains('|') || at(&f, 0) == "room_constant" || name.starts_with("room_") {
            for (k, c) in part(&f, 1..).iter().enumerate() {
                let r: Vec<&str> = c.split('|').collect();
                out.push(Row {
                    function: at(&f, 0).into(),
                    variant: at(&r, 0).into(),
                    args: at(&r, 1).into(),
                    error: at(&r, 2).into(),
                    case: case(k),
                });
            }
        } else {
            out.push(Row {
                function: at(&f, 0).into(),
                variant: at(&f, 1).into(),
                args: at(&f, 2).into(),
                error: at(&f, 3).into(),
                case: case(0),
            });
        }
    }
    out
}

fn die(message: String) -> ! {
    let _ = writeln!(std::io::stderr(), "{message}");
    std::process::exit(1)
}
fn at<T: Copy>(s: &[T], i: usize) -> T {
    *s.get(i)
        .unwrap_or_else(|| die(format!("missing field {i}")))
}
fn slot<T>(s: &mut [T], i: usize) -> &mut T {
    s.get_mut(i)
        .unwrap_or_else(|| die(format!("missing field {i}")))
}
fn part<T, R: core::slice::SliceIndex<[T], Output = [T]>>(s: &[T], r: R) -> &[T] {
    s.get(r)
        .unwrap_or_else(|| die("invalid fixture slice".into()))
}
fn small(n: usize) -> u32 {
    u32::try_from(n).unwrap_or_else(|e| die(e.to_string()))
}
fn number(n: usize) -> f64 {
    f64::from(small(n))
}
fn size(n: f64) -> usize {
    usize::try_from(
        n.floor_to_i32()
            .unwrap_or_else(|| die("invalid count".into())),
    )
    .unwrap_or_else(|e| die(e.to_string()))
}
fn num(s: &str) -> f64 {
    s.parse()
        .unwrap_or_else(|e| die(format!("bad number {s:?}: {e}")))
}

fn group(g: &[Vec<f64>], i: usize) -> &[f64] {
    g.get(i).unwrap_or_else(|| die("missing group".into()))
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
    let n = weighting_filter(w, T::from_f64(rate), &mut sos).unwrap_or_else(|e| die(e.to_string()));
    part(&sos, ..n)
        .iter()
        .flatten()
        .map(|v| v.to_f64())
        .collect()
}

/// The numbered function, flat arguments and caller buffer lengths of one row.
#[rustfmt::skip]
fn flat(row: &Row, single: bool) -> (String, Vec<f64>, Vec<usize>) {
    let a: Vec<f64> = if row.function == "daily_exposure_level" || row.function == "noise_dose" {
        Vec::new()
    } else if row.args == "-" {
        // A fixture row without arguments: the vapour fraction is not a number.
        let arity = match row.function.as_str() {
            "humid_air_density" => 3,
            "speed_of_sound_humid_air" => 2,
            _ => 1, };
        let mut a = part(&[293.15, 101_325.0], ..arity - 1).to_vec();
        a.push(f64::NAN);
        a } else {
        row.args.split(';').map(num).collect() };
    transform(row, single, &a) }
#[rustfmt::skip]
fn transform(row: &Row, single: bool, a: &[f64]) -> (String, Vec<f64>, Vec<usize>) {
    let (v, e) = (row.variant.as_str(), row.error.as_str());
    let mut name = row.function.clone();
    let mut cap = Vec::new();
    let tail = |from: usize, to: usize| part(&a, from..a.len() - to).to_vec();
    let flatv: Vec<f64> = match row.function.as_str() {
        "equivalent_level" | "exceedance_level" => [vec![at(&a, a.len() - 1)], tail(0, 1)].concat(),
        "exposure_level" => [part(&a, a.len() - 2..).to_vec(), tail(0, 2)].concat(),
        "frequency_weighting" => vec![code(v), at(&a, 0)],
        "absorption_area" | "mean_absorption_coefficient" => {
            [vec![number(a.len() / 2)], a.to_vec()].concat() }
        "millington_reverberation_time" => {
            let n = a.len(); [
                vec![at(&a, 0), at(&a, n - 2), at(&a, n - 1), number((n - 3) / 2)],
                part(&a, 1..n - 2).to_vec(),
            ] .concat() }
        "schroeder_decay" | "decay_time" | "decay_time_between" | "clarity" | "definition"
        | "centre_time" => {
            let h = signal(part(&a, ..4), single);
            match row.function.as_str() {
                "schroeder_decay" => h,
                "decay_time" => [vec![at(&a, 4), code(v)], h].concat(),
                "decay_time_between" => [vec![at(&a, 4), at(&a, 5), at(&a, 6)], h].concat(),
                "centre_time" => [vec![at(&a, 4)], h].concat(),
                _ => [vec![at(&a, 4), at(&a, 5)], h].concat(), } }
        "band_filter" => {
            cap = vec![size(at(&a, 5))];
            part(&a, ..4).to_vec() }
        "rectangular_mode_frequency" => vec![at(&a, 6), at(&a, 0), at(&a, 1), at(&a, 2), at(&a, 3), at(&a, 4), at(&a, 5)],
        "fitzroy_reverberation_time" => vec![at(&a, 0), at(&a, 7), at(&a, 1), at(&a, 2), at(&a, 3), at(&a, 4), at(&a, 5), at(&a, 6)],
        "exponential_mean_squares" | "max_time_weighted_level" | "peak_level" => {
            let n = size(at(&a, 3));
            let block = part(&a, 6..);
            let mut p = vec![0.0; n];
            for i in size(at(&a, 4))..size(at(&a, 5)) {
                *slot(&mut p, i) = at(block, i % block.len()); }
            if e == "InvalidInput:out" { cap = vec![size(num(v))]; }
            match row.function.as_str() {
                "exponential_mean_squares" => [vec![at(&a, 0), at(&a, 1)], p].concat(),
                "max_time_weighted_level" => [vec![at(&a, 0), at(&a, 1), at(&a, 2)], p].concat(),
                _ => [vec![at(&a, 2)], p].concat(), } }
        "weighted_band_levels" | "weighted_total_level" => {
            let k = size(at(&a, 2));
            [vec![code(v), at(&a, 0), at(&a, 1)], part(&a, 3..3 + k).to_vec()].concat() }
        "weighting_filter" => {
            cap = vec![size(at(a, 3))];
            vec![code(v), at(&a, 0)] }
        "sos_response_db" => {
            let mut s = if single {
                filter::<f32>(w(v), at(&a, 0)) } else {
                filter::<f64>(w(v), at(&a, 0)) };
            if v == "zero" {
                s.iter_mut().take(3).for_each(|x| *x = 0.0); }
            [vec![at(&a, 1), at(&a, 0)], s].concat() }
        "sos_filter" => {
            let mut s = if single {
                filter::<f32>(Weighting::A, at(&a, 0)) } else {
                filter::<f64>(Weighting::A, at(&a, 0)) };
            let max = if single {
                f64::from(f32::MAX) } else {
                f64::MAX };
            let mut input = vec![1.0, 1.0];
            match v {
                "sos" => *slot(&mut s, 3) = 2.0,
                "input" => *slot(&mut input, 0) = f64::NAN,
                "overflow" => {
                    *slot(&mut s, 0) = max;
                    *slot(&mut input, 0) = max; }
                _ => cap = vec![if v == "out" { 1 } else { 2 }, if v == "state" { 2 } else { 3 }], }
            [vec![3.0], s, vec![0.0; 6], input].concat() }
        "daily_exposure_level" | "noise_dose" => {
            let g: Vec<Vec<f64>> = row.args.split(';').map(list).collect();
            if row.function == "noise_dose" {
                name = "noise_dose".into(); [
                    vec![at(group(&g, 2), 0), at(group(&g, 3), 0), at(group(&g, 4), 0), at(group(&g, 5), 0), number(group(&g, 0).len())],
                    group(&g, 0).to_vec(),
                    group(&g, 1).to_vec(),
                ] .concat() } else {
                [vec![at(group(&g, 2), 0), number(group(&g, 0).len())], group(&g, 0).to_vec(), group(&g, 1).to_vec()].concat() } }
        _ => a.to_vec(), };
    (name, flatv, cap) }

fn w(v: &str) -> Weighting {
    match v {
        "C" => Weighting::C,
        "Z" => Weighting::Z,
        _ => Weighting::A,
    }
}

/// The test impulse response of the decay rows, rounded the way of the fixture header.
#[rustfmt::skip]
fn signal(p: &[f64], single: bool) -> Vec<f64> {
    (0..small(size(at(&p, 3))))
        .map(|i| {
            let x = f64::from(i);
            let g = 10f64.powf(-6.0 * x / at(&p, 0)) + at(&p, 2) * 10f64.powf(-6.0 * x / at(&p, 1));
            if single {
                f64::from(f32::from_f64(g.sqrt()))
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
                .unwrap_or_else(|| die(format!("no function {function}")));
            let mut out = Vec::new();
            let result = if *single {
                call_with_buffers::<f32>(small(id), &args, &cap, &mut out)
            } else {
                call_with_buffers::<f64>(small(id), &args, &cap, &mut out)
            };
            let (status, detail) = match &result {
                Ok(()) => (0, "-".to_string()),
                Err(Fault::BadCall(why)) => {
                    writeln!(std::io::stderr(), "{}: BadCall {why}", row.case)
                        .unwrap_or_else(|e| die(e.to_string()));
                    failures += 1;
                    (100, "-".to_string())
                }
                Err(Fault::Core(f)) => {
                    let d = f.detail();
                    let field: Vec<u8> = d
                        .field
                        .iter()
                        .take_while(|c| **c != 0)
                        .map(|c| c.to_ne_bytes()[0])
                        .collect();
                    (d.code, String::from_utf8_lossy(&field).into_owned())
                }
            };
            let kind = status & 0xff;
            let ok = match row.error.as_str() {
                "-" => status == 0,
                "NoValue" => kind == 2,
                e => kind == 1 && e.strip_prefix("InvalidInput:") == Some(detail.as_str()),
            };
            if !ok {
                writeln!(
                    std::io::stderr(),
                    "{}: {function} expected {} got {status} {detail}",
                    row.case,
                    row.error
                )
                .unwrap_or_else(|e| die(e.to_string()));
                failures += 1;
            }
            let detail = if detail.is_empty() {
                "-".to_string()
            } else {
                detail
            };
            let caps = cap
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",");
            writeln!(
                std::io::stdout(),
                "R\t{ty}\t{id}\t{}\t{}\t{}\t{status}\t{detail}\t{caps}",
                row.case,
                hex(&args),
                hex(&out)
            )
            .unwrap_or_else(|e| die(e.to_string()));
            count += 1;
        }
    }
    writeln!(std::io::stdout(), "END {count}").unwrap_or_else(|e| die(e.to_string()));
    if failures > 0 {
        die(format!("{failures} failing rows"));
    }
}
