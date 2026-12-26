//! Tests of the Schroeder decay curve and the reverberation times: replay of every fixture
//! row (routes O and X) and the route P properties.

#[cfg(test)]
mod common;

use ricemath_acoustics::decay::{decay_time, decay_time_between, schroeder_decay};
use ricemath_acoustics::{DecayRange, Error, Float};

fn counts(r: &common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    [
        counts(&common::replay::<T, _>("schroeder_decay", |_, a| {
            let h = common::signal(&a[..4]);
            let mut s = vec![T::ZERO; h.len()];
            schroeder_decay(&h, &mut s).map(|()| s[usize::try_from(common::uint(a[4])).unwrap()])
        })),
        counts(&common::replay::<T, _>("decay_time_between", |_, a| {
            let h = common::signal(&a[..4]);
            let mut s = vec![T::ZERO; h.len()];
            decay_time_between(&h, a[4], a[5], a[6], &mut s)
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(37, 1), (31, 12)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(37, 1), (20, 7), (28, 12)]);
}

fn assert_curve<T: Float>(impulse: &[T]) {
    let mut out = vec![T::from_f64(7.5); impulse.len() + 1];
    schroeder_decay(impulse, &mut out).unwrap();
    let curve = &out[..impulse.len()];
    assert!(
        common::within(curve[0].to_f64().abs(), 0.0),
        "the curve does not start at 0 dB"
    );
    for pair in curve.windows(2) {
        assert!(pair[1] <= pair[0], "the decay curve rises");
    }
    assert!(
        common::within((out[impulse.len()] - T::from_f64(7.5)).to_f64().abs(), 0.0),
        "samples past the impulse were changed"
    );
}

/// Route P: the curve starts at 0 dB and does not rise, including a tail of zeros.
#[test]
fn curve_starts_at_zero_and_does_not_rise() {
    assert_curve(&common::signal::<f64>(&[1000.0, 1000.0, 0.0, 2500.0]));
    assert_curve(&common::signal::<f32>(&[1000.0, 1000.0, 0.0, 2500.0]));
    assert_curve(&common::signal::<f64>(&[1500.0, 300.0, 9.0, 3000.0]));
    let mut out = [1.0_f64; 3];
    schroeder_decay(&[1.0, 0.5, 0.0], &mut out).unwrap();
    assert!(common::within(out[0].abs(), 0.0));
    assert!(out[1] <= out[0] && out[2] <= out[1]);
    assert!(out[2].is_infinite() && out[2].is_sign_negative());
}

fn exponential<T: Float>(n: f64) -> Vec<T> {
    common::signal(&[
        T::from_f64(1000.0),
        T::from_f64(1000.0),
        T::ZERO,
        T::from_f64(n),
    ])
}

fn time_of<T: Float>(impulse: &[T], range: DecayRange) -> Result<T, Error> {
    let mut scratch = vec![T::ZERO; impulse.len()];
    let (start, end) = range.levels_db();
    decay_time_between(
        impulse,
        T::from_f64(1000.0),
        T::from_f64(start),
        T::from_f64(end),
        &mut scratch,
    )
}

/// `decay_time` is withdrawn: it returns the error for every input; `decay_time_between` gives a value.
#[test]
fn decay_time_is_withdrawn_and_between_still_works() {
    let impulse = exponential::<f64>(2500.0);
    let mut scratch = vec![0.0; impulse.len()];
    for input in [&impulse[..], &[][..], &[f64::NAN][..]] {
        let mut s = vec![0.0; input.len()];
        match decay_time(input, 1000.0, DecayRange::T20, &mut s) {
            Err(Error::NoValue { reason }) => {
                assert!(reason.contains("docs/WITHDRAWN.md"));
                assert!(reason.contains("decay_time_between"));
            }
            other => panic!("expected NoValue, got {other:?}"),
        }
    }
    let t = decay_time_between(&impulse, 1000.0, -5.0, -25.0, &mut scratch).unwrap();
    assert!((t - 1.0).abs() <= 1e-3);
}

/// Route P: `ma = 1000` samples per 60 dB at 1000 Hz gives T20 and T30 within a relative 1e-3 of 1 s.
#[test]
fn exponential_t20_and_t30_are_near_one_second() {
    for (t20, t30) in [
        (
            time_of::<f64>(&exponential(2500.0), DecayRange::T20)
                .unwrap()
                .to_f64(),
            time_of::<f64>(&exponential(2500.0), DecayRange::T30)
                .unwrap()
                .to_f64(),
        ),
        (
            time_of::<f32>(&exponential(2500.0), DecayRange::T20)
                .unwrap()
                .to_f64(),
            time_of::<f32>(&exponential(2500.0), DecayRange::T30)
                .unwrap()
                .to_f64(),
        ),
    ] {
        assert!((t20 - 1.0).abs() <= 1e-3);
        assert!((t30 - 1.0).abs() <= 1e-3);
    }
}

/// Route P: scaling the impulse by 1e10 keeps T20 and T30 within a relative 1e-12 (f64).
#[test]
fn scaled_impulse_keeps_the_decay_time() {
    let impulse = exponential::<f64>(2500.0);
    let t20 = time_of(&impulse, DecayRange::T20).unwrap();
    let t30 = time_of(&impulse, DecayRange::T30).unwrap();
    let scaled: Vec<f64> = impulse.iter().map(|sample| sample * 1e10).collect();
    let t20_scaled = time_of(&scaled, DecayRange::T20).unwrap();
    let t30_scaled = time_of(&scaled, DecayRange::T30).unwrap();
    assert!((t20_scaled - t20).abs() <= 1e-12 * t20.abs());
    assert!((t30_scaled - t30).abs() <= 1e-12 * t30.abs());
}

/// Route P: EDT is shorter than T30 for the two-slope impulse `[1500, 300, 9, 3000]`.
#[test]
fn early_decay_is_shorter_than_t30_for_two_slopes() {
    for (edt, t30) in [
        (
            time_of::<f64>(
                &common::signal(&[1500.0, 300.0, 9.0, 3000.0]),
                DecayRange::EarlyDecay,
            )
            .unwrap()
            .to_f64(),
            time_of::<f64>(
                &common::signal(&[1500.0, 300.0, 9.0, 3000.0]),
                DecayRange::T30,
            )
            .unwrap()
            .to_f64(),
        ),
        (
            time_of::<f32>(
                &common::signal(&[1500.0, 300.0, 9.0, 3000.0]),
                DecayRange::EarlyDecay,
            )
            .unwrap()
            .to_f64(),
            time_of::<f32>(
                &common::signal(&[1500.0, 300.0, 9.0, 3000.0]),
                DecayRange::T30,
            )
            .unwrap()
            .to_f64(),
        ),
    ] {
        assert!(edt < t30);
    }
}

/// Route P: a curve that does not reach -35 dB has no T30.
#[test]
fn t30_needs_the_curve_to_reach_minus_35() {
    let impulse = exponential::<f64>(40.0);
    assert!(time_of(&impulse, DecayRange::EarlyDecay).is_ok());
    assert!(matches!(
        time_of(&impulse, DecayRange::T30),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        time_of(&exponential::<f32>(40.0), DecayRange::T30),
        Err(Error::NoValue { .. })
    ));
}

/// Route P: an `out` slice shorter than the impulse is `InvalidInput` `"out"`.
#[test]
fn short_out_is_invalid_input() {
    let impulse = [1.0_f64, 0.5, 0.25, 0.125];
    assert!(matches!(
        schroeder_decay(&impulse, &mut [0.0; 3]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        schroeder_decay(&[1.0_f32, 0.5, 0.25], &mut [0.0; 2]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        decay_time(&impulse, 1000.0, DecayRange::T20, &mut [0.0; 3]),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    assert!(matches!(
        decay_time_between(&impulse, 0.0, 1.0, 1.0, &mut []),
        Err(Error::InvalidInput {
            name: "sample_rate",
            ..
        })
    ));
    assert!(matches!(
        schroeder_decay(&[0.0_f64, -0.0], &mut [0.0; 2]),
        Err(Error::NoValue { .. })
    ));
}
