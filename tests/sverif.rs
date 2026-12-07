//! SVERIF route P checks of release 0.1 (docs/sverif/dod.md D3 and D4).
//! Fresh O/X points and the statement report await the separately scoped generator/report row.
#[cfg(test)]
mod common;
use ricemath_acoustics::{self as ac, DecayRange, Error, Float, Weighting};
// Given valid arguments, when each float argument is nonfinite, then it is named;
// when a later argument is also invalid, the earlier argument still wins (D3.1/2/32).
fn check_inputs<T: Float, const N: usize>(
    function: &str,
    values: [T; N],
    fields: [&str; N],
    call: impl Fn([T; N]) -> Result<T, Error>,
) {
    assert!(call(values).is_ok(), "{function}: invalid control");
    for (index, &field) in fields.iter().enumerate() {
        for bad in [T::NAN, T::INFINITY, T::NEG_INFINITY] {
            let mut args = values;
            args[index] = bad;
            let error = call(args).unwrap_err();
            assert!(
                matches!(error, Error::InvalidInput { name, .. } if name == field),
                "{function}({index}): {error}"
            );
            assert!(error.to_string().contains(field));
            for later in index + 1..N {
                args[later] = T::NAN;
                let error = call(args).unwrap_err();
                assert!(
                    matches!(error, Error::InvalidInput { name, .. } if name == field),
                    "{function}({index}, {later}): {error}"
                );
            }
        }
    }
}
macro_rules! check {
        ($name:ident, [$($value:expr),+], [$($field:literal),+], $call:expr) => {
            check_inputs(stringify!($name), [$(T::from_f64($value)),+], [$($field),+], $call);
        };
}
fn nonfinite_scalars<T: Float>() {
    check!(db_from_power_ratio, [1.3], ["ratio"], |a| {
        ac::db_from_power_ratio(a[0])
    });
    check!(db_from_amplitude_ratio, [1.3], ["ratio"], |a| {
        ac::db_from_amplitude_ratio(a[0])
    });
    check!(power_ratio_from_db, [23.0], ["level"], |a| {
        ac::power_ratio_from_db(a[0])
    });
    check!(amplitude_ratio_from_db, [23.0], ["level"], |a| {
        ac::amplitude_ratio_from_db(a[0])
    });
    check!(db_sum, [23.0], ["levels"], |a| ac::db_sum(&a));
    check!(db_mean, [23.0], ["levels"], |a| ac::db_mean(&a));
    check!(db_difference, [23.0, 17.0], ["total", "background"], |a| {
        ac::db_difference(a[0], a[1])
    });
    check!(speed_of_sound_air, [287.0], ["temperature"], |a| {
        ac::speed_of_sound_air(a[0])
    });
    check!(
        air_density,
        [287.0, 99900.0],
        ["temperature", "pressure"],
        |a| ac::air_density(a[0], a[1])
    );
    check!(
        characteristic_impedance_air,
        [287.0, 99900.0],
        ["temperature", "pressure"],
        |a| ac::characteristic_impedance_air(a[0], a[1])
    );
    check!(wavelength, [343.0, 731.0], ["speed", "frequency"], |a| {
        ac::wavelength(a[0], a[1])
    });
    check!(band_index, [731.0], ["frequency"], |a| ac::band_index(
        3, a[0]
    )
    .map(|v| T::from_f64(f64::from(v))));
    check!(a_weighting, [731.0], ["frequency"], |a| ac::a_weighting(
        a[0]
    ));
    check!(c_weighting, [731.0], ["frequency"], |a| ac::c_weighting(
        a[0]
    ));
    for weighting in [Weighting::A, Weighting::C, Weighting::Z] {
        check!(frequency_weighting, [731.0], ["frequency"], |a| {
            ac::frequency_weighting(weighting, a[0])
        });
    }
}
fn nonfinite_levels_room<T: Float>() {
    check!(
        equivalent_level,
        [0.3, 0.02],
        ["pressures", "reference"],
        |a| ac::equivalent_level(&a[..1], a[1])
    );
    check!(
        exposure_level,
        [0.3, 1200.0, 0.02],
        ["pressures", "sample_rate", "reference"],
        |a| ac::exposure_level(&a[..1], a[1], a[2])
    );
    check!(
        exposure_level_from_leq,
        [23.0, 1.7],
        ["leq", "duration"],
        |a| ac::exposure_level_from_leq(a[0], a[1])
    );
    check!(exceedance_level, [23.0, 37.0], ["levels", "percent"], |a| {
        ac::exceedance_level(&mut [a[0]], a[1])
    });
    check!(
        absorption_area,
        [31.0, 0.37],
        ["areas", "coefficients"],
        |a| ac::absorption_area(&a[..1], &a[1..])
    );
    check!(
        mean_absorption_coefficient,
        [31.0, 0.37],
        ["areas", "coefficients"],
        |a| ac::mean_absorption_coefficient(&a[..1], &a[1..])
    );
    check!(
        sabine_reverberation_time,
        [73.0, 31.0, 343.0, 0.001],
        ["volume", "absorption_area", "speed", "attenuation"],
        |a| ac::sabine_reverberation_time(a[0], a[1], a[2], a[3])
    );
    check!(
        eyring_reverberation_time,
        [73.0, 31.0, 0.37, 343.0, 0.001],
        [
            "volume",
            "surface_area",
            "mean_coefficient",
            "speed",
            "attenuation"
        ],
        |a| ac::eyring_reverberation_time(a[0], a[1], a[2], a[3], a[4])
    );
    check!(
        millington_reverberation_time,
        [73.0, 31.0, 0.37, 343.0, 0.001],
        ["volume", "areas", "coefficients", "speed", "attenuation"],
        |a| ac::millington_reverberation_time(a[0], &a[1..2], &a[2..3], a[3], a[4])
    );
}
fn nonfinite_impulse<T: Float>() {
    check!(schroeder_decay, [1.0], ["impulse"], |a| {
        ac::schroeder_decay(&a, &mut [T::ZERO]).map(|()| T::ZERO)
    });
    let impulse = |first| {
        [
            first,
            T::from_f64(0.1),
            T::from_f64(0.01),
            T::from_f64(0.001),
            T::from_f64(0.0001),
        ]
    };
    for range in [DecayRange::EarlyDecay, DecayRange::T20, DecayRange::T30] {
        // EarlyDecay needs more than one point above -10 dB.
        check!(decay_time, [1.0, 1200.0], ["impulse", "sample_rate"], |a| {
            let h = [
                a[0],
                T::from_f64(0.5),
                T::from_f64(0.2),
                T::from_f64(0.05),
                T::from_f64(0.01),
                T::from_f64(0.001),
            ];
            ac::decay_time(&h, a[1], range, &mut [T::ZERO; 6])
        });
    }
    check!(
        decay_time_between,
        [1.0, 1200.0, -5.0, -55.0],
        ["impulse", "sample_rate", "start_db", "end_db"],
        |a| ac::decay_time_between(&impulse(a[0]), a[1], a[2], a[3], &mut [T::ZERO; 5])
    );
    check!(
        clarity,
        [1.0, 1200.0, 0.001],
        ["impulse", "sample_rate", "early_time"],
        |a| ac::clarity(&impulse(a[0]), a[1], a[2])
    );
    check!(
        definition,
        [1.0, 1200.0, 0.001],
        ["impulse", "sample_rate", "early_time"],
        |a| ac::definition(&impulse(a[0]), a[1], a[2])
    );
    check!(
        centre_time,
        [1.0, 1200.0],
        ["impulse", "sample_rate"],
        |a| ac::centre_time(&impulse(a[0]), a[1])
    );
}
fn nonfinite_partition<T: Float>() {
    check!(
        mass_law_normal,
        [7.0, 731.0, 413.0],
        ["surface_mass", "frequency", "impedance"],
        |a| ac::mass_law_normal(a[0], a[1], a[2])
    );
    check!(
        mass_law_diffuse,
        [7.0, 731.0, 413.0, 1.2],
        ["surface_mass", "frequency", "impedance", "limit_angle"],
        |a| ac::mass_law_diffuse(a[0], a[1], a[2], a[3])
    );
    check!(
        critical_frequency,
        [343.0, 0.013, 2e11, 7800.0, 0.3],
        [
            "speed",
            "thickness",
            "young_modulus",
            "density",
            "poisson_ratio"
        ],
        |a| ac::critical_frequency(a[0], a[1], a[2], a[3], a[4])
    );
}
#[test]
fn d3_nonfinite_arguments_and_order_f64() {
    nonfinite_scalars::<f64>();
    nonfinite_levels_room::<f64>();
    nonfinite_impulse::<f64>();
    nonfinite_partition::<f64>();
}
#[test]
fn d3_nonfinite_arguments_and_order_f32() {
    nonfinite_scalars::<f32>();
    nonfinite_levels_room::<f32>();
    nonfinite_impulse::<f32>();
    nonfinite_partition::<f32>();
}
// Given empty input or insufficient caller storage, when slice APIs run, then
// InvalidInput identifies the slice (D3.5/23); no arithmetic result hides it.
fn slice_edges<T: Float>() {
    for (result, field) in [
        (ac::db_sum::<T>(&[]), "levels"),
        (ac::db_mean::<T>(&[]), "levels"),
        (ac::equivalent_level(&[], T::ONE), "pressures"),
        (ac::exposure_level(&[], T::ONE, T::ONE), "pressures"),
        (ac::exceedance_level(&mut [], T::ZERO), "levels"),
        (ac::absorption_area(&[], &[T::ONE]), "areas"),
        (
            ac::mean_absorption_coefficient(&[T::ONE], &[]),
            "coefficients",
        ),
        (
            ac::schroeder_decay::<T>(&[], &mut []).map(|()| T::ZERO),
            "impulse",
        ),
        (
            ac::schroeder_decay(&[T::ONE], &mut []).map(|()| T::ZERO),
            "out",
        ),
        (
            ac::decay_time(&[T::ONE], T::ONE, DecayRange::T30, &mut []),
            "scratch",
        ),
        (
            ac::decay_time_between(&[T::ONE], T::ONE, T::ZERO, -T::ONE, &mut []),
            "scratch",
        ),
    ] {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == field),
            "{field}: {result:?}"
        );
    }
    // D3.4/6/17/24/33: valid inputs can have no finite acoustic value.
    for result in [
        ac::db_from_power_ratio(T::ZERO),
        ac::db_from_amplitude_ratio(T::ZERO),
        ac::db_difference(T::ONE, T::ONE),
        ac::db_difference(T::ZERO, T::ONE),
        ac::equivalent_level(&[T::ZERO], T::ONE),
        ac::schroeder_decay(&[T::ZERO], &mut [T::ZERO]).map(|()| T::ZERO),
        ac::decay_time(&[T::ONE], T::ONE, DecayRange::T30, &mut [T::ZERO]),
        ac::centre_time(&[T::ZERO], T::ONE),
    ] {
        let error = result.unwrap_err();
        assert!(matches!(error, Error::NoValue { .. }));
        let dynamic: &dyn core::error::Error = &error;
        assert_ne!(dynamic.to_string(), "");
    }
    // D3.10: integer-only band APIs have no float input to poison.
    for result in [
        ac::exact_centre_frequency::<T>(0, 0),
        ac::band_edges::<T>(0, 0).map(|b| b.centre),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput {
                name: "fraction",
                ..
            })
        ));
    }
}
#[test]
fn d3_slice_domains_and_errors_both_types() {
    slice_edges::<f64>();
    slice_edges::<f32>();
    assert!(matches!(
        ac::power_ratio_from_db(400.0_f32),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        ac::power_ratio_from_db(3200.0_f64),
        Err(Error::NoValue { .. })
    ));
}
// Given 100 deterministically spread levels, when both ratio round trips run,
// then each recovers the input within 4 epsilon scale (D4.1/2).
fn round_trips<T: Float>() {
    for index in 0..100 {
        let level = T::from_f64(-300.0 + 600.0 * f64::from(index) / 99.0);
        let power = ac::power_ratio_from_db(level).unwrap();
        let amplitude = ac::amplitude_ratio_from_db(level).unwrap();
        assert!(common::close(
            ac::db_from_power_ratio(power).unwrap(),
            level,
            4.0
        ));
        assert!(common::close(
            ac::db_from_amplitude_ratio(amplitude).unwrap(),
            level,
            4.0
        ));
        assert!(common::close(
            ac::db_from_amplitude_ratio(amplitude).unwrap(),
            T::TWO * ac::db_from_power_ratio(amplitude).unwrap(),
            4.0
        ));
    }
}
#[test]
fn d4_ratio_round_trips_both_types() {
    round_trips::<f64>();
    round_trips::<f32>();
}
// Given fresh levels in every permutation, when every integer percentile is
// requested, then nearest rank, endpoints and order agree (D3.18/19, D4.18).
fn ranks<T: Float>() {
    for values in [
        [-17.0, 11.0, 37.0],
        [37.0, -17.0, 11.0],
        [11.0, 37.0, -17.0],
    ] {
        for percent in 0..=100 {
            let expected = if percent <= 33 {
                37.0
            } else if percent <= 66 {
                11.0
            } else {
                -17.0
            };
            let mut levels = values.map(T::from_f64);
            let got = ac::exceedance_level(&mut levels, T::from_f64(f64::from(percent))).unwrap();
            assert!(common::close(got, T::from_f64(expected), 0.0));
            assert!(levels.windows(2).all(|pair| pair[0] >= pair[1]));
        }
    }
}
#[test]
fn d3_d4_exceedance_nearest_ranks_both_types() {
    ranks::<f64>();
    ranks::<f32>();
}

