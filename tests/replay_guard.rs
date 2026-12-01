//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::{Table, opt};
use ricemath_acoustics::db::{db_difference, db_mean, db_sum};
use ricemath_acoustics::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("db_sum", |_, a| db_sum(a).map(|v| v * (1.0 + 1e-12)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("db_difference", |_, a| {
        db_difference(a[0], a[1]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("db_mean", |_, a| {
        if a.is_empty() {
            return Ok(0.0);
        }
        db_mean(a)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("db_difference", |_, a| {
        db_difference(a[0], a[1]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

/// The textbook sum `10 log10(sum 10^(L / 10))` overflows at 3500 dB in f64: the rows reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_sum() {
    common::replay::<f64, _>("db_sum", |_, a| {
        db_sum(a)?;
        let s: f64 = a.iter().map(|l| 10f64.powf(l / 10.0)).sum();
        Ok(10.0 * s.log10())
    });
}

/// The textbook mean `10 log10(mean of 10^(L / 10))` loses the digits of a mean near 0 dB.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_mean() {
    common::replay::<f64, _>("db_mean", |_, a| {
        db_mean(a)?;
        let m = a.iter().fold(f64::NEG_INFINITY, |x, &y| x.max(y));
        let n: f64 = a.iter().map(|_| 1.0).sum();
        let s: f64 = a.iter().map(|l| 10f64.powf((l - m) / 10.0)).sum();
        Ok(m + 10.0 * (s / n).log10())
    });
}

type Key = (String, String, Vec<u64>);

/// The fixture result of each row, by (function, variant, bits of the arguments).
struct Oracle {
    map: HashMap<Key, Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, a, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("args"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&r[a])
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = match opt(&r[o]) {
                Some(x) => Ok(x),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), r[v].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, variant: &str, args: &[T]) -> Result<T, Error> {
        let key = (
            function.to_string(),
            variant.to_string(),
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(T::from_f64(*x)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, a| oracle.get(function, v, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 35);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 35);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    let a = t.col("args");
    for r in &t.rows {
        for v in common::args::<f64>(&r[a]) {
            let back = <f32 as Float>::from_f64(v).to_f64();
            assert!(v.is_nan() || back.to_bits() == v.to_bits(), "{v}");
        }
    }
}

/// The variant texts of the fixture name valid band fields, weightings and decay ranges.
#[test]
fn variants_parse() {
    let t = Table::read::<f64>();
    let (f, v) = (t.col("function"), t.col("variant"));
    let band = ricemath_acoustics::Band {
        lower: 1.0_f64,
        centre: 2.0,
        upper: 3.0,
    };
    for r in &t.rows {
        match r[f].as_str() {
            "band_edges" => assert!(common::band_field(&r[v], band) >= 1.0),
            "frequency_weighting" => {
                common::weighting(&r[v]);
            }
            "decay_time" => {
                common::decay_range(&r[v]);
            }
            _ => assert_eq!(r[v], "-"),
        }
    }
}
