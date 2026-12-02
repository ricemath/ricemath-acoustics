//! Digital weighting filters: oracle replay (O/X), streaming and signal properties (P).
#[cfg(test)]
mod common;
use ricemath_acoustics::weighting::{
    frequency_weighting, sos_filter, sos_response_db, weighting_filter,
};
use ricemath_acoustics::{Error, Float, Weighting};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    let mut errors = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let a = common::args::<T>(f[2]);
        let mut sos = [[T::ZERO; 6]; 3];
        let got = match f[0] {
            "weighting_filter" => {
                counts[0] += 1;
                let capacity = common::uint(a[3]) as usize;
                weighting_filter(common::weighting(f[1]), a[0], &mut sos[..capacity])
                    .map(|_| sos[common::uint(a[1]) as usize][common::uint(a[2]) as usize])
            }
            "sos_response_db" => {
                counts[1] += 1;
                let weight = if f[1] == "zero" {
                    Weighting::A
                } else {
                    common::weighting(f[1])
                };
                let n = weighting_filter(weight, a[0], &mut sos).unwrap();
                if f[1] == "zero" {
                    sos[0][0] = T::ZERO;
                    sos[0][1] = T::ZERO;
                    sos[0][2] = T::ZERO;
                }
                sos_response_db(&sos[..n], a[1], a[0])
            }
            "sos_filter" => {
                counts[2] += 1;
                let mut state = [[T::ZERO; 2]; 3];
                let mut out = [T::ZERO; 2];
                let mut input = [T::ONE; 2];
                let mut n = weighting_filter(Weighting::A, a[0], &mut sos).unwrap();
                let mut len = 2;
                if f[1] == "sos" {
                    sos[0][3] = T::TWO;
                }
                if f[1] == "state" {
                    n = 2;
                }
                if f[1] == "out" {
                    len = 1;
                }
                if f[1] == "input" {
                    input[0] = T::NAN;
                }
                if f[1] == "overflow" {
                    sos[0][0] = T::MAX;
                    input[0] = T::MAX;
                }
                sos_filter(&sos, &mut state[..n], &input, &mut out[..len]).map(|()| out[0])
            }
            other => panic!("unknown {other}"),
        };
        if f[3] == "-" {
            let y = got.unwrap().to_f64();
            let o = common::num(f[4]);
            let bound = common::num(f[6]) * common::eps::<T>() * common::num(f[5]);
            assert!(
                common::within((y - o).abs(), bound),
                "{line}: {y}, bound {bound}"
            );
            if let Some(x) = common::opt(f[7]) {
                assert!(common::within((o - x).abs(), 1e-6 * common::num(f[5])));
                assert!(common::within((y - x).abs(), bound + (o - x).abs()));
            }
        } else {
            errors += 1;
            let valid = if let Some(want) = f[3].strip_prefix("InvalidInput:") {
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
            } else {
                matches!(got, Err(Error::NoValue { .. }))
            };
            assert!(valid, "{line}: {got:?}");
        }
    }
    assert_eq!(counts, [128, 247, 5]);
    assert_eq!(errors, 20);
}
#[test]
fn replay_f64_and_f32() {
    replay::<f64>(include_str!("data/weighting_filters.tsv"));
    replay::<f32>(include_str!("data/weighting_filters_f32.tsv"));
}

fn properties<T: Float>() {
    for weight in [Weighting::A, Weighting::C] {
        for rate in [8000, 44100, 48000, 96000] {
            let fs = T::from_i32(rate);
            let mut sos = [[T::ZERO; 6]; 3];
            let n = weighting_filter(weight, fs, &mut sos).unwrap();
            let rows = &sos[..n];
            let f = T::from_f64(1000.0);
            let delta =
                sos_response_db(rows, f, fs).unwrap() - frequency_weighting(weight, f).unwrap();
            assert!(
                common::within(delta.to_f64().abs(), 2048.0 * common::eps::<T>()),
                "{weight:?} {rate} delta={delta:?} eps={:?}",
                T::EPSILON
            );
            for hz in [100.0, 200.0, 300.0] {
                let hz = T::from_f64(hz);
                let delta = sos_response_db(rows, hz, fs).unwrap()
                    - frequency_weighting(weight, hz).unwrap();
                assert!(common::within(delta.to_f64().abs(), 0.5));
            }
            let input: Vec<T> = (0..rate)
                .map(|i| (T::TWO * T::PI * f * T::from_i32(i) / fs).sin())
                .collect();
            let mut out = vec![T::ZERO; input.len() + 1];
            let mut state = [[T::ZERO; 2]; 3];
            sos_filter(rows, &mut state, &input, &mut out).unwrap();
            let split = input.len() / 2;
            let mut chunked = vec![T::ZERO; input.len()];
            let mut other = [[T::ZERO; 2]; 3];
            sos_filter(rows, &mut other, &input[..split], &mut chunked[..split]).unwrap();
            sos_filter(rows, &mut other, &input[split..], &mut chunked[split..]).unwrap();
            for (a, b) in out.iter().zip(&chunked) {
                assert!(common::close(*a, *b, 0.0));
            }
            let energy = |v: &[T]| {
                v.iter()
                    .skip(split)
                    .map(|x| x.to_f64().powi(2))
                    .sum::<f64>()
            };
            let measured = 10.0 * (energy(&out[..input.len()]) / energy(&input)).log10();
            let response = sos_response_db(rows, f, fs).unwrap().to_f64();
            assert!(common::within((measured - response).abs(), 0.002));
            assert!(common::close(out[input.len()], T::ZERO, 0.0));
        }
    }
    let mut sos = [[T::ONE; 6]; 3];
    assert_eq!(weighting_filter(Weighting::Z, T::ONE, &mut sos).unwrap(), 0);
    assert!(common::close(sos[0][0], T::ONE, 0.0));
    let mut out = [T::ZERO; 2];
    sos_filter(&[], &mut [], &[T::ONE, -T::ONE], &mut out).unwrap();
    assert!(common::close(out[0], T::ONE, 0.0));
    assert!(common::close(out[1], -T::ONE, 0.0));
    assert!(common::close(
        sos_response_db(&[], T::ONE, T::TEN).unwrap(),
        T::ZERO,
        0.0
    ));
}
#[test]
fn normalization_analog_agreement_sine_streaming_and_z() {
    properties::<f64>();
    properties::<f32>();
}
