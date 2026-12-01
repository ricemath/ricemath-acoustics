//! Tests of the air functions (seed): the replay of every fixture row with the routes O and X,
//! and the route P properties of the ideal gas.

#[cfg(test)]
mod common;

use ricemath_acoustics::Float;
use ricemath_acoustics::air::{
    air_density, characteristic_impedance_air, speed_of_sound_air, wavelength,
};

fn counts(r: &common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    [
        counts(&common::replay::<T, _>("speed_of_sound_air", |_, a| {
            speed_of_sound_air(a[0])
        })),
        counts(&common::replay::<T, _>("air_density", |_, a| {
            air_density(a[0], a[1])
        })),
        counts(&common::replay::<T, _>(
            "characteristic_impedance_air",
            |_, a| characteristic_impedance_air(a[0], a[1]),
        )),
        counts(&common::replay::<T, _>("wavelength", |_, a| {
            wavelength(a[0], a[1])
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(12, 4), (32, 8), (32, 8), (13, 8)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(12, 4), (32, 8), (32, 8), (13, 9)]);
}

/// Route P: the speed goes with the square root of the temperature and does not depend on the
/// pressure; the density goes with p / T; the impedance is the density times the speed.
#[test]
fn ideal_gas_scaling() {
    let c1 = speed_of_sound_air(250.0_f64).unwrap();
    let c4 = speed_of_sound_air(1000.0_f64).unwrap();
    assert!(common::close(c4, 2.0 * c1, 4.0));
    let r = air_density(300.0_f64, 2e5).unwrap() / air_density(300.0_f64, 1e5).unwrap();
    assert!(common::close(r, 2.0, 4.0));
    for t in [180.0_f32, 293.15, 500.0] {
        let z = characteristic_impedance_air(t, 101_325.0).unwrap();
        let rc = air_density(t, 101_325.0).unwrap() * speed_of_sound_air(t).unwrap();
        assert!(common::close(z, rc, 8.0));
    }
    let c = speed_of_sound_air(293.15_f64).unwrap();
    assert!(Float::abs(c - 343.236) < 1e-3);
    assert!(common::close(wavelength(c, c / 4.0).unwrap(), 4.0, 2.0));
}