// Given a finite temperature at the f32 range end, when the published-coefficient
// formula runs in f64 and rounds once (D45), then its finite result is preserved.
#[test]
fn f1_sound_speed_f32_range_end() {
    let temperature = f32::MAX;
    let expected = libm::sqrt(1.4 * 8.314_462_618 / 0.028_964_5 * f64::from(temperature));
    let actual = ac::speed_of_sound_air(temperature);
    assert!(
        actual.is_ok_and(|value| common::within(
            (f64::from(value) - expected).abs(),
            f64::from(f32::EPSILON) * expected
        )),
        "expected finite sound speed {expected:e} m/s; got {actual:?}"
    );
}

// Given the smallest positive f32 frequency, when the f64-coefficient weighting
// rounds once, then pole/frequency intermediate overflow cannot discard the result.
#[test]
fn f2_weighting_f32_range_end() {
    let frequency = f32::from_bits(1);
    let expected = f32::from_f64(ac::a_weighting(f64::from(frequency)).unwrap());
    let actual = ac::a_weighting(frequency).unwrap();
    assert!(actual.is_finite());
    assert_eq!(actual.to_bits(), expected.to_bits());
}

// Given the smallest positive f32 frequency, C independently preserves the
// finite result of f64 evaluation rounded once, even if the A regression fails.
#[test]
fn f2_weighting_f32_range_end_c() {
    let frequency = f32::from_bits(1);
    let expected = f32::from_f64(ac::c_weighting(f64::from(frequency)).unwrap());
    let actual = ac::c_weighting(frequency).unwrap();
    assert!(actual.is_finite());
    assert_eq!(actual.to_bits(), expected.to_bits());
}

