//! Numeric checks of the formulas and derivations named in `docs/methods/`: the expected value is
//! calculated here from the printed formula, with no call of the code under test.

use ricemath_acoustics::air::{air_density, characteristic_impedance_air, speed_of_sound_air};
use ricemath_acoustics::levels::{
    allowed_duration, daily_exposure_level, dose_to_twa, exceedance_level,
    exponential_mean_squares, max_time_weighted_level, noise_dose,
};
use ricemath_acoustics::room::{
    critical_distance, direct_reverberant_level, eyring_reverberation_time, mean_free_path,
    millington_reverberation_time, mode_count, sabine_reverberation_time, schroeder_frequency,
};

const R: f64 = 8.314_462_618;
const M: f64 = 0.028_964_5;
const GAMMA: f64 = 1.4;

fn near(got: f64, want: f64, rel: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs(),
        "got {got}, want {want}"
    );
}

/// Given T and p, when the air functions run, then they equal the ideal gas and adiabatic formulas.
#[test]
fn air_formulas_follow_the_derivation() {
    let (t, p) = (293.15_f64, 101_325.0_f64);
    let rho = p * M / (R * t);
    let c = (GAMMA * R * t / M).sqrt();
    near(air_density(t, p).unwrap(), rho, 1e-12);
    near(speed_of_sound_air(t).unwrap(), c, 1e-12);
    near(characteristic_impedance_air(t, p).unwrap(), rho * c, 1e-12);
    near(
        characteristic_impedance_air(t, p).unwrap(),
        p * (GAMMA * M / (R * t)).sqrt(),
        1e-12,
    );
}

/// Given an adiabat p(rho), when dp/drho is taken by central differences, then it equals c^2.
#[test]
fn speed_of_sound_is_the_adiabatic_derivative() {
    let (t, p0) = (300.0_f64, 100_000.0_f64);
    let rho0 = air_density(t, p0).unwrap();
    let h = rho0 * 1e-5;
    let p_of = |rho: f64| p0 * (rho / rho0).powf(GAMMA);
    let slope = (p_of(rho0 + h) - p_of(rho0 - h)) / (2.0 * h);
    let c = speed_of_sound_air(t).unwrap();
    near(slope, c * c, 1e-8);
}

/// Given the exchange rate rule, when level, dose and average level are calculated, then they agree.
#[test]
fn exposure_rule_follows_the_definition() {
    let (lc, tc, q) = (85.0_f64, 8.0_f64, 3.0_f64);
    near(allowed_duration(88.0, lc, tc, q).unwrap(), tc / 2.0, 1e-12);
    near(allowed_duration(82.0, lc, tc, q).unwrap(), tc * 2.0, 1e-12);
    let levels = [88.0_f64, 85.0];
    let times = [2.0_f64, 4.0];
    let dose = 100.0 * (2.0 / 4.0 + 4.0 / 8.0);
    near(
        noise_dose(&levels, &times, lc, tc, q, 80.0).unwrap(),
        dose,
        1e-12,
    );
    // a constant level for the criterion time that gives the dose of 200 percent is lc + q
    near(dose_to_twa(200.0, lc, q).unwrap(), lc + q, 1e-12);
    // the level that gives the same dose in the criterion time
    let twa = dose_to_twa(dose, lc, q).unwrap();
    near(
        100.0 * tc / allowed_duration(twa, lc, tc, q).unwrap(),
        dose,
        1e-12,
    );
    let sum = 2.0 * 10f64.powf(8.8) + 4.0 * 10f64.powf(8.5);
    near(
        daily_exposure_level(&levels, &times, 8.0).unwrap(),
        10.0 * (sum / 8.0).log10(),
        1e-12,
    );
}

/// Given a held pressure, when the time weighting runs, then it follows y = P (1 - exp(-t / tau)).
#[test]
fn exponential_weighting_is_the_exact_step() {
    let (fs, tau, p) = (1000.0_f64, 0.125_f64, 2.0_f64);
    let samples = [p; 200];
    let mut out = [0.0_f64; 200];
    exponential_mean_squares(&samples, fs, tau, &mut out).unwrap();
    for (n, count) in [(0usize, 1.0_f64), (9, 10.0), (99, 100.0), (199, 200.0)] {
        let t = count / fs;
        near(out[n], p * p * (1.0 - (-t / tau).exp()), 1e-10);
    }
    let l = max_time_weighted_level(&samples, fs, tau, 2e-5).unwrap();
    near(l, 10.0 * (out[199] / (2e-5 * 2e-5)).log10(), 1e-10);
}

