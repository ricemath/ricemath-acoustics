//! Programme loudness: oracle rows (route O), properties (route P) and error rows.
//! No fixture value is typed; the signals are made from the formulas of the tests.
mod common;

use ricemath_acoustics::loudness::*;
use ricemath_acoustics::weighting::sos_response_db;
use ricemath_acoustics::{Error, Float};

const TAU: f64 = core::f64::consts::TAU;

fn sine(fs: f64, f: f64, amp: f64, n: usize) -> Vec<f64> {
    (0..n).map(|i| amp * (TAU * f * fl(i) / fs).sin()).collect()
}

fn fl(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

fn ix(v: f64) -> usize {
    usize::try_from(common::uint(v)).unwrap()
}

fn list(field: &str) -> Vec<f64> {
    field.split(':').map(common::num).collect()
}

/// The synthetic channels of the generator: `amp_c gain[i / seg] sin(2 pi (f + 137 c) i / fs)`.
fn chans(fs: f64, nch: usize, f: f64, amps: &[f64], gains: &[f64]) -> Vec<Vec<f64>> {
    let seg = segment_length(fs).unwrap();
    (0..nch)
        .map(|c| {
            (0..seg * gains.len())
                .map(|i| amps[c] * gains[i / seg] * (TAU * (f + 137.0 * fl(c)) * fl(i) / fs).sin())
                .collect()
        })
        .collect()
}

fn layout_of(code: f64) -> Layout {
    match common::uint(code) {
        0 => Layout::Mono,
        1 => Layout::Stereo,
        _ => Layout::Surround51,
    }
}

fn weights_of(layout: Layout) -> Vec<f64> {
    let mut w = vec![0.0; 6];
    let n = channel_weights(layout, &mut w).unwrap();
    w.truncate(n);
    w
}

fn segments_of(x: &[Vec<f64>], layout: Layout, fs: f64) -> Vec<f64> {
    let refs: Vec<&[f64]> = x.iter().map(Vec::as_slice).collect();
    let mut state = [[[0.0; 2]; 2]; 6];
    let mut out = vec![0.0; x[0].len() / segment_length(fs).unwrap()];
    let n = segment_powers(&refs, &weights_of(layout), fs, &mut state, &mut out).unwrap();
    out.truncate(n);
    out
}

fn near(got: f64, want: f64, k: f64, row: &str) {
    assert!(
        common::within((got - want).abs(), k * want.abs().max(1.0)),
        "{row}: got {got}, want {want}"
    );
}

#[test]
fn oracle_rows_agree_within_the_documented_bound() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/loudness.tsv"
    ))
    .unwrap();
    let mut seen = 0;
    for row in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = row.split('\t').collect();
        let o = common::num(f[2]);
        let a: Vec<&str> = f[1].split(';').collect();
        let chain = |a: &[&str]| {
            let fs = common::num(a[0]);
            let layout = layout_of(common::num(a[1]));
            let x = chans(
                fs,
                layout.channels(),
                common::num(a[2]),
                &list(a[3]),
                &list(a[4]),
            );
            (fs, layout, segments_of(&x, layout, fs))
        };
        let nums = |from: usize| -> Vec<f64> { a[from..].iter().map(|v| common::num(v)).collect() };
        let mut out = vec![0.0; 64];
        let got = match f[0] {
            "channel_weights" => weights_of(layout_of(common::num(a[0])))[ix(common::num(a[1]))],
            "segment_length" => {
                f64::from(u32::try_from(segment_length(common::num(a[0])).unwrap()).unwrap())
            }
            "k_weighting_design" => k_weighting_design(common::num(a[0])).unwrap()
                [ix(common::num(a[1]))][ix(common::num(a[2]))],
            "segment_powers" => chain(&a).2[ix(common::num(a[5]))],
            "programme_loudness" => {
                let (fs, layout, _) = chain(&a);
                let x = chans(
                    fs,
                    layout.channels(),
                    common::num(a[2]),
                    &list(a[3]),
                    &list(a[4]),
                );
                let refs: Vec<&[f64]> = x.iter().map(Vec::as_slice).collect();
                programme_loudness(&refs, layout, fs, &mut out).unwrap()
            }
            "loudness_from_power" => loudness_from_power(common::num(a[0])).unwrap(),
            "loudness_from_power_u" => {
                loudness_from_power_u(common::num(a[0]), common::num(a[1])).unwrap()
            }
            "windowed_loudness" => {
                let (w, idx) = (ix(common::num(a[0])), ix(common::num(a[1])));
                windowed_loudness(&nums(2), w, &mut out).unwrap();
                out[idx]
            }
            "momentary_loudness_series" => {
                momentary_loudness_series(&nums(1), &mut out).unwrap();
                out[ix(common::num(a[0]))]
            }
            "short_term_loudness_series" => {
                short_term_loudness_series(&nums(1), &mut out).unwrap();
                out[ix(common::num(a[0]))]
            }
            "integrated_loudness" => integrated_loudness(&nums(0)).unwrap(),
            other => panic!("{other}"),
        };
        near(got, o, 1e-9, row);
        seen += 1;
    }
    assert!(seen > 90);
}

