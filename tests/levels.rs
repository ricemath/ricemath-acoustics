//! Replay and route P checks for equivalent, exposure, and exceedance levels.

#[cfg(test)]
mod common;

use ricemath_acoustics::levels::{
    equivalent_level, exceedance_level, exposure_level, exposure_level_from_leq,
};
use ricemath_acoustics::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("equivalent_level", |_, a| {
        let (p, r) = a.split_at(a.len() - 1);
        equivalent_level(p, r[0])
    });
    assert_eq!((r.rows, r.error_rows), (24, 8));
    let r = common::replay::<T, _>("exposure_level", |_, a| {
        let (p, r) = a.split_at(a.len() - 2);
        exposure_level(p, r[0], r[1])
    });
    assert_eq!((r.rows, r.error_rows), (45, 13));
    let r = common::replay::<T, _>("exposure_level_from_leq", |_, a| {
        exposure_level_from_leq(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (10, 6));
    let r = common::replay::<T, _>("exceedance_level", |_, a| {
        let (l, p) = a.split_at(a.len() - 1);
        let mut l = l.to_vec();
        exceedance_level(&mut l, p[0])
    });
    assert_eq!((r.rows, r.error_rows), (23, 5));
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
fn constant_pressure_and_repeated_samples() {
    let reference = 2e-5_f64;
    for p in [-0.2_f64, 0.01, 2.0] {
        let got = equivalent_level(&[p; 8], reference).unwrap();
        let expected = 20.0 * Float::log10(p.abs() / reference);
        assert!(common::within(
            (got - expected).abs(),
            1e-13 * expected.abs()
        ));
    }
    let p = [0.1_f64, -0.3, 0.2, -0.5];
    let repeated = p.repeat(2);
    assert!(common::close(
        equivalent_level(&p, reference).unwrap(),
        equivalent_level(&repeated, reference).unwrap(),
        8.0,
    ));
}

#[test]
fn exposure_agrees_with_leq_and_duration() {
    let p = [0.1_f64, -0.3, 0.2, -0.5];
    for fs in [1.0, 8.0, 48_000.0] {
        let sel = exposure_level(&p, fs, 2e-5).unwrap();
        let leq = equivalent_level(&p, 2e-5).unwrap();
        let from_leq = exposure_level_from_leq(leq, 4.0 / fs).unwrap();
        assert!(common::within((sel - from_leq).abs(), 1e-12));
    }
}

#[test]
fn exceedance_extrema_and_monotonicity() {
    let mut levels = [20.0_f64, -10.0, 80.0, 40.0, 40.0];
    assert_eq!(
        exceedance_level(&mut levels, 0.0).unwrap().to_bits(),
        80.0_f64.to_bits()
    );
    assert_eq!(
        exceedance_level(&mut levels, 100.0).unwrap().to_bits(),
        (-10.0_f64).to_bits()
    );
    let mut previous = f64::INFINITY;
    for n in (0..=100).step_by(10) {
        let current = exceedance_level(&mut levels, f64::from(n)).unwrap();
        assert!(current <= previous);
        previous = current;
    }
    assert!(levels.windows(2).all(|pair| pair[0] >= pair[1]));
    // The rank changes just above 20 percent for five samples.
    assert_eq!(
        exceedance_level(&mut levels, 20.0).unwrap().to_bits(),
        80.0_f64.to_bits()
    );
    assert_eq!(
        exceedance_level(&mut levels, 20.01).unwrap().to_bits(),
        40.0_f64.to_bits()
    );
}

#[test]
fn zero_pressure_and_empty_levels() {
    assert!(matches!(
        equivalent_level(&[0.0_f64; 8], 2e-5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exposure_level(&[0.0_f64; 8], 48_000.0, 2e-5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exceedance_level(&mut [], 50.0_f64),
        Err(Error::InvalidInput { name: "levels", .. })
    ));
}

#[test]
fn invalid_inputs_follow_argument_order_without_sorting() {
    assert!(matches!(
        exposure_level(&[f64::NAN], 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "pressures",
            ..
        })
    ));
    assert!(matches!(
        exposure_level(&[0.0_f64], 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "sample_rate",
            ..
        })
    ));
    assert!(matches!(
        equivalent_level(&[0.0_f64], 0.0),
        Err(Error::InvalidInput {
            name: "reference",
            ..
        })
    ));
    assert!(matches!(
        exposure_level_from_leq(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "leq", .. })
    ));
    let mut levels = [1.0_f64, 3.0, 2.0];
    assert!(matches!(
        exceedance_level(&mut levels, f64::NAN),
        Err(Error::InvalidInput {
            name: "percent",
            ..
        })
    ));
    assert_eq!(
        levels.map(f64::to_bits),
        [1.0_f64, 3.0, 2.0].map(f64::to_bits)
    );
}
