//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_acoustics::loudness::Layout;
use ricemath_acoustics::recording::Setup;
use ricemath_acoustics::*;
use ricemath_acoustics::{
    air::*, bands::band_filter, levels::*, loudness::*, recording::*, room::*, weighting::*,
    whole_task::*,
};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers: zero, minus one and the smallest and largest values of the types.
const WHOLE: [i64; 6] = [0, -1, 1, i32::MIN as i64, i32::MAX as i64, u32::MAX as i64];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A float call with whole-number arguments: each whole value in each of them.
fn whole_sweep<R: Debug, E: Debug>(
    name: &str,
    good: [i64; 2],
    call: impl Fn(i64, i64) -> Result<R, E>,
) {
    assert!(
        call(good[0], good[1]).is_ok(),
        "{name}: the good input fails"
    );
    for x in WHOLE {
        for y in WHOLE {
            let result = catch_unwind(AssertUnwindSafe(|| call(x, y)));
            let result = result.unwrap_or_else(|_| panic!("panic in {name}({x}, {y})"));
            if let Ok(value) = result {
                let text = format!("{value:?}");
                assert!(!text.contains("NaN"), "{name}({x}, {y}) gave {text}");
            }
        }
    }
}

fn u(x: i64) -> u32 {
    u32::try_from(x).unwrap_or(u32::MAX)
}
fn i(x: i64) -> i32 {
    i32::try_from(x).unwrap_or(i32::MAX)
}

#[test]
fn air_functions() {
    sweeps! {
        speed_of_sound_air(t = 20.0) => speed_of_sound_air(t);
        air_density(t = 20.0, p = 101_325.0) => air_density(t, p);
        molar_mass_humid_air(x = 0.01) => molar_mass_humid_air(x);
        heat_capacity_ratio_humid_air(x = 0.01) => heat_capacity_ratio_humid_air(x);
        speed_of_sound_humid_air(t = 20.0, x = 0.01) => speed_of_sound_humid_air(t, x);
        humid_air_density(t = 20.0, p = 101_325.0, x = 0.01) => humid_air_density(t, p, x);
        characteristic_impedance_air(t = 20.0, p = 101_325.0) => characteristic_impedance_air(t, p);
        wavelength(s = 343.0, f = 1000.0) => wavelength(s, f);
    }
}

#[test]
fn band_functions() {
    whole_sweep("exact_centre_frequency", [3, 0], |f, n| {
        exact_centre_frequency::<f64>(u(f), i(n))
    });
    whole_sweep("band_edges", [3, 0], |f, n| band_edges::<f64>(u(f), i(n)));
    whole_sweep("highest_band_index", [3, 48_000], |f, s| {
        highest_band_index(u(f), f64::from(i(s)))
    });
    sweeps! {
        band_index(f = 1000.0) => band_index(3, f);
        highest_band_index(s = 48_000.0) => highest_band_index(3, s);
        band_filter(s = 48_000.0) => {
            let mut sos = [[0.0; 6]; 4];
            band_filter(3, 0, 2, s, &mut sos)
        };
    }
    for order in WHOLE {
        let mut sos = [[0.0; 6]; 4];
        run("band_filter", &[f64::from(i(order))], || {
            band_filter(3, 0, u(order), 48_000.0, &mut sos)
        });
    }
}

#[test]
fn clarity_functions() {
    sweeps! {
        clarity(a = 1.0, b = 0.5, c = 0.25, r = 100.0, e = 0.02) =>
            clarity(&[a, b, c, 0.1], r, e);
        definition(a = 1.0, b = 0.5, c = 0.25, r = 100.0, e = 0.02) =>
            definition(&[a, b, c, 0.1], r, e);
        centre_time(a = 1.0, b = 0.5, c = 0.25, r = 100.0) => centre_time(&[a, b, c, 0.1], r);
    }
}

