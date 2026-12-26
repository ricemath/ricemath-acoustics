//! Tests of `whole_task::level_sum_and_distance`: the worked examples of the row, equality with
//! the direct calls, and the errors.

use ricemath_acoustics::Error;
use ricemath_acoustics::db::{db_from_amplitude_ratio, db_sum};
use ricemath_acoustics::uncertain::Measured;
use ricemath_acoustics::whole_task::{level_sum_and_distance, level_sum_and_distance_u};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

/// Replays `tests/data/whole_task.tsv`; its first two rows are the worked examples of the row.
#[test]
fn replay_reference_rows() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/whole_task.tsv");
    let text = std::fs::read_to_string(path).unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let levels: Vec<f64> = f[1].split(';').map(|x| x.parse().unwrap()).collect();
        let r = level_sum_and_distance(&levels, num(2), num(3)).unwrap();
        assert!(near(r.level_sum, num(4)), "{line}");
        assert!(near(r.attenuation, num(5)), "{line}");
        assert!(near(r.level, num(6)), "{line}");
        assert_eq!(r.loudest, f[7].parse::<usize>().unwrap(), "{line}");
        assert!(near(r.above_loudest, num(8)), "{line}");
        rows += 1;
    }
    assert_eq!(rows, 5);
}

#[test]
fn fields_equal_direct_calls_bitwise() {
    let l = [61.5_f64, 74.25, 74.25, 50.0];
    let r = level_sum_and_distance(&l, 3.0, 17.0).unwrap();
    let s = db_sum(&l).unwrap();
    let a = db_from_amplitude_ratio(17.0_f64 / 3.0).unwrap();
    assert_eq!(r.level_sum.to_bits(), s.to_bits());
    assert_eq!(r.attenuation.to_bits(), a.to_bits());
    assert_eq!(r.level.to_bits(), (s - a).to_bits());
    assert_eq!(r.loudest, 1);
    assert_eq!(r.above_loudest.to_bits(), (s - 74.25_f64).to_bits());
    let f = level_sum_and_distance(&[60.0_f32], 1.0, 2.0).unwrap();
    assert!(f.above_loudest.abs() < 1e-6);
}

fn name_of(e: &Result<impl Sized, Error>) -> &'static str {
    match *e {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "novalue",
        Err(_) => "other",
        Ok(_) => "ok",
    }
}

#[test]
fn bad_inputs_name_the_argument() {
    let ok = [80.0_f64];
    assert_eq!(
        name_of(&level_sum_and_distance::<f64>(&[], 1.0, 1.0)),
        "levels"
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            name_of(&level_sum_and_distance(&[80.0, bad], 1.0, 1.0)),
            "levels"
        );
        assert_eq!(
            name_of(&level_sum_and_distance(&ok, bad, 1.0)),
            "reference_distance"
        );
        assert_eq!(name_of(&level_sum_and_distance(&ok, 1.0, bad)), "distance");
    }
    for bad in [0.0_f64, -1.0] {
        assert_eq!(
            name_of(&level_sum_and_distance(&ok, bad, 1.0)),
            "reference_distance"
        );
        assert_eq!(name_of(&level_sum_and_distance(&ok, 1.0, bad)), "distance");
    }
}

#[test]
fn overflow_gives_no_value() {
    let e = level_sum_and_distance(&[80.0_f64], f64::MIN_POSITIVE, f64::MAX);
    assert_eq!(name_of(&e), "novalue");
}

#[test]
fn uncertain_form_matches_plain_and_derivatives() {
    let l = [
        Measured::new(85.0_f64, 1.0).unwrap(),
        Measured::new(88.0, 0.5).unwrap(),
        Measured::exact(80.0),
    ];
    let rd = Measured::new(1.0, 0.1).unwrap();
    let d = Measured::new(10.0, 0.5).unwrap();
    let u = level_sum_and_distance_u(&l, rd, d).unwrap();
    let p = level_sum_and_distance(&[85.0_f64, 88.0, 80.0], 1.0, 10.0).unwrap();
    assert_eq!(u.level.value.to_bits(), p.level.to_bits());
    assert_eq!(u.loudest, p.loudest);
    let ln10 = 10.0_f64.ln();
    let t: f64 = [85.0_f64, 88.0, 80.0]
        .iter()
        .map(|x| 10f64.powf(x / 10.0))
        .sum();
    let w0 = 10f64.powf(8.5) / t;
    let w1 = 10f64.powf(8.8) / t;
    let a = 20.0 / (ln10 * 10.0) * 0.5;
    let b = 20.0 / (ln10 * 1.0) * 0.1;
    let want = ((w0 * 1.0).powi(2) + (w1 * 0.5).powi(2) + a * a + b * b).sqrt();
    assert!(near(u.level.std_dev, want));
    assert!(near(u.attenuation.std_dev, (a * a + b * b).sqrt()));
    let bad = Measured::exact(f64::NAN);
    assert!(level_sum_and_distance_u(&[bad], rd, d).is_err());
    assert!(level_sum_and_distance_u(&[], rd, d).is_err());
}
