//! Tests for humid air mixture functions.

#[cfg(test)]
mod common;

use ricemath_acoustics::Float;
use ricemath_acoustics::air::{
    air_density, heat_capacity_ratio_humid_air, humid_air_density, molar_mass_humid_air,
    speed_of_sound_air, speed_of_sound_humid_air,
};

fn table(name: &str) -> common::Table {
    use std::fs;
    let path = [env!("CARGO_MANIFEST_DIR"), "tests", "data", name]
        .iter()
        .collect::<std::path::PathBuf>();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns = lines
        .next()
        .unwrap()
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows = lines
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect();
    common::Table {
        name: name.to_string(),
        columns,
        rows,
    }
}

fn replay<T: Float>(name: &str) {
    replay_rows::<T>(&table(name));
}

fn replay_rows<T: Float>(t: &common::Table) {
    let (cf, ca, ce, co, cs, ck, cx) = (
        t.col("function"),
        t.col("args"),
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let mut counts = [0_usize; 4];
    for row in &t.rows {
        replay_row::<T>(row, (cf, ca, ce, co, cs, ck, cx), &mut counts);
    }
    assert_eq!(counts[0], 128, "unexpected row count: {counts:?}");
    assert_eq!(counts[1], 8, "unexpected error count: {counts:?}");
    assert_eq!(counts[2], 120, "unexpected route X count: {counts:?}");
}

fn replay_row<T: Float>(row: &[String], cols: (usize, usize, usize, usize, usize, usize, usize), counts: &mut [usize; 4]) {
    let (cf, ca, ce, co, cs, ck, cx) = cols;
    let f = row[cf].as_str();
        let mut a = common::args::<T>(&row[ca]);
        if a.is_empty() && f == "molar_mass_humid_air" {
            a.push(T::from_f64(-0.01));
        }
        if a.is_empty() && f == "heat_capacity_ratio_humid_air" {
            a.push(T::from_f64(-0.01));
        }
        if a.is_empty() && f == "speed_of_sound_humid_air" {
            a.extend([T::from_f64(200.0), T::from_f64(-0.01)]);
        }
        if a.is_empty() && f == "humid_air_density" {
            a.extend([
                T::from_f64(200.0),
                T::from_f64(50_000.0),
                T::from_f64(-0.01),
            ]);
        }
        let result = match f {
            "molar_mass_humid_air" => molar_mass_humid_air(a[0]),
            "heat_capacity_ratio_humid_air" => heat_capacity_ratio_humid_air(a[0]),
            "speed_of_sound_humid_air" => speed_of_sound_humid_air(a[0], a[1]),
            "humid_air_density" => humid_air_density(a[0], a[1], a[2]),
            other => panic!("unknown function {other}"),
        };
        counts[0] += 1;
        let error = row[ce].as_str();
        if error == "-" {
            let y = result.unwrap().to_f64();
            let o = common::num(&row[co]);
            let scale = common::num(&row[cs]);
            let k = common::num(&row[ck]);
            assert!(
                common::within((y - o).abs(), k * common::eps::<T>() * scale),
                "{f} {row:?}: {y} vs {o}"
            );
            if row[cx] != "-" {
                counts[2] += 1;
                let x = common::num(&row[cx]);
                assert!(common::within(
                    (y - x).abs(),
                    k * common::eps::<T>() * scale + (x - o).abs()
                ));
            }
        } else {
            counts[1] += 1;
            assert!(
                matches!(
                    (result, error),
                    (Err(ricemath_acoustics::Error::NoValue { .. }), "NoValue")
                        | (
                            Err(ricemath_acoustics::Error::InvalidInput {
                                name: "vapour_fraction",
                                ..
                            }),
                            "InvalidInput:vapour_fraction"
                        )
                        | (
                            Err(ricemath_acoustics::Error::InvalidInput {
                                name: "temperature",
                                ..
                            }),
                            "InvalidInput:temperature"
                        )
                        | (
                            Err(ricemath_acoustics::Error::InvalidInput {
                                name: "pressure",
                                ..
                            }),
                            "InvalidInput:pressure"
                        )
                ),
                "{f} {row:?}"
            );
        }
    }
}

#[test]
fn oracle_and_numpy_f64() {
    replay::<f64>("humid_air.tsv");
}

#[test]
fn oracle_and_numpy_f32() {
    replay::<f32>("humid_air_f32.tsv");
}

#[test]
fn mixture_properties_and_dry_limit() {
    for t in [200.0_f64, 293.15, 400.0] {
        assert!(common::close(
            speed_of_sound_humid_air(t, 0.0).unwrap(),
            speed_of_sound_air(t).unwrap(),
            8.0
        ));
        for p in [50_000.0, 101_325.0, 200_000.0] {
            assert!(common::close(
                humid_air_density(t, p, 0.0).unwrap(),
                air_density(t, p).unwrap(),
                8.0
            ));
            let c0 = speed_of_sound_humid_air(t, 0.0).unwrap();
            let c1 = speed_of_sound_humid_air(t, 1.0).unwrap();
            let r0 = humid_air_density(t, p, 0.0).unwrap();
            let r1 = humid_air_density(t, p, 1.0).unwrap();
            assert!(c1 > c0 && r1 < r0);
        }
    }
}