#[test]
fn db_functions() {
    sweeps! {
        db_from_power_ratio(r = 2.0) => db_from_power_ratio(r);
        db_from_amplitude_ratio(r = 2.0) => db_from_amplitude_ratio(r);
        power_ratio_from_db(l = 3.0) => power_ratio_from_db(l);
        amplitude_ratio_from_db(l = 3.0) => amplitude_ratio_from_db(l);
        db_sum(a = 60.0, b = 63.0, c = 57.0) => db_sum(&[a, b, c]);
        db_mean(a = 60.0, b = 63.0, c = 57.0) => db_mean(&[a, b, c]);
        db_difference(t = 70.0, b = 60.0) => db_difference(t, b);
    }
}

/// An exponential decay of 32 samples; the first two come from the arguments.
fn response(a: f64, b: f64) -> [f64; 32] {
    let mut x = [0.0; 32];
    for (k, v) in x.iter_mut().enumerate() {
        *v = 0.8_f64.powi(i32::try_from(k).unwrap());
    }
    x[0] = a;
    x[1] = b;
    x
}

#[test]
fn decay_functions() {
    sweeps! {
        schroeder_decay(a = 1.0, b = 0.5, c = 0.25) => {
            let mut out = [0.0; 4];
            schroeder_decay(&[a, b, c, 0.1], &mut out).map(|()| out)
        };
        decay_time_between(a = 1.0, r = 100.0, s = -5.0, e = -25.0) => {
            let mut scratch = [0.0; 32];
            decay_time_between(&response(a, 0.8), r, s, e, &mut scratch)
        };
    }
}

/// `decay_time` is withdrawn and always gives an error; it must still never panic or give NaN.
#[test]
fn withdrawn_decay_time() {
    for x in SPECIAL {
        for y in SPECIAL {
            let mut scratch = [0.0; 32];
            run("decay_time", &[x, y], || {
                decay_time(&response(x, y), y, DecayRange::T20, &mut scratch)
            });
        }
    }
}

#[test]
fn level_functions() {
    sweeps! {
        equivalent_level(a = 1.0, b = 2.0, r = 20.0e-6) => equivalent_level(&[a, b], r);
        exposure_level(a = 1.0, b = 2.0, s = 100.0, r = 20.0e-6) =>
            exposure_level(&[a, b], s, r);
        exposure_level_from_leq(l = 80.0, d = 3600.0) => exposure_level_from_leq(l, d);
        exceedance_level(a = 60.0, b = 70.0, p = 50.0) => exceedance_level(&mut [a, b], p);
        exponential_mean_squares(a = 1.0, b = 2.0, s = 100.0, t = 0.125) => {
            let mut out = [0.0; 2];
            exponential_mean_squares(&[a, b], s, t, &mut out).map(|()| out)
        };
        max_time_weighted_level(a = 1.0, b = 2.0, s = 100.0, t = 0.125, r = 20.0e-6) =>
            max_time_weighted_level(&[a, b], s, t, r);
        peak_level(a = 1.0, b = -2.0, r = 20.0e-6) => peak_level(&[a, b], r);
        daily_exposure_level(a = 80.0, b = 85.0, d = 3600.0, e = 3600.0, r = 28_800.0) =>
            daily_exposure_level(&[a, b], &[d, e], r);
        noise_dose(a = 80.0, b = 85.0, d = 3600.0, c = 85.0, k = 28_800.0, x = 3.0, h = 80.0) =>
            noise_dose(&[a, b], &[d, 3600.0], c, k, x, h);
        allowed_duration(l = 90.0, c = 85.0, d = 28_800.0, x = 3.0) =>
            allowed_duration(l, c, d, x);
        dose_to_twa(d = 1.0, c = 85.0, x = 3.0) => dose_to_twa(d, c, x);
    }
}

/// A square wave of `n` samples.
fn tone(n: usize) -> Vec<f64> {
    (0..n).map(|k| if k % 8 < 4 { 0.1 } else { -0.1 }).collect()
}

/// Forty segment powers; the first two come from the arguments.
fn powers(a: f64, b: f64) -> [f64; 40] {
    let mut x = [0.01; 40];
    x[0] = a;
    x[1] = b;
    x
}

