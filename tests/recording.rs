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
fn tone_at_band_centre_has_its_level_and_neighbours_are_attenuated() {
    // Unit sine: rms^2 = 1/2, so 10 log10(1/2) dB re 1 Pa.
    let x = tone(1000.0, 1.0, 48000);
    let l = bands(&x, -1, 3, 1.0);
    let expect = 10.0 * 0.5_f64.log10();
    assert!((l[1] - expect).abs() < 0.02, "{l:?}");
    eprintln!("MEAS {l:?}");
    assert!(l[1] - l[0] > 20.0 && l[1] - l[2] > 20.0, "{l:?}");
}

#[test]
fn white_noise_rises_three_db_per_octave() {
    let x = noise(96000);
    let l = bands(&x, 0, 4, 1.0);
    for w in l.windows(2) {
        assert!((w[1] - w[0] - 3.0103).abs() < 0.5, "{l:?}");
    }
}

#[test]
fn calibration_scales_levels_by_twenty_log() {
    let x = tone(1000.0, 1.0, 9600);
    let a = bands(&x, 0, 1, 1.0)[0];
    let b = bands(&x, 0, 1, 2.0)[0];
    assert!((b - a - 20.0 * 2.0_f64.log10()).abs() < 1e-9);
}

#[test]
fn parts_of_a_recording_in_any_split_give_the_same_bits() {
    let x = noise(5000);
    let (mut sos, mut st1, mut e1) = ([[0.0; 6]; 8], [[0.0; 2]; 8], [0.0; 2]);
    band_bank_design(1, 0, 4, FS, &mut sos).unwrap();
    band_bank_accumulate(4, &sos, &mut st1, &x, 1.0, &mut e1).unwrap();
    for cut in [1, 7, 2500, 4999] {
        let (mut st2, mut e2) = ([[0.0; 2]; 8], [0.0; 2]);
        band_bank_accumulate(4, &sos, &mut st2, &x[..cut], 1.0, &mut e2).unwrap();
        band_bank_accumulate(4, &sos, &mut st2, &x[cut..], 1.0, &mut e2).unwrap();
        for k in 0..2 {
            assert_eq!(e1[k].to_bits(), e2[k].to_bits());
        }
    }
    let mut stream = [0.0; 2];
    band_bank_levels(&e1, x.len(), 1.0, &mut stream).unwrap();
    let one = bands(&x, 0, 2, 1.0);
    assert_eq!(stream[0].to_bits(), one[0].to_bits());
    assert_eq!(stream[1].to_bits(), one[1].to_bits());
    // The weighted total: the same.
    let (mut s1, mut s2) = ([[0.0; 6]; 3], [[0.0; 2]; 3]);
    let whole = recording_total_level(Weighting::A, &x, su(), &mut s1, &mut s2).unwrap();
    let n = ricemath_acoustics::weighting::weighting_filter(Weighting::A, FS, &mut s1).unwrap();
    let mut st = [[0.0; 2]; 3];
    let mut e = 0.0;
    weighted_energy_accumulate(&s1[..n], &mut st, &x[..123], 1.0, &mut e).unwrap();
    weighted_energy_accumulate(&s1[..n], &mut st, &x[123..], 1.0, &mut e).unwrap();
    let parts = 10.0 * libm::log10(e / 5000.0);
    assert_eq!(whole.to_bits(), parts.to_bits());
}

