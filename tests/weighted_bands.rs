//! Weighted fractional-octave band levels, oracle replay, and aggregation properties.

#[cfg(test)]
mod common;

use ricemath_acoustics::weighting::{weighted_band_levels, weighted_total_level};
use ricemath_acoustics::{Error, Float, Weighting};

#[expect(
    clippy::too_many_lines,
    reason = "fixture replay checks two function row shapes"
)]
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
    let ei = table.col("error");
    let oi = table.col("o");
    let si = table.col("scale");
    let ki = table.col("k");
    let xi = table.col("x");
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
        let levels = &a[3..3 + n];
        if name == "weighted_total_level" {
            let got = weighted_total_level(weighting, frac, first, levels);
            if row[ei] == "-" {
                let y = got.unwrap();
                let bound = common::num(&row[ki]) * common::eps::<T>() * common::num(&row[si]);
                assert!(
                    common::within((y.to_f64() - common::num(&row[oi])).abs(), bound),
                    "{row:?}: {y}"
                );
                if row[xi] != "-" {
                    assert!((y.to_f64() - common::num(&row[xi])).abs() <= 2e-3);
                }
            } else {
                assert!(matches!(
                    got,
                    Err(Error::InvalidInput { .. } | Error::NoValue { .. })
                ));
            }
        } else {
            let mut out = vec![T::ZERO; n];
            weighted_band_levels(weighting, frac, first, levels, &mut out).unwrap();
            for (i, y) in out.iter().enumerate() {
                let value_row = table
                    .rows
                    .iter()
                    .find(|candidate| {
                        candidate[fi] == name
                            && candidate[vi] == row[vi]
                            && candidate[ai] == row[ai]
                            && candidate[4] == row[4]
                    })
                    .unwrap();
                let expected = common::num(&value_row[oi]);
                let bound =
                    common::num(&value_row[ki]) * common::eps::<T>() * common::num(&value_row[si]);
                assert!(
                    common::within((y.to_f64() - expected).abs(), bound),
                    "band {i}: {value_row:?} got {y}"
                );
            }
        }
        count += 1;
    }
    count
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
