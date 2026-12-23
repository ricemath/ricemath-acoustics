//! Tests of the uncertain forms (`_u`, `_propagate`) of the air, db and levels functions.
//!
//! The reference derivatives come from `tests/data/uncertain_reference.tsv`, made by
//! `tools/oracle/uncertain_reference.py` (mpmath, 50 digits).

use ricemath_acoustics::Weighting;
use ricemath_acoustics::air::*;
use ricemath_acoustics::db::*;
use ricemath_acoustics::levels::*;
use ricemath_acoustics::partition::*;
use ricemath_acoustics::room::*;
use ricemath_acoustics::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_acoustics::weighting::*;

type Case = (
    &'static str,
    [f64; 2],
    [f64; 2],
    f64,
    Box<dyn Fn(f64, f64) -> f64>,
);

const TSV: &str = include_str!("data/uncertain_reference.tsv");

/// The full gradient of a function at exact inputs.
fn gradient(name: &str, x: &[f64]) -> Vec<f64> {
    macro_rules! g {
        ($f:ident, $n:literal) => {{
            let v: [f64; $n] = x.try_into().unwrap();
            $f(v, [0.0; $n], None).unwrap().gradient.to_vec()
        }};
    }
    match name {
        "speed_of_sound_air" => g!(speed_of_sound_air_propagate, 1),
        "air_density" => g!(air_density_propagate, 2),
        "molar_mass_humid_air" => g!(molar_mass_humid_air_propagate, 1),
        "heat_capacity_ratio_humid_air" => g!(heat_capacity_ratio_humid_air_propagate, 1),
        "speed_of_sound_humid_air" => g!(speed_of_sound_humid_air_propagate, 2),
        "humid_air_density" => g!(humid_air_density_propagate, 3),
        "characteristic_impedance_air" => g!(characteristic_impedance_air_propagate, 2),
        "wavelength" => g!(wavelength_propagate, 2),
        "db_from_power_ratio" => g!(db_from_power_ratio_propagate, 1),
        "db_from_amplitude_ratio" => g!(db_from_amplitude_ratio_propagate, 1),
        "power_ratio_from_db" => g!(power_ratio_from_db_propagate, 1),
        "amplitude_ratio_from_db" => g!(amplitude_ratio_from_db_propagate, 1),
        "db_difference" => g!(db_difference_propagate, 2),
        "exposure_level_from_leq" => g!(exposure_level_from_leq_propagate, 2),
        "allowed_duration" => g!(allowed_duration_propagate, 4),
        "dose_to_twa" => g!(dose_to_twa_propagate, 3),
        "mass_law_normal" => g!(mass_law_normal_propagate, 3),
        "mass_law_diffuse" => g!(mass_law_diffuse_propagate, 4),
        "critical_frequency" => g!(critical_frequency_propagate, 5),
        "sabine_reverberation_time" => g!(sabine_reverberation_time_propagate, 4),
        "eyring_reverberation_time" => g!(eyring_reverberation_time_propagate, 5),
        "sabine_absorption_area" => g!(sabine_absorption_area_propagate, 4),
        "eyring_mean_coefficient" => g!(eyring_mean_coefficient_propagate, 5),
        "room_constant" => g!(room_constant_propagate, 2),
        "critical_distance" => g!(critical_distance_propagate, 2),
        "direct_reverberant_level" => g!(direct_reverberant_level_propagate, 4),
        "schroeder_frequency" => g!(schroeder_frequency_propagate, 3),
        "mode_count" => g!(mode_count_propagate, 5),
        "modal_density" => g!(modal_density_propagate, 5),
        "mean_free_path" => g!(mean_free_path_propagate, 2),
        "a_weighting" => g!(a_weighting_propagate, 1),
        "c_weighting" => g!(c_weighting_propagate, 1),
        _ => panic!("unknown function {name}"),
    }
}

