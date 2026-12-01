//! Room formula replay (routes O and X) and physical properties (route P).
#[cfg(test)]
mod common;

use ricemath_acoustics::room::{
    absorption_area, eyring_reverberation_time, mean_absorption_coefficient,
    millington_reverberation_time, sabine_reverberation_time,
};
use ricemath_acoustics::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("absorption_area", |_, a| {
        let (s, c) = common::halves(a);
        absorption_area(s, c)
    });
    assert_eq!((r.rows, r.error_rows), (10, 5));
    let r = common::replay::<T, _>("mean_absorption_coefficient", |_, a| {
        let (s, c) = common::halves(a);
        mean_absorption_coefficient(s, c)
    });
    assert_eq!((r.rows, r.error_rows), (10, 5));
    let r = common::replay::<T, _>("sabine_reverberation_time", |_, a| {
        sabine_reverberation_time(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows), (20, 15));
    let r = common::replay::<T, _>("eyring_reverberation_time", |_, a| {
        eyring_reverberation_time(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows), (25, 19));
    let r = common::replay::<T, _>("millington_reverberation_time", |_, a| {
        let n = a.len();
        let (s, c) = common::halves(&a[1..n - 2]);
        millington_reverberation_time(a[0], s, c, a[n - 2], a[n - 1])
    });
    assert_eq!((r.rows, r.error_rows), (18, 13));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn properties<T: Float>() {
    let (v, s, c) = (T::from_f64(100.0), T::from_f64(150.0), T::from_f64(343.0));
    let small = T::from_f64(1e-6);
    let sabine = sabine_reverberation_time(v, s * small, c, T::ZERO).unwrap();
    let eyring = eyring_reverberation_time(v, s, small, c, T::ZERO).unwrap();
    let millington = millington_reverberation_time(v, &[s], &[small], c, T::ZERO).unwrap();
    for t in [eyring, millington] {
        assert!((t / sabine - T::ONE).abs() <= T::from_f64(1e-5));
    }
    for i in 1..=18 {
        let alpha = T::from_f64(f64::from(i) * 0.05);
        let ts = sabine_reverberation_time(v, s * alpha, c, T::ZERO).unwrap();
        let te = eyring_reverberation_time(v, s, alpha, c, T::ZERO).unwrap();
        let tm = millington_reverberation_time(v, &[s], &[alpha], c, T::ZERO).unwrap();
        assert!(te <= ts);
        let relative_bound = if T::MANTISSA_DIGITS == 53 {
            1e-14
        } else {
            1e-6
        };
        assert!((tm / te - T::ONE).abs() <= T::from_f64(relative_bound));
        let m = T::from_f64(1e-3);
        assert!(sabine_reverberation_time(v, s * alpha, c, m).unwrap() < ts);
        assert!(eyring_reverberation_time(v, s, alpha, c, m).unwrap() < te);
        assert!(millington_reverberation_time(v, &[s], &[alpha], c, m).unwrap() < tm);
        let scaled = sabine_reverberation_time(v * T::TWO, s * alpha, c, T::ZERO).unwrap();
        assert!(common::close(scaled, T::TWO * ts, 4.0));
    }
}

fn domain_properties<T: Float>() {
    let (v, s, c) = (T::from_f64(100.0), T::from_f64(150.0), T::from_f64(343.0));
    let small = T::from_f64(1e-6);
    let zero = eyring_reverberation_time(v, s, T::ONE, c, T::ZERO).unwrap();
    assert_eq!(zero.to_f64().to_bits(), 0.0_f64.to_bits());
    let zero = millington_reverberation_time(v, &[s], &[T::ONE], c, T::ZERO).unwrap();
    assert_eq!(zero.to_f64().to_bits(), 0.0_f64.to_bits());
    for result in [
        sabine_reverberation_time(v, T::ZERO, c, T::ZERO),
        eyring_reverberation_time(v, s, T::ZERO, c, T::ZERO),
        millington_reverberation_time(v, &[s], &[T::ZERO], c, T::ZERO),
        mean_absorption_coefficient(&[T::ZERO], &[T::ZERO]),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
    for result in [
        absorption_area(&[s, s], &[small]),
        mean_absorption_coefficient(&[s, s], &[small]),
        millington_reverberation_time(v, &[s, s], &[small], c, T::ZERO),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput {
                name: "coefficients",
                ..
            })
        ));
    }
    assert!(matches!(
        millington_reverberation_time(T::ZERO, &[], &[], T::ZERO, -T::ONE),
        Err(Error::InvalidInput { name: "volume", .. })
    ));
    assert!(matches!(
        absorption_area(&[-T::ONE], &[T::NAN]),
        Err(Error::InvalidInput { name: "areas", .. })
    ));
}

#[test]
fn properties_f64() {
    properties::<f64>();
    domain_properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
    domain_properties::<f32>();
}
