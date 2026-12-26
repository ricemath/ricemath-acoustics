//! Band levels of a recording: properties (route P) and error rows; no fixture value is typed.
use ricemath_acoustics::Error;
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

fn noise(n: u32) -> Vec<f64> {
    // Test-only generator: 64-bit LCG, uniform in [-1, 1).
    let mut s: u64 = 0x1234_5678_9abc_def1;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from(u32::try_from(s >> 32).unwrap()) / 2_147_483_648.0 - 1.0
        })
        .collect()
}

fn bands(x: &[f64], first: i32, count: usize, cal: f64) -> Vec<f64> {
    let (mut sos, mut st, mut out) = (
        vec![[0.0; 6]; count * 4],
        vec![[0.0; 2]; count * 4],
        vec![0.0; count],
    );
    recording_band_levels(
        1,
        first,
        4,
        x,
        Setup {
            sample_rate: FS,
            calibration: cal,
            reference: 1.0,
        },
        &mut sos,
        &mut st,
        &mut out,
    )
    .unwrap();
    out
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

fn near(got: f64, want: f64, rel: f64, row: &str) {
    assert!(
        (got - want).abs() <= rel * want.abs().max(1.0),
        "{row}: {got} vs {want}"
    );
}

/// Band rows: args are fraction;index;order;fs;calibration;reference;samples.
fn band_row(name: &str, a: &[f64]) -> f64 {
    let order = common::uint(a[2]);
    let n = usize::try_from(order).unwrap();
    let (mut sos, mut st, mut out) = (vec![[0.0; 6]; 4], vec![[0.0; 2]; 4], [0.0; 1]);
    let (sos, st) = (&mut sos[..n], &mut st[..n]);
    let setup = Setup {
        sample_rate: a[3],
        calibration: a[4],
        reference: a[5],
    };
    let (fraction, index) = (common::uint(a[0]), common::int(a[1]));
    if name == "band_bank_accumulate" {
        band_bank_design(fraction, index, order, a[3], sos).unwrap();
        band_bank_accumulate(order, sos, st, &a[6..], a[4], &mut out).unwrap();
    } else {
        recording_band_levels(fraction, index, order, &a[6..], setup, sos, st, &mut out).unwrap();
    }
    out[0]
}

/// Z-weighted and calibration rows.
fn total_row(name: &str, a: &[f64]) -> f64 {
    let (mut s1, mut s2) = ([[0.0; 6]; 3], [[0.0; 2]; 3]);
    match name {
        "weighted_energy_accumulate" => {
            let mut e = 0.0;
            weighted_energy_accumulate(&[], &mut [], &a[1..], a[0], &mut e).unwrap();
            e
        }
        "recording_total_level" => {
            let setup = Setup {
                sample_rate: a[0],
                calibration: a[1],
                reference: a[2],
            };
            recording_total_level(Weighting::Z, &a[3..], setup, &mut s1, &mut s2).unwrap()
        }
        _ => {
            let s = &a[4..];
            let mut out = vec![0.0; s.len()];
            let setup = Setup {
                sample_rate: a[0],
                calibration: a[1],
                reference: a[3],
            };
            recording_level_series(Weighting::Z, s, setup, a[2], &mut s1, &mut s2, &mut out)
                .unwrap();
            out[s.len() - 1]
        }
    }
}

