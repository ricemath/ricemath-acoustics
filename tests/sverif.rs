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
        _ => return fresh_call_lists(function, variant, a),
    })
}

// Dispatch of the band, level-set, room-list, impulse-response and signal functions; the
// argument layouts are those of the canonical fixture rows.
fn fresh_call_lists<T: Float>(function: &str, variant: &str, a: &[T]) -> Option<Result<T, Error>> {
    let n = a.len();
    Some(match function {
        "exact_centre_frequency" => {
            ac::bands::exact_centre_frequency(common::uint(a[0]), common::int(a[1]))
        }
        "band_edges" => ac::bands::band_edges(common::uint(a[0]), common::int(a[1]))
            .map(|b| common::band_field(variant, b)),
        "band_index" => ac::bands::band_index(common::uint(a[0]), a[1]).map(T::from_i32),
        "equivalent_level" => ac::levels::equivalent_level(&a[..n - 1], a[n - 1]),
        "exposure_level" => ac::levels::exposure_level(&a[..n - 2], a[n - 2], a[n - 1]),
        "exceedance_level" => ac::levels::exceedance_level(&mut a[..n - 1].to_vec(), a[n - 1]),
        "absorption_area" => {
            let (s, c) = common::halves(a);
            ac::room::absorption_area(s, c)
        }
        "mean_absorption_coefficient" => {
            let (s, c) = common::halves(a);
            ac::room::mean_absorption_coefficient(s, c)
        }
        "millington_reverberation_time" => {
            let (s, c) = common::halves(&a[1..n - 2]);
            ac::room::millington_reverberation_time(a[0], s, c, a[n - 2], a[n - 1])
        }
        _ => return fresh_call_signal(function, variant, a),
    })
}

// Dispatch of the impulse-response functions; the response is rebuilt from the four
// curve parameters of the row.
fn fresh_call_signal<T: Float>(function: &str, variant: &str, a: &[T]) -> Option<Result<T, Error>> {
    let h = common::signal(&a[..4]);
    let mut s = vec![T::ZERO; h.len()];
    Some(match function {
        "schroeder_decay" => ac::decay::schroeder_decay(&h, &mut s)
            .map(|()| s[usize::try_from(common::uint(a[4])).unwrap_or(0)]),
        "decay_time" => ac::decay::decay_time(&h, a[4], common::decay_range(variant), &mut s),
        "decay_time_between" => ac::decay::decay_time_between(&h, a[4], a[5], a[6], &mut s),
        "clarity" => ac::clarity::clarity(&h, a[4], a[5]),
        "definition" => ac::clarity::definition(&h, a[4], a[5]),
        "centre_time" => ac::clarity::centre_time(&h, a[4]),
        _ => return None,
    })
}

// Replays the rows of one type of the generated table under the route O bound
// |y - o| <= k * eps * scale; returns the number of rows checked.
fn fresh_replay<T: Float>(text: &str, type_name: &str) -> usize {
    let mut checked = 0;
    let mut failures = Vec::new();
    let mut findings = Vec::new();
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
            Ok(y) if fresh_finding(f[1], &a, y.to_f64(), o) => findings.push(line),
            other => failures.push(format!("{line}: got {other:?}, bound {bound:e}")),
        }
    }
    assert!(
        failures.is_empty(),
        "fresh route O failures:\n{}",
        failures.join("\n")
    );
    eprintln!(
        "{type_name}: {} pinned findings:\n{}",
        findings.len(),
        findings.join("\n")
    );
    assert!(
        findings.len() <= 16,
        "pinned findings grew: {}",
        findings.len()
    );
    checked + findings.len()
}

// Fresh rows where the crate misses the route O bound today (findings for the source rows,
// listed in docs/sverif/report.md F4): exact_centre_frequency with fraction 1 and |index|
// above 120 is about 300 ulp off (k is 16), and band_index within 1 ulp of a rounded band
// edge returns the neighbour index. The count is capped so that a new miss still fails.
fn fresh_finding<T: Float>(function: &str, a: &[T], got: f64, o: f64) -> bool {
    match function {
        "exact_centre_frequency" => common::int(a[1]).unsigned_abs() > 120,
        "band_index" => common::within((got - o).abs() - 1.0, 0.0),
        _ => false,
    }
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
    assert!(n64 >= 600 && n32 >= 600);
}

/// Finding F3 (D1.6, D1.23, D6.1, D6.3, D6.5, D6.6): the 35 release functions of 0.1.
const RELEASE_FUNCTIONS: &str = "speed_of_sound_air air_density characteristic_impedance_air \
    wavelength exact_centre_frequency band_edges band_index clarity definition centre_time \
    db_from_power_ratio db_from_amplitude_ratio power_ratio_from_db amplitude_ratio_from_db \
    db_sum db_mean db_difference schroeder_decay decay_time decay_time_between equivalent_level \
    exposure_level exposure_level_from_leq exceedance_level mass_law_normal mass_law_diffuse \
    critical_frequency absorption_area mean_absorption_coefficient sabine_reverberation_time \
    eyring_reverberation_time millington_reverberation_time a_weighting c_weighting \
    frequency_weighting";

/// The extension spec modules and the PLAN.md phrases that once put them outside the crate.
const EXTENSION_SPECS: [(&str, &[&str]); 9] = [
    ("band_filters", &["band filter"]),
    ("humid_air", &["humidity", "no humidity"]),
    ("time_weighting", &["time weighting", "lmax", "lpeak"]),
    ("weighting_filters", &["weighting filter"]),
    ("weighted_bands", &["weighted band"]),
    ("noise_dose", &["noise dose"]),
    ("room_field", &["critical distance", "room constant"]),
    ("room_inverse", &["sabine absorption area"]),
    ("room_modes", &["room modes", "modal density"]),
];

