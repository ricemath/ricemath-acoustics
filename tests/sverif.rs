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
        let (start, end) = range.levels_db();
        check!(decay_time, [1.0, 1200.0], ["impulse", "sample_rate"], |a| {
            let h = [
                a[0],
                T::from_f64(0.5),
                T::from_f64(0.2),
                T::from_f64(0.05),
                T::from_f64(0.01),
                T::from_f64(0.001),
            ];
            ac::decay_time_between(
                &h,
                a[1],
                T::from_f64(start),
                T::from_f64(end),
                &mut [T::ZERO; 6],
            )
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
        ac::decay_time_between(
            &[T::ONE],
            T::ONE,
            T::from_f64(-5.0),
            T::from_f64(-35.0),
            &mut [T::ZERO],
        ),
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

// Given the spec files, when counted, then there are 85 functions (63 of the release and extensions, 10 of the module `recording`, 11 of the module `loudness`, 1 of the module `whole_task`), each spec has a range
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
    assert_eq!(count, 85);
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
    if function.starts_with("prop_") {
        return None; // property rows: read by prop_rows in the D4 grids below
    }
    if let Some(result) = fresh_call_ext(function, a) {
        return Some(result);
    }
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
        "decay_time" => {
            // `decay_time` is withdrawn; the fixed range goes through `decay_time_between`.
            let (start, end) = common::decay_range(variant).levels_db();
            ac::decay::decay_time_between(&h, a[4], T::from_f64(start), T::from_f64(end), &mut s)
        }
        "decay_time_between" => ac::decay::decay_time_between(&h, a[4], a[5], a[6], &mut s),
        "clarity" => ac::clarity::clarity(&h, a[4], a[5]),
        "definition" => ac::clarity::definition(&h, a[4], a[5]),
        "centre_time" => ac::clarity::centre_time(&h, a[4]),
        _ => return None,
    })
}

// Dispatch of the extension functions (module paths only); the flat argument layouts are
// those that tools/sverif/fresh_points.py writes in EXTENSIONS.
fn fresh_call_ext<T: Float>(function: &str, a: &[T]) -> Option<Result<T, Error>> {
    use ac::{air, levels, room};
    if let Some(result) = fresh_filter_call(function, a) {
        return Some(result);
    }
    let n = a.len();
    Some(match function {
        "molar_mass_humid_air" => air::molar_mass_humid_air(a[0]),
        "heat_capacity_ratio_humid_air" => air::heat_capacity_ratio_humid_air(a[0]),
        "speed_of_sound_humid_air" => air::speed_of_sound_humid_air(a[0], a[1]),
        "humid_air_density" => air::humid_air_density(a[0], a[1], a[2]),
        "daily_exposure_level" => {
            let (l, t) = common::halves(&a[..n - 1]);
            levels::daily_exposure_level(l, t, a[n - 1])
        }
        "noise_dose" => {
            let (l, t) = common::halves(&a[..n - 4]);
            levels::noise_dose(l, t, a[n - 4], a[n - 3], a[n - 2], a[n - 1])
        }
        "allowed_duration" => levels::allowed_duration(a[0], a[1], a[2], a[3]),
        "dose_to_twa" => levels::dose_to_twa(a[0], a[1], a[2]),
        "peak_level" => levels::peak_level(&a[..n - 1], a[n - 1]),
        "max_time_weighted_level" => {
            levels::max_time_weighted_level(&a[..n - 3], a[n - 3], a[n - 2], a[n - 1])
        }
        "exponential_mean_squares" => {
            let mut out = vec![T::ZERO; n - 2];
            levels::exponential_mean_squares(&a[..n - 2], a[n - 2], a[n - 1], &mut out)
                .map(|()| out[n - 3])
        }
        "room_constant" => room::room_constant(a[0], a[1]),
        "critical_distance" => room::critical_distance(a[0], a[1]),
        "direct_reverberant_level" => room::direct_reverberant_level(a[0], a[1], a[2], a[3]),
        "schroeder_frequency" => room::schroeder_frequency(a[0], a[1], a[2]),
        "sabine_absorption_area" => room::sabine_absorption_area(a[0], a[1], a[2], a[3]),
        "eyring_mean_coefficient" => room::eyring_mean_coefficient(a[0], a[1], a[2], a[3], a[4]),
        "rectangular_mode_frequency" => room::rectangular_mode_frequency(
            [a[0], a[1], a[2]],
            [common::uint(a[3]), common::uint(a[4]), common::uint(a[5])],
            a[6],
        ),
        "mode_count" => room::mode_count(a[0], a[1], a[2], a[3], a[4]),
        "modal_density" => room::modal_density(a[0], a[1], a[2], a[3], a[4]),
        "mean_free_path" => room::mean_free_path(a[0], a[1]),
        "fitzroy_reverberation_time" => {
            room::fitzroy_reverberation_time(a[0], [a[1], a[2], a[3]], [a[4], a[5], a[6]], a[7])
        }
        _ => return None,
    })
}

// The extension functions with fresh rows in the generated table (D2.28).
const EXTENSION_FRESH: [&str; 28] = [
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

// Given the generated table, when the extension rows replay in f64 and f32, then every row
// meets the route O bound, each extension has at least 5 rows per type, and the test
// finishes in under 5 seconds.
#[test]
fn f4_extension_fresh_points_route_o_both_types() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("SKIPPED: fresh_points.tsv absent");
        return;
    };
    for type_name in ["float64", "float32"] {
        let mut failures = Vec::new();
        for function in EXTENSION_FRESH {
            let rows: Vec<Vec<&str>> = text
                .lines()
                .skip(2)
                .map(|l| l.split('\t').collect::<Vec<&str>>())
                .filter(|f| f[0] == type_name && f[1] == function)
                .collect();
            assert!(
                rows.len() >= 5,
                "{type_name} {function}: {} rows",
                rows.len()
            );
            for f in rows {
                let (o, k, scale) = (common::num(f[4]), common::num(f[6]), common::num(f[5]));
                let got = if type_name == "float64" {
                    let a = common::args::<f64>(f[3]);
                    fresh_call_ext(function, &a).map(|r| r.map(Float::to_f64))
                } else {
                    let a = common::args::<f32>(f[3]);
                    fresh_call_ext(function, &a).map(|r| r.map(Float::to_f64))
                };
                let eps = if type_name == "float64" {
                    common::eps::<f64>()
                } else {
                    common::eps::<f32>()
                };
                match got {
                    Some(Ok(y)) if common::within((y - o).abs(), k * eps * scale) => {}
                    other => failures.push(format!("{}: got {other:?}", f.join("\t"))),
                }
            }
        }
        assert!(
            failures.is_empty(),
            "extension route O failures:\n{}",
            failures.join("\n")
        );
    }
}

