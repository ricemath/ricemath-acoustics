//! Partition fixture replays (routes O/X) and mass-law and plate properties (route P).

#[cfg(test)]
mod common;

use ricemath_acoustics::partition::{critical_frequency, mass_law_diffuse, mass_law_normal};
use ricemath_acoustics::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("mass_law_normal", |_, a| mass_law_normal(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (29, 12));
    let r = common::replay::<T, _>("mass_law_diffuse", |_, a| {
        mass_law_diffuse(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows), (67, 16));
    let r = common::replay::<T, _>("critical_frequency", |_, a| {
        critical_frequency(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (25, 19));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

#[test]
fn normal_loss_doubling_mass_or_frequency() {
    let base = mass_law_normal(1e6_f64, 1000.0, 400.0).unwrap();
    let expected_rise = 20.0 * Float::log10(2.0_f64);
    for loss in [
        mass_law_normal(2e6_f64, 1000.0, 400.0).unwrap(),
        mass_law_normal(1e6_f64, 2000.0, 400.0).unwrap(),
    ] {
        assert!((loss - base - expected_rise).abs() < 1e-6);
    }
}

fn diffuse_properties<T: Float>() {
    let m = T::from_f64(10.0);
    let f = T::from_f64(500.0);
    let z = T::from_f64(400.0);
    let normal = mass_law_normal(m, f, z).unwrap();
    for angle in [T::from_f64(0.5), T::ONE, T::PI * T::HALF] {
        let diffuse = mass_law_diffuse(m, f, z, angle).unwrap();
        assert!(diffuse < normal);
    }
    let a = ((T::PI * f) * m) / z;
    let q = a * a;
    let expected = -T::TEN * (q.ln_1p() / q).log10();
    let full = mass_law_diffuse(m, f, z, T::PI * T::HALF).unwrap();
    assert!(common::close(full, expected, 8.0));
}

#[test]
fn diffuse_loss_and_hemisphere_limit() {
    diffuse_properties::<f64>();
    diffuse_properties::<f32>();
}

#[test]
fn critical_frequency_halves_with_double_thickness() {
    let base = critical_frequency(343.0_f64, 0.01, 2e11, 7800.0, 0.3).unwrap();
    let doubled = critical_frequency(343.0_f64, 0.02, 2e11, 7800.0, 0.3).unwrap();
    assert!((doubled / (base * 0.5) - 1.0).abs() < 1e-14);
}

#[test]
fn angle_and_poisson_ratio_domains() {
    assert!(matches!(
        mass_law_diffuse(10.0_f64, 500.0, 400.0, 2.0),
        Err(Error::InvalidInput {
            name: "limit_angle",
            ..
        })
    ));
    assert!(matches!(
        critical_frequency(343.0_f64, 0.01, 2e11, 7800.0, 1.0),
        Err(Error::InvalidInput {
            name: "poisson_ratio",
            ..
        })
    ));
    assert!(critical_frequency(343.0_f32, 0.01, 2e11, 7800.0, 0.0).is_ok());
}

#[test]
fn validates_arguments_before_computing() {
    assert!(matches!(
        mass_law_normal(f64::MAX, 2.0, 0.0),
        Err(Error::InvalidInput {
            name: "impedance",
            ..
        })
    ));
    assert!(matches!(
        mass_law_diffuse(f64::MAX, 2.0, 400.0, 2.0),
        Err(Error::InvalidInput {
            name: "limit_angle",
            ..
        })
    ));
    assert!(matches!(
        critical_frequency(f64::MAX, 0.01, 2e11, 7800.0, 1.0),
        Err(Error::InvalidInput {
            name: "poisson_ratio",
            ..
        })
    ));
}

#[test]
fn tiny_diffuse_parameter_uses_zero_limit() {
    let loss = mass_law_diffuse(1e-200_f64, 1.0, 1.0, 1.0).unwrap();
    assert_eq!(loss.to_bits(), 0.0_f64.to_bits());
}