#[test]
fn loudness_functions() {
    sweeps! {
        k_weighting_design(s = 48_000.0) => k_weighting_design(s);
        segment_length(s = 48_000.0) => segment_length(s);
        loudness_from_power(p = 0.01) => loudness_from_power(p);
        windowed_loudness(a = 0.01, b = 0.02) => {
            let mut out = [0.0; 40];
            windowed_loudness(&powers(a, b), 2, &mut out).map(|n| (n, out))
        };
        momentary_loudness_series(a = 0.01, b = 0.02) => {
            let mut out = [0.0; 40];
            momentary_loudness_series(&powers(a, b), &mut out).map(|n| (n, out))
        };
        short_term_loudness_series(a = 0.01, b = 0.02) => {
            let mut out = [0.0; 40];
            short_term_loudness_series(&powers(a, b), &mut out).map(|n| (n, out))
        };
        integrated_loudness(a = 0.01, b = 0.02) => integrated_loudness(&powers(a, b));
        segment_powers(a = 0.1, w = 1.0, s = 48_000.0) => {
            let mut state = [[[0.0; 2]; 2]; 1];
            let mut out = [0.0; 8];
            let mut channel = tone(24_000);
            channel[0] = a;
            segment_powers(&[&channel], &[w], s, &mut state, &mut out).map(|n| (n, out))
        };
        programme_loudness(a = 0.1, s = 48_000.0) => {
            let mut segments = [0.0; 64];
            let mut channel = tone(24_000);
            channel[0] = a;
            programme_loudness(&[&channel], Layout::Mono, s, &mut segments)
        };
    }
}

#[test]
fn channel_layouts() {
    for layout in [Layout::Mono, Layout::Stereo, Layout::Surround51] {
        for len in 0..8 {
            let mut weights = [0.0_f64; 8];
            run("channel_weights", &[], || {
                channel_weights(layout, &mut weights[..len])
            });
        }
    }
}

#[test]
fn partition_functions() {
    sweeps! {
        mass_law_normal(m = 10.0, f = 1000.0, z = 413.0) => mass_law_normal(m, f, z);
        mass_law_diffuse(m = 10.0, f = 1000.0, z = 413.0, l = 1.3) =>
            mass_law_diffuse(m, f, z, l);
        critical_frequency(c = 343.0, h = 0.01, e = 7.0e10, d = 2500.0, p = 0.25) =>
            critical_frequency(c, h, e, d, p);
    }
}