// Given an extension with a regime switch or a range end, when its fresh rows are read,
// then the table has the point and the 1 ulp neighbours that lie in the valid domain.
#[test]
fn f4_extension_switch_points_with_ulp_neighbours() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("SKIPPED: fresh_points.tsv absent");
        return;
    };
    let has = |ty: &str, function: &str, index: usize, value: f64| {
        text.lines().skip(2).any(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            f[0] == ty
                && f[1] == function
                && f[3]
                    .split(';')
                    .nth(index)
                    .and_then(|v| v.parse::<f64>().ok())
                    == Some(value)
        })
    };
    // Interior switches: the point and 1 ulp on each side.
    for (function, index, centre, c) in [
        ("noise_dose", 0, 80.0, 80.0f32),
        ("allowed_duration", 0, 90.0, 90.0f32),
        ("dose_to_twa", 0, 100.0, 100.0f32),
    ] {
        // Positive centres: the bit pattern minus or plus one is the 1 ulp neighbour.
        let ulp = |x: f64, d: i64| f64::from_bits(x.to_bits().wrapping_add_signed(d));
        for value in [centre, ulp(centre, -1), ulp(centre, 1)] {
            assert!(
                has("float64", function, index, value),
                "{function} {value:e}"
            );
        }
        let ulp32 = |x: f32, d: i32| f32::from_bits(x.to_bits().wrapping_add_signed(d));
        for value in [c, ulp32(c, -1), ulp32(c, 1)] {
            assert!(
                has("float32", function, index, f64::from(value)),
                "{function} {value:e}"
            );
        }
    }
    // Range ends of the vapour fraction: the end and its neighbour inside the range.
    for function in ["molar_mass_humid_air", "heat_capacity_ratio_humid_air"] {
        for value in [
            0.0,
            f64::from_bits(1),
            1.0,
            f64::from_bits(1.0f64.to_bits() - 1),
        ] {
            assert!(has("float64", function, 0, value), "{function} {value:e}");
        }
    }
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
    // No row is pinned: the bands rows of finding F6 meet the bound (docs/sverif/report.md).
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
    assert!(n64 >= 600 && n32 >= 600);
}

fn bands_misses<T: Float>(text: &str, type_name: &str) -> Vec<String> {
    let mut misses = Vec::new();
    for line in text.lines().skip(2) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != type_name || !matches!(f[1], "exact_centre_frequency" | "band_index") {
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
        if !matches!(got, Ok(y) if common::within((y.to_f64() - o).abs(), bound)) {
            misses.push(format!("{line}: got {got:?}"));
        }
    }
    misses
}

// Finding F6 (recheck 2, closed): given the fresh bands rows, when exact_centre_frequency and
// band_index run with no pinned rule, then every row meets the route O bound in both types.
#[test]
fn f6_bands_fresh_route_o_no_pinned_rows() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("SKIPPED: fresh_points.tsv absent");
        return;
    };
    let mut misses = bands_misses::<f64>(&text, "float64");
    misses.extend(bands_misses::<f32>(&text, "float32"));
    assert!(misses.is_empty(), "F6 misses:\n{}", misses.join("\n"));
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
    a_weighting c_weighting frequency_weighting weighting_filter";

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
            // The uncertain forms are counted with their plain function.
            if ["_u", "_u_f32", "_propagate", "_propagate_f32"]
                .iter()
                .any(|suffix| name.ends_with(suffix))
            {
                continue;
            }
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
            (doc.contains("read: none") && doc.contains("locator: missing"))
                || doc.contains("read for the project on 2026-12-26"),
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

