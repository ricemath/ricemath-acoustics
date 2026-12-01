//! Tests of the decibel arithmetic (seed): the replay of every fixture row with the routes O
//! and X, and the route P properties of the relations.

#[cfg(test)]
mod common;

use ricemath_acoustics::db::{
    amplitude_ratio_from_db, db_difference, db_from_amplitude_ratio, db_from_power_ratio, db_mean,
    db_sum, power_ratio_from_db,
};
use ricemath_acoustics::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 7] {
    [
        counts(&common::replay::<T, _>("db_from_power_ratio", |_, a| {
            db_from_power_ratio(a[0])
        })),
        counts(&common::replay::<T, _>(
            "db_from_amplitude_ratio",
            |_, a| db_from_amplitude_ratio(a[0]),
        )),
        counts(&common::replay::<T, _>("power_ratio_from_db", |_, a| {
            power_ratio_from_db(a[0])
        })),
        counts(&common::replay::<T, _>(
            "amplitude_ratio_from_db",
            |_, a| amplitude_ratio_from_db(a[0]),
        )),
        counts(&common::replay::<T, _>("db_sum", |_, a| db_sum(a))),
        counts(&common::replay::<T, _>("db_mean", |_, a| db_mean(a))),
        counts(&common::replay::<T, _>("db_difference", |_, a| {
            db_difference(a[0], a[1])
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [
            (17, 4),
            (17, 4),
            (23, 4),
            (23, 3),
            (16, 3),
            (16, 3),
            (12, 5)
        ]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [
            (17, 5),
            (17, 5),
            (22, 7),
            (22, 5),
            (16, 3),
            (16, 3),
            (12, 6)
        ]
    );
}

/// Route P: a level and its ratio are inverse functions of each other.
#[test]
fn round_trips() {
    for l in [-120.0_f64, -3.0, 0.0, 0.5, 20.0, 94.0, 140.0] {
        let p = power_ratio_from_db(l).unwrap();
        assert!(Float::abs(db_from_power_ratio(p).unwrap() - l) <= 1e-12 * (1.0 + Float::abs(l)));
        let a = amplitude_ratio_from_db(l).unwrap();
        assert!(
            Float::abs(db_from_amplitude_ratio(a).unwrap() - l) <= 1e-12 * (1.0 + Float::abs(l))
        );
    }
}

/// Route P: the sum does not depend on the order, n equal levels give 10 log10(n) more, the
/// mean of equal levels is that level, and the difference undoes the sum.
#[test]
fn sum_mean_and_difference() {
    let a = db_sum(&[70.0_f64, 80.0, 75.0]).unwrap();
    let b = db_sum(&[75.0_f64, 70.0, 80.0]).unwrap();
    assert!(common::close(a, b, 4.0));
    let four = db_sum(&[60.0_f64; 4]).unwrap();
    assert!(common::close(four, 60.0 + 10.0 * 4.0_f64.log10(), 8.0));
    let mean = db_mean(&[55.5_f32; 7]).unwrap();
    assert!(common::close(mean, 55.5, 4.0));
    let total = db_sum(&[88.0_f64, 85.0]).unwrap();
    assert!(Float::abs(db_difference(total, 85.0).unwrap() - 88.0) <= 1e-12);
    assert!(db_mean(&[90.0_f64, 70.0]).unwrap() < db_sum(&[90.0_f64, 70.0]).unwrap());
}

/// The input checks come first, in the order of the arguments.
#[test]
fn errors_name_the_first_bad_argument() {
    assert!(matches!(
        db_difference(f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "total", .. })
    ));
    assert!(matches!(
        db_mean(&[1.0_f32, f32::NAN]),
        Err(Error::InvalidInput { name: "levels", .. })
    ));
}