// Given full absorption, when Sabine time is computed, then it is positive (D3.20).
#[test]
fn d3_20_full_absorption_sabine_positive() {
    let a = ac::absorption_area(&[10.0_f64, 20.0], &[1.0, 1.0]).unwrap();
    let t = ac::sabine_reverberation_time(100.0, a, 343.0, 0.0).unwrap();
    assert!(t > 0.0 && t.is_finite());
}

// Given A weighting, when frequency rises a decade at high frequency, then it falls
// by 40 dB (D4.14).
#[test]
fn d4_14_a_weighting_high_frequency_slope() {
    let low = ac::a_weighting(1.0e6_f64).unwrap();
    let high = ac::a_weighting(1.0e7_f64).unwrap();
    assert!(((high - low) + 40.0).abs() < 0.05, "slope {}", high - low);
}

// Given zero attenuation, when volume doubles at fixed A, then Sabine time doubles;
// with attenuation above 0 it does not (D4.20).
#[test]
fn d4_20_volume_proportionality_needs_zero_attenuation() {
    let t1 = ac::sabine_reverberation_time(100.0_f64, 20.0, 343.0, 0.0).unwrap();
    let t2 = ac::sabine_reverberation_time(200.0_f64, 20.0, 343.0, 0.0).unwrap();
    assert!(((t2 / t1) - 2.0).abs() < 1e-12);
    let u1 = ac::sabine_reverberation_time(100.0_f64, 20.0, 343.0, 0.01).unwrap();
    let u2 = ac::sabine_reverberation_time(200.0_f64, 20.0, 343.0, 0.01).unwrap();
    assert!(((u2 / u1) - 2.0).abs() > 1e-3);
}

// Given the spec files, when counted, then there are 63 functions, each spec has a range
// note and citations, and the README names 35 release functions and 28 extensions.
#[test]
fn docs_spec_coverage_consistent() {
    let mut count = 0;
    for entry in std::fs::read_dir("spec").unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        assert!(text.contains("range_note:") && text.contains("citations:"));
        let line = text.lines().find(|l| l.starts_with("functions:")).unwrap();
        count += line.matches(',').count() + 1;
    }
    assert_eq!(count, 63);
    let readme = std::fs::read_to_string("README.md").unwrap();
    assert!(readme.contains("35 release functions") && readme.contains("28 extensions"));
}

