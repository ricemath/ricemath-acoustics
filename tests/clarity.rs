//! Tests of the clarity, the definition and the centre time: the replay of every fixture row
//! with the routes O and X, and the route P properties of the relations.

#[cfg(test)]
mod common;

use ricemath_acoustics::Error;
use ricemath_acoustics::clarity::{centre_time, clarity, definition};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("clarity", |_, a| {
        let h = common::signal(&a[..4]);
        clarity(&h, a[4], a[5])
    });
    assert_eq!((r.rows, r.error_rows), (39, 23));
    let r = common::replay::<f64, _>("definition", |_, a| {
        let h = common::signal(&a[..4]);
        definition(&h, a[4], a[5])
    });
    assert_eq!((r.rows, r.error_rows), (39, 9));
    let r = common::replay::<f64, _>("centre_time", |_, a| {
        let h = common::signal(&a[..4]);
        centre_time(&h, a[4])
    });
    assert_eq!((r.rows, r.error_rows), (11, 5));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("clarity", |_, a| {
        let h = common::signal(&a[..4]);
        clarity(&h, a[4], a[5])
    });
    assert_eq!((r.rows, r.error_rows), (39, 23));
    let r = common::replay::<f32, _>("definition", |_, a| {
        let h = common::signal(&a[..4]);
        definition(&h, a[4], a[5])
    });
    assert_eq!((r.rows, r.error_rows), (39, 9));
    let r = common::replay::<f32, _>("centre_time", |_, a| {
        let h = common::signal(&a[..4]);
        centre_time(&h, a[4])
    });
    assert_eq!((r.rows, r.error_rows), (11, 5));
}

/// `|got - reference| <= tol * |reference|`.
fn relative_within(got: f64, reference: f64, tol: f64) -> bool {
    (got - reference).abs() <= tol * reference.abs()
}

/// Route P: `C = 10 log10(D / (1 - D))`, `D` is a fraction, and clarity rises with the early
/// time.
#[test]
fn clarity_matches_definition_and_rises() {
    let h = common::signal(&[1000.0_f64, 1000.0, 0.0, 2500.0]);
    let sample_rate = 1000.0_f64;
    let mut previous = f64::NEG_INFINITY;
    for early_time in [0.002_f64, 0.05, 0.08] {
        let c = clarity(&h, sample_rate, early_time).unwrap();
        let d = definition(&h, sample_rate, early_time).unwrap();
        assert!((0.0..=1.0).contains(&d));
        let from_d = 10.0 * (d / (1.0 - d)).log10();
        assert!(
            (c - from_d).abs() <= 1e-10,
            "early_time {early_time}: clarity {c}, from definition {from_d}"
        );
        assert!(
            c > previous,
            "clarity did not rise at early_time {early_time}"
        );
        previous = c;
    }
}

/// Route P: a gain on the impulse does not change the clarity, the definition or the centre
/// time (the method divides by the largest sample).
#[test]
fn scaled_impulse_gives_the_same_results() {
    let h = common::signal(&[1000.0_f64, 1000.0, 0.0, 2500.0]);
    let big: Vec<f64> = h.iter().map(|sample| sample * 1e10).collect();
    let sample_rate = 1000.0_f64;
    for early_time in [0.05_f64, 0.08] {
        let c = clarity(&h, sample_rate, early_time).unwrap();
        let c_big = clarity(&big, sample_rate, early_time).unwrap();
        assert!(relative_within(c_big, c, 1e-12));
        let d = definition(&h, sample_rate, early_time).unwrap();
        let d_big = definition(&big, sample_rate, early_time).unwrap();
        assert!(relative_within(d_big, d, 1e-12));
    }
    let ts = centre_time(&h, sample_rate).unwrap();
    let ts_big = centre_time(&big, sample_rate).unwrap();
    assert!(relative_within(ts_big, ts, 1e-12));
}

/// Route P: a slower decay (larger `ma`) moves the centre of energy later.
#[test]
fn centre_time_rises_when_the_decay_is_slower() {
    let sample_rate = 48_000.0_f64;
    let mut previous = 0.0_f64;
    for ma in [500.0_f64, 1000.0, 2000.0] {
        let h = common::signal(&[ma, ma, 0.0, 8000.0]);
        let ts = centre_time(&h, sample_rate).unwrap();
        assert!(ts > previous, "ma {ma}: centre time {ts} did not rise");
        previous = ts;
    }
}

/// Route P: an impulse of zeros has no ratio and no centre, and an early time of 0 is rejected
/// before any sum. The impulse is checked before the sample rate, and the sample rate before
/// the early time.
#[test]
fn zeros_and_invalid_early_time() {
    let zeros = [0.0_f64; 4];
    assert!(matches!(
        clarity(&zeros, 1000.0, 0.05),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        definition(&zeros, 1000.0, 0.05),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        centre_time(&zeros, 1000.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        clarity(&[0.0_f32; 2], 1000.0, 0.08),
        Err(Error::NoValue { .. })
    ));
    let h = [1.0_f64, 1.0];
    assert!(matches!(
        clarity(&h, 1000.0, 0.0),
        Err(Error::InvalidInput {
            name: "early_time",
            ..
        })
    ));
    assert!(matches!(
        definition(&h, 48_000.0, 0.0),
        Err(Error::InvalidInput {
            name: "early_time",
            ..
        })
    ));
    assert!(matches!(
        clarity(&[f64::NAN], 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "impulse",
            ..
        })
    ));
    assert!(matches!(
        clarity(&h, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "sample_rate",
            ..
        })
    ));
    assert!(matches!(
        centre_time(&h, f64::INFINITY),
        Err(Error::InvalidInput {
            name: "sample_rate",
            ..
        })
    ));
}