#[test]
fn total_levels_of_a_1k_tone() {
    let x = tone(1000.0, 1.0, 48000);
    let (mut sos, mut st) = ([[0.0; 6]; 3], [[0.0; 2]; 3]);
    let expect = 10.0 * 0.5_f64.log10();
    for w in [Weighting::A, Weighting::C, Weighting::Z] {
        let l = recording_total_level(w, &x, su(), &mut sos, &mut st).unwrap();
        assert!((l - expect).abs() < 0.05, "{w:?} {l}");
    }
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

#[test]
fn bands_the_sample_rate_cannot_give() {
    assert_eq!(highest_band_index(1, FS).unwrap(), 4);
    let (mut sos, mut st, mut out) = ([[0.0; 6]; 4], [[0.0; 2]; 4], [0.0; 1]);
    // The 16 kHz octave at 32 kHz sampling: upper edge above Nyquist.
    let r = recording_band_levels(
        1,
        4,
        4,
        &[1.0; 8],
        Setup {
            sample_rate: 32000.0,
            ..su()
        },
        &mut sos,
        &mut st,
        &mut out,
    );
    assert!(matches!(
        r,
        Err(Error::InvalidInput {
            name: "sample_rate",
            ..
        })
    ));
    assert!(matches!(
        highest_band_index(0, FS),
        Err(Error::InvalidInput {
            name: "fraction",
            ..
        })
    ));
    assert!(matches!(
        highest_band_index(1, 0.0),
        Err(Error::InvalidInput {
            name: "sample_rate",
            ..
        })
    ));
}

#[test]
fn each_limited_argument_has_an_invalid_input_error() {
    let x = [1.0_f64, 2.0, 3.0];
    let (mut sos, mut st, mut out) = ([[0.0; 6]; 4], [[0.0; 2]; 4], [0.0; 1]);
    let name = |r: Result<(), Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let mut call = |f, o, s: &[f64], fs, c, r, sos: &mut [[f64; 6]]| {
        recording_band_levels(
            f,
            0,
            o,
            s,
            Setup {
                sample_rate: fs,
                calibration: c,
                reference: r,
            },
            sos,
            &mut st,
            &mut out,
        )
    };
    assert_eq!(name(call(0, 4, &x, FS, 1.0, 1.0, &mut sos)), "fraction");
    assert_eq!(name(call(1, 5, &x, FS, 1.0, 1.0, &mut sos)), "order");
    assert_eq!(name(call(1, 4, &[], FS, 1.0, 1.0, &mut sos)), "samples");
    assert_eq!(
        name(call(1, 4, &x, -1.0, 1.0, 1.0, &mut sos)),
        "sample_rate"
    );
    assert_eq!(name(call(1, 4, &x, FS, 0.0, 1.0, &mut sos)), "calibration");
    assert_eq!(name(call(1, 4, &x, FS, 1.0, 0.0, &mut sos)), "reference");
    assert_eq!(name(call(1, 4, &x, FS, 1.0, 1.0, &mut sos[..2])), "sos");
    assert!(calibration_factor(&[0.0_f64; 3], 1.0).is_err());
    assert!(calibration_factor(&x, f64::NAN).is_err());
    assert!(calibration_level_u(1.0, -1.0).is_err());
    let (mut s1, mut s2) = ([[0.0; 6]; 3], [[0.0; 2]; 3]);
    let r = recording_level_series(Weighting::A, &x, su(), 0.0, &mut s1, &mut s2, &mut [0.0; 3]);
    assert!(matches!(
        r,
        Err(Error::InvalidInput {
            name: "time_constant",
            ..
        })
    ));
    let r = recording_level_series(Weighting::A, &x, su(), 1.0, &mut s1, &mut s2, &mut [0.0; 2]);
    assert!(matches!(r, Err(Error::InvalidInput { name: "out", .. })));
    assert!(band_bank_levels(&[1.0_f64], 0, 1.0, &mut [0.0]).is_err());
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

#[test]
fn oracle_rows_agree_within_the_documented_bound() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/recording.tsv"
    ))
    .unwrap();
    let mut seen = 0;
    for row in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = row.split('\t').collect();
        let a = common::args::<f64>(f[1]);
        let o = common::num(f[2]);
        let got = match f[0] {
            "band_bank_design" => {
                let mut sos = vec![[0.0; 6]; usize::try_from(common::uint(a[2])).unwrap()];
                band_bank_design(
                    common::uint(a[0]),
                    common::int(a[1]),
                    common::uint(a[2]),
                    a[3],
                    &mut sos,
                )
                .unwrap();
                let (k, c) = (
                    usize::try_from(common::uint(a[4])),
                    usize::try_from(common::uint(a[5])),
                );
                sos[k.unwrap()][c.unwrap()]
            }
            "band_bank_accumulate" | "recording_band_levels" => band_row(f[0], &a),
            "band_bank_levels" => {
                let mut out = [0.0];
                let count = usize::try_from(common::uint(a[1])).unwrap();
                band_bank_levels(&[a[0]], count, a[2], &mut out).unwrap();
                out[0]
            }
            "weighted_energy_accumulate" | "recording_total_level" | "recording_level_series" => {
                total_row(f[0], &a)
            }
            "calibration_factor" => calibration_factor(&a[1..], a[0]).unwrap(),
            "calibration_level_u" => calibration_level_u(a[0], a[1]).unwrap(),
            "highest_band_index" => {
                f64::from(highest_band_index(common::uint(a[0]), a[1]).unwrap())
            }
            other => panic!("{other}"),
        };
        near(
            got,
            o,
            if f[0] == "band_bank_design" {
                1e-12
            } else {
                1e-9
            },
            row,
        );
        if let Some(x) = common::opt(f[3]) {
            near(got, x, 1e-6, row); // route X: scipy butter and sosfilt
        }
        seen += 1;
    }
    assert!(seen > 100);
}