// Given the generated fresh O/X table, when it exists, then it has the dated header,
// the column row, a known type per row and at least three points for each function.
// When the oracle packages were unavailable the table is absent and the check says SKIPPED.
#[test]
fn f4_fresh_points_table_shape_or_skipped() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!(
            "SKIPPED: fresh_points.tsv absent; generator needs mpmath, numpy, scipy, acoustics"
        );
        return;
    };
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("");
    assert!(
        header.starts_with("# generator: tools/sverif/fresh_points.py 20"),
        "dated header"
    );
    assert!(
        header.contains(" mpmath ") && header.contains(" upstream "),
        "versioned header"
    );
    assert_eq!(
        lines.next(),
        Some("type\tfunction\tvariant\targs\to\tscale\tk\tx")
    );
    let mut counts = std::collections::BTreeMap::<(String, String), usize>::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "eight columns: {line}");
        assert!(f[0] == "float32" || f[0] == "float64", "type: {line}");
        assert!(
            f[3].split(';').all(|v| v.parse::<f64>().is_ok()),
            "args: {line}"
        );
        assert!(
            f[4].parse::<f64>().is_ok() && f[5].parse::<f64>().is_ok(),
            "o/scale: {line}"
        );
        *counts
            .entry((f[0].to_string(), f[1].to_string()))
            .or_default() += 1;
    }
    assert!(
        counts.values().all(|&n| n >= 3),
        "at least three fresh points per function"
    );
}

// Dispatch of the fresh-point functions whose arguments are plain scalars or one level
// slice; the band, impulse-response and signal functions are not dispatched here.
fn fresh_call<T: Float>(function: &str, variant: &str, a: &[T]) -> Option<Result<T, Error>> {
    Some(match function {
        "db_from_power_ratio" => ac::db_from_power_ratio(a[0]),
        "db_from_amplitude_ratio" => ac::db_from_amplitude_ratio(a[0]),
        "power_ratio_from_db" => ac::power_ratio_from_db(a[0]),
        "amplitude_ratio_from_db" => ac::amplitude_ratio_from_db(a[0]),
        "db_sum" => ac::db_sum(a),
        "db_mean" => ac::db_mean(a),
        "db_difference" => ac::db_difference(a[0], a[1]),
        "speed_of_sound_air" => ac::speed_of_sound_air(a[0]),
        "air_density" => ac::air_density(a[0], a[1]),
        "characteristic_impedance_air" => ac::characteristic_impedance_air(a[0], a[1]),
        "wavelength" => ac::wavelength(a[0], a[1]),
        "a_weighting" => ac::a_weighting(a[0]),
        "c_weighting" => ac::c_weighting(a[0]),
        "frequency_weighting" => ac::frequency_weighting(common::weighting(variant), a[0]),
        "sabine_reverberation_time" => ac::sabine_reverberation_time(a[0], a[1], a[2], a[3]),
        "eyring_reverberation_time" => ac::eyring_reverberation_time(a[0], a[1], a[2], a[3], a[4]),
        "mass_law_normal" => ac::mass_law_normal(a[0], a[1], a[2]),
        "mass_law_diffuse" => ac::mass_law_diffuse(a[0], a[1], a[2], a[3]),
        "critical_frequency" => ac::critical_frequency(a[0], a[1], a[2], a[3], a[4]),
        "exposure_level_from_leq" => ac::exposure_level_from_leq(a[0], a[1]),
        _ => return None,
    })
}

// Replays the rows of one type of the generated table under the route O bound
// |y - o| <= k * eps * scale; returns the number of rows checked.
fn fresh_replay<T: Float>(text: &str, type_name: &str) -> usize {
    let mut checked = 0;
    let mut failures = Vec::new();
    for line in text.lines().skip(2) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != type_name {
            continue;
        }
        let a = common::args::<T>(f[3]);
        let Some(got) = fresh_call::<T>(f[1], f[2], &a) else {
            continue;
        };
        let (o, bound) = (
            common::num(f[4]),
            common::num(f[6]) * common::eps::<T>() * common::num(f[5]),
        );
        match got {
            Ok(y) if common::within((y.to_f64() - o).abs(), bound) => checked += 1,
            other => failures.push(format!("{line}: got {other:?}, bound {bound:e}")),
        }
    }
    assert!(
        failures.is_empty(),
        "fresh route O failures:\n{}",
        failures.join("\n")
    );
    checked
}

// Given the generated fresh mpmath O values, when the scalar and level-slice functions
// run in f64 and f32, then each result meets the route O bound of the canonical fixture.
#[test]
fn f4_fresh_points_route_o_both_types() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("SKIPPED: fresh_points.tsv absent");
        return;
    };
    let n64 = fresh_replay::<f64>(&text, "float64");
    let n32 = fresh_replay::<f32>(&text, "float32");
    eprintln!("fresh route O rows checked: f64 {n64}, f32 {n32}");
    assert!(n64 >= 100 && n32 >= 100);
}

// ---- Row ACOUSTICS-SVERIF-FIX-R2-4: D4 property grids, D3.25, D3.31, D1.9, D6.8 ----

/// `|a - b| <= k eps max(1, |a|, |b|)` in the type of the arguments.
fn near<T: Float>(a: T, b: T, k: f64) -> bool {
    let (a, b) = (a.to_f64(), b.to_f64());
    common::within(
        (a - b).abs(),
        k * common::eps::<T>() * 1.0_f64.max(a.abs()).max(b.abs()),
    )
}
fn lg<T: Float>(x: f64) -> T {
    T::from_f64(libm::log10(x))
}