#[test]
fn both_filter_stages_have_a_gain_of_0_691_db_at_997_hz() {
    let sos = k_weighting_design(48000.0_f64).unwrap();
    let g = sos_response_db(&sos, 997.0, 48000.0).unwrap();
    assert!(common::within((g - 0.691).abs(), 1e-3), "{g}");
}

#[test]
fn a_full_scale_997_hz_sine_in_one_front_channel_is_minus_3_01_lkfs() {
    let x = sine(48000.0, 997.0, 1.0, 48000 * 5);
    let z = vec![0.0; x.len()];
    let mut work = vec![0.0; 64];
    let l = programme_loudness(&[&x, &z], Layout::Stereo, 48000.0, &mut work).unwrap();
    assert!(common::within((l + 3.01).abs(), 5e-3), "{l}");
}

#[test]
fn the_surround_channel_counts_1_41_times_and_the_low_frequency_channel_not_at_all() {
    let x = sine(48000.0, 997.0, 0.1, 48000 * 3);
    let z = vec![0.0; x.len()];
    let mut work = vec![0.0; 64];
    let mut at = |k: usize| {
        let mut ch: Vec<&[f64]> = vec![&z; 6];
        ch[k] = &x;
        programme_loudness(&ch, Layout::Surround51, 48000.0, &mut work)
    };
    let front = at(0).unwrap();
    let surround = at(4).unwrap();
    assert!(common::within(
        (surround - front - 10.0 * 1.41_f64.log10()).abs(),
        1e-9
    ));
    assert!(matches!(at(3), Err(Error::NoValue { .. })));
}

#[test]
fn silence_before_and_after_does_not_change_the_gated_loudness() {
    let fs = 48000.0;
    let seg = 4800;
    // 24 loud segments, with 3 quiet segments (-40 dB) at each end.
    let gains: Vec<f64> = (0..30)
        .map(|k| if (3..27).contains(&k) { 0.5 } else { 0.01 })
        .collect();
    let x = chans(fs, 1, 997.0, &[1.0], &gains);
    let mut padded = vec![0.0; 7 * seg];
    padded.extend(&x[0]);
    padded.extend(vec![0.0; 5 * seg]);
    let mut w1 = vec![0.0; 64];
    let mut w2 = vec![0.0; 64];
    let plain = programme_loudness(&[&x[0]], Layout::Mono, fs, &mut w1).unwrap();
    let with = programme_loudness(&[&padded], Layout::Mono, fs, &mut w2).unwrap();
    assert!(
        common::within((plain - with).abs(), 1e-12),
        "{plain} {with}"
    );
}

#[test]
fn gating_drops_a_quiet_stretch() {
    let loud = vec![0.01_f64; 20];
    let mut all = loud.clone();
    all.extend(vec![0.0001; 20]);
    let a = integrated_loudness(&loud).unwrap();
    let b = integrated_loudness(&all).unwrap();
    // The quiet blocks are 20 LU below: only the blocks that mix both stretches stay.
    assert!(b < a + 1e-12 && b > a - 1.0, "{a} {b}");
}