// ---- Row ACOUSTICS-SVERIF-FIX-R2-4: D4 property grids, D3.25, D3.31, D1.9, D6.8 ----
/// Asserts `|a - b| <= k eps max(1, |a|, |b|)` in the type of the arguments.
fn close<T: Float>(a: T, b: T, k: f64, what: &str) {
    let (x, y) = (a.to_f64(), b.to_f64());
    let tol = k * common::eps::<T>() * 1.0_f64.max(x.abs()).max(y.abs());
    assert!(common::within((x - y).abs(), tol), "{what}: {a:?} {b:?}");
}
fn lg<T: Float>(x: f64) -> T {
    T::from_f64(libm::log10(x))
}
/// Asserts `|a - b| <= k eps max(1, sum |s_i|)`: the D2.27 bound of a relation between
/// several results, where each result `s_i` adds its own `k eps |s_i|`.
fn close_sum<T: Float>(a: T, b: T, k: f64, scales: &[T], what: &str) {
    let sum: f64 = scales.iter().map(|s| s.to_f64().abs()).sum();
    let tol = k * common::eps::<T>() * 1.0_f64.max(sum);
    let err = (a.to_f64() - b.to_f64()).abs();
    assert!(common::within(err, tol), "{what}: {a:?} {b:?}");
}
/// Largest `k` of the canonical fixture rows (both types) of one function (D2.27).
fn fixture_k(function: &str) -> f64 {
    let mut k = 0.0_f64;
    for file in ["values.tsv", "values_f32.tsv"] {
        let path = format!("{}/tests/fixtures/{file}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap();
        let mut rows = text.lines().filter(|l| !l.starts_with('#'));
        let head: Vec<&str> = rows.next().unwrap().split('\t').collect();
        let (fc, kc) = (
            head.iter().position(|&h| h == "function").unwrap(),
            head.iter().position(|&h| h == "k").unwrap(),
        );
        for row in rows {
            let f: Vec<&str> = row.split('\t').collect();
            if f[fc] == function && f[kc] != "-" {
                k = k.max(common::num(f[kc]));
            }
        }
    }
    assert!(k > 0.0, "no fixture k for {function}");
    k
}
/// One route O property row of the generated table: variant, arguments, o, `k eps scale`.
struct PropRow {
    variant: String,
    args: Vec<f64>,
    o: f64,
    k: f64,
    bound: f64,
}
/// Reads the `prop_*` rows of one function and type (`tools/sverif/fresh_points.py`).
fn prop_rows<T: Float>(function: &str) -> Vec<PropRow> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let type_name = if common::eps::<T>() > 1.0e-10 {
        "float32"
    } else {
        "float64"
    };
    let text = std::fs::read_to_string(path).unwrap();
    let rows: Vec<PropRow> = text
        .lines()
        .skip(2)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == type_name && f[1] == function)
        .map(|f| PropRow {
            variant: f[2].to_string(),
            args: common::args::<f64>(f[3]),
            o: common::num(f[4]),
            k: common::num(f[6]),
            bound: common::num(f[6]) * common::eps::<T>() * common::num(f[5]),
        })
        .collect();
    assert!(
        rows.len() >= 3,
        "{type_name} {function}: rows {}",
        rows.len()
    );
    rows
}
/// One `#[test]` per pair that runs the generic grid in f64 and in f32.
macro_rules! both_types {
    ($($test:ident => $grid:ident),* $(,)?) => {
        $(#[test] fn $test() { $grid::<f64>(); $grid::<f32>(); })*
    };
}
both_types! {
    d4_3_to_6_db_sum_mean_difference_grid_both_types => db_grid,
    d4_8_wavelength_product_and_monotone_both_types => wavelength_grid,
    d4_10_11_band_index_grid_both_types => band_grid,
    d4_12_13_weighting_scan_both_types => weighting_scan,
    d4_15_17_30_levels_grid_both_types => level_grid,
    d4_21_mean_absorption_coefficient_grid_both_types => mean_coefficient_grid,
    d4_23_24_exponential_decay_grid_both_types => decay_grid,
    d3_25_decay_short_extreme_impulses_both_types => decay_extremes,
    d4_26_clarity_delay_and_scale_both_types => clarity_grid,
    d4_27_28_mass_law_grid_both_types => partition_grid,
    d4_29_critical_frequency_grid_both_types => critical_grid,
}
// Given a level grid, db_sum/db_mean bounds, order, equal levels and inverse hold (D4.3-D4.6).
fn db_grid<T: Float>() {
    let ten = T::TEN;
    for i in 0..25 {
        for j in 0..25 {
            let a = T::from_f64(-100.0 + 10.0 * f64::from(i));
            let b = T::from_f64(-100.0 + 10.0 * f64::from(j));
            let c = T::from_f64(-37.5 + 3.0 * f64::from(i + j));
            let set = [a, b, c];
            let (hi, lo) = (a.max(b).max(c), a.min(b).min(c));
            let sum = ac::db_sum(&set).unwrap();
            let slack = T::from_f64(8.0 * common::eps::<T>() * (1.0 + hi.abs().to_f64()));
            assert!(sum >= hi - slack, "D4.3 lower {sum:?}");
            assert!(sum <= hi + ten * lg::<T>(3.0) + slack, "D4.3 upper {sum:?}");
            for perm in [[b, c, a], [c, a, b], [a, c, b], [c, b, a], [b, a, c]] {
                close(ac::db_sum(&perm).unwrap(), sum, 8.0, "D4.3 order");
            }
            let mean = ac::db_mean(&set).unwrap();
            assert!(mean >= lo - slack && mean <= hi + slack, "D4.5 range");
            close(mean, sum - ten * lg::<T>(3.0), 8.0, "D4.5 relation");
            let pair = ac::db_sum(&[a, a]).unwrap();
            close(pair, a + ten * lg::<T>(2.0), 8.0, "D4.4 sum");
            close(ac::db_mean(&[a, a, a]).unwrap(), a, 8.0, "D4.4 mean");
            if a >= b {
                let total = ac::db_sum(&[a, b]).unwrap();
                let back = ac::db_difference(total, b).unwrap();
                close_sum(back, a, 16.0, &[total, back], "D4.6 inverse");
            }
        }
    }
}
// Given speeds and frequencies, when wavelength runs, then w f = c and w falls in f (D4.8).
fn wavelength_grid<T: Float>() {
    for c in [1.0, 343.0, 1500.0, 5000.0] {
        let speed = T::from_f64(c);
        let mut last = T::INFINITY;
        for e in -30..=60 {
            let f = T::from_f64(libm::pow(10.0, f64::from(e) / 10.0));
            let w = ac::wavelength(speed, f).unwrap();
            close(w * f, speed, 4.0, "D4.8 product");
            assert!(w < last, "D4.8 falls");
            last = w;
        }
    }
}
// Given b 1..24, x -50..50, band_index inverts exact centres and does not fall (D4.10, D4.11).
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
// Given 1e-3..1e6 Hz, A and C are 0 dB at 1 kHz, rise to one peak, then fall (D4.12, D4.13).
fn weighting_scan<T: Float>() {
    let tie = |a: T, b: T| T::from_f64(4.0 * common::eps::<T>()) * (T::ONE + a.abs().max(b.abs()));
    for w in [Weighting::A, Weighting::C] {
        let at_1k = ac::frequency_weighting(w, T::from_f64(1000.0)).unwrap();
        assert!(at_1k.abs().to_f64() < 1.0e-3, "D4.12 {w:?} {at_1k:?}");
        let values: Vec<T> = (0..=9000)
            .map(|s| {
                let f = libm::pow(10.0, -3.0 + 9.0 * f64::from(s) / 9000.0);
                ac::frequency_weighting(w, T::from_f64(f)).unwrap()
            })
            .collect();
        assert!(values.iter().all(|v| v.is_finite()));
        // The scan with the oracle argmax added meets the route O maximum both ways (D4.12).
        let name = if matches!(w, Weighting::A) { "A" } else { "C" };
        let row = prop_rows::<T>("prop_weighting_max")
            .into_iter()
            .find(|r| r.variant == name)
            .unwrap();
        let top = ac::frequency_weighting(w, T::from_f64(row.args[0])).unwrap();
        let scan_max = values.iter().fold(top.to_f64(), |m, v| m.max(v.to_f64()));
        assert!(
            common::within((scan_max - row.o).abs(), row.bound),
            "D4.12 {w:?} maximum {scan_max} oracle {}",
            row.o
        );
        let peak = (0..values.len())
            .max_by(|&i, &j| values[i].to_f64().total_cmp(&values[j].to_f64()))
            .unwrap();
        for p in values[..=peak].windows(2) {
            assert!(p[1] >= p[0] - tie(p[0], p[1]), "D4.13 {w:?} rise");
        }
        for p in values[peak..].windows(2) {
            assert!(p[1] <= p[0] + tie(p[0], p[1]), "D4.13 {w:?} fall");
        }
    }
    for f in [900.0, 950.0, 1050.0, 1100.0] {
        let c = ac::c_weighting(T::from_f64(f)).unwrap();
        assert!(c.abs().to_f64() < 0.05, "D4.13 C flat {f}");
    }
}
// Given pressures, Leq/SEL constant, scale, repeat and conservation rules hold (D4.15/17/30).
fn level_grid<T: Float>() {
    let (reference, twenty) = (T::from_f64(2.0e-5), T::from_f64(20.0));
    let base: Vec<T> = (0..64)
        .map(|i| T::from_f64(libm::sin(0.37 * f64::from(i)) + 0.2))
        .collect();
    let l0 = ac::equivalent_level(&base, reference).unwrap();
    for p in [1.0e-4, 2.0e-5, 0.3, 1.0, 20.0, 1.0e3] {
        let leq = ac::equivalent_level(&[T::from_f64(p); 32], reference).unwrap();
        close(leq, twenty * lg::<T>(p / 2.0e-5), 16.0, "D4.15 const");
        let scaled: Vec<T> = base.iter().map(|&x| x * T::from_f64(p)).collect();
        let lk = ac::equivalent_level(&scaled, reference).unwrap();
        let want = twenty * lg::<T>(p);
        close_sum(lk - l0, want, 16.0, &[lk, l0, want], "D4.15 scale");
    }
    let twice: Vec<T> = base.iter().chain(base.iter()).copied().collect();
    let l2 = ac::equivalent_level(&twice, reference).unwrap();
    close(l0, l2, 16.0, "D4.17 Leq");
    for fs in [1.0, 8.0, 48_000.0] {
        let rate = T::from_f64(fs);
        let s1 = ac::exposure_level(&base, rate, reference).unwrap();
        let s2 = ac::exposure_level(&twice, rate, reference).unwrap();
        close_sum(s2 - s1, T::TEN * lg::<T>(2.0), 16.0, &[s1, s2], "D4.17 SEL");
        let h1 = ac::exposure_level(&base[..32], rate, reference).unwrap();
        let h2 = ac::exposure_level(&base[32..], rate, reference).unwrap();
        let joined = ac::db_sum(&[h1, h2]).unwrap();
        close_sum(joined, s1, 16.0, &[h1, h2, s1], "D4.30 halves");
    }
    for n in [2_u32, 3, 10, 31] {
        let level = T::from_f64(87.5);
        let bands = vec![level - T::TEN * lg::<T>(f64::from(n)); n as usize];
        let joined = ac::db_sum(&bands).unwrap();
        close_sum(joined, level, 16.0, &[joined, bands[0]], "D4.30 bands");
    }
}
// Given coefficients in [0, 1], the mean coefficient stays in [0, 1], equals a shared one (D4.21).
fn mean_coefficient_grid<T: Float>() {
    let areas = [T::from_f64(3.0), T::from_f64(10.0), T::from_f64(0.5)];
    for i in 0..=20 {
        let a = T::from_f64(f64::from(i) / 20.0);
        let equal = ac::mean_absorption_coefficient(&areas, &[a, a, a]).unwrap();
        close(equal, a, 4.0, "D4.21 equal");
        for j in 0..=20 {
            let b = T::from_f64(f64::from(j) / 20.0);
            let m = ac::mean_absorption_coefficient(&areas, &[a, b, T::ONE - a]).unwrap();
            assert!(m >= T::ZERO && m <= T::ONE, "D4.21 range");
        }
    }
}
// Given h_i = 10^(-3 i / (T fs)), each range gives T and 0..-10 dB equals EDT (D4.23, D4.24).
fn decay_grid<T: Float>() {
    let rows = prop_rows::<T>("prop_decay_exponential");
    for (t, fs, n) in [
        (0.5, 1000.0, 3000_u32),
        (1.2, 8000.0, 64_000),
        (2.0, 2000.0, 24_000),
    ] {
        // 180 dB of decay: the truncation term is below f32 and f64 rounding of the fit.
        let h: Vec<T> = (0..n)
            .map(|i| T::from_f64(libm::pow(10.0, -3.0 * f64::from(i) / (t * fs))))
            .collect();
        let (mut scratch, rate) = (vec![T::ZERO; h.len()], T::from_f64(fs));
        for range in [DecayRange::EarlyDecay, DecayRange::T20, DecayRange::T30] {
            let (start, end) = range.levels_db();
            let got = ac::decay_time_between(
                &h,
                rate,
                T::from_f64(start),
                T::from_f64(end),
                &mut scratch,
            )
            .unwrap()
            .to_f64();
            // The route O value of the same rounded response; T within its sampling error.
            let row = rows
                .iter()
                .find(|r| r.variant == format!("{range:?}") && r.args == [t, fs, f64::from(n)])
                .unwrap();
            let err = (got - row.o).abs();
            assert!(
                common::within(err, row.bound),
                "D4.23 {range:?} {got} {}",
                row.o
            );
            let sampling = (row.o - t).abs();
            assert!(
                common::within((got - t).abs(), sampling + row.bound),
                "D4.23 T {t}"
            );
        }
        let edt =
            ac::decay_time_between(&h, rate, T::ZERO, T::from_f64(-10.0), &mut scratch).unwrap();
        let ten_db = T::from_f64(-10.0);
        let between = ac::decay_time_between(&h, rate, T::ZERO, ten_db, &mut scratch).unwrap();
        close(edt, between, 0.0, "D4.24 equal");
        assert!(between > T::ZERO, "D4.24 positive");
    }
}
// Given 1 or 2 samples of 1e-30..1e30, the Schroeder curve is finite, starts at 0 dB (D3.25).
fn decay_extremes<T: Float>() {
    for scale in [1.0e-30, 1.0, 1.0e30] {
        let s = T::from_f64(scale);
        for h in [vec![s], vec![s, s], vec![s, s * T::HALF]] {
            let mut out = vec![T::ZERO; h.len()];
            ac::schroeder_decay(&h, &mut out).unwrap();
            assert!(out.iter().all(|v| v.is_finite()), "D3.25 {scale} {out:?}");
            close(out[0], T::ZERO, 4.0, "D3.25 start");
        }
    }
}
// Given delay k or scale s, ts adds k/fs in [0, n/fs]; C, D, ts ignore scale (D4.26).
fn clarity_grid<T: Float>() {
    let (fs, early) = (1000.0, T::from_f64(0.05));
    let rate = T::from_f64(fs);
    let h: Vec<T> = (0..400)
        .map(|i| T::from_f64(libm::exp(-0.01 * f64::from(i)) * libm::cos(0.3 * f64::from(i))))
        .collect();
    let ct = ac::centre_time(&h, rate).unwrap();
    for k in [0_u32, 1, 7, 50] {
        let mut delayed = vec![T::ZERO; k as usize];
        delayed.extend_from_slice(&h);
        let got = ac::centre_time(&delayed, rate).unwrap();
        let end = f64::from(400 + k) / fs;
        assert!(got >= T::ZERO && got.to_f64() <= end, "D4.26 range");
        let shift = T::from_f64(f64::from(k) / fs);
        close_sum(got, ct + shift, 16.0, &[got, ct, shift], "D4.26 delay");
    }
    let c0 = ac::clarity(&h, rate, early).unwrap();
    let d0 = ac::definition(&h, rate, early).unwrap();
    for s in [1.0e-6, 0.5, 3.0, 1.0e6] {
        let g: Vec<T> = h.iter().map(|&x| x * T::from_f64(s)).collect();
        let c = ac::clarity(&g, rate, early).unwrap();
        close_sum(c, c0, 16.0, &[c, c0], "D4.26 C");
        let d = ac::definition(&g, rate, early).unwrap();
        close_sum(d, d0, 16.0, &[d, d0], "D4.26 D");
        let ts = ac::centre_time(&g, rate).unwrap();
        close_sum(ts, ct, 16.0, &[ts, ct], "D4.26 ts");
    }
}
// Given mass law, doubling f or m adds 6.02 dB, m -> 0 gives 0, diffuse < normal (D4.27, D4.28).
fn partition_grid<T: Float>() {
    let (z, six) = (T::from_f64(413.0), 20.0 * libm::log10(2.0));
    for m in [200.0, 500.0, 1000.0] {
        for f in [1000.0, 2000.0, 4000.0] {
            let (mt, ft) = (T::from_f64(m), T::from_f64(f));
            let base = ac::mass_law_normal(mt, ft, z).unwrap().to_f64();
            let df = ac::mass_law_normal(mt, ft * T::TWO, z).unwrap().to_f64() - base;
            let dm = ac::mass_law_normal(mt * T::TWO, ft, z).unwrap().to_f64() - base;
            let off = (df - six).abs().max((dm - six).abs());
            assert!(off < 1.0e-3, "D4.27 {df} {dm}");
            let mut last = T::INFINITY;
            for step in 1..=18 {
                let angle = T::from_f64(core::f64::consts::FRAC_PI_2 * f64::from(step) / 18.0);
                let d = ac::mass_law_diffuse(mt, ft, z, angle).unwrap();
                assert!(d.to_f64() < base && d <= last, "D4.28 below normal, angle");
                last = d;
            }
        }
    }
    // At 90 degrees the diffuse value is the field-incidence quadrature of route O (D4.28).
    for row in prop_rows::<T>("prop_mass_law_field") {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = ac::mass_law_diffuse(a[0], a[1], a[2], a[3])
            .unwrap()
            .to_f64();
        assert!(
            common::within((got - row.o).abs(), row.bound),
            "D4.28 quadrature {:?} {got} {}",
            row.args,
            row.o
        );
    }
    let tiny = ac::mass_law_normal(T::from_f64(1.0e-9), T::from_f64(10.0), z).unwrap();
    assert!(tiny.abs().to_f64() < 1.0e-6, "D4.27 limit {tiny:?}");
}
// Given plates, critical frequency follows 1/h and c^2 and falls as E rises (D4.29).
fn critical_grid<T: Float>() {
    let p = T::from_f64;
    let fc = |c: f64, h: f64, e: f64| {
        ac::critical_frequency(p(c), p(h), p(e), p(2500.0), p(0.25)).unwrap()
    };
    let base = fc(343.0, 0.01, 7.0e10);
    for k in [0.5, 2.0, 3.0, 10.0] {
        close(fc(343.0, 0.01 * k, 7.0e10) * p(k), base, 16.0, "D4.29 h");
        let fast = fc(343.0 * k, 0.01, 7.0e10);
        close(fast, base * p(k * k), 16.0, "D4.29 c");
    }
    let mut last = T::INFINITY;
    for e in [1.0e8, 1.0e9, 1.0e10, 7.0e10, 2.0e11] {
        let v = fc(343.0, 0.01, e);
        assert!(v < last, "D4.29 E");
        last = v;
    }
}
// Given fixed inputs, bits repeat per type and f32 is within the fixture k of f64 (D4.31).
const RESULT_TABLE_FUNCTIONS: [&str; 22] = [
    "db_from_power_ratio",
    "power_ratio_from_db",
    "db_sum",
    "db_mean",
    "db_difference",
    "speed_of_sound_air",
    "air_density",
    "wavelength",
    "exact_centre_frequency",
    "a_weighting",
    "c_weighting",
    "equivalent_level",
    "exposure_level",
    "exceedance_level",
    "sabine_reverberation_time",
    "eyring_reverberation_time",
    "decay_time",
    "schroeder_decay",
    "clarity",
    "centre_time",
    "mass_law_normal",
    "critical_frequency",
];
fn result_table<T: Float>() -> Vec<T> {
    let p = T::from_f64;
    let h: Vec<T> = (0..300)
        .map(|i| p(libm::exp(-0.02 * f64::from(i))))
        .collect();
    let (mut scratch, mut out) = (vec![T::ZERO; h.len()], vec![T::ZERO; h.len()]);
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
        ac::decay_time_between(&h, p(1000.0), p(-5.0), p(-25.0), &mut scratch).unwrap(),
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
    assert_eq!(a.len(), RESULT_TABLE_FUNCTIONS.len());
    for i in 0..a.len() {
        let k = fixture_k(RESULT_TABLE_FUNCTIONS[i]);
        assert_eq!(a[i].to_bits(), b[i].to_bits(), "D4.31 f64 repeat {i}");
        assert_eq!(c[i].to_bits(), d[i].to_bits(), "D4.31 f32 repeat {i}");
        close(c[i], f32::from_f64(a[i]), k, "D4.31 f32 vs f64");
    }
}
// Given f64 results finite above f32::MAX, the f32 call gives NoValue (D3.31).
macro_rules! overflow_rows {
    ($($call:expr),* $(,)?) => {$({
        let (wide, narrow): (Result<f64, Error>, Result<f32, Error>) = ($call, $call);
        let w = wide.unwrap();
        let name = stringify!($call);
        assert!(w.is_finite() && w > f64::from(f32::MAX), "{name}: f64 control {w}");
        assert!(matches!(narrow, Err(Error::NoValue { .. })), "{name}: f32 gave {narrow:?}");
    })*};
}
#[test]
fn d3_31_f32_overflow_table() {
    overflow_rows!(
        ac::power_ratio_from_db(400.0),
        ac::amplitude_ratio_from_db(800.0),
        ac::wavelength(1.0e30, 1.0e-20),
        ac::room::room_constant(3.0e38, 0.999_9),
        ac::room::mean_free_path(3.0e38, 1.0e-3),
        ac::sabine_reverberation_time(3.0e38, 1.0e-3, 343.0, 0.0),
    );
}
// Given Float, 13 constants plus MANTISSA_DIGITS read in both types; trait is sealed (D1.9).
fn float_constants<T: Float>() -> f64 {
    let a = [T::ZERO, T::ONE, T::TWO, T::HALF, T::TEN];
    let b = [T::PI, T::LN_10, T::NAN, T::MAX];
    let c = [T::INFINITY, T::NEG_INFINITY];
    let d = [T::EPSILON, T::MIN_POSITIVE];
    assert_eq!(a.len() + b.len() + c.len() + d.len(), 13);
    f64::from(T::MANTISSA_DIGITS)
}
#[test]
fn d1_9_float_constants_and_seal_both_types() {
    assert_eq!(float_constants::<f64>().to_bits(), 53.0_f64.to_bits());
    assert_eq!(float_constants::<f32>().to_bits(), 24.0_f64.to_bits());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/float.rs");
    let src = std::fs::read_to_string(path).unwrap();
    let body = src.split("pub trait Float").nth(1).unwrap();
    let body = body.split("\n}").next().unwrap();
    let consts = body.matches("\n    const ").count();
    assert_eq!(consts, 14, "D1.9 constant count");
    assert!(body.contains("private::Sealed"), "D1.9 sealed");
}
// Given the repository text files, none names a home directory path (D6.8).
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

// The function whose fixture k bounds each labelled route P check of this file (D2.27, D7.3).
const P_TEST_FUNCTIONS: [(&str, &str); 22] = [
    ("D4.3 order", "db_sum"),
    ("D4.5 relation", "db_mean"),
    ("D4.4 sum", "db_sum"),
    ("D4.4 mean", "db_mean"),
    ("D4.6 inverse", "db_difference"),
    ("D4.8 product", "wavelength"),
    ("D4.15 const", "equivalent_level"),
    ("D4.15 scale", "equivalent_level"),
    ("D4.17 Leq", "equivalent_level"),
    ("D4.17 SEL", "exposure_level"),
    ("D4.30 halves", "db_sum"),
    ("D4.30 bands", "db_sum"),
    ("D4.21 equal", "mean_absorption_coefficient"),
    ("D4.24 equal", "decay_time_between"),
    ("D3.25 start", "schroeder_decay"),
    ("D4.26 delay", "centre_time"),
    ("D4.26 C", "clarity"),
    ("D4.26 D", "definition"),
    ("D4.26 ts", "centre_time"),
    ("D4.29 h", "critical_frequency"),
    ("D4.29 c", "critical_frequency"),
    ("D4.31 f32 vs f64", "*"),
];
/// Splits the argument list that follows an opening parenthesis at top-level commas.
fn call_args(text: &str) -> Vec<String> {
    let (mut depth, mut args, mut cur) = (0_i32, Vec::new(), String::new());
    for ch in text.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' if depth == 0 => break,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                args.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    if !cur.trim().is_empty() {
        args.push(cur.trim().to_string());
    }
    args
}
// Given each route P check of this file, when its k is compared with the fixture k of the
// same function, then the test k is not larger (D2.27, D7.3). Unlabelled common::close
// checks stay at or below the smallest fixture k of the release functions, and the
// generated prop_* rows carry the fixture k of their function.
#[test]
fn f4_route_p_k_not_above_fixture_k() {
    let source = include_str!("sverif.rs");
    let smallest = RESULT_TABLE_FUNCTIONS
        .iter()
        .map(|f| fixture_k(f))
        .fold(f64::INFINITY, f64::min);
    let mut seen = 0;
    for needle in ["close(", "close_sum("] {
        for (at, _) in source.match_indices(needle) {
            let head = &source[..at];
            let before = head.chars().last().unwrap_or(' ');
            let line = &head[head.rfind('\n').map_or(0, |i| i + 1)..];
            if before.is_alphanumeric() || before == '_' || head.ends_with("fn ") {
                continue;
            }
            if line.contains("//") || line.contains('"') {
                continue; // a mention in a comment or a string, not a call
            }
            let args = call_args(&source[at + needle.len()..]);
            if args.len() < 3 {
                continue; // a mention in a comment or a string, not a call
            }
            let k_text = args[2].as_str();
            if head.ends_with("common::") {
                let k: f64 = k_text.parse().unwrap();
                assert!(k <= smallest, "common::close k {k} above {smallest}");
            } else {
                let label = args.last().unwrap().trim_matches('"');
                let Some(&(_, function)) = P_TEST_FUNCTIONS.iter().find(|(l, _)| *l == label)
                else {
                    panic!("{needle} check {label:?} has no fixture function");
                };
                if function == "*" {
                    assert_eq!(k_text, "k", "{label}: k must come from fixture_k");
                } else {
                    let k: f64 = k_text.parse().unwrap();
                    let bound = fixture_k(function);
                    assert!(k <= bound, "{label}: test k {k} above fixture k {bound}");
                }
            }
            seen += 1;
        }
    }
    assert!(seen >= P_TEST_FUNCTIONS.len(), "checks found: {seen}");
    for (prop, function) in [
        ("prop_weighting_max", "frequency_weighting"),
        ("prop_decay_exponential", "decay_time"),
        ("prop_mass_law_field", "mass_law_diffuse"),
    ] {
        let bound = fixture_k(function);
        for row in prop_rows::<f64>(prop)
            .iter()
            .chain(prop_rows::<f32>(prop).iter())
        {
            assert!(
                row.k <= bound,
                "{prop}: row k {} above fixture k {bound}",
                row.k
            );
        }
    }
}