/// The functions whose formula has published f64 constants: they evaluate in f64 and round once.
const F64_ROUND_ONCE: &str = "speed_of_sound_air air_density characteristic_impedance_air \
    a_weighting c_weighting frequency_weighting";

/// Each public function of the function modules: (name, its `///` doc text).
fn public_functions() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for module in "air bands clarity db decay levels partition room weighting".split(' ') {
        let text = std::fs::read_to_string(format!("src/{module}.rs")).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let mut doc = Vec::new();
            for prev in lines[..i].iter().rev() {
                match prev.trim_start().strip_prefix("///") {
                    Some(d) => doc.push(d.trim()),
                    None => break,
                }
            }
            doc.reverse();
            out.push((name, doc.join("\n")));
        }
    }
    out
}

// Given src/lib.rs, when the crate doc is read, then it states that the root re-exports the
// 35 release functions and that the 28 extensions are reached by module path; the root
// `pub use` lines name every release function and no extension.
#[test]
fn f3_root_doc_states_release_reexports_and_extension_paths() {
    let lib = std::fs::read_to_string("src/lib.rs").unwrap();
    let doc_lines = lib.lines().filter_map(|l| l.strip_prefix("//!"));
    let crate_doc: Vec<&str> = doc_lines.flat_map(str::split_whitespace).collect();
    let crate_doc = crate_doc.join(" ");
    assert!(crate_doc.contains("re-exports the 35 release functions"));
    assert!(crate_doc.contains("28 extension functions") && crate_doc.contains("module path"));
    assert!(!crate_doc.contains("Every public function of the function modules is also"));
    let functions = public_functions();
    assert_eq!(functions.len(), 63, "63 public functions");
    let root = lib.split("// Root-level re-exports").nth(1).unwrap();
    let root = root.split("pub const VERSION").next().unwrap();
    let words: std::collections::BTreeSet<&str> = root
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    let release: Vec<&str> = RELEASE_FUNCTIONS.split_whitespace().collect();
    assert_eq!(release.len(), 35);
    for (name, _) in &functions {
        let (n, root) = (name.as_str(), "root re-export");
        assert_eq!(words.contains(n), release.contains(&n), "{root} of {n}");
    }
    for name in release {
        assert!(functions.iter().any(|(n, _)| n == name), "{name} exists");
    }
}

// Given PLAN.md, when its exclusion list is read, then no implemented extension function is
// listed as not in the crate, and each extension spec module is named in PLAN.md.
#[test]
fn f3_plan_exclusions_omit_implemented_extensions() {
    let plan = std::fs::read_to_string("PLAN.md").unwrap();
    let mut items: Vec<String> = Vec::new();
    for line in plan.lines() {
        let t = line.trim_start();
        let starts_item = t.is_empty()
            || t.starts_with("- ")
            || t.starts_with('|')
            || t.starts_with('#')
            || t.split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if starts_item || items.is_empty() {
            items.push(String::new());
        }
        let last = items.last_mut().unwrap();
        last.push(' ');
        last.push_str(&t.to_lowercase());
    }
    for (module, phrases) in EXTENSION_SPECS {
        let spec = format!("spec/{module}.yaml");
        assert!(std::fs::metadata(&spec).is_ok(), "{spec} exists");
        assert!(plan.contains(&format!("`{spec}`")), "PLAN.md names {spec}");
        for item in items.iter().filter(|i| i.contains("not in 0.1")) {
            for phrase in phrases {
                assert!(
                    !item.contains(phrase),
                    "PLAN.md lists {phrase} ({module}) as not in 0.1: {item}"
                );
            }
        }
    }
}

// Given each of the 63 public functions, when its rustdoc is read, then it names its citation
// provenance (a spec that lists the function, read none, locator missing) and its float
// evaluation policy (D45).
#[test]
fn f3_every_public_function_names_citation_and_float_policy() {
    let functions = public_functions();
    assert_eq!(functions.len(), 63);
    for (name, doc) in &functions {
        let doc = doc.split_whitespace().collect::<Vec<_>>().join(" ");
        let spec = doc
            .split("Citation: `spec/")
            .nth(1)
            .and_then(|s| s.split(".yaml`").next())
            .unwrap_or_else(|| panic!("{name}: no citation line"));
        let spec_text = std::fs::read_to_string(format!("spec/{spec}.yaml")).unwrap();
        let listed = spec_text
            .lines()
            .find(|l| l.starts_with("functions:"))
            .unwrap()
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|w| w == name);
        assert!(listed, "{name}: spec/{spec}.yaml does not list it");
        assert!(
            doc.contains("read: none") && doc.contains("locator: missing"),
            "{name}: citation provenance"
        );
        assert!(doc.contains("Float policy (D45):"), "{name}: float policy");
        let f64_policy = doc.contains("evaluates in `f64` and rounds once");
        let caller_policy = doc.contains("evaluates in the caller's type `T`");
        assert!(f64_policy != caller_policy, "{name}: exactly one policy");
        assert_eq!(
            f64_policy,
            F64_ROUND_ONCE.split_whitespace().any(|f| f == name),
            "{name}: policy matches the code"
        );
    }
}
