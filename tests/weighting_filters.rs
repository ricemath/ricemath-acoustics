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

type Curve = fn(f64) -> Result<f64, Error>;

/// The filter follows the curve from 10 Hz to min(20000, 0.45 fs) within the stated bounds.
#[test]
fn filters_follow_the_curves_up_to_0_45_fs() {
    use ricemath_acoustics::weighting::{a_weighting, c_weighting};
    let rates = [
        8000.0, 16000.0, 22050.0, 32000.0, 44100.0, 48000.0, 96000.0, 192_000.0,
    ];
    let bounds = [0.10, 0.15, 0.17, 0.20, 0.21, 0.21, 0.002, 0.002];
    let curves: [(Weighting, Curve); 2] = [
        (Weighting::A, a_weighting::<f64>),
        (Weighting::C, c_weighting::<f64>),
    ];
    for (weight, curve) in curves {
        for (fs, bound) in rates.into_iter().zip(bounds) {
            let mut sos = [[0.0_f64; 6]; 3];
            let n = weighting_filter(weight, fs, &mut sos).unwrap();
            let top = 20000.0_f64.min(0.45 * fs);
            let mut worst = 0.0_f64;
            for i in 0..200 {
                let f = 10.0 * (top / 10.0).powf(f64::from(i) / 199.0);
                let d = sos_response_db(&sos[..n], f, fs).unwrap() - curve(f).unwrap();
                worst = worst.max(d.abs());
            }
            assert!(worst <= bound, "{weight:?} {fs}: {worst} > {bound}");
            let d = sos_response_db(&sos[..n], 1000.0, fs).unwrap() - curve(1000.0).unwrap();
            assert!(d.abs() <= 1e-9, "{weight:?} {fs} at 1000 Hz: {d}");
        }
    }
}

fn listed_a48() -> [[f64; 6]; 3] {
    [
        [
            1.258_439_289_447_083,
            -2.516_878_578_894_166,
            1.258_439_289_447_083,
            1.0,
            -1.994_614_459_236_6,
            0.994_621_710_248_928_8,
        ],
        [
            1.0,
            -2.0,
            1.0,
            1.0,
            -1.893_938_990_943_602,
            0.895_227_288_874_626_6,
        ],
        [
            0.471_047_031_441_546_4,
            0.144_547_176_265_848_2,
            -0.015_452_246_737_628_1,
            1.0,
            -0.405_322_549_042_830_3,
            0.041_071_592_190_644_4,
        ],
    ]
}

fn listed_c48() -> [[f64; 6]; 2] {
    [
        [
            1.006_774_661_268_315,
            -2.013_549_322_536_631,
            1.006_774_661_268_315,
            1.0,
            -1.994_614_459_236_6,
            0.994_621_710_248_928_8,
        ],
        [
            0.497_609_427_362_273_8,
            0.152_752_882_415_593_6,
            -0.016_324_808_671_762_95,
            1.0,
            -0.405_322_549_042_830_3,
            0.041_071_592_190_644_4,
        ],
    ]
}

fn listed_a8() -> [[f64; 6]; 3] {
    [
        [
            1.253_691_435_750_224,
            -2.507_382_871_500_448,
            1.253_691_435_750_224,
            1.0,
            -1.967_903_506_352_626,
            0.968_161_052_578_74,
        ],
        [
            1.0,
            -2.0,
            1.0,
            1.0,
            -1.479_095_155_166_927,
            0.514_754_169_329_477_6,
        ],
        [
            0.695_125_362_056_552_1,
            0.027_283_211_610_994_81,
            -0.006_409_161_095_437_427,
            1.0,
            -0.000_138_565_340_427_395_9,
            4.800_088_391_940_026e-9,
        ],
    ]
}

#[test]
fn design_coefficients_match_the_listed_lines() {
    let (a48, c48, a8) = (listed_a48(), listed_c48(), listed_a8());
    let cases: [(Weighting, f64, &[[f64; 6]]); 3] = [
        (Weighting::A, 48000.0, &a48),
        (Weighting::C, 48000.0, &c48),
        (Weighting::A, 8000.0, &a8),
    ];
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

/// Given rejected rates or short output, preserve both the `InvalidInput` field and reason.
#[test]
fn design_invalid_input_details_are_preserved() {
    for weight in [Weighting::A, Weighting::C] {
        let mut sos = [[0.0_f64; 6]; 3];
        assert!(matches!(
            weighting_filter(weight, 2000.0, &mut sos),
            Err(Error::InvalidInput {
                name: "sample_rate",
                reason: "must exceed 2000 Hz"
            })
        ));
        let capacity = if weight == Weighting::A { 2 } else { 1 };
        assert!(matches!(
            weighting_filter(weight, 48000.0, &mut sos[..capacity]),
            Err(Error::InvalidInput {
                name: "sos",
                reason: "too short"
            })
        ));
    }
}
