//! Replay (routes O and X) and route P checks for time weighting, Lmax and Lpeak.
//!
//! The row format is in the header of `tests/data/time_weighting.tsv`.

#[cfg(test)]
mod common;

use ricemath_acoustics::levels::{
    TIME_CONSTANT_FAST, TIME_CONSTANT_SLOW, exponential_mean_squares, max_time_weighted_level,
    peak_level,
};
use ricemath_acoustics::{Error, Float};

/// `p_i = block[i % len]` for `start <= i < end`, else 0, for `i < n`.
fn signal<T: Float>(n: usize, start: usize, end: usize, block: &[T]) -> Vec<T> {
    (0..n)
        .map(|i| {
            if i >= start && i < end {
                block[i % block.len()]
            } else {
                T::ZERO
            }
        })
        .collect()
}

fn index(field: &str) -> usize {
    field.parse().unwrap()
}

/// Replays one data file; returns (rows, error rows) of each function.
fn replay<T: Float>(text: &str) -> [(usize, usize); 3] {
    let mut counts = [(0, 0); 3];
    let mut failures = Vec::new();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tvariant\targs\terror\to\tscale\tk\tx")
    );
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let a: Vec<&str> = f[2].split(';').collect();
        let number = |s: &str| T::from_f64(common::num(s));
        let (fs, tau, reference) = (number(a[0]), number(a[1]), number(a[2]));
        let block: Vec<T> = a[6..].iter().map(|s| number(s)).collect();
        let p = signal(index(a[3]), index(a[4]), index(a[5]), &block);
        let (which, got) = match f[0] {
            "exponential_mean_squares" => {
                // The variant is the index to read; in the "out" row, the length of `out`.
                let at = index(f[1]);
                let short = f[3] == "InvalidInput:out";
                let mut out = vec![T::ZERO; if short { at } else { p.len() }];
                let r = exponential_mean_squares(&p, fs, tau, &mut out);
                (0, r.map(|()| out[at]))
            }
            "max_time_weighted_level" => (1, max_time_weighted_level(&p, fs, tau, reference)),
            "peak_level" => (2, peak_level(&p, reference)),
            other => panic!("unknown function {other}"),
        };
        counts[which].0 += 1;
        if f[3] != "-" {
            counts[which].1 += 1;
            let ok = match f[3].strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{line}: got {got:?}"));
            }
            continue;
        }
        let (o, x) = (common::num(f[4]), common::num(f[7]));
        let bound = common::num(f[6]) * common::eps::<T>() * common::num(f[5]);
        match got.map(Float::to_f64) {
            Ok(y) => {
                if !common::within((y - o).abs(), bound) {
                    failures.push(format!("route O: {line}: got {y:e}, bound {bound:e}"));
                }
                if !common::within((y - x).abs(), bound + (x - o).abs()) {
                    failures.push(format!("route X: {line}: got {y:e}"));
                }
            }
            Err(e) => failures.push(format!("{line}: got the error {e:?}")),
        }
    }
    common::finish("time_weighting", &failures);
    counts
}

/// (rows, error rows) of the three functions, as `gen_time_weighting.py` lists them.
const COUNTS: [(usize, usize); 3] = [(73, 13), (56, 16), (68, 8)];

#[test]
fn replay_f64() {
    let counts = replay::<f64>(include_str!("data/time_weighting.tsv"));
    assert_eq!(counts, COUNTS);
}

#[test]
fn replay_f32() {
    let counts = replay::<f32>(include_str!("data/time_weighting_f32.tsv"));
    assert_eq!(counts, COUNTS);
}

fn constant_pressure<T: Float>() {
    for tau in [TIME_CONSTANT_FAST, TIME_CONSTANT_SLOW] {
        let tau = T::from_f64(tau);
        let fs = T::from_f64(8000.0);
        let p = T::from_f64(0.5);
        let mut out = [T::ZERO; 64];
        exponential_mean_squares(&[p; 64], fs, tau, &mut out).unwrap();
        let g = -Float::exp_m1(-1.0 / (8000.0 * tau.to_f64()));
        let mut rest = 1.0;
        for y in out {
            rest *= 1.0 - g;
            let want = 0.25 * (1.0 - rest);
            // The closed form subtracts from 1: its error is absolute, not relative.
            let bound = 64.0 * common::eps::<T>() * 0.25;
            assert!(common::within((y.to_f64() - want).abs(), bound));
        }
    }
}

#[test]
fn constant_pressure_follows_the_closed_form() {
    constant_pressure::<f64>();
    constant_pressure::<f32>();
}

#[test]
fn doubling_adds_and_peak_is_not_below_max() {
    let p = [0.1_f64, -0.3, 0.2, -0.5, 0.0, 0.4];
    let double: Vec<f64> = p.iter().map(|v| 2.0 * v).collect();
    let step = 20.0 * Float::log10(2.0_f64);
    let reference = 2e-5;
    for tau in [TIME_CONSTANT_FAST, TIME_CONSTANT_SLOW] {
        let max = max_time_weighted_level(&p, 48_000.0, tau, reference).unwrap();
        let max2 = max_time_weighted_level(&double, 48_000.0, tau, reference).unwrap();
        assert!(common::within((max2 - max - step).abs(), 1e-12));
        let peak = peak_level(&p, reference).unwrap();
        let peak2 = peak_level(&double, reference).unwrap();
        assert!(common::within((peak2 - peak - step).abs(), 1e-12));
        assert!(peak >= max);
    }
}

#[test]
fn large_f32_pressures_and_longer_out() {
    // The square of 1e20 is above the largest f32: the levels scale, the mean squares cannot.
    let p = [1e20_f32; 4];
    assert!(max_time_weighted_level(&p, 8.0, 1.0, 1.0).is_ok());
    let mut out = [7.0_f32; 5];
    let r = exponential_mean_squares(&p, 8.0, 1.0, &mut out);
    assert!(matches!(r, Err(Error::NoValue { .. })));
    exponential_mean_squares(&[0.0_f32; 4], 8.0, 1.0, &mut out).unwrap();
    assert_eq!(
        out.map(f32::to_bits),
        [0.0_f32, 0.0, 0.0, 0.0, 7.0].map(f32::to_bits)
    );
}
