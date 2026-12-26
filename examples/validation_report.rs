//! The validation report: replays every fixture row of the 35 functions, and the rows of `tests/data/loudness.tsv` and
//! `tests/data/recording.tsv` (f64 only: those files have no f32 rows; the unit there is
//! `EPSILON max(1, |o|)`), through the crate root
//! and prints one JSON object (sorted keys, fixed formatting). A row outside its bound makes
//! the example print the row and exit with code 1. The optional argument is a folder with
//! `values.tsv` and `values_f32.tsv` (default: `tests/fixtures`).

use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_acoustics::loudness::{
    Layout, channel_weights, integrated_loudness, k_weighting_design, loudness_from_power,
    loudness_from_power_u, momentary_loudness_series, programme_loudness, segment_length,
    segment_powers, short_term_loudness_series, windowed_loudness,
};
use ricemath_acoustics::recording::{
    Setup, band_bank_accumulate, band_bank_design, band_bank_levels, calibration_factor,
    calibration_level_u, highest_band_index, recording_band_levels, recording_level_series,
    recording_total_level, weighted_energy_accumulate,
};
use ricemath_acoustics::{
    Band, DecayRange, Error, Float, Weighting, a_weighting, absorption_area, air_density,
    amplitude_ratio_from_db, band_edges, band_index, c_weighting, centre_time,
    characteristic_impedance_air, clarity, critical_frequency, db_difference,
    db_from_amplitude_ratio, db_from_power_ratio, db_mean, db_sum, decay_time, decay_time_between,
    definition, equivalent_level, exact_centre_frequency, exceedance_level, exposure_level,
    exposure_level_from_leq, eyring_reverberation_time, frequency_weighting, mass_law_diffuse,
    mass_law_normal, mean_absorption_coefficient, millington_reverberation_time,
    power_ratio_from_db, sabine_reverberation_time, schroeder_decay, speed_of_sound_air,
    wavelength,
};

/// The number of public functions that the report must list.
const FUNCTIONS: usize = 35;

fn uint<T: Float>(v: T) -> u32 {
    format!("{}", v.to_f64()).parse().unwrap_or(0)
}

fn int<T: Float>(v: T) -> i32 {
    format!("{}", v.to_f64()).parse().unwrap_or(0)
}

fn arg<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

