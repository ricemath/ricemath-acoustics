//! Band levels of a recording: properties (route P) and error rows; no fixture value is typed.
use ricemath_acoustics::Weighting;
use ricemath_acoustics::levels::TIME_CONSTANT_FAST;
use ricemath_acoustics::recording::*;

const FS: f64 = 48000.0;

fn su() -> Setup<f64> {
    Setup {
        sample_rate: FS,
        calibration: 1.0,
        reference: 1.0,
    }
}

fn tone(f: f64, amplitude: f64, n: u32) -> Vec<f64> {
    (0..n)
        .map(|i| amplitude * (2.0 * core::f64::consts::PI * f * f64::from(i) / FS).sin())
        .collect()
}

#[test]
fn fast_level_series_follows_the_exponential_law() {
    let x = vec![2.0_f64; 3000];
    let (mut sos, mut st, mut out) = ([[0.0; 6]; 3], [[0.0; 2]; 3], vec![0.0; 3000]);
    recording_level_series(
        Weighting::Z,
        &x,
        su(),
        TIME_CONSTANT_FAST,
        &mut sos,
        &mut st,
        &mut out,
    )
    .unwrap();
    let g = 1.0 - (-1.0 / (FS * TIME_CONSTANT_FAST)).exp();
    for n in [0_i32, 10, 2999] {
        let m = 4.0 * (1.0 - (1.0 - g).powi(n + 1));
        assert!((out[usize::try_from(n).unwrap()] - 10.0 * m.log10()).abs() < 1e-9);
    }
}

#[test]
fn calibration_factor_and_its_uncertainty() {
    let x = tone(1000.0, 0.25, 48000);
    let c = calibration_factor(&x, 1.0).unwrap();
    assert!((c * 0.25 / 2.0_f64.sqrt() - 1.0).abs() < 1e-6);
    let u = calibration_level_u(2.0, 0.02).unwrap();
    assert!((u - 20.0 / 10.0_f64.ln() * 0.01).abs() < 1e-12);
}

#[cfg(test)]
mod common;

