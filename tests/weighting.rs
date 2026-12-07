//! Tests of the A, C and Z frequency weightings: the replay of every fixture row with the
//! routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_acoustics::weighting::{a_weighting, c_weighting, frequency_weighting};
use ricemath_acoustics::{Error, Float, Weighting};

fn counts(r: &common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    [
        counts(&common::replay::<T, _>("a_weighting", |_, a| {
            a_weighting(a[0])
        })),
        counts(&common::replay::<T, _>("c_weighting", |_, a| {
            c_weighting(a[0])
        })),
        counts(&common::replay::<T, _>("frequency_weighting", |v, a| {
            frequency_weighting(common::weighting(v), a[0])
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(28, 4), (28, 4), (14, 2)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(28, 4), (28, 4), (14, 2)]);
}

/// Forty frequencies from 10 Hz to 20 kHz, endpoints included, spaced evenly in log frequency.
fn frequencies_10_hz_to_20_khz() -> [f64; 40] {
    let mut out = [0.0_f64; 40];
    for (i, slot) in out.iter_mut().enumerate() {
        let t = f64::from(u32::try_from(i).unwrap()) / 39.0;
        *slot = 10.0 * 2000.0_f64.powf(t);
    }
    out[0] = 10.0;
    out[39] = 20_000.0;
    out
}

/// Route P: the stated normalizations leave both weightings within 0.001 dB of 0 at 1 kHz.
#[test]
fn route_p_reference_at_1_khz() {
    assert!(common::within(a_weighting(1000.0_f64).unwrap().abs(), 1e-3));
    assert!(common::within(c_weighting(1000.0_f64).unwrap().abs(), 1e-3));
    assert!(common::within(
        f64::from(a_weighting(1000.0_f32).unwrap().abs()),
        1e-3
    ));
    assert!(common::within(
        f64::from(c_weighting(1000.0_f32).unwrap().abs()),
        1e-3
    ));
}

/// Route P: C lies above A below the crossing near 1 kHz, and A lies above C from 1 kHz up.
///
/// The curves meet between 999.9 Hz and 1000 Hz (the fixture rows). Above that, A is above C
/// by up to about 1.94 dB, so `C >= A` does not hold on the whole band from 10 Hz to 20 kHz.
#[test]
fn route_p_c_and_a_from_10_hz_to_20_khz() {
    let freqs = frequencies_10_hz_to_20_khz();
    assert_eq!(freqs.len(), 40);
    assert_eq!(freqs[0].to_bits(), 10.0_f64.to_bits());
    assert_eq!(freqs[39].to_bits(), 20_000.0_f64.to_bits());
    for f in freqs {
        let a = a_weighting(f).unwrap();
        let c = c_weighting(f).unwrap();
        assert_eq!(
            frequency_weighting(Weighting::A, f).unwrap().to_bits(),
            a.to_bits()
        );
        assert_eq!(
            frequency_weighting(Weighting::C, f).unwrap().to_bits(),
            c.to_bits()
        );
        if f < 999.9 {
            assert!(c >= a - 1e-9, "f={f} c={c} a={a}");
        } else {
            assert!(a >= c - 1e-9, "f={f} c={c} a={a}");
        }
    }
}

/// Route P: far below `f1`, A rises by 80 dB per decade and C by 40; far above `f4`, both fall by 40.
#[test]
fn route_p_slope_per_decade() {
    let a_lo = a_weighting(1e-3_f64).unwrap();
    let a_hi = a_weighting(1e-2_f64).unwrap();
    assert!(common::within((a_hi - a_lo - 80.0).abs(), 0.01));
    let c_lo = c_weighting(1e-3_f64).unwrap();
    let c_hi = c_weighting(1e-2_f64).unwrap();
    assert!(common::within((c_hi - c_lo - 40.0).abs(), 0.01));
    let a_below = a_weighting(1e6_f64).unwrap();
    let a_above = a_weighting(1e7_f64).unwrap();
    assert!(common::within((a_below - a_above - 40.0).abs(), 0.01));
    let c_below = c_weighting(1e6_f64).unwrap();
    let c_above = c_weighting(1e7_f64).unwrap();
    assert!(common::within((c_below - c_above - 40.0).abs(), 0.01));
}

/// Route P: Z is exactly 0 dB, by bits, at every valid frequency.
#[test]
fn route_p_z_is_zero_by_bits() {
    for f in frequencies_10_hz_to_20_khz() {
        assert_z_zero(f);
    }
    for f in [1e-30_f64, 1.0, 1e30] {
        assert_z_zero(f);
    }
}

fn assert_z_zero(f: f64) {
    let z = frequency_weighting(Weighting::Z, f).unwrap();
    assert_eq!(z.to_bits(), 0.0_f64.to_bits());
    let z32 = frequency_weighting(Weighting::Z, f32::from_f64(f)).unwrap();
    assert_eq!(z32.to_bits(), 0.0_f32.to_bits());
}

/// Given invalid frequencies, all weighting entry points retain the frequency error name.
#[test]
fn route_p_invalid_frequency_is_named() {
    invalid_frequencies::<f64>();
    invalid_frequencies::<f32>();
}

fn invalid_frequencies<T: Float>() {
    for f in [
        T::ZERO,
        -T::ZERO,
        -T::ONE,
        T::NAN,
        T::INFINITY,
        T::NEG_INFINITY,
    ] {
        for result in [
            a_weighting(f),
            c_weighting(f),
            frequency_weighting(Weighting::A, f),
            frequency_weighting(Weighting::C, f),
            frequency_weighting(Weighting::Z, f),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput {
                    name: "frequency",
                    ..
                })
            ));
        }
    }
}

/// Given ordinary and extreme f32 inputs, A and C round the f64 formula exactly once.
#[test]
fn route_p_f32_single_rounding() {
    for f in [
        f32::from_bits(1),
        f32::MIN_POSITIVE,
        1e-30,
        10.0,
        1000.0,
        20_000.0,
        1e30,
        f32::MAX,
    ] {
        for w in [Weighting::A, Weighting::C] {
            let expected = f32::from_f64(frequency_weighting(w, f64::from(f)).unwrap());
            let actual = frequency_weighting(w, f).unwrap();
            assert!(actual.is_finite());
            assert_eq!(actual.to_bits(), expected.to_bits(), "{w:?} at {f:e} Hz");
        }
    }
}

/// Route P: `f32` agrees with `f64` within 0.0001 dB from 10 Hz to 20 kHz.
#[test]
fn route_p_f32_agrees_with_f64() {
    for f in frequencies_10_hz_to_20_khz() {
        let f32_hz = f32::from_f64(f);
        let f64_hz = f64::from(f32_hz);
        assert!(common::within(
            (a_weighting(f64_hz).unwrap() - f64::from(a_weighting(f32_hz).unwrap())).abs(),
            1e-4
        ));
        assert!(common::within(
            (c_weighting(f64_hz).unwrap() - f64::from(c_weighting(f32_hz).unwrap())).abs(),
            1e-4
        ));
        for w in [Weighting::A, Weighting::C, Weighting::Z] {
            let y64 = frequency_weighting(w, f64_hz).unwrap();
            let y32 = frequency_weighting(w, f32_hz).unwrap();
            assert!(common::within((y64 - f64::from(y32)).abs(), 1e-4));
        }
    }
}
