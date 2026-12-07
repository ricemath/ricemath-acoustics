//! Fixture replay and route P properties for fractional-octave bands.

#[cfg(test)]
mod common;

use ricemath_acoustics::bands::{band_edges, band_index, exact_centre_frequency};
use ricemath_acoustics::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let r = common::replay::<T, _>("exact_centre_frequency", |_, a| {
        exact_centre_frequency(common::uint(a[0]), common::int(a[1]))
    });
    let centre = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("band_edges", |v, a| {
        band_edges(common::uint(a[0]), common::int(a[1])).map(|b| common::band_field(v, b))
    });
    let edges = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("band_index", |_, a| {
        band_index(common::uint(a[0]), a[1]).map(T::from_i32)
    });
    [centre, edges, (r.rows, r.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(56, 4), (168, 12), (82, 5)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(56, 7), (168, 21), (78, 5)]);
}

fn joined_edges_and_round_trips<T: Float>() {
    for b in [1, 3, 6, 12] {
        for x in -20..=20 {
            let band = band_edges::<T>(b, x).unwrap();
            let next = band_edges::<T>(b, x + 1).unwrap();
            assert!(common::close(band.upper, next.lower, 64.0));
            let centre = exact_centre_frequency::<T>(b, x).unwrap();
            assert_eq!(band_index(b, centre), Ok(x));
            // band_index compares with the exact edges (finding F6): a rounded edge is in one
            // of the two bands that meet there, and 64 eps away from it the band is fixed.
            let lower = band_index(b, band.lower).unwrap();
            assert!(lower == x || lower == x - 1, "lower edge b={b} x={x}");
            let upper = band_index(b, band.upper).unwrap();
            assert!(upper == x || upper == x + 1, "upper edge b={b} x={x}");
            let step = T::from_u32(64) * T::EPSILON;
            assert_eq!(band_index(b, band.lower * (T::ONE + step)), Ok(x));
            assert_eq!(band_index(b, band.lower * (T::ONE - step)), Ok(x - 1));
            assert_eq!(band_index(b, band.upper * (T::ONE - step)), Ok(x));
            assert_eq!(band_index(b, band.upper * (T::ONE + step)), Ok(x + 1));
        }
    }
}

#[test]
fn joined_edges_and_round_trips_f64() {
    joined_edges_and_round_trips::<f64>();
}

#[test]
fn joined_edges_and_round_trips_f32() {
    joined_edges_and_round_trips::<f32>();
}

#[test]
fn geometric_mean_and_octave_span() {
    let octave = Float::exp10(0.3_f64);
    for b in [1, 3, 6, 12] {
        for x in -20..=20 {
            let band = band_edges::<f64>(b, x).unwrap();
            let mean = Float::sqrt(band.lower * band.upper);
            assert!(common::within((band.centre - mean).abs(), 1e-14 * mean));
            let shifted = exact_centre_frequency::<f64>(b, x + i32::try_from(b).unwrap()).unwrap();
            assert!(common::close(shifted / band.centre, octave, 64.0));
            let single = band_edges::<f32>(b, x).unwrap();
            for (a, d) in [
                (single.lower, band.lower),
                (single.centre, band.centre),
                (single.upper, band.upper),
            ] {
                assert!(common::within(
                    (f64::from(a) - d).abs(),
                    64.0 * f64::from(f32::EPSILON) * d,
                ));
            }
        }
    }
}

#[test]
fn input_order_and_unrepresentable_results() {
    assert!(matches!(
        band_edges::<f64>(0, 0),
        Err(Error::InvalidInput {
            name: "fraction",
            ..
        })
    ));
    assert!(matches!(
        band_index(0, f64::NAN),
        Err(Error::InvalidInput {
            name: "fraction",
            ..
        })
    ));
    for f in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            band_index(1, f),
            Err(Error::InvalidInput {
                name: "frequency",
                ..
            })
        ));
    }
    assert!(matches!(
        exact_centre_frequency::<f32>(1, 1000),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exact_centre_frequency::<f32>(1, -140),
        Err(Error::NoValue { .. })
    ));
    for x in [i32::MIN, i32::MAX] {
        assert!(matches!(
            band_edges::<f64>(1, x),
            Err(Error::NoValue { .. })
        ));
    }
}