// Given a level grid, when db_sum, db_mean and db_difference run, then the bounds,
// order invariance, equal-level values and the inverse hold (D4.3 to D4.6).
fn db_grid<T: Float>() {
    let ten = T::TEN;
    for i in 0..25 {
        for j in 0..25 {
            let a = T::from_f64(-100.0 + 10.0 * f64::from(i));
            let b = T::from_f64(-100.0 + 10.0 * f64::from(j));
            let c = T::from_f64(-37.5 + 3.0 * f64::from(i + j));
            let set = [a, b, c];
            let hi = a.max(b).max(c);
            let lo = a.min(b).min(c);
            let sum = ac::db_sum(&set).unwrap();
            let scale = 1.0 + hi.abs().to_f64();
            let slack = T::from_f64(8.0 * common::eps::<T>() * scale);
            assert!(sum >= hi - slack, "D4.3 lower {sum:?}");
            assert!(sum <= hi + ten * lg::<T>(3.0) + slack, "D4.3 upper {sum:?}");
            for perm in [[b, c, a], [c, a, b], [a, c, b], [c, b, a], [b, a, c]] {
                assert!(near(ac::db_sum(&perm).unwrap(), sum, 8.0), "D4.3 order");
            }
            let mean = ac::db_mean(&set).unwrap();
            assert!(mean >= lo - slack && mean <= hi + slack, "D4.5 range");
            assert!(near(mean, sum - ten * lg::<T>(3.0), 8.0), "D4.5 relation");
            let two = ac::db_sum(&[a, a]).unwrap();
            assert!(near(two, a + ten * lg::<T>(2.0), 8.0), "D4.4 sum");
            assert!(near(ac::db_mean(&[a, a, a]).unwrap(), a, 8.0), "D4.4 mean");
            if a >= b {
                let total = ac::db_sum(&[a, b]).unwrap();
                let back = ac::db_difference(total, b).unwrap();
                assert!(near(back, a, 32.0), "D4.6 {a:?} {b:?} {back:?}");
            }
        }
    }
}
#[test]
fn d4_3_to_6_db_sum_mean_difference_grid_both_types() {
    db_grid::<f64>();
    db_grid::<f32>();
}

// Given speeds and frequencies, when wavelength runs, then w f = c and w falls in f (D4.8).
fn wavelength_grid<T: Float>() {
    for c in [1.0, 343.0, 1500.0, 5000.0] {
        let speed = T::from_f64(c);
        let mut last = T::INFINITY;
        for e in -30..=60 {
            let f = T::from_f64(libm::pow(10.0, f64::from(e) / 10.0));
            let w = ac::wavelength(speed, f).unwrap();
            assert!(near(w * f, speed, 4.0), "D4.8 product");
            assert!(w < last, "D4.8 falls");
            last = w;
        }
    }
}
#[test]
fn d4_8_wavelength_product_and_monotone_both_types() {
    wavelength_grid::<f64>();
    wavelength_grid::<f32>();
}

// Given b = 1 to 24 and x in -50..50, when band_index reads the exact centre, then it
// returns x; on a fine log grid band_index does not fall (D4.10, D4.11).
fn band_grid<T: Float>() {
    for b in 1..=24_u32 {
        for x in -50..=50 {
            let centre: T = ac::exact_centre_frequency(b, x).unwrap();
            assert_eq!(ac::band_index(b, centre).unwrap(), x, "D4.10 b={b} x={x}");
        }
        let mut last = i32::MIN;
        for step in 0..=4000 {
            let f = T::from_f64(libm::pow(10.0, -1.0 + 6.0 * f64::from(step) / 4000.0));
            let index = ac::band_index(b, f).unwrap();
            assert!(index >= last, "D4.11 b={b}");
            last = index;
        }
    }
}
#[test]
fn d4_10_11_band_index_grid_both_types() {
    band_grid::<f64>();
    band_grid::<f32>();
}

// Given a scan from 1e-3 to 1e6 Hz, when A and C run, then both are near 0 dB at
// 1000 Hz, A rises to its scan maximum and C is flat near 1000 Hz and falls to both
// sides of its maximum (D4.12, D4.13).
fn weighting_scan<T: Float>() {
    for w in [Weighting::A, Weighting::C] {
        let at_1k = ac::frequency_weighting(w, T::from_f64(1000.0)).unwrap();
        assert!(at_1k.abs().to_f64() < 1.0e-3, "D4.12 {w:?} {at_1k:?}");
        let n = 9000;
        let values: Vec<T> = (0..=n)
            .map(|s| {
                let f = libm::pow(10.0, -3.0 + 9.0 * f64::from(s) / f64::from(n));
                ac::frequency_weighting(w, T::from_f64(f)).unwrap()
            })
            .collect();
        let peak = (0..values.len())
            .max_by(|&i, &j| values[i].to_f64().total_cmp(&values[j].to_f64()))
            .unwrap();
        let tie = |a: T, b: T| {
            T::from_f64(4.0 * common::eps::<T>() * (1.0 + a.abs().to_f64().max(b.abs().to_f64())))
        };
        for pair in values[..=peak].windows(2) {
            assert!(
                pair[1] >= pair[0] - tie(pair[0], pair[1]),
                "D4.13 {w:?} rise"
            );
        }
        for pair in values[peak..].windows(2) {
            assert!(
                pair[1] <= pair[0] + tie(pair[0], pair[1]),
                "D4.13 {w:?} fall"
            );
        }
        assert!(values.iter().all(|v| v.is_finite()));
    }
    for f in [900.0, 950.0, 1050.0, 1100.0] {
        let c = ac::c_weighting(T::from_f64(f)).unwrap();
        assert!(c.abs().to_f64() < 0.05, "D4.13 C flat {f}");
    }
}
#[test]
fn d4_12_13_weighting_scan_both_types() {
    weighting_scan::<f64>();
    weighting_scan::<f32>();
}