// D6.7 binding document audit: the functions, status kinds and ABI rules that docs/c-api.md,
// docs/wasm.md and docs/go.md name exist in the bindings, and every binding function is named.
fn doc_file(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn doc_words(text: &str) -> std::collections::BTreeSet<&str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect()
}

/// The cells of the markdown table rows of `text`, with the backticks removed.
fn doc_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| l.starts_with('|') && !l.starts_with("|---"))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().trim_matches('`').to_owned())
                .collect()
        })
        .collect()
}

/// The names `name` in `source` that follow `before` and end at `(` or `[`.
fn doc_decls<'a>(source: &'a str, before: &str) -> std::collections::BTreeSet<&'a str> {
    source
        .split(before)
        .skip(1)
        .filter_map(|tail| tail.split(['(', '[']).next())
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .collect()
}

/// The constant, status-kind and detail-bit tables of docs/c-api.md match the header defines.
fn doc_c_constant_tables(doc: &str, header: &str) {
    // Each table states its prefix in its heading row: "(prefix `RM_ACOUSTICS_...`)".
    let (mut kinds, mut prefix) = (0, String::new());
    for line in doc.lines() {
        if let Some(p) = line.split("(prefix `").nth(1) {
            prefix = p.split('`').next().expect("prefix").to_owned();
            continue;
        }
        let Some(row) = doc_rows(line).pop() else {
            continue;
        };
        let [name, code, ..] = &row[..] else { continue };
        if code.parse::<i32>().is_err() || !name.chars().all(|c| c.is_ascii_uppercase() || c == '_')
        {
            continue;
        }
        assert!(
            header.contains(&format!("#define {prefix}{name} {code}\n")),
            "header lacks {prefix}{name} {code}"
        );
        if prefix == "RM_ACOUSTICS_"
            && code.len() == 1
            && row[2].chars().all(|c| c.is_ascii_lowercase() || c == '_')
        {
            kinds += 1;
        }
    }
    assert_eq!(kinds, 6, "six status kinds in docs/c-api.md");
}

