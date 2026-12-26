//! Digital weighting filters: oracle replay (O/X), streaming and signal properties (P).
#[cfg(test)]
mod common;
use ricemath_acoustics::weighting::{
    frequency_weighting, sos_filter, sos_response_db, weighting_filter,
};
use ricemath_acoustics::{Error, Float, Weighting};

fn replay<T: Float>(text: &str) {
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let a = common::args::<T>(f[2]);
        let mut sos = [[T::ZERO; 6]; 3];
        let got = match f[0] {
            "weighting_filter" => {
                let capacity = common::uint(a[3]) as usize;
                weighting_filter(common::weighting(f[1]), a[0], &mut sos[..capacity])
                    .map(|_| sos[common::uint(a[1]) as usize][common::uint(a[2]) as usize])
            }
            "sos_response_db" => {
                let weight = common::weighting(if f[1] == "zero" { "A" } else { f[1] });
                let n = weighting_filter(weight, a[0], &mut sos).unwrap();
                if f[1] == "zero" {
                    sos[0][..3].fill(T::ZERO);
                }
                sos_response_db(&sos[..n], a[1], a[0])
            }
            "sos_filter" => {
                let mut state = [[T::ZERO; 2]; 3];
                let mut out = [T::ZERO; 2];
                let mut input = [T::ONE; 2];
                weighting_filter(Weighting::A, a[0], &mut sos).unwrap();
                match f[1] {
                    "sos" => sos[0][3] = T::TWO,
                    "input" => input[0] = T::NAN,
                    "overflow" => {
                        sos[0][0] = T::MAX;
                        input[0] = T::MAX;
                    }
                    _ => {}
                }
                let n = if f[1] == "state" { 2 } else { 3 };
                let len = if f[1] == "out" { 1 } else { 2 };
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
            }
        } else {
            let valid = if let Some(want) = f[3].strip_prefix("InvalidInput:") {
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
            } else {
                matches!(got, Err(Error::NoValue { .. }))
            };
            assert!(valid, "{line}: {got:?}");
        }
    }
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
            let tolerance = 2048.0 * common::eps::<T>();
            assert!(common::within(delta.to_f64().abs(), tolerance));
            for hz in [100.0, 200.0, 300.0] {
                let hz = T::from_f64(hz);
                let delta = sos_response_db(rows, hz, fs).unwrap()
                    - frequency_weighting(weight, hz).unwrap();
                assert!(common::within(delta.to_f64().abs(), 0.5));
            }
            let input: Vec<T> = (0..rate)
                .map(|i| (T::TWO * T::PI * f * T::from_i32(i) / fs).sin())
                .collect();
            let mut out = vec![T::ZERO; input.len()];
            let mut state = [[T::ZERO; 2]; 3];
            sos_filter(rows, &mut state, &input, &mut out).unwrap();
            let split = input.len() / 2;
            let [output_energy, input_energy] = [&out[..input.len()], &input]
                .map(|v| v[split..].iter().map(|x| x.to_f64().powi(2)).sum::<f64>());
            let measured = 10.0 * (output_energy / input_energy).log10();
            let response = sos_response_db(rows, f, fs).unwrap().to_f64();
            assert!(common::within((measured - response).abs(), 0.002));
        }
    }
    let mut sos = [[T::ONE; 6]; 3];
    assert_eq!(weighting_filter(Weighting::Z, T::ONE, &mut sos).unwrap(), 0);
}
#[test]
fn oracle_normalization_sine_streaming_and_z() {
    replay::<f64>(include_str!("data/weighting_filters.tsv"));
    replay::<f32>(include_str!("data/weighting_filters_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}

/// The A filter at 48000 Hz is about 1.2 dB low at 10000 Hz and about 6.2 dB low at 15800 Hz
/// (the bilinear transform without prewarping); `a_weighting` is exact there.
#[test]
fn a_filter_at_48000_hz_is_low_at_high_frequencies_as_documented() {
    let mut sos = [[0.0_f64; 6]; 3];
    let n = weighting_filter(Weighting::A, 48000.0, &mut sos).unwrap();
    for (frequency, low) in [(10000.0, 1.2), (15800.0, 6.2)] {
        let filter = sos_response_db(&sos[..n], frequency, 48000.0).unwrap();
        let exact = ricemath_acoustics::weighting::a_weighting(frequency).unwrap();
        assert!(
            (exact - filter - low).abs() <= 0.1,
            "{frequency}: {exact} {filter}"
        );
    }
}
