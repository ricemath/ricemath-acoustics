//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_acoustics::air::speed_of_sound_air_u;
use ricemath_acoustics::batch::{air_density_batch, speed_of_sound_air_batch};
use ricemath_acoustics::levels::{allowed_duration, dose_to_twa, peak_level};
use ricemath_acoustics::loudness::loudness_from_power;
use ricemath_acoustics::recording::calibration_factor;
use ricemath_acoustics::room::{
    eyring_mean_coefficient, mean_free_path, sabine_absorption_area, sabine_reverberation_time,
};
use ricemath_acoustics::uncertain::Measured;
use ricemath_acoustics::weighting::weighting_filter;
use ricemath_acoustics::whole_task::level_sum_and_distance;
use ricemath_acoustics::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// An exponential decay of 32 samples with the given ratio between samples.
fn decay_of(ratio: f64) -> [f64; 32] {
    let mut x = [1.0; 32];
    for k in 1..32 {
        x[k] = x[k - 1] * ratio;
    }
    x
}

#[test]
fn db_power_ratio_and_level_are_inverse_functions() {
    law(13, [(10.0, 100.0)], |[level]| {
        let ratio = power_ratio_from_db(level).unwrap();
        close("level", db_from_power_ratio(ratio).unwrap(), level, 1e-12);
        let amplitude = amplitude_ratio_from_db(level).unwrap();
        close(
            "level",
            db_from_amplitude_ratio(amplitude).unwrap(),
            level,
            1e-12,
        );
    });
}

#[test]
fn db_amplitude_level_is_twice_the_power_level_of_the_same_ratio() {
    law(17, [(1.5, 100.0)], |[r]| {
        let amplitude = db_from_amplitude_ratio(r).unwrap();
        close(
            "20 log",
            amplitude,
            2.0 * db_from_power_ratio(r).unwrap(),
            1e-12,
        );
    });
}

#[test]
fn db_sum_of_equal_levels_adds_ten_log_of_the_count() {
    law(19, [(30.0, 100.0)], |[level]| {
        let sum = db_sum(&[level; 4]).unwrap();
        close("sum", sum, level + 10.0 * 4.0_f64.log10(), 1e-12);
        close("mean", db_mean(&[level; 4]).unwrap(), level, 1e-12);
    });
}

#[test]
fn air_wavelength_and_impedance_laws() {
    law(
        23,
        [(253.0, 313.0), (90_000.0, 105_000.0), (20.0, 20_000.0)],
        |[t, p, f]| {
            let c = speed_of_sound_air(t).unwrap();
            close("wavelength", wavelength(c, f).unwrap() * f, c, 1e-12);
            let z = characteristic_impedance_air(t, p).unwrap();
            close("impedance", z, air_density(t, p).unwrap() * c, 1e-9);
            assert!(speed_of_sound_air(t + 1.0).unwrap() > c, "order in t = {t}");
        },
    );
}

#[test]
fn band_edges_surround_the_centre_and_the_index_is_found_again() {
    law(29, [(-20.0, 20.0)], |[x]| {
        let index = (-20..20_i32)
            .take_while(|k| f64::from(*k) <= x)
            .last()
            .unwrap_or(-20);
        for fraction in [1_u32, 3] {
            let band = band_edges::<f64>(fraction, index).unwrap();
            let centre = exact_centre_frequency::<f64>(fraction, index).unwrap();
            close("centre", (band.lower * band.upper).sqrt(), centre, 1e-12);
            assert!(band.lower < centre && centre < band.upper);
            assert_eq!(band_index(fraction, centre).unwrap(), index);
        }
    });
}

#[test]
fn clarity_is_the_log_ratio_of_definition_and_ignores_the_scale() {
    law(
        31,
        [(0.1, 1.0), (0.1, 1.0), (0.1, 1.0), (1.0, 50.0)],
        |[a, b, c, k]| {
            let h = [1.0, a, b, c, 0.5 * a, 0.5 * b, 0.25 * c, 0.1];
            let scaled = h.map(|v| v * k);
            let d = definition(&h, 100.0, 0.04).unwrap();
            let ratio = 10.0 * (d / (1.0 - d)).log10();
            close("clarity", clarity(&h, 100.0, 0.04).unwrap(), ratio, 1e-9);
            close(
                "scaled",
                clarity(&scaled, 100.0, 0.04).unwrap(),
                clarity(&h, 100.0, 0.04).unwrap(),
                1e-9,
            );
            close(
                "centre",
                centre_time(&scaled, 100.0).unwrap(),
                centre_time(&h, 100.0).unwrap(),
                1e-9,
            );
        },
    );
}

#[test]
fn decay_time_halves_when_the_sample_rate_doubles() {
    law(37, [(0.7, 0.9), (50.0, 500.0)], |[ratio, rate]| {
        let h = decay_of(ratio);
        let mut scratch = [0.0; 32];
        let slow = decay_time_between(&h, rate, -5.0, -25.0, &mut scratch).unwrap();
        let fast = decay_time_between(&h, 2.0 * rate, -5.0, -25.0, &mut scratch).unwrap();
        close("time", fast, slow / 2.0, 1e-9);
        let mut curve = [0.0; 32];
        schroeder_decay(&h, &mut curve).unwrap();
        assert!(
            curve.windows(2).all(|w| w[1] <= w[0]),
            "curve rises, ratio {ratio}"
        );
    });
}