fn parse(list: &str) -> Vec<f64> {
    list.split(',').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn reference_derivatives_agree_with_mpmath() {
    let mut rows = 0;
    for line in TSV.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let (x, want) = (parse(cols[1]), parse(cols[2]));
        let got = gradient(cols[0], &x);
        assert_eq!(got.len(), want.len(), "{}", cols[0]);
        for (g, w) in got.iter().zip(&want) {
            assert!(
                (g - w).abs() <= 1e-9 * w.abs().max(1e-300),
                "{} at {:?}: {g} against {w}",
                cols[0],
                x
            );
        }
        rows += 1;
    }
    assert!(rows >= 70);
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = speed_of_sound_humid_air_u(m(293.15, 0.5), m(0.01, 0.001)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        speed_of_sound_humid_air(293.15_f64, 0.01)
            .unwrap()
            .to_bits()
    );
    assert!(r.std_dev > 0.0 && r.warning.is_none());
    let r = allowed_duration_u(
        Measured::exact(90.0_f64),
        Measured::exact(85.0_f64),
        Measured::exact(8.0_f64),
        Measured::exact(3.0_f64),
    )
    .unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(
        r.value.to_bits(),
        allowed_duration(90.0_f64, 85.0, 8.0, 3.0)
            .unwrap()
            .to_bits()
    );
    let f = db_from_power_ratio_u(Measured::new(100.0_f32, 1.0).unwrap()).unwrap();
    assert_eq!(
        f.value.to_bits(),
        db_from_power_ratio(100.0_f32).unwrap().to_bits()
    );
    assert!(f.std_dev > 0.0);
}

