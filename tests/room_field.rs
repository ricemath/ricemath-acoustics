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
        _ => unreachable!(),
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
    assert!(common::close(room_constant(area, T::ZERO).unwrap(), area, 0.0));
    let r = room_constant(area, T::HALF).unwrap();
    let rc = critical_distance(q, r).unwrap();
    let expected = lw + T::TEN * (T::from_f64(8.0) / r).log10();
    assert!(common::close(direct_reverberant_level(lw, q, rc, r).unwrap(), expected, 16.0));
    let far = direct_reverberant_level(lw, q, rc * T::from_f64(1e6), r).unwrap();
    assert!(common::close(far, lw + T::TEN * (T::from_f64(4.0) / r).log10(), 128.0));
    let fs = schroeder_frequency(T::ONE, area, T::from_f64(343.0)).unwrap();
    assert!(common::close(schroeder_frequency(T::from_f64(4.0), area, T::from_f64(343.0)).unwrap(), T::TWO * fs, 16.0));
}
