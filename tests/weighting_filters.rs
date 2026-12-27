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

/// The filter follows the curve from 10 Hz to min(20000, 0.45 fs) within the stated bounds.
#[test]
fn filters_follow_the_curves_up_to_0_45_fs() {
    use ricemath_acoustics::weighting::{a_weighting, c_weighting};
    let rates = [8000.0, 16000.0, 22050.0, 32000.0, 44100.0, 48000.0, 96000.0, 192000.0];
    let bounds = [0.10, 0.15, 0.17, 0.20, 0.21, 0.21, 0.002, 0.002];
    let curves: [(Weighting, fn(f64) -> Result<f64, Error>); 2] =
        [(Weighting::A, a_weighting::<f64>), (Weighting::C, c_weighting::<f64>)];
    for (weight, curve) in curves {
        for (fs, bound) in rates.into_iter().zip(bounds) {
            let mut sos = [[0.0_f64; 6]; 3];
            let n = weighting_filter(weight, fs, &mut sos).unwrap();
            let top = 20000.0_f64.min(0.45 * fs);
            let mut worst = 0.0_f64;
            for i in 0..200 {
                let f = 10.0 * (top / 10.0).powf(i as f64 / 199.0);
                let d = sos_response_db(&sos[..n], f, fs).unwrap() - curve(f).unwrap();
                worst = worst.max(d.abs());
            }
            assert!(worst <= bound, "{weight:?} {fs}: {worst} > {bound}");
            let d = sos_response_db(&sos[..n], 1000.0, fs).unwrap() - curve(1000.0).unwrap();
            assert!(d.abs() <= 1e-9, "{weight:?} {fs} at 1000 Hz: {d}");
        }
    }
}

#[test]
fn design_coefficients_match_the_listed_lines() {
    let a48 = [
        [1.258439289447083, -2.516878578894166, 1.258439289447083, 1.0, -1.9946144592366, 0.9946217102489288],
        [1.0, -2.0, 1.0, 1.0, -1.893938990943602, 0.8952272888746266],
        [0.4710470314415464, 0.1445471762658482, -0.0154522467376281, 1.0, -0.4053225490428303, 0.0410715921906444],
    ];
    let c48 = [
        [1.006774661268315, -2.013549322536631, 1.006774661268315, 1.0, -1.9946144592366, 0.9946217102489288],
        [0.4976094273622738, 0.1527528824155936, -0.01632480867176295, 1.0, -0.4053225490428303, 0.0410715921906444],
    ];
    let a8 = [
        [1.253691435750224, -2.507382871500448, 1.253691435750224, 1.0, -1.967903506352626, 0.96816105257874],
        [1.0, -2.0, 1.0, 1.0, -1.479095155166927, 0.5147541693294776],
        [0.6951253620565521, 0.02728321161099481, -0.006409161095437427, 1.0, -0.0001385653404273959, 4.800088391940026e-9],
    ];
    let cases: [(Weighting, f64, &[[f64; 6]]); 3] =
        [(Weighting::A, 48000.0, &a48), (Weighting::C, 48000.0, &c48), (Weighting::A, 8000.0, &a8)];
    for (weight, fs, want) in cases {
        let mut sos = [[0.0_f64; 6]; 3];
        let n = weighting_filter(weight, fs, &mut sos).unwrap();
        assert_eq!(n, want.len());
        for (row, w) in sos.iter().zip(want) {
            for (g, e) in row.iter().zip(w) {
                assert!((g - e).abs() <= 1e-11, "{weight:?} {fs}: {g} vs {e}");
            }
        }
    }
}