/// The test impulse response from `[ma, mb, w, n]`, the first four arguments of a row.
fn signal<T: Float>(a: &[T]) -> Vec<T> {
    let ma = arg(a, 0).to_f64();
    let mb = arg(a, 1).to_f64();
    let w = arg(a, 2).to_f64();
    (0..uint(arg(a, 3)))
        .map(|i| {
            let x = f64::from(i);
            let g = 10f64.powf(-6.0 * x / ma) + w * 10f64.powf(-6.0 * x / mb);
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

fn weighting(variant: &str) -> Weighting {
    match variant {
        "A" => Weighting::A,
        "C" => Weighting::C,
        _ => Weighting::Z,
    }
}

fn range(variant: &str) -> DecayRange {
    match variant {
        "EarlyDecay" => DecayRange::EarlyDecay,
        "T20" => DecayRange::T20,
        _ => DecayRange::T30,
    }
}

/// The functions of `db`, `air`, `bands`, `weighting` and `levels`.
fn call_levels<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Result<T, Error>> {
    let x = |i: usize| arg(a, i);
    let last = |d: usize| arg(a, a.len().saturating_sub(d));
    let head = |d: usize| a.get(..a.len().saturating_sub(d)).unwrap_or_default();
    Some(match name {
        "db_from_power_ratio" => db_from_power_ratio(x(0)),
        "db_from_amplitude_ratio" => db_from_amplitude_ratio(x(0)),
        "power_ratio_from_db" => power_ratio_from_db(x(0)),
        "amplitude_ratio_from_db" => amplitude_ratio_from_db(x(0)),
        "db_sum" => db_sum(a),
        "db_mean" => db_mean(a),
        "db_difference" => db_difference(x(0), x(1)),
        "speed_of_sound_air" => speed_of_sound_air(x(0)),
        "air_density" => air_density(x(0), x(1)),
        "characteristic_impedance_air" => characteristic_impedance_air(x(0), x(1)),
        "wavelength" => wavelength(x(0), x(1)),
        "exact_centre_frequency" => exact_centre_frequency(uint(x(0)), int(x(1))),
        "band_edges" => band_edges(uint(x(0)), int(x(1))).map(|b| field(v, b)),
        "band_index" => band_index(uint(x(0)), x(1)).map(T::from_i32),
        "a_weighting" => a_weighting(x(0)),
        "c_weighting" => c_weighting(x(0)),
        "frequency_weighting" => frequency_weighting(weighting(v), x(0)),
        "equivalent_level" => equivalent_level(head(1), last(1)),
        "exposure_level" => exposure_level(head(2), last(2), last(1)),
        "exposure_level_from_leq" => exposure_level_from_leq(x(0), x(1)),
        "exceedance_level" => exceedance_level(&mut head(1).to_vec(), last(1)),
        _ => return None,
    })
}

/// The functions of `room`, `decay`, `clarity` and `partition`.
fn call_rooms<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Result<T, Error>> {
    let x = |i: usize| arg(a, i);
    let last = |d: usize| arg(a, a.len().saturating_sub(d));
    Some(match name {
        "absorption_area" => {
            let (s, c) = halves(a);
            absorption_area(s, c)
        }
        "mean_absorption_coefficient" => {
            let (s, c) = halves(a);
            mean_absorption_coefficient(s, c)
        }
        "sabine_reverberation_time" => sabine_reverberation_time(x(0), x(1), x(2), x(3)),
        "eyring_reverberation_time" => eyring_reverberation_time(x(0), x(1), x(2), x(3), x(4)),
        "millington_reverberation_time" => {
            let middle = a.get(1..a.len().saturating_sub(2)).unwrap_or_default();
            let (s, c) = halves(middle);
            millington_reverberation_time(x(0), s, c, last(2), last(1))
        }
        "schroeder_decay" => {
            let h = signal(a);
            let mut s = vec![T::ZERO; h.len()];
            let i = usize::try_from(uint(x(4))).unwrap_or(0);
            schroeder_decay(&h, &mut s).map(|()| arg(&s, i))
        }
        "decay_time" => {
            let h = signal(a);
            let mut s = vec![T::ZERO; h.len()];
            decay_time(&h, x(4), range(v), &mut s)
        }
        "decay_time_between" => {
            let h = signal(a);
            let mut s = vec![T::ZERO; h.len()];
            decay_time_between(&h, x(4), x(5), x(6), &mut s)
        }
        "clarity" => clarity(&signal(a), x(4), x(5)),
        "definition" => definition(&signal(a), x(4), x(5)),
        "centre_time" => centre_time(&signal(a), x(4)),
        "mass_law_normal" => mass_law_normal(x(0), x(1), x(2)),
        "mass_law_diffuse" => mass_law_diffuse(x(0), x(1), x(2), x(3)),
        "critical_frequency" => critical_frequency(x(0), x(1), x(2), x(3), x(4)),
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

/// A number field; a bad field is NaN, which fails every bound check.
fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}

/// Checks one fixture row against its result and counts it; returns the failed checks.
fn check<T: Float>(
    row: &BTreeMap<&str, &str>,
    got: Result<T, Error>,
    st: &mut Stat,
) -> Vec<String> {
    let text = |c: &str| row.get(c).copied().unwrap_or("");
    let error = text("error");
    st.rows += 1;
    if error != "-" {
        st.error_rows += 1;
        let ok = match error.strip_prefix("InvalidInput:") {
            Some(w) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == w),
            None => matches!(got, Err(Error::NoValue { .. })),
        };
        let failed = (!ok).then(|| format!("expected {error}, got {got:?}"));
        return failed.into_iter().collect();
    }
    let o = num(text("o"));
    let y = match got {
        Ok(y) => y.to_f64(),
        Err(e) => return vec![format!("expected {o:e}, got the error {e:?}")],
    };
    let k = num(text("k"));
    let unit = T::EPSILON.to_f64() * num(text("scale"));
    let bound = k * unit;
    let err = (y - o).abs();
    st.k = st.k.max(k);
    if unit > 0.0 {
        st.worst = st.worst.max(err / unit);
    }
    let mut failures = Vec::new();
    if err.is_nan() || bound.is_nan() || err > bound {
        failures.push(format!("route O: got {y:e}, oracle {o:e}, bound {bound:e}"));
    }
    if text("x") != "-" {
        st.x_rows += 1;
        let x = num(text("x"));
        let off = (y - x).abs();
        if off.is_nan() || off > bound + (x - o).abs() {
            failures.push(format!("route X: got {y:e}, x {x:e}"));
        }
    }
    failures
}

/// Replays one fixture file: the statistics by function; adds the failed rows to `failures`.
fn replay<T: Float>(path: &str, failures: &mut Vec<String>) -> BTreeMap<String, Stat> {
    let mut stats: BTreeMap<String, Stat> = BTreeMap::new();
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            failures.push(format!("{path}: {e}"));
            return stats;
        }
    };
    // The functions that docs/withdrawn.txt names are skipped: they are no longer replayed.
    let withdrawn: std::collections::BTreeSet<&str> = include_str!("../docs/withdrawn.txt")
        .lines()
        .filter_map(|l| l.split('\t').next())
        .collect();
    let mut skipped: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    for line in lines {
        let row: BTreeMap<&str, &str> = columns.iter().copied().zip(line.split('\t')).collect();
        let cell = |c: &str| row.get(c).copied().unwrap_or("");
        let (name, variant, list) = (cell("function"), cell("variant"), cell("args"));
        if withdrawn.contains(name) {
            skipped.insert(name.to_string());
            continue;
        }
        let args: Vec<T> = if list == "-" {
            Vec::new()
        } else {
            list.split(';').map(|v| T::from_f64(num(v))).collect()
        };
        let first = call_levels(name, variant, &args);
        let Some(got) = first.or_else(|| call_rooms(name, variant, &args)) else {
            continue;
        };
        let st = stats.entry(name.to_string()).or_default();
        for f in check(&row, got, st) {
            failures.push(format!("{path}: {name} variant={variant} args={list}: {f}"));
        }
    }
    if stats.len() + skipped.len() != FUNCTIONS {
        failures.push(format!(
            "{path}: {} of {FUNCTIONS} functions",
            stats.len() + skipped.len()
        ));
    }
    stats
}

const TAU: f64 = core::f64::consts::TAU;

fn fl(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(0))
}

fn ix(v: f64) -> usize {
    format!("{v}").parse().unwrap_or(0)
}

fn colon_list(field: &str) -> Vec<f64> {
    field.split(':').map(num).collect()
}

fn layout_of(code: f64) -> Layout {
    match ix(code) {
        0 => Layout::Mono,
        1 => Layout::Stereo,
        _ => Layout::Surround51,
    }
}

/// The synthetic channels of the loudness rows: `amp_c gain[i / seg] sin(2 pi (f + 137 c) i / fs)`.
fn loudness_channels(a: &[&str]) -> Option<(f64, Layout, Vec<Vec<f64>>)> {
    let fs = num(a.first()?);
    let layout = layout_of(num(a.get(1)?));
    let f = num(a.get(2)?);
    let (amps, gains) = (colon_list(a.get(3)?), colon_list(a.get(4)?));
    let seg = segment_length(fs).ok()?;
    let x = (0..layout.channels())
        .map(|c| {
            (0..seg * gains.len())
                .map(|i| {
                    let g = gains.get(i / seg).copied().unwrap_or(0.0);
                    let amp = amps.get(c).copied().unwrap_or(0.0);
                    amp * g * (TAU * (f + 137.0 * fl(c)) * fl(i) / fs).sin()
                })
                .collect()
        })
        .collect();
    Some((fs, layout, x))
}

fn loudness_weights(layout: Layout) -> Option<Vec<f64>> {
    let mut w = vec![0.0; 6];
    let n = channel_weights(layout, &mut w).ok()?;
    w.truncate(n);
    Some(w)
}

/// One row of `tests/data/loudness.tsv`; the same calls as `tests/loudness.rs`.
fn loudness_row(name: &str, a: &[&str]) -> Option<f64> {
    let n = |i: usize| a.get(i).map_or(f64::NAN, |v| num(v));
    let nums = |from: usize| -> Vec<f64> { a.iter().skip(from).map(|v| num(v)).collect() };
    let mut out = vec![0.0; 64];
    Some(match name {
        "channel_weights" => loudness_weights(layout_of(n(0)))?.get(ix(n(1))).copied()?,
        "segment_length" => fl(segment_length(n(0)).ok()?),
        "k_weighting_design" => k_weighting_design(n(0))
            .ok()?
            .get(ix(n(1)))?
            .get(ix(n(2)))
            .copied()?,
        "segment_powers" | "programme_loudness" => {
            let (fs, layout, x) = loudness_channels(a)?;
            let refs: Vec<&[f64]> = x.iter().map(Vec::as_slice).collect();
            if name == "programme_loudness" {
                programme_loudness(&refs, layout, fs, &mut out).ok()?
            } else {
                let mut state = [[[0.0; 2]; 2]; 6];
                let mut seg = vec![0.0; x.first()?.len() / segment_length(fs).ok()?];
                let k = segment_powers(&refs, &loudness_weights(layout)?, fs, &mut state, &mut seg)
                    .ok()?;
                seg.truncate(k);
                seg.get(ix(n(5))).copied()?
            }
        }
        "loudness_from_power" => loudness_from_power(n(0)).ok()?,
        "loudness_from_power_u" => loudness_from_power_u(n(0), n(1)).ok()?,
        "windowed_loudness" => {
            windowed_loudness(&nums(2), ix(n(0)), &mut out).ok()?;
            out.get(ix(n(1))).copied()?
        }
        "momentary_loudness_series" => {
            momentary_loudness_series(&nums(1), &mut out).ok()?;
            out.get(ix(n(0))).copied()?
        }
        "short_term_loudness_series" => {
            short_term_loudness_series(&nums(1), &mut out).ok()?;
            out.get(ix(n(0))).copied()?
        }
        "integrated_loudness" => integrated_loudness(&nums(0)).ok()?,
        _ => return None,
    })
}

/// The band rows: `fraction;index;order;fs;calibration;reference;samples`.
fn band_row(name: &str, a: &[f64]) -> Option<f64> {
    let at = |i: usize| a.get(i).copied();
    let k = ix(at(2)?);
    let order = u32::try_from(k).ok()?;
    let fraction = u32::try_from(ix(at(0)?)).ok()?;
    let index: i32 = format!("{}", at(1)?).parse().ok()?;
    let (mut sos, mut st, mut out) = (vec![[0.0; 6]; 4], vec![[0.0; 2]; 4], [0.0]);
    let (sos, st) = (sos.get_mut(..k)?, st.get_mut(..k)?);
    if name == "band_bank_design" {
        band_bank_design(fraction, index, order, at(3)?, sos).ok()?;
        return sos.get(ix(at(4)?))?.get(ix(at(5)?)).copied();
    }
    if name == "band_bank_accumulate" {
        band_bank_design(fraction, index, order, at(3)?, sos).ok()?;
        band_bank_accumulate(order, sos, st, a.get(6..)?, at(4)?, &mut out).ok()?;
    } else {
        let setup = Setup {
            sample_rate: at(3)?,
            calibration: at(4)?,
            reference: at(5)?,
        };
        recording_band_levels(
            fraction,
            index,
            order,
            a.get(6..)?,
            setup,
            sos,
            st,
            &mut out,
        )
        .ok()?;
    }
    out.first().copied()
}

/// The weighted rows, the Z weighting only.
fn total_row(name: &str, a: &[f64]) -> Option<f64> {
    let at = |i: usize| a.get(i).copied();
    let (mut s1, mut s2) = ([[0.0; 6]; 3], [[0.0; 2]; 3]);
    Some(match name {
        "weighted_energy_accumulate" => {
            let mut e = 0.0;
            weighted_energy_accumulate(&[], &mut [], a.get(1..)?, at(0)?, &mut e).ok()?;
            e
        }
        "recording_total_level" => {
            let setup = Setup {
                sample_rate: at(0)?,
                calibration: at(1)?,
                reference: at(2)?,
            };
            recording_total_level(Weighting::Z, a.get(3..)?, setup, &mut s1, &mut s2).ok()?
        }
        _ => {
            let s = a.get(4..)?;
            let mut series = vec![0.0; s.len()];
            let setup = Setup {
                sample_rate: at(0)?,
                calibration: at(1)?,
                reference: at(3)?,
            };
            recording_level_series(
                Weighting::Z,
                s,
                setup,
                at(2)?,
                &mut s1,
                &mut s2,
                &mut series,
            )
            .ok()?;
            series.last().copied()?
        }
    })
}

/// One row of `tests/data/recording.tsv`; the same calls as `tests/recording.rs`.
fn recording_row(name: &str, a: &[f64]) -> Option<f64> {
    let at = |i: usize| a.get(i).copied();
    Some(match name {
        "band_bank_design" | "band_bank_accumulate" | "recording_band_levels" => band_row(name, a)?,
        "band_bank_levels" => {
            let mut out = [0.0];
            band_bank_levels(&[at(0)?], ix(at(1)?), at(2)?, &mut out).ok()?;
            out[0]
        }
        "weighted_energy_accumulate" | "recording_total_level" | "recording_level_series" => {
            total_row(name, a)?
        }
        "calibration_factor" => calibration_factor(a.get(1..)?, at(0)?).ok()?,
        "calibration_level_u" => calibration_level_u(at(0)?, at(1)?).ok()?,
        "highest_band_index" => {
            let fraction = u32::try_from(ix(at(0)?)).ok()?;
            f64::from(highest_band_index(fraction, at(1)?).ok()?)
        }
        _ => return None,
    })
}

/// Replays `tests/data/<file>`: the unit is `EPSILON max(1, |o|)`; the bound of a row is the
/// relative bound of its test (`1e-12` for `band_bank_design`, else `1e-9`; route X `1e-6`).
fn replay_data(dir: &str, file: &str, failures: &mut Vec<String>) -> BTreeMap<String, Stat> {
    let mut stats: BTreeMap<String, Stat> = BTreeMap::new();
    let path = format!("{dir}/{file}");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => {
            failures.push(format!("{path}: {e}"));
            return stats;
        }
    };
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (Some(&name), Some(&list), Some(&oracle)) = (f.first(), f.get(1), f.get(2)) else {
            continue;
        };
        let items: Vec<&str> = list.split(';').collect();
        let got = if file == "loudness.tsv" {
            loudness_row(name, &items)
        } else {
            let a: Vec<f64> = items.iter().map(|v| num(v)).collect();
            recording_row(name, &a)
        };
        let st = stats.entry(name.to_string()).or_default();
        st.rows += 1;
        let o = num(oracle);
        let rel = if name == "band_bank_design" {
            1e-12
        } else {
            1e-9
        };
        let unit = f64::EPSILON * o.abs().max(1.0);
        st.k = st.k.max(rel / f64::EPSILON);
        let Some(y) = got else {
            failures.push(format!("{path}: {name} args={list}: no value"));
            continue;
        };
        let err = (y - o).abs();
        st.worst = st.worst.max(err / unit);
        if err.is_nan() || err > rel * o.abs().max(1.0) {
            failures.push(format!(
                "{path}: {name} args={list}: got {y:e}, oracle {o:e}"
            ));
        }
        if let Some(xs) = f.get(3).filter(|v| **v != "-") {
            st.x_rows += 1;
            let x = num(xs);
            if (y - x).abs().is_nan() || (y - x).abs() > 1e-6 * x.abs().max(1.0) {
                failures.push(format!(
                    "{path}: {name} args={list}: route X: got {y:e}, x {x:e}"
                ));
            }
        }
    }
    stats
}

