//! Tests of the uncertain forms (`_u`, `_propagate`) of the air, db and levels functions.
//!
//! The reference derivatives come from `tests/data/uncertain_reference.tsv`, made by
//! `tools/oracle/uncertain_reference.py` (mpmath, 50 digits).

use ricemath_acoustics::air::*;
use ricemath_acoustics::db::*;
use ricemath_acoustics::levels::*;
use ricemath_acoustics::uncertain::{Measured, UncertainError, WarningKind};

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
    assert!(rows >= 30);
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
        Measured::exact(85.0),
        Measured::exact(8.0),
        Measured::exact(3.0),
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
        molar_mass_humid_air_u(Measured::exact(1.0))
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
