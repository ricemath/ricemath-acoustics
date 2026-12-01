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
        _ => panic!("unknown fixture function {function}"),
    }
}

fn properties<T: Float>() {
    let check = |a, b, k| assert!(common::close::<T>(a, b, k));
    let (area, q, lw) = (T::from_f64(40.0), T::TWO, T::from_f64(90.0));
    check(room_constant(area, T::ZERO).unwrap(), area, 0.0);
    let r = room_constant(area, T::HALF).unwrap();
    let rc = critical_distance(q, r).unwrap();
    let level = |distance| direct_reverberant_level(lw, q, distance, r).unwrap();
    let diffuse = |factor| lw + T::TEN * (T::from_f64(factor) / r).log10();
    check(level(rc), diffuse(8.0), 16.0);
    check(level(rc * T::from_f64(1e8)), diffuse(4.0), 128.0);
    let frequency = |time| schroeder_frequency(time, area, T::from_f64(343.0)).unwrap();
    check(
        frequency(T::from_f64(4.0)),
        T::TWO * frequency(T::ONE),
        16.0,
    );
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 4];
    let mut errors = [0; 4];
    let mut x_counts = [0; 4];
    let lines = text.lines().filter(|l| !l.starts_with('#')).skip(1);
    for (index, line) in lines.enumerate() {
        let mut cells = line.split('\t');
        let function = cells.next().unwrap();
        for case in cells {
            let r: Vec<_> = case.split('|').collect();
            assert_eq!(r.len(), 8);
            counts[index] += 1;
            let a = common::args::<T>(r[1]);
            let result = evaluate(function, &a);
            if r[2] == "-" {
                let y = result.unwrap().to_f64();
                let o = common::num(r[3]);
                let bound = common::num(r[6]) * common::eps::<T>() * common::num(r[5]);
                assert!(common::within((y - o).abs(), bound), "route O: {line}: {y}");
                if let Some(x) = common::opt(r[7]) {
                    x_counts[index] += 1;
                    assert!(
                        common::within((y - x).abs(), bound + (x - o).abs()),
                        "route X: {line}: {y}"
                    );
                }
            } else {
                errors[index] += 1;
                let valid = match r[2].strip_prefix("InvalidInput:") {
                    Some(want) => {
                        matches!(result, Err(Error::InvalidInput { name, .. }) if name == want)
                    }
                    None => r[2] == "NoValue" && matches!(result, Err(Error::NoValue { .. })),
                };
                assert!(valid, "{function}: {case}: {result:?}");
            }
        }
    }
    assert_eq!(counts, [42, 42, 52, 48]);
    assert_eq!(errors, [12, 11, 21, 17]);
    assert!(x_counts.iter().all(|n| *n >= 30));
}

#[test]
fn replay_f64() {
    properties::<f64>();
    replay::<f64>(include_str!("data/room_field.tsv"));
}

#[test]
fn replay_f32() {
    properties::<f32>();
    replay::<f32>(include_str!("data/room_field_f32.tsv"));
}