#[test]
fn the_meter_does_not_depend_on_the_split_and_follows_the_batch_result() {
    let fs = 48000.0;
    let gains: Vec<f64> = (0..40)
        .map(|k| if k % 9 == 4 { 0.02 } else { 0.4 })
        .collect();
    let x = chans(fs, 2, 440.0, &[1.0, 0.7], &gains);
    let segs = segments_of(&x, Layout::Stereo, fs);
    let mut mom = vec![0.0; 64];
    let mut sho = vec![0.0; 64];
    let nm = momentary_loudness_series(&segs, &mut mom).unwrap();
    let ns = short_term_loudness_series(&segs, &mut sho).unwrap();
    let exact = integrated_loudness(&segs).unwrap();
    let mut results = Vec::new();
    for step in [x[0].len(), 1, 977, 4800, 5001] {
        let mut m = LoudnessMeter::new(Layout::Stereo, fs).unwrap();
        let mut from = 0;
        while from < x[0].len() {
            let to = (from + step).min(x[0].len());
            m.process(&[&x[0][from..to], &x[1][from..to]]).unwrap();
            from = to;
        }
        results.push((
            m.momentary().unwrap(),
            m.short_term().unwrap(),
            m.integrated().unwrap(),
        ));
        if step > 100 {
            // The same bits as the batch series at the last segment.
            assert_eq!(results[0].0.to_bits(), mom[nm - 1].to_bits());
            assert_eq!(results[0].1.to_bits(), sho[ns - 1].to_bits());
            assert!(
                common::within((results[0].2 - exact).abs(), 0.05),
                "{exact}"
            );
        }
    }
    for r in &results {
        assert_eq!(r.0.to_bits(), results[0].0.to_bits());
        assert_eq!(r.1.to_bits(), results[0].1.to_bits());
        assert_eq!(r.2.to_bits(), results[0].2.to_bits());
    }
}

#[test]
fn the_meter_memory_is_fixed_and_silence_gives_minus_infinity() {
    let mut m = LoudnessMeter::new(Layout::Mono, 48000.0_f64).unwrap();
    let z = vec![0.0; 48000];
    for _ in 0..40 {
        m.process(&[&z]).unwrap();
    }
    assert!(m.momentary().unwrap().is_infinite() && m.short_term().unwrap() < 0.0);
    assert!(matches!(m.integrated(), Err(Error::NoValue { .. })));
}

#[test]
fn f32_gives_the_same_loudness_within_its_precision() {
    let x64 = sine(48000.0, 997.0, 0.5, 48000 * 2);
    let x32: Vec<f32> = x64.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let mut w64 = vec![0.0; 32];
    let mut w32 = vec![0.0_f32; 32];
    let a = programme_loudness(&[&x64], Layout::Mono, 48000.0, &mut w64).unwrap();
    let b = programme_loudness(&[&x32], Layout::Mono, 48000.0_f32, &mut w32).unwrap();
    assert!(common::within((a - f64::from(b)).abs(), 1e-3), "{a} {b}");
}