fn json(types: [(&str, &BTreeMap<String, Stat>); 2]) -> String {
    let mut out = String::from("{\n");
    for (i, (ty, stats)) in types.into_iter().enumerate() {
        let _ = writeln!(out, "  \"{ty}\": {{");
        for (j, (name, s)) in stats.iter().enumerate() {
            let comma = if j + 1 < stats.len() { "," } else { "" };
            let _ = writeln!(
                out,
                "    \"{name}\": {{\"bound_k\": {:.3}, \"error_rows\": {}, \"rows\": {}, \
                 \"worst_error\": {:.3}, \"x_rows\": {}}}{comma}",
                s.k, s.error_rows, s.rows, s.worst, s.x_rows
            );
        }
        out.push_str(if i == 0 { "  },\n" } else { "  }\n" });
    }
    out.push_str("}\n");
    out
}

fn main() -> ExitCode {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| format!("{}/tests/fixtures", env!("CARGO_MANIFEST_DIR")));
    let mut failures = Vec::new();
    let double = replay::<f64>(&format!("{dir}/values.tsv"), &mut failures);
    let mut double = double;
    let single = replay::<f32>(&format!("{dir}/values_f32.tsv"), &mut failures);
    let data = format!("{}/tests/data", env!("CARGO_MANIFEST_DIR"));
    for file in ["loudness.tsv", "recording.tsv"] {
        double.extend(replay_data(&data, file, &mut failures));
    }
    for f in &failures {
        let _ = writeln!(std::io::stderr(), "FAILED {f}");
    }
    let report = json([("f32", &single), ("f64", &double)]);
    let written = std::io::stdout().write_all(report.as_bytes());
    if failures.is_empty() && written.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