// Given constant and scaled pressures, when Leq and SEL run, then Leq = 20 log10(p/pref),
// scaling by k adds 20 log10 k, repetition keeps Leq and adds 3.0103 dB to SEL, and the
// conservation sums hold (D4.15, D4.17, D4.30).
fn level_grid<T: Float>() {
    let reference = T::from_f64(2.0e-5);
    let base: Vec<T> = (0..64)
        .map(|i| T::from_f64(libm::sin(0.37 * f64::from(i)) + 0.2))
        .collect();
    for p in [1.0e-4, 2.0e-5, 0.3, 1.0, 20.0, 1.0e3] {
        let constant = vec![T::from_f64(p); 32];
        let leq = ac::equivalent_level(&constant, reference).unwrap();
        let expected = T::from_f64(20.0) * lg::<T>(p / 2.0e-5);
        assert!(near(leq, expected, 16.0), "D4.15 const");
        let scaled: Vec<T> = base.iter().map(|&x| x * T::from_f64(p)).collect();
        let l0 = ac::equivalent_level(&base, reference).unwrap();
        let lk = ac::equivalent_level(&scaled, reference).unwrap();
        assert!(
            near(lk - l0, T::from_f64(20.0) * lg::<T>(p), 64.0),
            "D4.15 scale {p}"
        );
    }
    for fs in [1.0, 8.0, 48_000.0] {
        let rate = T::from_f64(fs);
        let twice: Vec<T> = base.iter().chain(base.iter()).copied().collect();
        let l1 = ac::equivalent_level(&base, reference).unwrap();
        let l2 = ac::equivalent_level(&twice, reference).unwrap();
        assert!(near(l1, l2, 16.0), "D4.17 Leq");
        let s1 = ac::exposure_level(&base, rate, reference).unwrap();
        let s2 = ac::exposure_level(&twice, rate, reference).unwrap();
        assert!(near(s2 - s1, T::TEN * lg::<T>(2.0), 64.0), "D4.17 SEL");
        let half = base.len() / 2;
        let h1 = ac::exposure_level(&base[..half], rate, reference).unwrap();
        let h2 = ac::exposure_level(&base[half..], rate, reference).unwrap();
        assert!(
            near(ac::db_sum(&[h1, h2]).unwrap(), s1, 32.0),
            "D4.30 halves"
        );
    }
    for n in [2_u32, 3, 10, 31] {
        let level = T::from_f64(87.5);
        let band = level - T::TEN * lg::<T>(f64::from(n));
        let bands = vec![band; n as usize];
        assert!(
            near(ac::db_sum(&bands).unwrap(), level, 32.0),
            "D4.30 bands"
        );
    }
}
#[test]
fn d4_15_17_30_levels_grid_both_types() {
    level_grid::<f64>();
    level_grid::<f32>();
}

// Given coefficients in [0, 1], when the mean coefficient runs, then it is in [0, 1] and
// equals a shared coefficient (D4.21).
fn mean_coefficient_grid<T: Float>() {
    let areas = [T::from_f64(3.0), T::from_f64(10.0), T::from_f64(0.5)];
    for i in 0..=20 {
        let a = T::from_f64(f64::from(i) / 20.0);
        let equal = ac::mean_absorption_coefficient(&areas, &[a, a, a]).unwrap();
        assert!(near(equal, a, 4.0), "D4.21 equal");
        for j in 0..=20 {
            let b = T::from_f64(f64::from(j) / 20.0);
            let m = ac::mean_absorption_coefficient(&areas, &[a, b, T::ONE - a]).unwrap();
            assert!(m >= T::ZERO && m <= T::ONE, "D4.21 range");
        }
    }
}
#[test]
fn d4_21_mean_absorption_coefficient_grid_both_types() {
    mean_coefficient_grid::<f64>();
    mean_coefficient_grid::<f32>();
}

// Given h_i = 10^(-3 i / (T fs)), when decay_time and decay_time_between run, then each
// range gives T, and the 0 to -10 dB range equals EDT (D4.23, D4.24).
fn decay_grid<T: Float>() {
    for (t, fs, n) in [
        (0.5, 1000.0, 3000_u32),
        (1.2, 8000.0, 64_000),
        (2.0, 2000.0, 24_000),
    ] {
        // 180 dB of decay: the truncation term is below f32 and f64 rounding of the fit.
        let h: Vec<T> = (0..n)
            .map(|i| T::from_f64(libm::pow(10.0, -3.0 * f64::from(i) / (t * fs))))
            .collect();
        let mut scratch = vec![T::ZERO; h.len()];
        let rate = T::from_f64(fs);
        let k = if common::eps::<T>() > 1.0e-10 {
            1.0e-3
        } else {
            1.0e-9
        };
        for range in [DecayRange::EarlyDecay, DecayRange::T20, DecayRange::T30] {
            let got = ac::decay_time(&h, rate, range, &mut scratch)
                .unwrap()
                .to_f64();
            assert!((got - t).abs() <= k * t, "D4.23 {range:?} {got} {t}");
        }
        let edt = ac::decay_time(&h, rate, DecayRange::EarlyDecay, &mut scratch).unwrap();
        let between =
            ac::decay_time_between(&h, rate, T::ZERO, T::from_f64(-10.0), &mut scratch).unwrap();
        assert!(near(edt, between, 0.0), "D4.24 equal");
        assert!(between > T::ZERO, "D4.24 positive");
    }
}
#[test]
fn d4_23_24_exponential_decay_grid_both_types() {
    decay_grid::<f64>();
    decay_grid::<f32>();
}

// Given impulses of length 1 and 2 with samples 1e-30 and 1e30, when the Schroeder
// curve runs, then each value is finite and the curve starts at 0 dB (D3.25).
fn decay_extremes<T: Float>() {
    for scale in [1.0e-30, 1.0, 1.0e30] {
        let s = T::from_f64(scale);
        for h in [vec![s], vec![s, s], vec![s, s * T::HALF]] {
            let mut out = vec![T::ZERO; h.len()];
            ac::schroeder_decay(&h, &mut out).unwrap();
            assert!(out.iter().all(|v| v.is_finite()), "D3.25 {scale} {out:?}");
            assert!(near(out[0], T::ZERO, 4.0), "D3.25 start");
        }
    }
}
#[test]
fn d3_25_decay_short_extreme_impulses_both_types() {
    decay_extremes::<f64>();
    decay_extremes::<f32>();
}