#[test]
fn recording_functions() {
    let setup = |s: f64, c: f64, r: f64| Setup {
        sample_rate: s,
        calibration: c,
        reference: r,
    };
    let wave = [0.1, -0.1, 0.2, -0.2, 0.1, -0.1, 0.2, -0.2];
    sweeps! {
        calibration_factor(a = 0.1, k = 1.0) => calibration_factor(&[a, -0.1, 0.2], k);
        calibration_level_u(c = 1.0, u = 0.01) => calibration_level_u(c, u);
        band_bank_design(s = 48_000.0) => {
            let mut sos = [[0.0; 6]; 8];
            band_bank_design(3, 0, 2, s, &mut sos)
        };
        band_bank_accumulate(a = 0.1, c = 1.0) => {
            let mut sos = [[0.0; 6]; 2];
            band_bank_design(3, 10, 2, 48_000.0, &mut sos).unwrap();
            let mut state = [[0.0; 2]; 2];
            let mut energy = [0.0; 1];
            band_bank_accumulate(2, &sos, &mut state, &[a, 0.2, -0.1], c, &mut energy)
                .map(|()| energy)
        };
        band_bank_levels(e = 1.0, r = 20.0e-6) => {
            let mut out = [0.0; 2];
            band_bank_levels(&[e, 2.0], 100, r, &mut out).map(|()| out)
        };
        recording_band_levels(a = 0.1, s = 48_000.0, c = 1.0, r = 20.0e-6) => {
            let mut sos = [[0.0; 6]; 4];
            let mut state = [[0.0; 2]; 4];
            let mut out = [0.0; 2];
            let mut samples = wave;
            samples[0] = a;
            recording_band_levels(3, 10, 2, &samples, setup(s, c, r), &mut sos, &mut state, &mut out)
                .map(|()| out)
        };
        weighted_energy_accumulate(a = 0.1, c = 1.0) => {
            let mut sos = [[0.0; 6]; 4];
            let n = weighting_filter(Weighting::A, 48_000.0, &mut sos).unwrap();
            let mut state = [[0.0; 2]; 4];
            let mut energy = 0.0;
            weighted_energy_accumulate(&sos[..n], &mut state[..n], &[a, 0.2], c, &mut energy)
                .map(|()| energy)
        };
        recording_total_level(a = 0.1, s = 48_000.0, c = 1.0, r = 20.0e-6) => {
            let mut sos = [[0.0; 6]; 4];
            let mut state = [[0.0; 2]; 4];
            let mut samples = wave;
            samples[0] = a;
            recording_total_level(Weighting::A, &samples, setup(s, c, r), &mut sos, &mut state)
        };
        recording_level_series(a = 0.1, s = 48_000.0, t = 0.125, r = 20.0e-6) => {
            let mut sos = [[0.0; 6]; 4];
            let mut state = [[0.0; 2]; 4];
            let mut out = [0.0; 8];
            let mut samples = wave;
            samples[0] = a;
            recording_level_series(Weighting::A, &samples, setup(s, 1.0, r), t, &mut sos, &mut state, &mut out)
                .map(|()| out)
        };
    }
}

#[test]
fn room_functions() {
    sweeps! {
        absorption_area(a = 10.0, b = 20.0, c = 0.1, d = 0.2) =>
            absorption_area(&[a, b], &[c, d]);
        mean_absorption_coefficient(a = 10.0, b = 20.0, c = 0.1, d = 0.2) =>
            mean_absorption_coefficient(&[a, b], &[c, d]);
        sabine_reverberation_time(v = 200.0, a = 20.0, s = 343.0, m = 0.0) =>
            sabine_reverberation_time(v, a, s, m);
        eyring_reverberation_time(v = 200.0, a = 220.0, c = 0.2, s = 343.0, m = 0.0) =>
            eyring_reverberation_time(v, a, c, s, m);
        sabine_absorption_area(v = 200.0, t = 0.8, s = 343.0, m = 0.0) =>
            sabine_absorption_area(v, t, s, m);
        eyring_mean_coefficient(v = 200.0, a = 220.0, t = 0.8, s = 343.0, m = 0.0) =>
            eyring_mean_coefficient(v, a, t, s, m);
        millington_reverberation_time(v = 200.0, a = 10.0, b = 20.0, c = 0.1, d = 0.2, s = 343.0, m = 0.0) =>
            millington_reverberation_time(v, &[a, b], &[c, d], s, m);
        room_constant(a = 20.0, c = 0.1) => room_constant(a, c);
        critical_distance(q = 1.0, r = 20.0) => critical_distance(q, r);
        direct_reverberant_level(w = 90.0, q = 1.0, d = 2.0, r = 20.0) =>
            direct_reverberant_level(w, q, d, r);
        schroeder_frequency(t = 0.8, v = 200.0, s = 343.0) => schroeder_frequency(t, v, s);
        rectangular_mode_frequency(a = 5.0, b = 4.0, c = 3.0, s = 343.0) =>
            rectangular_mode_frequency([a, b, c], [1, 0, 1], s);
        mode_count(v = 200.0, a = 220.0, e = 48.0, f = 500.0, s = 343.0) =>
            mode_count(v, a, e, f, s);
        modal_density(v = 200.0, a = 220.0, e = 48.0, f = 500.0, s = 343.0) =>
            modal_density(v, a, e, f, s);
        mean_free_path(v = 200.0, a = 220.0) => mean_free_path(v, a);
        fitzroy_reverberation_time(v = 200.0, a = 40.0, b = 30.0, c = 20.0, x = 0.1, y = 0.2, z = 0.3, s = 343.0) =>
            fitzroy_reverberation_time(v, [a, b, c], [x, y, z], s);
    }
    for order in [0_u32, 1, u32::MAX] {
        run("rectangular_mode_frequency", &[], || {
            rectangular_mode_frequency([5.0, 4.0, 3.0], [order, 0, 1], 343.0)
        });
    }
}

