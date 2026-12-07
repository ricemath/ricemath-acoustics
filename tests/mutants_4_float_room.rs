//! Boundary tests at the places of the mutants of `src/float.rs`, `src/room.rs` and `src/bands.rs`
//! that the other tests miss (see `docs/mutants/4-float-room.md`).
#[cfg(test)]
mod common;

use ricemath_acoustics::bands::band_filter;
use ricemath_acoustics::room::{fitzroy_reverberation_time, rectangular_mode_frequency};
use ricemath_acoustics::{Float, band_edges};

/// `<f32 as Float>::from_f64` at the limits of each branch; every expected value is exact.
#[test]
fn f32_from_f64_branch_limits() {
    let cases: [(f64, u32); 10] = [
        (f64::INFINITY, 0x7f80_0000),
        (f64::NEG_INFINITY, 0xff80_0000),
        (-0.0, 0x8000_0000),
        // 2^-126: f64 exponent 897, the smallest normal f32.
        (f64::from_bits(897 << 52), 0x0080_0000),
        (-f64::from_bits(897 << 52), 0x8080_0000),
        // 2^-127: f64 exponent 896, a subnormal f32.
        (f64::from_bits(896 << 52), 0x0040_0000),
        // 2^-126 - 2^-149: the largest subnormal f32.
        (
            f64::from_bits(897 << 52) - f64::from_bits(874 << 52),
            0x007f_ffff,
        ),
        // 2^-149: the smallest subnormal f32.
        (f64::from_bits(874 << 52), 0x0000_0001),
        // 2^-150 is the halfway tie to zero and rounds to even (zero).
        (f64::from_bits(873 << 52), 0x0000_0000),
        (1.0, 0x3f80_0000),
    ];
    for (input, bits) in cases {
        assert_eq!(
            <f32 as Float>::from_f64(input).to_bits(),
            bits,
            "input {input:e}"
        );
    }
    // A NaN keeps its sign and the high 22 payload bits, and becomes quiet.
    let nan = f64::from_bits(0xfff4_0000_2000_0000);
    assert_eq!(<f32 as Float>::from_f64(nan).to_bits(), 0xffe0_0001);
    let signaling = f64::from_bits(0x7ff0_0000_2000_0000);
    assert_eq!(<f32 as Float>::from_f64(signaling).to_bits(), 0x7fc0_0001);
}

/// An axial mode: only one order is above zero, so the frequency is exactly c / (2 L).
#[test]
fn axial_mode_has_zero_orders_at_the_limit() {
    let f = rectangular_mode_frequency([2.0_f64, 3.0, 5.0], [1, 0, 0], 340.0).unwrap();
    assert_eq!(f.to_bits(), 85.0_f64.to_bits());
    let g = rectangular_mode_frequency([3.0_f32, 2.0, 5.0], [0, 1, 0], 340.0).unwrap();
    assert_eq!(g.to_bits(), 85.0_f32.to_bits());
}

/// A coefficient exactly 1 (the upper limit) absorbs all sound: with every coefficient 1 the
/// reverberation time is exactly zero.
#[test]
fn fitzroy_coefficient_at_the_upper_limit() {
    let t = fitzroy_reverberation_time(200.0_f64, [40.0, 50.0, 60.0], [1.0; 3], 343.0).unwrap();
    assert_eq!(t.to_bits(), 0.0_f64.to_bits());
    let t = fitzroy_reverberation_time(200.0_f32, [40.0, 50.0, 60.0], [1.0; 3], 343.0).unwrap();
    assert_eq!(t.to_bits(), 0.0_f32.to_bits());
}

/// Order 1 at a tiny scale reaches the place where both candidate poles have the same imaginary
/// part; the design still gives finite sections with a positive gain.
#[test]
fn band_filter_at_a_tiny_scale_is_finite() {
    for index in [-500, -530] {
        let band = band_edges::<f64>(1, index).unwrap();
        let mut sos = [[0.0_f64; 6]; 1];
        let n = band_filter(1, index, 1, 2.1 * band.upper, &mut sos).unwrap();
        assert_eq!(n, 1);
        assert!(sos[0].iter().all(|v| v.is_finite()));
        assert!(sos[0][0] > 0.0);
        assert_eq!(sos[0][3].to_bits(), 1.0_f64.to_bits());
    }
}