#[test]
fn levels_follow_the_scale_law_and_the_duration_law() {
    law(
        41,
        [
            (0.1, 1.0),
            (0.1, 1.0),
            (1.0, 10.0),
            (50.0, 90.0),
            (1.0, 3600.0),
        ],
        |[a, b, k, leq, d]| {
            let reference = 20.0e-6;
            let level = equivalent_level(&[a, b], reference).unwrap();
            let scaled = equivalent_level(&[a * k, b * k], reference).unwrap();
            close("scale", scaled, level + 20.0 * k.log10(), 1e-12);
            close(
                "peak",
                peak_level(&[a * k], reference).unwrap(),
                peak_level(&[a], reference).unwrap() + 20.0 * k.log10(),
                1e-12,
            );
            close(
                "exposure",
                exposure_level_from_leq(leq, d).unwrap(),
                leq + 10.0 * d.log10(),
                1e-12,
            );
            close(
                "duration",
                allowed_duration(leq, leq, d, 3.0).unwrap(),
                d,
                1e-12,
            );
            close("twa", dose_to_twa(100.0, leq, 3.0).unwrap(), leq, 1e-12);
        },
    );
}

#[test]
fn loudness_rises_by_the_level_step_of_the_power_step() {
    law(43, [(1.0e-4, 1.0e-2), (1.0, 20.0)], |[power, step]| {
        let up = power * 10.0_f64.powf(step / 10.0);
        let rise = loudness_from_power(up).unwrap() - loudness_from_power(power).unwrap();
        close("step", rise, step, 1e-9);
    });
}

#[test]
fn mass_law_gains_six_decibel_when_the_mass_doubles() {
    law(47, [(100.0, 200.0), (1000.0, 5000.0)], |[mass, f]| {
        let one = mass_law_normal(mass, f, 413.0).unwrap();
        let two = mass_law_normal(2.0 * mass, f, 413.0).unwrap();
        close("six decibel", two - one, 20.0 * 2.0_f64.log10(), 1e-4);
        assert!(mass_law_diffuse(mass, f, 413.0, 1.3).unwrap() < one + 1e-9);
    });
}

#[test]
fn recording_calibration_is_linear_in_the_known_level() {
    law(
        53,
        [(0.1, 1.0), (0.1, 1.0), (0.5, 5.0), (1.0, 9.0)],
        |[a, b, known, k]| {
            let samples = [a, -b, b, -a];
            let one = calibration_factor(&samples, known).unwrap();
            close(
                "linear",
                calibration_factor(&samples, known * k).unwrap(),
                one * k,
                1e-12,
            );
        },
    );
}

#[test]
fn room_time_and_absorption_are_inverse_functions() {
    law(
        59,
        [(50.0, 500.0), (0.05, 0.5), (330.0, 350.0)],
        |[volume, alpha, c]| {
            let surface = 6.0 * volume.powf(2.0 / 3.0);
            let time = sabine_reverberation_time(volume, alpha * surface, c, 0.0).unwrap();
            close(
                "sabine",
                sabine_absorption_area(volume, time, c, 0.0).unwrap(),
                alpha * surface,
                1e-9,
            );
            let time = eyring_reverberation_time(volume, surface, alpha, c, 0.0).unwrap();
            close(
                "eyring",
                eyring_mean_coefficient(volume, surface, time, c, 0.0).unwrap(),
                alpha,
                1e-9,
            );
            close(
                "path",
                mean_free_path(volume, surface).unwrap(),
                4.0 * volume / surface,
                1e-12,
            );
        },
    );
}

#[test]
fn weighting_z_is_flat_and_a_equals_its_own_function() {
    law(61, [(20.0, 20_000.0)], |[f]| {
        assert_eq!(
            frequency_weighting(Weighting::Z, f).unwrap().to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            frequency_weighting(Weighting::A, f).unwrap().to_bits(),
            a_weighting(f).unwrap().to_bits()
        );
        if f < 200.0 {
            assert!(
                a_weighting(f).unwrap() < c_weighting(f).unwrap(),
                "order at {f}"
            );
        }
        let mut sos = [[0.0; 6]; 4];
        assert!(weighting_filter(Weighting::A, 48_000.0, &mut sos).is_ok());
    });
}

#[test]
fn level_at_a_distance_falls_by_twenty_log_of_the_distance_ratio() {
    law(
        67,
        [(50.0, 90.0), (50.0, 90.0), (1.0, 5.0), (1.0, 50.0)],
        |[a, b, reference, ratio]| {
            let r = level_sum_and_distance(&[a, b], reference, reference * ratio).unwrap();
            close("sum", r.level_sum, db_sum(&[a, b]).unwrap(), 1e-12);
            close("fall", r.attenuation, 20.0 * ratio.log10(), 1e-9);
        },
    );
}

#[test]
fn batch_results_equal_the_plain_calls_bit_for_bit() {
    law(71, [(253.0, 313.0), (90_000.0, 105_000.0)], |[t, p]| {
        let mut out = [Ok(0.0); 1];
        speed_of_sound_air_batch(&[t], &mut out).unwrap();
        assert_eq!(
            out[0].unwrap().to_bits(),
            speed_of_sound_air(t).unwrap().to_bits()
        );
        air_density_batch(&[t], &[p], &mut out).unwrap();
        assert_eq!(
            out[0].unwrap().to_bits(),
            air_density(t, p).unwrap().to_bits()
        );
    });
}

#[test]
fn uncertain_result_keeps_the_value_and_the_spread_grows_with_the_input_spread() {
    law(73, [(263.0, 308.0), (0.1, 1.0)], |[t, sigma]| {
        let none = speed_of_sound_air_u(Measured::new(t, 0.0).unwrap()).unwrap();
        close("value", none.value, speed_of_sound_air(t).unwrap(), 1e-12);
        let small = speed_of_sound_air_u(Measured::new(t, sigma).unwrap()).unwrap();
        let large = speed_of_sound_air_u(Measured::new(t, 2.0 * sigma).unwrap()).unwrap();
        assert!(
            small.std_dev > 0.0 && large.std_dev > small.std_dev,
            "spread at {t}"
        );
    });
}
