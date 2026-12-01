//! Room field helpers: independent oracle replay and diffuse-field identities.
#[cfg(test)]
mod common;

use ricemath_acoustics::room::{
    critical_distance, direct_reverberant_level, room_constant, schroeder_frequency,
};
use ricemath_acoustics::{Error, Float};

fn evaluate<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "room_constant" => room_constant(a[0], a[1]),
        "critical_distance" => critical_distance(a[0], a[1]),
        "direct_reverberant_level" => direct_reverberant_level(a[0], a[1], a[2], a[3]),
        "schroeder_frequency" => schroeder_frequency(a[0], a[1], a[2]),
        _ => Err(Error::NoValue {
            reason: "unknown fixture function",
        }),
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}

fn properties<T: Float>() {
    let (area, q, lw) = (T::from_f64(40.0), T::TWO, T::from_f64(90.0));
    assert!(common::close(
        room_constant(area, T::ZERO).unwrap(),
        area,
        0.0
    ));
    let r = room_constant(area, T::HALF).unwrap();
    let rc = critical_distance(q, r).unwrap();
    let expected = lw + T::TEN * (T::from_f64(8.0) / r).log10();
    assert!(common::close(
        direct_reverberant_level(lw, q, rc, r).unwrap(),
        expected,
        16.0
    ));
    let far = direct_reverberant_level(lw, q, rc * T::from_f64(1e8), r).unwrap();
    assert!(common::close(
        far,
        lw + T::TEN * (T::from_f64(4.0) / r).log10(),
        128.0
    ));
    let fs = schroeder_frequency(T::ONE, area, T::from_f64(343.0)).unwrap();
    assert!(common::close(
        schroeder_frequency(T::from_f64(4.0), area, T::from_f64(343.0)).unwrap(),
        T::TWO * fs,
        16.0
    ));
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 4];
    let mut errors = [0; 4];
    let mut x_counts = [0; 4];
    let names = [
        "room_constant",
        "critical_distance",
        "direct_reverberant_level",
        "schroeder_frequency",
    ];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1).flat_map(|l| {
        let mut cells = l.split('\t');
        let name = cells.next().unwrap();
        cells.map(move |case| format!("{name}|{case}"))
    }) {
        let r: Vec<_> = line.split('|').collect();
        assert_eq!(r.len(), 9);
        let index = names.iter().position(|n| *n == r[0]).unwrap();
        counts[index] += 1;
        let a = common::args::<T>(r[2]);
        let result = evaluate(r[0], &a);
        if r[3] == "-" {
            let y = result.unwrap().to_f64();
            let o = common::num(r[4]);
            let bound = common::num(r[7]) * common::eps::<T>() * common::num(r[6]);
            assert!(common::within((y - o).abs(), bound), "route O: {line}: {y}");
            if let Some(x) = common::opt(r[8]) {
                x_counts[index] += 1;
                assert!(
                    common::within((y - x).abs(), bound + (x - o).abs()),
                    "route X: {line}: {y}"
                );
            }
        } else {
            errors[index] += 1;
            if let Some(want) = r[3].strip_prefix("InvalidInput:") {
                assert!(
                    matches!(result, Err(Error::InvalidInput { name, .. }) if name == want),
                    "{line}: {result:?}"
                );
            } else {
                assert_eq!(r[3], "NoValue");
                assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{line}: {result:?}"
                );
            }
        }
    }
    assert_eq!(counts, [42, 42, 52, 48]);
    assert_eq!(errors, [12, 11, 21, 17]);
    assert!(x_counts.iter().all(|n| *n >= 30));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/room_field.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/room_field_f32.tsv"));
}