#[test]
fn near_limit_names_the_input() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = speed_of_sound_air_u(m(1.0, 0.6)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "temperature"));
    assert_eq!(w.to_string(), "near_limit: temperature");
    assert!(
        r.to_string()
            .ends_with("(warning: near_limit: temperature)")
    );
    let r = molar_mass_humid_air_u(m(0.99, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "vapour_fraction");
    let r = molar_mass_humid_air_u(m(0.5, 0.01)).unwrap();
    assert!(r.warning.is_none());
    // the difference of two levels: the edge is total = background
    let r = db_difference_u(m(60.5, 0.5), m(60.0, 0.5)).unwrap();
    assert_eq!(r.warning.unwrap().input, "total");
    // an exact input at the edge of its range gives no warning
    assert!(
        molar_mass_humid_air_u(Measured::exact(1.0_f64))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn errors() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    assert!(matches!(
        speed_of_sound_air_u(m(-1.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let e = Measured::new(1.0_f64, bad).unwrap_err();
        assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
        let e = wavelength_propagate([343.0, 1000.0], [bad, 0.0], None).unwrap_err();
        assert_eq!(
            e.to_string(),
            "std_dev of input `speed` is negative, infinite or NaN"
        );
    }
    let v = [343.0, 1000.0];
    let s = [1.0, 1.0];
    for (r, text) in [
        ([[1.0, 0.5], [0.4, 1.0]], "is not symmetric"),
        ([[1.0, 0.5], [0.5, 2.0]], "has a diagonal other than 1"),
        ([[1.0, 2.0], [2.0, 1.0]], "is not positive semidefinite"),
    ] {
        let e = wavelength_propagate(v, s, Some(&r)).unwrap_err();
        assert_eq!(e.to_string(), format!("correlation matrix {text}"));
    }
    // fully linked inputs are positive semidefinite
    assert!(wavelength_propagate(v, s, Some(&[[1.0, 1.0], [1.0, 1.0]])).is_ok());
}

/// A generator of normal numbers with a fixed seed.
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from((self.0 >> 32) as u32) + 0.5) / 4_294_967_296.0
    }
    fn next(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(2.0 * core::f64::consts::PI * b)
    }
}

/// The standard deviation of a plain function of two inputs with correlation `rho`.
fn monte_carlo(f: impl Fn(f64, f64) -> f64, x: [f64; 2], s: [f64; 2], rho: f64) -> f64 {
    let mut rng = Normal(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let (z1, z2) = (rng.next(), rng.next());
        let a = x[0] + s[0] * z1;
        let b = x[1] + s[1] * (rho * z1 + libm::sqrt(1.0 - rho * rho) * z2);
        let y = f(a, b);
        sum += y;
        sum2 += y * y;
    }
    let mean = sum / f64::from(n);
    libm::sqrt(sum2 / f64::from(n) - mean * mean)
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_with_linked_inputs() {
    let cases: [Case; 5] = [
        (
            "wavelength",
            [343.0, 1000.0],
            [3.0, 20.0],
            0.8,
            Box::new(|a, b| wavelength(a, b).unwrap()),
        ),
        (
            "air_density",
            [293.15, 101_325.0],
            [2.0, 500.0],
            0.0,
            Box::new(|a, b| air_density(a, b).unwrap()),
        ),
        (
            "db_difference",
            [70.0, 60.0],
            [0.5, 0.5],
            0.0,
            Box::new(|a, b| db_difference(a, b).unwrap()),
        ),
        (
            "exposure_level_from_leq",
            [80.0, 3600.0],
            [1.0, 100.0],
            0.0,
            Box::new(|a, b| exposure_level_from_leq(a, b).unwrap()),
        ),
        (
            "speed_of_sound_humid_air",
            [293.15, 0.02],
            [1.0, 0.004],
            0.0,
            Box::new(|a, b| speed_of_sound_humid_air(a, b).unwrap()),
        ),
    ];
    for (name, x, s, rho, f) in cases {
        let r = [[1.0, rho], [rho, 1.0]];
        let sd = match name {
            "wavelength" => wavelength_propagate(x, s, Some(&r)),
            "air_density" => air_density_propagate(x, s, Some(&r)),
            "db_difference" => db_difference_propagate(x, s, Some(&r)),
            "exposure_level_from_leq" => exposure_level_from_leq_propagate(x, s, Some(&r)),
            _ => speed_of_sound_humid_air_propagate(x, s, Some(&r)),
        }
        .unwrap()
        .output
        .std_dev;
        let mc = monte_carlo(f, x, s, rho);
        assert!(
            (sd / mc - 1.0).abs() < 0.03,
            "{name}: propagated {sd}, Monte Carlo {mc}"
        );
    }
}

// ---- Part 2: partition, room and weighting ----

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn part2_values_have_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    let r = mass_law_normal_u(m(10.0, 0.5), m(500.0, 5.0), m(413.0, 4.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        mass_law_normal(10.0_f64, 500.0, 413.0).unwrap().to_bits()
    );
    let r = mass_law_normal_u(
        Measured::exact(10.0_f64),
        Measured::exact(500.0_f64),
        Measured::exact(413.0_f64),
    )
    .unwrap();
    assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    let r = critical_distance_u(m(2.0, 0.2), m(50.0, 5.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        critical_distance(2.0_f64, 50.0).unwrap().to_bits()
    );
    let r = schroeder_frequency_u(
        Measured::exact(0.8_f64),
        Measured::exact(200.0_f64),
        Measured::exact(343.0_f64),
    )
    .unwrap();
    assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    for w in [Weighting::A, Weighting::C, Weighting::Z] {
        let r = frequency_weighting_u(w, m(1000.0, 10.0)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            frequency_weighting(w, 1000.0_f64).unwrap().to_bits()
        );
    }
    assert_eq!(
        frequency_weighting_u(Weighting::Z, m(1000.0, 10.0))
            .unwrap()
            .std_dev
            .to_bits(),
        0.0_f64.to_bits()
    );
    let f = a_weighting_u(Measured::new(1000.0_f32, 10.0).unwrap()).unwrap();
    assert_eq!(
        f.value.to_bits(),
        a_weighting(1000.0_f32).unwrap().to_bits()
    );
}

#[test]
fn part2_near_limit_names_the_input() {
    let w = a_weighting_u(m(10.0, 6.0)).unwrap().warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "frequency"));
    let w = room_constant_u(m(40.0, 1.0), m(0.97, 0.02))
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.input, "mean_coefficient");
    let w = critical_frequency_u(
        m(343.0, 1.0),
        m(0.012, 0.0005),
        m(7.0e10, 1.0e9),
        m(2500.0, 50.0),
        m(0.99, 0.01),
    )
    .unwrap()
    .warning
    .unwrap();
    assert_eq!(w.input, "poisson_ratio");
    let w = mass_law_diffuse_u(m(10.0, 0.5), m(500.0, 5.0), m(413.0, 4.0), m(1.55, 0.02))
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.input, "limit_angle");
    let w = mode_count_u(
        m(200.0, 2.0),
        m(190.0, 2.0),
        m(60.0, 1.0),
        m(1.0, 0.8),
        m(343.0, 1.0),
    )
    .unwrap()
    .warning
    .unwrap();
    assert_eq!(w.input, "frequency");
    // a nominal value outside the range is an error, as in the plain call
    assert!(matches!(
        room_constant_u(m(40.0, 1.0), m(1.2, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    let e = Measured::new(10.0_f64, f64::NAN).unwrap_err();
    assert!(e.to_string().contains("std_dev"));
}

#[test]
fn part2_eyring_time_has_no_slope_at_a_coefficient_of_one() {
    let exact = |a: f64| Measured::new(a, 0.0).unwrap();
    // exact coefficient: `_u` gives the plain value 0 and uses no derivative of it
    let r = eyring_reverberation_time_u(
        m(200.0, 2.0),
        m(190.0, 2.0),
        exact(1.0),
        m(343.0, 1.0),
        m(0.001, 0.0001),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    // uncertain coefficient: the output is unavailable and names the input
    let e = eyring_reverberation_time_u(
        m(200.0, 2.0),
        m(190.0, 2.0),
        m(1.0, 0.01),
        m(343.0, 1.0),
        m(0.001, 0.0001),
    );
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    // `_propagate` promises the full gradient: unavailable even for exact inputs
    let e = eyring_reverberation_time_propagate([200.0, 190.0, 1.0, 343.0, 0.001], [0.0; 5], None)
        .unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    // inside the range, near the edge: normal result with the warning
    let r = eyring_reverberation_time_u(
        m(200.0, 2.0),
        m(190.0, 2.0),
        m(0.99, 0.01),
        m(343.0, 1.0),
        m(0.001, 0.0001),
    )
    .unwrap();
    assert!(r.std_dev.is_finite() && r.warning.unwrap().input == "mean_coefficient");
}

#[test]
fn part2_diffuse_clamp_seam_corner_and_jump() {
    // Corner: a tiny `a`, the loss is 0 on both sides.
    let tiny = 1.0e-170;
    let r = mass_law_diffuse_u(
        m(tiny, tiny * 100.0),
        m(500.0, 5.0),
        m(413.0, 4.0),
        m(0.5, 0.01),
    )
    .unwrap();
    assert!(r.warning.is_some());
    assert!(r.std_dev.is_finite());
    // Jump: a = 1 and an angle so small that the plain function clamps to 0 but the real loss is 3 dB.
    let a_m = 413.0 / (core::f64::consts::PI * 500.0);
    let e = mass_law_diffuse_u(
        m(a_m, 0.01),
        m(500.0, 5.0),
        m(413.0, 4.0),
        m(1.0e-200, 1.0e-200),
    );
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    // away from the seam there is no warning
    let r = mass_law_diffuse_u(m(10.0, 0.5), m(500.0, 5.0), m(413.0, 4.0), m(1.0, 0.02)).unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn part2_monte_carlo_agrees_with_linked_inputs() {
    let f = |a: f64, b: f64| critical_distance(a, b).unwrap();
    let r = [[1.0, 0.6], [0.6, 1.0]];
    let sd = critical_distance_propagate([2.0, 50.0], [0.2, 5.0], Some(&r))
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(f, [2.0, 50.0], [0.2, 5.0], 0.6);
    assert!((sd / mc - 1.0).abs() < 0.03, "{sd} against {mc}");
    let f = |a: f64, b: f64| room_constant(a, b).unwrap();
    let sd = room_constant_propagate([40.0, 0.3], [2.0, 0.03], Some(&r))
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(f, [40.0, 0.3], [2.0, 0.03], 0.6);
    assert!((sd / mc - 1.0).abs() < 0.03, "{sd} against {mc}");
    let f = |a: f64, b: f64| mean_free_path(a, b).unwrap();
    let sd = mean_free_path_propagate([200.0, 190.0], [2.0, 2.0], Some(&[[1.0, 0.9], [0.9, 1.0]]))
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(f, [200.0, 190.0], [2.0, 2.0], 0.9);
    assert!((sd / mc - 1.0).abs() < 0.03, "{sd} against {mc}");
    let f = |a: f64, b: f64| direct_reverberant_level(90.0, 2.0, a, b).unwrap();
    let sd = direct_reverberant_level_propagate(
        [90.0, 2.0, 3.0, 50.0],
        [0.0, 0.0, 0.1, 5.0],
        Some(&[
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.5],
            [0.0, 0.0, 0.5, 1.0],
        ]),
    )
    .unwrap()
    .output
    .std_dev;
    let mc = monte_carlo(f, [3.0, 50.0], [0.1, 5.0], 0.5);
    assert!((sd / mc - 1.0).abs() < 0.03, "{sd} against {mc}");
    let f = |a: f64, b: f64| mass_law_normal(10.0, a, b).unwrap();
    let sd = mass_law_normal_propagate(
        [10.0, 500.0, 413.0],
        [0.0, 5.0, 4.0],
        Some(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.7], [0.0, 0.7, 1.0]]),
    )
    .unwrap()
    .output
    .std_dev;
    let mc = monte_carlo(f, [500.0, 413.0], [5.0, 4.0], 0.7);
    assert!((sd / mc - 1.0).abs() < 0.03, "{sd} against {mc}");
}

#[test]
fn part2_inverse_room_edge_gives_a_warning() {
    // q is near 0: the reverberation time is close to the air-only limit.
    let r = sabine_absorption_area_u(
        m(200.0, 2.0),
        m(40.0, 10.0),
        m(343.0, 1.0),
        m(0.0007, 0.00002),
    )
    .unwrap();
    assert!(r.warning.is_some_and(|w| w.input == "reverberation_time"));
    let e = sabine_absorption_area_u(m(200.0, 2.0), m(0.1, 0.01), m(343.0, 1.0), m(1.0, 0.0));
    assert!(matches!(e, Err(UncertainError::Plain(_))));
}
