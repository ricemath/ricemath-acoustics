//! Weighted fractional-octave band levels, oracle replay, and aggregation properties.

#[cfg(test)]
mod common;

use ricemath_acoustics::weighting::{weighted_band_levels, weighted_total_level};
use ricemath_acoustics::{Error, Float, Weighting};

fn replay<T: Float>(name: &str) -> usize {
    let path = format!(
        "weighted_bands{suffix}.tsv",
        suffix = if T::MANTISSA_DIGITS == 24 { "_f32" } else { "" }
    );
    let text = std::fs::read_to_string(
        [env!("CARGO_MANIFEST_DIR"), "tests", "data", &path]
            .iter()
            .collect::<std::path::PathBuf>(),
    )
    .unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<String> = lines
        .next()
        .unwrap()
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows: Vec<Vec<String>> = lines
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    let table = common::Table {
        name: path,
        columns,
        rows,
    };
    let fi = table.col("function");
    let vi = table.col("variant");
    let ai = table.col("args");
    let mut count = 0;
    for row in &table.rows {
        if row[fi] != name {
            continue;
        }
        let a = common::args::<T>(&row[ai]);
        let weighting = common::weighting(&row[vi]);
        let frac = common::uint(a[0]);
        let first = common::int(a[1]);
        let n = common::uint(a[2]) as usize;
        replay_row::<T>(name, row, &table.rows, &a, weighting, frac, first, n);
        count += 1;
    }
    count
}

fn replay_row<T: Float>(
    name: &str,
    row: &[String],
    rows: &[Vec<String>],
    args: &[T],
    weighting: Weighting,
    fraction: u32,
    first_index: i32,
    count: usize,
) {
    let levels = &args[3..3 + count];
    if name == "weighted_total_level" {
        check_total_row::<T>(row, weighting, fraction, first_index, levels);
    } else {
        check_band_row::<T>(row, rows, weighting, fraction, first_index, levels);
    }
}

fn check_total_row<T: Float>(
    row: &[String],
    weighting: Weighting,
    fraction: u32,
    first_index: i32,
    levels: &[T],
) {
    let got = weighted_total_level(weighting, fraction, first_index, levels);
    if row[3] == "-" {
        let y = got.unwrap();
        let bound = common::num(&row[6]) * common::eps::<T>() * common::num(&row[5]);
        assert!(
            common::within((y.to_f64() - common::num(&row[4])).abs(), bound),
            "{row:?} got {y}"
        );
        if row[7] != "-" {
            assert!((y.to_f64() - common::num(&row[7])).abs() <= 2e-3);
        }
    } else {
        assert!(matches!(
            got,
            Err(Error::InvalidInput { .. } | Error::NoValue { .. })
        ));
    }
}

fn check_band_row<T: Float>(
    row: &[String],
    rows: &[Vec<String>],
    weighting: Weighting,
    fraction: u32,
    first_index: i32,
    levels: &[T],
) {
    let mut out = vec![T::ZERO; levels.len()];
    weighted_band_levels(weighting, fraction, first_index, levels, &mut out).unwrap();
    for (i, y) in out.iter().enumerate() {
        let target = first_index + i32::try_from(i).unwrap();
        let expected = rows
            .iter()
            .find(|r| {
                r[0] == "weighted_band_levels"
                    && r[1] == row[1]
                    && r[2].split(';').nth(1).and_then(|v| v.parse::<i32>().ok()) == Some(target)
                    && r[2].split(';').nth(3).and_then(|v| v.parse::<f64>().ok())
                        == levels.get(i).map(|v| {
                            if T::MANTISSA_DIGITS == 24 {
                                f64::from(v.to_f64() as f32)
                            } else {
                                v.to_f64()
                            }
                        })
            })
            .unwrap();
        let bound = common::num(&expected[6]) * common::eps::<T>() * common::num(&expected[5]);
        assert!(
            common::within((y.to_f64() - common::num(&expected[4])).abs(), bound),
            "{expected:?} got {y}"
        );
    }
}

#[test]
fn oracle_rows_f64() {
    assert!(replay::<f64>("weighted_total_level") > 0);
    assert!(replay::<f64>("weighted_band_levels") > 0);
}

#[test]
fn oracle_rows_f32() {
    assert!(replay::<f32>("weighted_total_level") > 0);
    assert!(replay::<f32>("weighted_band_levels") > 0);
}

#[test]
fn aggregation_properties_and_errors() {
    let levels = [-12.0_f64, 3.0, 8.0];
    let total = weighted_total_level(Weighting::Z, 3, -1, &levels).unwrap();
    assert!((total - ricemath_acoustics::db_sum(&levels).unwrap()).abs() < 1e-12);
    let shifted = [5.0, 20.0, 25.0];
    assert!(
        (weighted_total_level(Weighting::Z, 3, -1, &shifted).unwrap() - total - 17.0).abs() < 1e-12
    );
    assert!(weighted_total_level(Weighting::Z, 3, -1, &levels).unwrap() >= 8.0);
    let mut short = [];
    assert!(matches!(
        weighted_band_levels(Weighting::Z, 0, 0, &levels, &mut short),
        Err(Error::InvalidInput {
            name: "fraction",
            ..
        })
    ));
    assert!(matches!(
        weighted_total_level::<f64>(Weighting::Z, 3, 0, &[]),
        Err(Error::InvalidInput {
            name: "band_levels",
            ..
        })
    ));
    assert!(matches!(
        weighted_band_levels(Weighting::Z, 3, 0, &levels, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!((weighted_total_level(Weighting::Z, 3, 0, &[4.0]).unwrap() - 4.0).abs() < 1e-12);
}