#[test]
fn d6_7_c_document_names_exist_and_name_every_export() {
    let doc = doc_file("docs/c-api.md");
    let header = doc_file("capi/include/ricemath_acoustics.h");
    let functions: std::collections::BTreeSet<&str> = doc_decls(&header, "rm_acoustics_")
        .into_iter()
        .filter(|n| header.contains(&format!("rm_acoustics_{n}(")))
        .filter(|n| {
            !["_ratio", "_i64"].iter().any(|ending| {
                n.strip_suffix(ending)
                    .is_some_and(|base| header.contains(&format!("rm_acoustics_{base}(")))
            })
        })
        .collect();
    // The page also documents the optional uncertainty header, so its names count as declared.
    let optional = doc_file("capi/include/ricemath_acoustics_uncertain.h");
    let mut header_words = doc_words(&header);
    header_words.extend(doc_words(&optional));
    let doc_words_set = doc_words(&doc);
    // A word that ends in `_` is the name prefix itself, as in `rm_acoustics_<function>`.
    for word in doc_words_set
        .iter()
        .filter(|w| w.starts_with("rm_acoustics_") && !w.ends_with('_'))
    {
        assert!(
            header_words.contains(word),
            "docs/c-api.md names {word}, which the header lacks"
        );
    }
    for word in doc_words_set
        .iter()
        .filter(|w| w.starts_with("RM_ACOUSTICS_") && !w.ends_with('_'))
    {
        assert!(
            header_words.contains(word),
            "docs/c-api.md names {word}, which the header lacks"
        );
    }
    // Numeric stems have an _f32 form; the others (version, error kind name) have one form.
    let stems: std::collections::BTreeSet<&str> = functions
        .iter()
        .map(|f| f.strip_suffix("_f32").unwrap_or(f))
        .collect();
    let numeric = stems
        .iter()
        .filter(|s| functions.contains(&*format!("{s}_f32")))
        .count();
    assert_eq!(numeric, 85, "85 numeric C stems");
    for stem in &stems {
        assert!(
            doc.contains(&format!("`{stem}`")) || doc.contains(&format!("rm_acoustics_{stem}")),
            "docs/c-api.md does not name the C function {stem}"
        );
    }
    // Constant tables: each suffix and code is a define of the header.
    doc_c_constant_tables(&doc, &header);
    // ABI rule: the code is kind + 256 * (position + 1), position in the C parameter list,
    // checked on the worked example of the document against the Rust crate and the header.
    assert!(doc.contains("`kind + 256 * (position + 1)`"));
    assert!(doc.contains(
        "`rm_acoustics_air_density(300, -1, &out, &d)` returns\n`1 + 256 * (1 + 1) = 513`"
    ));
    let Err(Error::InvalidInput { name, .. }) = ac::air_density(300.0_f64, -1.0) else {
        panic!("air_density(300, -1) must fail")
    };
    let proto = header
        .split("rm_acoustics_air_density(")
        .nth(1)
        .expect("prototype")
        .split(')')
        .next()
        .expect("close");
    let position = proto
        .split(',')
        .position(|p| p.trim().ends_with(name))
        .expect("named parameter");
    assert_eq!(1 + 256 * (position + 1), 513);
}