#[test]
fn weighting_functions() {
    sweeps! {
        a_weighting(f = 1000.0) => a_weighting(f);
        c_weighting(f = 1000.0) => c_weighting(f);
        frequency_weighting(f = 1000.0) => frequency_weighting(Weighting::A, f);
        weighting_filter(s = 48_000.0) => {
            let mut sos = [[0.0; 6]; 4];
            weighting_filter(Weighting::A, s, &mut sos)
        };
        sos_response_db(b = 1.0, f = 1000.0, s = 48_000.0) =>
            sos_response_db(&[[b, 0.0, 0.0, 1.0, 0.0, 0.0]], f, s);
        sos_filter(b = 1.0, x = 0.5) => {
            let mut state = [[0.0; 2]; 1];
            let mut out = [0.0; 2];
            sos_filter(&[[b, 0.0, 0.0, 1.0, 0.0, 0.0]], &mut state, &[x, 0.25], &mut out)
                .map(|()| out)
        };
        weighted_band_levels(a = 60.0, b = 61.0) => {
            let mut out = [0.0; 3];
            weighted_band_levels(Weighting::A, 3, 10, &[a, b, 62.0], &mut out).map(|()| out)
        };
        weighted_total_level(a = 60.0, b = 61.0) =>
            weighted_total_level(Weighting::A, 3, 10, &[a, b, 62.0]);
    }
}

