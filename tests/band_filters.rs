//! Fractional-octave Butterworth band-pass SOS: oracle replay (O/X) and properties (P).
#[cfg(test)]
mod common;
use ricemath_acoustics::bands::{band_edges, band_filter};
use ricemath_acoustics::weighting::sos_response_db;
use ricemath_acoustics::{Error, Float};

const HALF_POWER_DB: f64 = -3.010_299_956_639_812;

fn replay<T: Float>(column: usize) {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/band_filters.tsv"
    ))
    .unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f[0], "band_filter");
        let a = common::args::<T>(f[2]);
        let mut sos = [[T::ZERO; 6]; 5];
        let capacity = common::uint(a[5]) as usize;
        let got = band_filter(
            common::uint(a[0]),
            common::int(a[1]),
            common::uint(a[2]),
            a[3],
            &mut sos[..capacity],
        )
        .and_then(|n| sos_response_db(&sos[..n], a[4], a[3]));
        if f[3] == "-" {
            rows += 1;
            let (y, o) = (got.unwrap().to_f64(), common::num(f[4]));
            let bound = common::num(f[column]) * common::eps::<T>() * common::num(f[5]);
            assert!(common::within((y - o).abs(), bound), "{line}: {y}, {bound}");
            let x = common::num(f[8]);
            assert!(
                common::within((o - x).abs(), 1e-5 * common::num(f[5])),
                "{line}"
            );
        } else {
            let valid = match f[3].strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            assert!(valid, "{line}: {got:?}");
        }
    }
    assert_eq!(rows, 40);
}

#[test]
fn oracle_rows_f64() {
    replay::<f64>(6);
}

#[test]
fn oracle_rows_f32() {
    replay::<f32>(7);
}

fn properties<T: Float>(tolerance: f64) {
    let cases = [
        (1, -5, 1, 44100),
        (1, 3, 4, 48000),
        (3, -15, 3, 44100),
        (3, 9, 2, 44100),
    ];
    for (fraction, index, order, rate) in cases {
        let fs = T::from_i32(rate);
        let mut sos = [[T::ZERO; 6]; 5];
        let n = band_filter(fraction, index, order, fs, &mut sos).unwrap();
        assert_eq!(n, order as usize);
        assert!(sos[..n].iter().all(|r| r[5].to_f64() < 1.0));
        let band = band_edges::<T>(fraction, index).unwrap();
        for edge in [band.lower, band.upper] {
            let db = sos_response_db(&sos[..n], edge, fs).unwrap().to_f64();
            assert!((db - HALF_POWER_DB).abs() < tolerance, "{db}");
        }
        let (lo, hi) = (band.lower.to_f64(), band.upper.to_f64());
        let warp =
            |f: f64| 2.0 * f64::from(rate) * (core::f64::consts::PI * f / f64::from(rate)).tan();
        let w0 = (warp(lo) * warp(hi)).sqrt();
        let peak = 2.0 * f64::from(rate) * (w0 / (2.0 * f64::from(rate))).atan()
            / (2.0 * core::f64::consts::PI);
        let at_peak = sos_response_db(&sos[..n], T::from_f64(peak), fs).unwrap();
        assert!(at_peak.to_f64().abs() < tolerance, "{at_peak}");
        for i in 1..60 {
            let f = 10.0 * (0.45 * f64::from(rate) / 10.0).powf(f64::from(i) / 60.0);
            let db = sos_response_db(&sos[..n], T::from_f64(f), fs)
                .unwrap()
                .to_f64();
            assert!(db < tolerance, "{f}: {db}");
        }
    }
}

#[test]
fn edges_peak_and_stopband_f64() {
    properties::<f64>(1e-6);
}

#[test]
fn edges_peak_and_stopband_f32() {
    properties::<f32>(0.15);
}