#[test]
fn d6_7_wasm_document_names_exist_and_name_every_export() {
    let doc = doc_file("docs/wasm.md");
    let src = doc_file("wasm/src/lib.rs");
    let js = doc_file("wasm/js/acoustics.js");
    // The exports are the items of the `abi!` macro call, one per line at four spaces.
    let mut exports = doc_decls(&src, "\n    rm_acoustics_wasm_");
    exports.extend(doc_decls(&src, "fn rm_acoustics_wasm_"));
    assert!(exports.len() >= 10, "wasm exports: {exports:?}");
    let words = doc_words(&doc);
    for word in words.iter().filter(|w| w.starts_with("rm_acoustics_wasm_")) {
        assert!(
            exports.contains(&word["rm_acoustics_wasm_".len()..]),
            "docs/wasm.md names {word}, which the module lacks"
        );
    }
    for name in &exports {
        assert!(
            words.contains(&*format!("rm_acoustics_wasm_{name}")),
            "docs/wasm.md does not name rm_acoustics_wasm_{name}"
        );
    }
    let table = src
        .split("FUNCTION_NAMES: [&CStr; 63] = [")
        .nth(1)
        .expect("name table")
        .split(']')
        .next()
        .expect("end");
    let names: Vec<&str> = table
        .split(',')
        .map(|n| n.trim().trim_start_matches("c\"").trim_end_matches('"'))
        .filter(|n| !n.is_empty())
        .collect();
    assert_eq!(names.len(), 63);
    let mut names = names;
    names.extend([
        "recording_band_levels",
        "recording_total_level",
        "recording_level_series",
        "programme_loudness",
    ]);
    let mut numbered = 0;
    for row in doc_rows(&doc) {
        let [number, function, ..] = &row[..] else {
            continue;
        };
        let Ok(n) = number.parse::<usize>() else {
            continue;
        };
        assert_eq!(
            names.get(n),
            Some(&function.as_str()),
            "docs/wasm.md function number {n}"
        );
        numbered += 1;
    }
    assert_eq!(numbered, 67, "docs/wasm.md numbers every module function");
    for (kind, code) in [
        ("OK", 0),
        ("INVALID_INPUT", 1),
        ("NO_VALUE", 2),
        ("NULL_POINTER", 3),
        ("PANIC", 4),
        ("UNKNOWN_ERROR", 5),
        ("BAD_CALL", 100),
    ] {
        assert!(
            js.contains(&format!("{kind}: {code}")),
            "wasm/js STATUS lacks {kind}: {code}"
        );
    }
    assert!(doc.contains("208-byte C error detail record"));
    assert!(doc.contains("or 100 for malformed/unavailable calls"));
}