// Given an impulse, when it is delayed by k samples or scaled, then centre time adds
// k / fs and stays in [0, n/fs], and clarity, definition and centre time do not change
// under scaling (D4.26).
fn clarity_grid<T: Float>() {
    let fs = 1000.0;
    let rate = T::from_f64(fs);
    let early = T::from_f64(0.05);
    let h: Vec<T> = (0..400)
        .map(|i| {
            let x = f64::from(i);
            T::from_f64(libm::exp(-0.01 * x) * libm::cos(0.3 * x))
        })
        .collect();
    let ct = ac::centre_time(&h, rate).unwrap();
    for k in [0_u32, 1, 7, 50] {
        let mut delayed = vec![T::ZERO; k as usize];
        delayed.extend_from_slice(&h);
        let got = ac::centre_time(&delayed, rate).unwrap();
        let end = f64::from(400 + k) / fs;
        assert!(got >= T::ZERO && got.to_f64() <= end, "D4.26 range");
        assert!(
            near(got, ct + T::from_f64(f64::from(k) / fs), 64.0),
            "D4.26 delay {k}"
        );
    }
    let c0 = ac::clarity(&h, rate, early).unwrap();
    let d0 = ac::definition(&h, rate, early).unwrap();
    for s in [1.0e-6, 0.5, 3.0, 1.0e6] {
        let scaled: Vec<T> = h.iter().map(|&x| x * T::from_f64(s)).collect();
        assert!(
            near(ac::clarity(&scaled, rate, early).unwrap(), c0, 64.0),
            "D4.26 C"
        );
        assert!(
            near(ac::definition(&scaled, rate, early).unwrap(), d0, 64.0),
            "D4.26 D"
        );
        assert!(
            near(ac::centre_time(&scaled, rate).unwrap(), ct, 64.0),
            "D4.26 ts"
        );
    }
}
#[test]
fn d4_26_clarity_delay_and_scale_both_types() {
    clarity_grid::<f64>();
    clarity_grid::<f32>();
}

// Given mass-law inputs, when f or m doubles at a >> 1, then the loss rises 20 log10 2 dB
// within 4 digits; at a << 1 it goes to 0; diffuse is below normal and does not rise with
// the limit angle (D4.27, D4.28).
fn partition_grid<T: Float>() {
    let z = T::from_f64(413.0);
    let six = 20.0 * libm::log10(2.0);
    for m in [200.0, 500.0, 1000.0] {
        for f in [1000.0, 2000.0, 4000.0] {
            let (mt, ft) = (T::from_f64(m), T::from_f64(f));
            let base = ac::mass_law_normal(mt, ft, z).unwrap().to_f64();
            let df = ac::mass_law_normal(mt, ft * T::TWO, z).unwrap().to_f64() - base;
            let dm = ac::mass_law_normal(mt * T::TWO, ft, z).unwrap().to_f64() - base;
            assert!(
                (df - six).abs() < 1.0e-3 && (dm - six).abs() < 1.0e-3,
                "D4.27 {df} {dm}"
            );
            let mut last = T::INFINITY;
            for step in 1..=18 {
                let angle = T::from_f64(core::f64::consts::FRAC_PI_2 * f64::from(step) / 18.0);
                let d = ac::mass_law_diffuse(mt, ft, z, angle).unwrap();
                assert!(d.to_f64() < base, "D4.28 below normal");
                assert!(d <= last, "D4.28 angle");
                last = d;
            }
        }
    }
    let tiny = ac::mass_law_normal(T::from_f64(1.0e-9), T::from_f64(10.0), z).unwrap();
    assert!(tiny.abs().to_f64() < 1.0e-6, "D4.27 limit {tiny:?}");
}
#[test]
fn d4_27_28_mass_law_grid_both_types() {
    partition_grid::<f64>();
    partition_grid::<f32>();
}

// Given plate inputs, when h, c or E change, then critical frequency follows 1/h, c^2 and
// falls as E rises (D4.29).
fn critical_grid<T: Float>() {
    let fc = |c: f64, h: f64, e: f64| {
        let p = T::from_f64;
        ac::critical_frequency(p(c), p(h), p(e), p(2500.0), p(0.25)).unwrap()
    };
    let base = fc(343.0, 0.01, 7.0e10);
    for k in [0.5, 2.0, 3.0, 10.0] {
        assert!(
            near(fc(343.0, 0.01 * k, 7.0e10) * T::from_f64(k), base, 16.0),
            "D4.29 h"
        );
        assert!(
            near(fc(343.0 * k, 0.01, 7.0e10), base * T::from_f64(k * k), 16.0),
            "D4.29 c"
        );
    }
    let mut last = T::INFINITY;
    for e in [1.0e8, 1.0e9, 1.0e10, 7.0e10, 2.0e11] {
        let v = fc(343.0, 0.01, e);
        assert!(v < last, "D4.29 E");
        last = v;
    }
}
#[test]
fn d4_29_critical_frequency_grid_both_types() {
    critical_grid::<f64>();
    critical_grid::<f32>();
}