fn invalid<T: core::fmt::Debug>(r: Result<T, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn invalid_inputs_give_errors() {
    let x = vec![0.1_f64; 9600];
    let mut st = [[[0.0_f64; 2]; 2]; 2];
    let mut out = [0.0_f64; 4];
    // sample_rate: zero, NaN, too low.
    for bad in [0.0, f64::NAN, -1.0] {
        invalid(k_weighting_design(bad).map(|_| ()), "sample_rate");
    }
    for bad in [0.0, f64::NAN, -1.0, 4.0] {
        invalid(segment_length(bad), "sample_rate");
    }
    invalid(
        segment_powers(&[&x[..]], &[1.0], 4.0, &mut st, &mut out),
        "sample_rate",
    );
    // weights: too short for the layout; wrong count; negative.
    invalid(
        channel_weights(Layout::Stereo, &mut [0.0_f64; 1]),
        "weights",
    );
    invalid(
        segment_powers(&[&x[..]], &[], 48000.0, &mut st, &mut out),
        "weights",
    );
    invalid(
        segment_powers(&[&x[..]], &[-1.0], 48000.0, &mut st, &mut out),
        "weights",
    );
    // channels: none, unequal, nonfinite.
    invalid(
        segment_powers::<f64>(&[], &[], 48000.0, &mut st, &mut out),
        "channels",
    );
    invalid(
        segment_powers(&[&x[..], &x[..10]], &[1.0, 1.0], 48000.0, &mut st, &mut out),
        "channels",
    );
    let mut bad = x.clone();
    bad[5] = f64::NAN;
    invalid(
        segment_powers(&[&bad[..]], &[1.0], 48000.0, &mut st, &mut out),
        "channels",
    );
    // state, out, input too short.
    invalid(
        segment_powers(&[&x[..]], &[1.0], 48000.0, &mut [], &mut out),
        "weights",
    );
    invalid(
        segment_powers(&[&x[..]], &[1.0], 48000.0, &mut st, &mut [0.0; 1]),
        "out",
    );
    assert!(matches!(
        segment_powers(&[&x[..100]], &[1.0], 48000.0, &mut st, &mut out),
        Err(Error::NoValue { .. })
    ));
    more_invalid(&x, &bad);
}

fn more_invalid(x: &[f64], bad: &[f64]) {
    let mut out = [0.0_f64; 4];
    // power, power_u, window, segments.
    invalid(loudness_from_power(-1.0_f64), "power");
    invalid(loudness_from_power(f64::NAN), "power");
    assert!(matches!(
        loudness_from_power(0.0_f64),
        Err(Error::NoValue { .. })
    ));
    invalid(loudness_from_power_u(0.0_f64, 0.1), "power");
    invalid(loudness_from_power_u(1.0_f64, -0.1), "power_u");
    invalid(windowed_loudness(&[1.0_f64; 4], 0, &mut out), "window");
    invalid(windowed_loudness(&[1.0_f64; 4], 1, &mut [0.0; 2]), "out");
    invalid(windowed_loudness(&[1.0_f64, -1.0], 1, &mut out), "segments");
    invalid(
        integrated_loudness(&[1.0_f64, f64::NAN, 1.0, 1.0]),
        "segments",
    );
    assert!(matches!(
        integrated_loudness(&[1.0_f64; 3]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        integrated_loudness(&[1e-12_f64; 8]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        momentary_loudness_series(&[1.0_f64; 3], &mut out),
        Err(Error::NoValue { .. })
    ));
    // The whole call: layout and channel count differ; the meter.
    invalid(
        programme_loudness(&[x], Layout::Stereo, 48000.0, &mut out),
        "channels",
    );
    invalid(
        LoudnessMeter::<f64>::new(Layout::Mono, 0.0).map(|_| ()),
        "sample_rate",
    );
    let mut m = LoudnessMeter::new(Layout::Mono, 48000.0_f64).unwrap();
    invalid(m.process(&[x, x]), "channels");
    invalid(m.process(&[bad]), "channels");
    assert!(m.momentary().is_err());
}

#[test]
fn the_meter_integrated_loudness_is_within_0_02_lu_of_the_exact_gating() {
    let fs = 48000.0;
    let mut s: u64 = 7;
    let x: Vec<f64> = (0..48000 * 60)
        .map(|i| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let r = f64::from(u32::try_from(s >> 40).unwrap()) / 16_777_216.0 - 0.5;
            let env = if (i / 48000) % 7 < 2 { 0.02 } else { 0.3 };
            env * (r + (0.05 * f64::from(i)).sin())
        })
        .collect();
    let mut seg = vec![0.0; 700];
    let exact = programme_loudness(&[&x[..]], Layout::Mono, fs, &mut seg).unwrap();
    let mut m = LoudnessMeter::new(Layout::Mono, fs).unwrap();
    m.process(&[&x[..]]).unwrap();
    let got = m.integrated().unwrap();
    assert!(
        common::within((got - exact).abs(), 0.02),
        "diff {} exact {exact}",
        got - exact
    );
}

#[test]
fn response_at_each_rate_follows_the_48_khz_response() {
    let reference = k_weighting_design(48000.0_f64).unwrap();
    let cases = [
        (8000.0, 0.030),
        (11025.0, 0.010),
        (16000.0, 0.005),
        (22050.0, 0.003),
        (32000.0, 0.001),
        (44100.0, 0.001),
        (88200.0, 0.002),
        (96000.0, 0.002),
        (192_000.0, 0.002),
    ];
    for (fs, bound) in cases {
        let sos = k_weighting_design(fs).unwrap();
        let top = (0.499 * fs).min(23900.0);
        let mut worst = 0.0_f64;
        for i in 0..200 {
            let f = 20.0 * (top / 20.0).powf(fl(i) / 199.0);
            let a = sos_response_db(&sos, f, fs).unwrap();
            let b = sos_response_db(&reference, f, 48000.0).unwrap();
            worst = worst.max((a - b).abs());
        }
        assert!(common::within(worst, bound), "{fs}: {worst} > {bound}");
    }
}

const LISTED: [(f64, [&str; 6], [&str; 6]); 4] = [
    (
        8000.0,
        [
            "1.313369770197917",
            "-0.9208657706981261",
            "0.2995001309196531",
            "1",
            "-0.4624421239323054",
            "0.1544462543517489",
        ],
        [
            "0.9754775667613648",
            "-1.95095513352273",
            "0.9754775667613648",
            "1",
            "-1.941021768682247",
            "0.9418924809008541",
        ],
    ),
    (
        22050.0,
        [
            "1.478593246163371",
            "-2.176142237953442",
            "0.8625423011752066",
            "1",
            "-1.342790521936156",
            "0.5077838313212915",
        ],
        [
            "0.9941592853710419",
            "-1.988318570742084",
            "0.9941592853710419",
            "1",
            "-1.978397935352163",
            "0.9785147486617762",
        ],
    ),
    (
        44100.0,
        [
            "1.530804238621167",
            "-2.65106424598668",
            "1.169127929522344",
            "1",
            "-1.663721602970567",
            "0.7125895251273987",
        ],
        [
            "0.9995597703162564",
            "-1.999119540632513",
            "0.9995597703162564",
            "1",
            "-1.989169681893314",
            "0.9891990440056926",
        ],
    ),
    (
        96000.0,
        [
            "1.559785834743427",
            "-2.926638774532735",
            "1.378154821154923",
            "1",
            "-1.844549025168841",
            "0.8558509065344559",
        ],
        [
            "1.002494759808105",
            "-2.00498951961621",
            "1.002494759808105",
            "1",
            "-1.995017529264498",
            "0.9950237436193219",
        ],
    ),
];

#[test]
fn coefficients_of_the_design_match_the_listed_values() {
    for (fs, shelf, high_pass) in LISTED {
        let sos = k_weighting_design(fs).unwrap();
        for (got, want) in sos[0].iter().zip(shelf).chain(sos[1].iter().zip(high_pass)) {
            assert!(
                common::within((got - common::num(want)).abs(), 1e-12),
                "{fs}: {got} {want}"
            );
        }
    }
}

#[test]
fn the_pole_angle_constants_match_the_48_khz_poles() {
    // Constants of src/loudness.rs; cos(theta) must equal -a1 / (2 sqrt(a2)) of the table.
    let table = [
        (
            0.156_962_436_773_335_45_f64,
            -1.690_659_293_182_41_f64,
            0.732_480_774_215_85_f64,
        ),
        (
            0.000_180_462_528_568_749_42,
            -1.990_047_454_833_98,
            0.990_072_250_366_21,
        ),
    ];
    for (theta, a1, a2) in table {
        let want = -a1 / (2.0 * a2.sqrt());
        assert!(common::within((theta.cos() - want).abs(), 1e-15));
    }
}

#[test]
fn the_48_khz_design_is_the_table() {
    let sos = k_weighting_design(48000.0_f64).unwrap();
    assert_eq!(sos[0][0].to_bits(), 1.535_124_859_586_97_f64.to_bits());
    assert_eq!(sos[0][5].to_bits(), 0.732_480_774_215_85_f64.to_bits());
    assert_eq!(sos[1][4].to_bits(), (-1.990_047_454_833_98_f64).to_bits());
    assert_eq!(sos[1][5].to_bits(), 0.990_072_250_366_21_f64.to_bits());
}

#[test]
fn at_96000_hz_the_sections_follow_the_two_sections_of_edition_6_within_0_002_db() {
    let fs = 96000.0_f64;
    let ours = k_weighting_design(fs).unwrap();
    let reference = [
        [
            1.559_783_971_667_62,
            -2.926_618_473_637_08,
            1.378_136_383_335_08,
            1.0,
            -1.844_549_025_168_84,
            0.855_850_906_534_456,
        ],
        [
            1.002_492_781_227_33,
            -2.004_985_562_454_65,
            1.002_492_781_227_33,
            1.0,
            -1.995_017_529_264_50,
            0.995_023_743_619_322,
        ],
    ];
    let mut worst = 0.0_f64;
    let mut f = 20.0_f64;
    while f <= 23900.0 {
        let a = sos_response_db(&ours, f, fs).unwrap();
        let b = sos_response_db(&reference, f, fs).unwrap();
        worst = worst.max((a - b).abs());
        f *= 1.01;
    }
    assert!(worst <= 0.002, "largest difference {worst} dB");
}