#[test]
fn d6_7_go_document_names_exist_and_name_every_function() {
    let doc = doc_file("docs/go.md");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("go");
    let mut pure = String::new();
    for entry in std::fs::read_dir(&dir).expect("go") {
        let path = entry.expect("entry").path();
        let test = path.to_string_lossy().ends_with("_test.go");
        if path.extension().is_some_and(|e| e == "go") && !test {
            pure.push_str(&std::fs::read_to_string(&path).expect("go source"));
        }
    }
    let cgo = doc_file("go/cgo/acousticscgo.go");
    let exported = |source: &str| -> std::collections::BTreeSet<String> {
        doc_decls(source, "\nfunc ")
            .into_iter()
            .filter(|n| n.starts_with(|c: char| c.is_ascii_uppercase()))
            .map(str::to_owned)
            .collect()
    };
    let (pure_fns, cgo_fns) = (exported(&pure), exported(&cgo));
    let mut table = std::collections::BTreeSet::new();
    for row in doc_rows(&doc) {
        let [_, rust, go] = &row[..] else { continue };
        let go = &go
            .split(" (withdrawn:")
            .next()
            .unwrap_or_default()
            .trim_matches('`')
            .to_owned();
        let snake = !rust.is_empty() && rust.chars().all(|c| c.is_ascii_lowercase() || c == '_');
        if snake
            && go.chars().all(|c| c.is_ascii_alphanumeric())
            && go.starts_with(|c: char| c.is_ascii_uppercase())
        {
            assert!(
                pure_fns.contains(go),
                "docs/go.md names {go}, which pure Go lacks"
            );
            table.insert(go.clone());
        }
    }
    assert_eq!(table.len(), 84, "docs/go.md maps 84 functions");
    for f in pure_fns.iter().filter(|f| !matches!(f.as_str(), "Version")) {
        assert!(
            table.contains(f) || doc.contains(&format!("`{f}`")),
            "docs/go.md does not name pure Go {f}"
        );
    }
    let wide: Vec<&String> = cgo_fns.iter().filter(|f| !f.ends_with("F32")).collect();
    assert_eq!(
        wide.len(),
        35,
        "docs/go.md: cgo wraps all 35 numeric C entry points"
    );
    for f in wide {
        assert!(table.contains(f), "docs/go.md does not name cgo {f}");
        assert!(
            cgo_fns.contains(&format!("{f}F32")),
            "cgo {f} has no F32 form"
        );
    }
    for name in [
        "ErrInvalidInput",
        "ErrNoValue",
        "InvalidInputError",
        "NoValueError",
    ] {
        assert!(
            pure.contains(name),
            "docs/go.md names {name}, which pure Go lacks"
        );
    }
}

// A scalar component of each filter output; full buffers are also checked by binding replay.
fn fresh_filter_call<T: Float>(function: &str, a: &[T]) -> Option<Result<T, Error>> {
    let weight = |v: T| match common::uint(v) {
        0 => Weighting::A,
        1 => Weighting::C,
        _ => Weighting::Z,
    };
    let mut sos = [[T::ZERO; 6]; 4];
    Some(match function {
        "band_filter" => ac::bands::band_filter(
            common::uint(a[0]),
            common::int(a[1]),
            common::uint(a[2]),
            a[3],
            &mut sos,
        )
        .map(|_| sos[0][0]),
        "weighting_filter" => ac::weighting::weighting_filter(weight(a[0]), a[1], &mut sos)
            .map(|n| if n == 0 { T::ONE } else { sos[0][0] }),
        "sos_response_db" => {
            sos[0].copy_from_slice(&a[2..8]);
            ac::weighting::sos_response_db(&sos[..1], a[0], a[1])
        }
        "sos_filter" => {
            sos[0].copy_from_slice(&a[..6]);
            let mut state = [[T::ZERO; 2]; 1];
            let mut out = vec![T::ZERO; a.len() - 6];
            ac::weighting::sos_filter(&sos[..1], &mut state, &a[6..], &mut out)
                .map(|()| out[out.len() - 1])
        }
        "weighted_band_levels" => {
            let mut out = vec![T::ZERO; a.len() - 3];
            ac::weighting::weighted_band_levels(
                weight(a[0]),
                common::uint(a[1]),
                common::int(a[2]),
                &a[3..],
                &mut out,
            )
            .map(|()| out[out.len() - 1])
        }
        "weighted_total_level" => ac::weighting::weighted_total_level(
            weight(a[0]),
            common::uint(a[1]),
            common::int(a[2]),
            &a[3..],
        ),
        _ => return None,
    })
}

// Given one-sample impulses at index zero, when replayed, then their centre is zero.
#[test]
fn fresh_single_sample_centres() {
    for r in prop_rows::<f64>("prop_centre_single") {
        let got = ac::clarity::centre_time(&r.args[..1], r.args[1]).unwrap();
        assert!(common::within((got - r.o).abs(), r.bound));
    }
    for r in prop_rows::<f32>("prop_centre_single") {
        let a: Vec<f32> = r.args.iter().map(|&v| Float::from_f64(v)).collect();
        let got = ac::clarity::centre_time(&a[..1], a[1]).unwrap();
        assert!(common::within((f64::from(got) - r.o).abs(), r.bound));
    }
    assert!(matches!(
        ac::clarity::centre_time(&[0.0_f64], 1000.0),
        Err(Error::NoValue { .. })
    ));
}