#[test]
fn whole_task_functions() {
    sweeps! {
        level_sum_and_distance(a = 60.0, b = 63.0, r = 1.0, d = 2.0) =>
            level_sum_and_distance(&[a, b], r, d);
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let nothing: [f64; 0] = [];
    run("db_sum", &[], || db_sum(&nothing));
    run("db_mean", &[], || db_mean(&nothing));
    run("equivalent_level", &[], || equivalent_level(&nothing, 1.0));
    run("exposure_level", &[], || exposure_level(&nothing, 1.0, 1.0));
    run("peak_level", &[], || peak_level(&nothing, 1.0));
    run("exceedance_level", &[], || exceedance_level(&mut [], 50.0));
    run("clarity", &[], || clarity(&nothing, 100.0, 0.02));
    run("definition", &[], || definition(&nothing, 100.0, 0.02));
    run("centre_time", &[], || centre_time(&nothing, 100.0));
    run("schroeder_decay", &[], || {
        schroeder_decay(&nothing, &mut [])
    });
    run("schroeder_decay", &[1.0], || {
        schroeder_decay(&[1.0, 2.0], &mut [0.0])
    });
    run("decay_time", &[], || {
        decay_time(&nothing, 100.0, DecayRange::T20, &mut [])
    });
    run("decay_time_between", &[], || {
        decay_time_between(&nothing, 100.0, -5.0, -25.0, &mut [])
    });
}

#[test]
fn empty_lists_and_wrong_lengths_of_rooms_and_loudness() {
    let nothing: [f64; 0] = [];
    run("absorption_area", &[], || {
        absorption_area(&nothing, &nothing)
    });
    run("absorption_area", &[1.0], || {
        absorption_area(&[1.0], &[0.1, 0.2])
    });
    run("mean_absorption_coefficient", &[1.0], || {
        mean_absorption_coefficient(&[1.0, 2.0], &[0.1])
    });
    run("millington_reverberation_time", &[1.0], || {
        millington_reverberation_time(200.0, &[1.0, 2.0], &[0.1], 343.0, 0.0)
    });
    run("daily_exposure_level", &[1.0], || {
        daily_exposure_level(&[80.0, 85.0], &[3600.0], 28_800.0)
    });
    run("noise_dose", &[1.0], || {
        noise_dose(&[80.0, 85.0], &[3600.0], 85.0, 28_800.0, 3.0, 80.0)
    });
    run("exponential_mean_squares", &[], || {
        exponential_mean_squares(&nothing, 100.0, 0.125, &mut [])
    });
    run("exponential_mean_squares", &[1.0], || {
        exponential_mean_squares(&[1.0, 2.0], 100.0, 0.125, &mut [0.0])
    });
    run("max_time_weighted_level", &[], || {
        max_time_weighted_level(&nothing, 100.0, 0.125, 1.0)
    });
    run("level_sum_and_distance", &[], || {
        level_sum_and_distance(&nothing, 1.0, 2.0)
    });
}

#[test]
fn empty_lists_and_wrong_lengths_of_filters_and_loudness() {
    let nothing: [f64; 0] = [];
    run("integrated_loudness", &[], || integrated_loudness(&nothing));
    run("windowed_loudness", &[], || {
        windowed_loudness(&nothing, 0, &mut [])
    });
    run("momentary_loudness_series", &[], || {
        momentary_loudness_series(&nothing, &mut [])
    });
    run("short_term_loudness_series", &[], || {
        short_term_loudness_series(&nothing, &mut [])
    });
    run("channel_weights", &[], || {
        channel_weights(Layout::Surround51, &mut [0.0; 2])
    });
    run("segment_powers", &[], || {
        segment_powers(&[], &[], 48_000.0, &mut [], &mut [])
    });
    run("programme_loudness", &[], || {
        programme_loudness(&[], Layout::Mono, 48_000.0, &mut [])
    });
    run("calibration_factor", &[], || {
        calibration_factor(&nothing, 1.0)
    });
    run("band_bank_levels", &[], || {
        band_bank_levels(&nothing, 0, 1.0, &mut [])
    });
    run("sos_filter", &[], || {
        sos_filter(&[], &mut [], &nothing, &mut [])
    });
    run("sos_filter", &[1.0], || {
        sos_filter(
            &[[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]],
            &mut [[0.0; 2]],
            &[1.0, 2.0],
            &mut [0.0],
        )
    });
    run("sos_response_db", &[], || {
        sos_response_db(&[], 1000.0, 48_000.0)
    });
    run("weighted_band_levels", &[], || {
        weighted_band_levels(Weighting::A, 3, 10, &nothing, &mut [])
    });
    run("weighted_total_level", &[], || {
        weighted_total_level(Weighting::A, 3, 10, &nothing)
    });
    run("weighting_filter", &[], || {
        weighting_filter(Weighting::A, 48_000.0, &mut [])
    });
    run("band_filter", &[], || {
        band_filter(3, 0, 2, 48_000.0, &mut [])
    });
    run("band_bank_design", &[], || {
        band_bank_design(3, 0, 2, 48_000.0, &mut [])
    });
    run("recording_total_level", &[], || {
        recording_total_level(
            Weighting::A,
            &nothing,
            Setup {
                sample_rate: 48_000.0,
                calibration: 1.0,
                reference: 20.0e-6,
            },
            &mut [],
            &mut [],
        )
    });
}

// not here: batch_kernel: a helper of the batch module, not a function of numbers
// not here: force_scalar_for_current_thread: switches a kernel, takes no number
// not here: channels: a method of Layout, gives a count
// not here: new: a constructor of LoudnessMeter, a method with state
// not here: process: a method of LoudnessMeter, a method with state
// not here: momentary: a method of LoudnessMeter, a method with state
// not here: short_term: a method of LoudnessMeter, a method with state
// not here: integrated: a method of LoudnessMeter, a method with state
// not here: levels_db: a method of DecayRange, gives a table
// not here: error_kind: a C function of an error code, gives a code
// not here: error_kind_name: a C function of an error code, gives a text
// not here: note_text: a C function that gives a text
// not here: version: a C function that gives a text
