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

fn nonfinite_inputs<T: Float>() {
    macro_rules! check {
        ($name:ident, [$($value:expr),+], [$($field:literal),+], $call:expr) => {
            check_inputs(stringify!($name), [$(T::from_f64($value)),+], [$($field),+], $call);
        };
    }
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
        [1.0, 1200.0, -5.0, -35.0],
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
    nonfinite_inputs::<f64>();
}

#[test]
fn d3_nonfinite_arguments_and_order_f32() {
    nonfinite_inputs::<f32>();
}