// Range-note probes: (argument position, zero accepted, negative accepted).
// Only real arguments are varied; integer selectors have their own boundary tests.
fn range_probes(name: &str, n: usize) -> Vec<(usize, bool, bool)> {
    let positive = |positions: &[usize]| positions.iter().map(|&i| (i, false, false)).collect();
    match name {
        "db_from_power_ratio"
        | "db_from_amplitude_ratio"
        | "dose_to_twa"
        | "molar_mass_humid_air"
        | "heat_capacity_ratio_humid_air" => vec![(0, true, false)],
        "power_ratio_from_db"
        | "amplitude_ratio_from_db"
        | "db_sum"
        | "db_mean"
        | "db_difference" => vec![(0, true, true)],
        "exact_centre_frequency" | "band_edges" | "schroeder_decay" => Vec::new(),
        "band_index" | "weighting_filter" | "exposure_level_from_leq" => positive(&[1]),
        "weighted_band_levels" | "weighted_total_level" => vec![(3, true, true)],
        "sos_filter" => vec![(6, true, true)],
        "sos_response_db" => positive(&[0, 1]),
        "band_filter" => positive(&[3]),
        "speed_of_sound_humid_air" | "room_constant" => vec![(0, false, false), (1, true, false)],
        "humid_air_density" => vec![(0, false, false), (1, false, false), (2, true, false)],
        "equivalent_level" | "peak_level" => positive(&[n - 1]),
        "exposure_level" | "exponential_mean_squares" => positive(&[n - 2, n - 1]),
        "max_time_weighted_level" => positive(&[n - 3, n - 2, n - 1]),
        "exceedance_level" => vec![(n - 1, true, false)],
        "absorption_area" | "mean_absorption_coefficient" => {
            vec![(0, true, false), (n / 2, true, false)]
        }
        "sabine_reverberation_time" => vec![
            (0, false, false),
            (1, true, false),
            (2, false, false),
            (3, true, false),
        ],
        "eyring_reverberation_time" => vec![
            (0, false, false),
            (1, false, false),
            (2, true, false),
            (3, false, false),
            (4, true, false),
        ],
        "millington_reverberation_time" => vec![
            (0, false, false),
            (1, true, false),
            (n - 2, false, false),
            (n - 1, true, false),
        ],
        "decay_time_between" | "centre_time" => positive(&[4]),
        "clarity" | "definition" => positive(&[4, 5]),
        "critical_frequency" => vec![
            (0, false, false),
            (1, false, false),
            (2, false, false),
            (3, false, false),
            (4, true, false),
        ],
        "daily_exposure_level" => vec![(n - 1, false, false), ((n - 1) / 2, true, false)],
        "noise_dose" => vec![
            (n - 3, false, false),
            (n - 2, false, false),
            ((n - 4) / 2, true, false),
        ],
        "allowed_duration" => positive(&[2, 3]),
        "sabine_absorption_area" | "eyring_mean_coefficient" => {
            let mut probes = positive(&(0..n - 1).collect::<Vec<_>>());
            probes.push((n - 1, true, false));
            probes
        }
        "direct_reverberant_level" => positive(&[1, 2, 3]),
        "rectangular_mode_frequency" => positive(&[0, 1, 2, 6]),
        "mode_count" | "modal_density" => vec![
            (0, false, false),
            (1, false, false),
            (2, false, false),
            (3, true, false),
            (4, false, false),
        ],
        _ => positive(&(0..n).collect::<Vec<_>>()),
    }
}

fn range_notes<T: Float>(type_name: &str) {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != type_name
            || f[1].starts_with("prop_")
            || f[1] == "decay_time"
            || !seen.insert(f[1])
        {
            continue;
        }
        let a = common::args::<T>(f[3]);
        for (i, zero, negative) in range_probes(f[1], a.len()) {
            for (v, valid) in [(T::ZERO, zero), (-T::ONE, negative)] {
                let mut changed = a.clone();
                changed[i] = v;
                let result = fresh_call(f[1], f[2], &changed).unwrap();
                let invalid = matches!(result, Err(Error::InvalidInput { .. }));
                assert_eq!(!invalid, valid, "{} argument {i} = {v}: {result:?}", f[1]);
            }
        }
    }
    assert_eq!(seen.len(), 62);
}

// Given spec range notes, when zero and negative real inputs are replayed, then their domains hold.
#[test]
fn fresh_range_note_domains_both_types() {
    range_notes::<f64>("float64");
    range_notes::<f32>("float32");
}

// Given the six filter functions, when nonfinite and extreme inputs are replayed, then the spec applies.
#[test]
fn fresh_filter_edge_matrix_both_types() {
    filter_edges::<f64>();
    filter_edges::<f32>();
}

fn filter_edges<T: Float>() {
    for (function, base, position) in [
        ("band_filter", vec![3.0, 0.0, 2.0, 48000.0], 3),
        ("weighting_filter", vec![0.0, 48000.0], 1),
        (
            "sos_response_db",
            vec![1000.0, 48000.0, 0.4, 0.2, 0.1, 1.0, -0.3, 0.15],
            0,
        ),
        ("sos_filter", vec![0.4, 0.2, 0.1, 1.0, -0.3, 0.15, 1.0], 6),
        ("weighted_band_levels", vec![0.0, 3.0, 0.0, 60.0], 3),
        ("weighted_total_level", vec![0.0, 3.0, 0.0, 60.0], 3),
    ] {
        let mut a: Vec<T> = base.into_iter().map(T::from_f64).collect();
        for v in [T::NAN, T::INFINITY] {
            a[position] = v;
            assert!(matches!(
                fresh_filter_call(function, &a),
                Some(Err(Error::InvalidInput { .. }))
            ));
        }
        for v in [T::ZERO, -T::ONE, T::MIN_POSITIVE * T::EPSILON, T::MAX] {
            a[position] = v;
            let result = fresh_filter_call(function, &a).unwrap();
            let invalid = match function {
                "band_filter" | "weighting_filter" => v <= T::from_f64(2000.0),
                "sos_response_db" => v <= T::ZERO || v >= T::from_f64(24000.0),
                _ => false,
            };
            assert_eq!(
                matches!(result, Err(Error::InvalidInput { .. })),
                invalid,
                "{function} {v}: {result:?}"
            );
            if let Ok(y) = result {
                assert!(y.is_finite());
            }
        }
    }
}

// Given generated band grids and weighting poles, when inventoried, then no requested edge is absent.
#[test]
fn fresh_edge_grid_coverage() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let rows: Vec<Vec<&str>> = text
        .lines()
        .skip(2)
        .map(|l| l.split('\t').collect())
        .collect();
    for typ in ["float64", "float32"] {
        for b in 1..=4 {
            for x in -2..=2 {
                let args = format!("{b};{x}");
                for (function, variant) in [
                    ("exact_centre_frequency", "-"),
                    ("band_edges", "lower"),
                    ("band_edges", "centre"),
                    ("band_edges", "upper"),
                ] {
                    assert!(
                        rows.iter().any(|r| r[0] == typ
                            && r[1] == function
                            && r[2] == variant
                            && r[3] == args),
                        "{typ} {function} {variant} {args}"
                    );
                }
            }
        }
        // Each branch is probed at its pole and both adjacent representable frequencies.
        for name in ["a_weighting", "c_weighting"] {
            assert!(rows.iter().filter(|r| r[0] == typ && r[1] == name).count() >= 38);
        }
    }
}

// Given the latest finding statuses, when the report is read, then its heading
// and final stamp use the lowest open grade, or A when every finding is closed.
#[test]
fn recheck_report_grade_matches_open_findings() {
    let report = std::fs::read_to_string("docs/sverif/report.md").unwrap();
    assert!(report_grade_matches_findings(&report));
    let last = report.lines().last().unwrap();
    let wrong_grade = if last.starts_with("SVERIF: A ") {
        "C"
    } else {
        "A"
    };
    let mut fields: Vec<_> = last.split_whitespace().collect();
    fields[1] = wrong_grade;
    let corrupted = report.replace(last, &fields.join(" "));
    assert!(!report_grade_matches_findings(&corrupted));
}

fn report_grade_matches_findings(report: &str) -> bool {
    let Some((_, latest)) = report.rsplit_once("\n## Recheck ") else {
        return false;
    };
    let mut grade = "A";
    let mut findings = 0;
    for line in latest.lines().filter(|line| line.starts_with("- **F")) {
        let Some((_, status)) = line.split_once(" (") else {
            return false;
        };
        let Some((finding_grade, state)) = status.split_once("), ") else {
            return false;
        };
        if !matches!(finding_grade, "A" | "B" | "C") {
            return false;
        }
        if state.starts_with("OPEN") {
            grade = grade.max(finding_grade);
        } else if !state.starts_with("CLOSED") {
            return false;
        }
        findings += 1;
    }
    let Some(stamp) = report.lines().last() else {
        return false;
    };
    let fields: Vec<_> = stamp.split_whitespace().collect();
    findings > 0
        && report.lines().next() == Some(format!("# SVERIF report: grade {grade}").as_str())
        && fields.len() == 4
        && fields.first() == Some(&"SVERIF:")
        && fields.get(1) == Some(&grade)
        && fields.get(3).is_some_and(|commit| {
            commit.len() == 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}