// Given fixed inputs, when each function of a table runs twice and in both types, then the
// bits repeat and the f32 result is within 64 eps_f32 scale of the f64 result (D4.31).
fn result_table<T: Float>() -> Vec<T> {
    let p = T::from_f64;
    let h: Vec<T> = (0..300)
        .map(|i| p(libm::exp(-0.02 * f64::from(i))))
        .collect();
    let mut scratch = vec![T::ZERO; h.len()];
    let mut out = vec![T::ZERO; h.len()];
    ac::schroeder_decay(&h, &mut out).unwrap();
    let mut lv = [p(60.0), p(71.0), p(55.0)];
    vec![
        ac::db_from_power_ratio(p(3.7)).unwrap(),
        ac::power_ratio_from_db(p(12.5)).unwrap(),
        ac::db_sum(&[p(60.0), p(71.0)]).unwrap(),
        ac::db_mean(&[p(60.0), p(71.0)]).unwrap(),
        ac::db_difference(p(71.0), p(60.0)).unwrap(),
        ac::speed_of_sound_air(p(293.15)).unwrap(),
        ac::air_density(p(293.15), p(101_325.0)).unwrap(),
        ac::wavelength(p(343.0), p(125.0)).unwrap(),
        ac::exact_centre_frequency(3, 7).unwrap(),
        ac::a_weighting(p(63.0)).unwrap(),
        ac::c_weighting(p(8000.0)).unwrap(),
        ac::equivalent_level(&h, p(2.0e-5)).unwrap(),
        ac::exposure_level(&h, p(1000.0), p(2.0e-5)).unwrap(),
        ac::exceedance_level(&mut lv, p(50.0)).unwrap(),
        ac::sabine_reverberation_time(p(200.0), p(40.0), p(343.0), p(0.0)).unwrap(),
        ac::eyring_reverberation_time(p(200.0), p(220.0), p(0.2), p(343.0), p(0.0)).unwrap(),
        ac::decay_time(&h, p(1000.0), DecayRange::T20, &mut scratch).unwrap(),
        out[150],
        ac::clarity(&h, p(1000.0), p(0.05)).unwrap(),
        ac::centre_time(&h, p(1000.0)).unwrap(),
        ac::mass_law_normal(p(20.0), p(500.0), p(413.0)).unwrap(),
        ac::critical_frequency(p(343.0), p(0.01), p(7.0e10), p(2500.0), p(0.25)).unwrap(),
    ]
}
#[test]
fn d4_31_determinism_and_f32_against_f64() {
    let (a, b) = (result_table::<f64>(), result_table::<f64>());
    let (c, d) = (result_table::<f32>(), result_table::<f32>());
    for i in 0..a.len() {
        assert_eq!(a[i].to_bits(), b[i].to_bits(), "D4.31 f64 repeat {i}");
        assert_eq!(c[i].to_bits(), d[i].to_bits(), "D4.31 f32 repeat {i}");
        let rounded = f32::from_f64(a[i]);
        assert!(
            near(c[i], rounded, 64.0),
            "D4.31 f32 vs f64 {i}: {} {}",
            c[i],
            a[i]
        );
    }
}

// Given points where the f64 result is finite and above f32::MAX, when the f32 call runs,
// then it gives NoValue, never infinity or NaN (D3.31).
type OverflowRow = (
    &'static str,
    fn() -> Result<f64, Error>,
    fn() -> Result<f32, Error>,
);
#[test]
fn d3_31_f32_overflow_table() {
    let rows: [OverflowRow; 6] = [
        (
            "power_ratio_from_db",
            || ac::power_ratio_from_db(400.0),
            || ac::power_ratio_from_db(400.0),
        ),
        (
            "amplitude_ratio_from_db",
            || ac::amplitude_ratio_from_db(800.0),
            || ac::amplitude_ratio_from_db(800.0),
        ),
        (
            "wavelength",
            || ac::wavelength(1.0e30, 1.0e-20),
            || ac::wavelength(1.0e30, 1.0e-20),
        ),
        (
            "room_constant",
            || ac::room::room_constant(3.0e38, 0.999_9),
            || ac::room::room_constant(3.0e38, 0.999_9),
        ),
        (
            "mean_free_path",
            || ac::room::mean_free_path(3.0e38, 1.0e-3),
            || ac::room::mean_free_path(3.0e38, 1.0e-3),
        ),
        (
            "sabine_reverberation_time",
            || ac::sabine_reverberation_time(3.0e38, 1.0e-3, 343.0, 0.0),
            || ac::sabine_reverberation_time(3.0e38, 1.0e-3, 343.0, 0.0),
        ),
    ];
    for (name, wide, narrow) in rows {
        let w = wide().unwrap();
        assert!(
            w.is_finite() && w > f64::from(f32::MAX),
            "{name}: f64 control {w}"
        );
        let n = narrow();
        assert!(
            matches!(n, Err(Error::NoValue { .. })),
            "{name}: f32 gave {n:?}"
        );
    }
}

// Given the Float trait, when a generic function reads the 14 constants of C1 in both
// types, then each exists, and the trait has 14 constants and the private seal (D1.9).
fn float_constants<T: Float>() -> [f64; 14] {
    [
        T::ZERO.to_f64(),
        T::ONE.to_f64(),
        T::TWO.to_f64(),
        T::HALF.to_f64(),
        T::TEN.to_f64(),
        T::PI.to_f64(),
        T::LN_10.to_f64(),
        T::NAN.to_f64(),
        T::INFINITY.to_f64(),
        T::NEG_INFINITY.to_f64(),
        T::EPSILON.to_f64(),
        T::MAX.to_f64(),
        T::MIN_POSITIVE.to_f64(),
        f64::from(T::MANTISSA_DIGITS),
    ]
}
#[test]
fn d1_9_float_constants_and_seal_both_types() {
    assert_eq!(float_constants::<f64>()[13].to_bits(), 53.0_f64.to_bits());
    assert_eq!(float_constants::<f32>()[13].to_bits(), 24.0_f64.to_bits());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/float.rs");
    let src = std::fs::read_to_string(path).unwrap();
    let body = src.split("pub trait Float").nth(1).unwrap();
    let body = body.split("\n}").next().unwrap();
    assert_eq!(
        body.matches("\n    const ").count(),
        14,
        "D1.9 constant count"
    );
    assert!(body.contains("private::Sealed"), "D1.9 sealed");
}

// Given the text files of the repository, when each is read, then none names a home
// directory path (D6.8).
fn path_walk(dir: &std::path::Path, needles: &[String], hits: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        if path.is_dir() {
            path_walk(&path, needles, hits);
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            if needles.iter().any(|n| text.contains(n.as_str())) {
                hits.push(path.display().to_string());
            }
        }
    }
}
#[test]
fn d6_8_no_home_directory_paths() {
    let needles = [["/", "home", "/"].concat(), ["/", "Users", "/"].concat()];
    let mut hits = Vec::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    path_walk(root, &needles, &mut hits);
    assert!(hits.is_empty(), "D6.8 paths in {hits:?}");
}