/// Given ten levels, when Ln is asked, then the nearest rank of the sorted levels is returned.
#[test]
fn exceedance_level_is_the_nearest_rank() {
    let mut a = [
        50.0_f64, 60.0, 70.0, 80.0, 90.0, 55.0, 65.0, 75.0, 85.0, 95.0,
    ];
    // 10 samples, 10 percent: rank 1 (the largest); 11 percent: rank 2; 100 percent: the smallest
    assert_eq!(
        exceedance_level(&mut a, 10.0).unwrap().to_bits(),
        95.0_f64.to_bits()
    );
    assert_eq!(
        exceedance_level(&mut a, 11.0).unwrap().to_bits(),
        90.0_f64.to_bits()
    );
    assert_eq!(
        exceedance_level(&mut a, 100.0).unwrap().to_bits(),
        50.0_f64.to_bits()
    );
    assert_eq!(
        exceedance_level(&mut a, 0.0).unwrap().to_bits(),
        95.0_f64.to_bits()
    );
}

/// Given a room, when the reverberation times run, then they equal the decay formulas with K = 24 ln 10.
#[test]
fn reverberation_formulas_follow_the_derivation() {
    let (v, s, c, m) = (200.0_f64, 220.0_f64, 343.0_f64, 0.001_f64);
    let k = 24.0 * 10f64.ln();
    let alpha = 0.2_f64;
    let a = s * alpha;
    near(
        sabine_reverberation_time(v, a, c, m).unwrap(),
        k * v / (c * (a + 4.0 * m * v)),
        1e-12,
    );
    near(
        eyring_reverberation_time(v, s, alpha, c, m).unwrap(),
        k * v / (c * (-s * (1.0 - alpha).ln() + 4.0 * m * v)),
        1e-12,
    );
    let areas = [100.0_f64, 120.0];
    let coef = [0.1_f64, 0.3];
    let term: f64 = areas
        .iter()
        .zip(coef)
        .map(|(s, a)| -s * (1.0 - a).ln())
        .sum();
    near(
        millington_reverberation_time(v, &areas, &coef, c, m).unwrap(),
        k * v / (c * (term + 4.0 * m * v)),
        1e-12,
    );
    near(mean_free_path(v, s).unwrap(), 4.0 * v / s, 1e-12);
}

/// Given a source in a room, when the level and the critical distance run, then the fields are equal there.
#[test]
fn direct_and_reverberant_fields_meet_at_the_critical_distance() {
    let (q, r_const, lw) = (2.0_f64, 80.0_f64, 90.0_f64);
    let pi = core::f64::consts::PI;
    let rc = critical_distance(q, r_const).unwrap();
    near(rc, (q * r_const / (16.0 * pi)).sqrt(), 1e-12);
    near(q / (4.0 * pi * rc * rc), 4.0 / r_const, 1e-12);
    let r = 3.0_f64;
    let want = lw + 10.0 * (q / (4.0 * pi * r * r) + 4.0 / r_const).log10();
    near(
        direct_reverberant_level(lw, q, r, r_const).unwrap(),
        want,
        1e-12,
    );
}

/// Given a room, when the Schroeder frequency and the mode count run, then they equal the printed forms.
#[test]
fn schroeder_and_mode_count_follow_the_derivation() {
    let pi = core::f64::consts::PI;
    let (t, v, c0) = (1.5_f64, 200.0_f64, 343.0_f64);
    let f = schroeder_frequency(t, v, c0).unwrap();
    near(
        f,
        c0.powf(1.5) * t.sqrt() / (2.0 * 10f64.ln().sqrt() * v.sqrt()),
        1e-12,
    );
    // three modes in one bandwidth: 4 pi V f^2 / c0^3 times 3 ln(10) / (pi T) is 3
    let band = 3.0 * 10f64.ln() / (pi * t);
    near(4.0 * pi * v * f * f / c0.powi(3) * band, 3.0, 1e-12);
    let (a, b, cc) = (8.0_f64, 5.0_f64, 5.0_f64);
    let (vol, surf, edge) = (
        a * b * cc,
        2.0 * (a * b + b * cc + cc * a),
        4.0 * (a + b + cc),
    );
    let q = 200.0 / c0;
    let want = 4.0 * pi / 3.0 * vol * q.powi(3) + pi / 4.0 * surf * q * q + edge / 8.0 * q;
    near(mode_count(vol, surf, edge, 200.0, c0).unwrap(), want, 1e-12);
}
