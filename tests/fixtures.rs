//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num};
use ricemath_acoustics::Float;

const PLAN: [&str; 35] = [
    "a_weighting",
    "absorption_area",
    "air_density",
    "amplitude_ratio_from_db",
    "band_edges",
    "band_index",
    "c_weighting",
    "centre_time",
    "characteristic_impedance_air",
    "clarity",
    "critical_frequency",
    "db_difference",
    "db_from_amplitude_ratio",
    "db_from_power_ratio",
    "db_mean",
    "db_sum",
    "decay_time",
    "decay_time_between",
    "definition",
    "equivalent_level",
    "exact_centre_frequency",
    "exceedance_level",
    "exposure_level",
    "exposure_level_from_leq",
    "eyring_reverberation_time",
    "frequency_weighting",
    "mass_law_diffuse",
    "mass_law_normal",
    "mean_absorption_coefficient",
    "millington_reverberation_time",
    "power_ratio_from_db",
    "sabine_reverberation_time",
    "schroeder_decay",
    "speed_of_sound_air",
    "wavelength",
];

/// The functions whose rows must be met exactly (scale 0).
const EXACT: [&str; 2] = ["band_index", "exceedance_level"];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (f, e, o) = (t.col("function"), t.col("error"), t.col("o"));
        let (s, k) = (t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                // The exact functions have scale 0; the others at least |o|.
                let exact = EXACT.contains(&r[f].as_str()) && r[s] == "0.0";
                assert!(exact || num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when `function` has a value row whose arguments equal `want` within a relative 1e-6
/// (the f32 file holds the rounded arguments).
fn has_value(t: &Table, function: &str, want: &[f64]) -> bool {
    let (f, a, o) = (t.col("function"), t.col("args"), t.col("o"));
    t.rows.iter().any(|r| {
        let got = common::args::<f64>(&r[a]);
        r[f] == function
            && r[o] != "-"
            && got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| (g - w).abs() <= 1e-6 * w.abs())
    })
}

/// The hard cases of `PLAN.md` have value rows in both files: levels whose power ratios
/// overflow, a mean near 0 dB, a weighting at an extreme frequency and at 1000 Hz, a tiny
/// absorption coefficient (Eyring), a tiny mass-law parameter, large pressures in the
/// levels, and a decay curve with two slopes.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let n = &t.name;
        assert!(has_value(&t, "db_sum", &[380.0, 380.0]), "{n}");
        assert!(has_value(&t, "db_mean", &[1e-9, -1e-9]), "{n}");
        assert!(has_value(&t, "a_weighting", &[1e30]), "{n}");
        assert!(has_value(&t, "a_weighting", &[1000.0]), "{n}");
        let big = [1e20, -1e20, 5e19, 2e-5];
        assert!(has_value(&t, "equivalent_level", &big), "{n}");
        let tiny = [100.0, 130.0, 1e-9, 343.0, 0.0];
        assert!(has_value(&t, "eyring_reverberation_time", &tiny), "{n}");
        assert!(
            has_value(&t, "mass_law_normal", &[1e-6, 1e-3, 413.3]),
            "{n}"
        );
        let two = [1500.0, 300.0, 9.0, 3000.0, 1000.0];
        assert!(has_value(&t, "decay_time", &two), "{n}");
    }
    let t = Table::read::<f64>();
    assert!(has_value(&t, "db_sum", &[3500.0, 3500.0, 3490.0]));
}
