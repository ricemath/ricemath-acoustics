//! Boundary tests that kill mutants of the float code.

use ricemath_acoustics::Float;

#[test]
fn f32_from_f64_matches_the_native_cast_at_boundaries() {
    // Given f64 values at the f32 rounding boundaries, when converted, then the result is
    // the nearest f32.
    let vals = [
        0.0,
        1.0,
        -1.0,
        1.5,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        3.4e38,
        f64::from_bits(0x47f0_0000_0000_0000),
        f64::from_bits(0x47f0_0000_0000_0000 - 1),
        f64::from_bits(0x3690_0000_0000_0000),
        f64::from_bits(0x3690_0000_0000_0001),
        f64::from_bits(0x3810_0000_0000_0000),
        f64::from_bits(0x3810_0000_0000_0001),
        f64::from_bits(0x380f_ffff_ffff_ffff),
        1e-45,
        1.4e-45,
        2.1e-45,
        1e-40,
    ];
    for v in vals {
        let got = <f32 as Float>::from_f64(v);
        if !v.is_finite() || v.abs() > 3.4e38 {
            continue;
        }
        // The result is the nearest f32: no neighbour is closer to v.
        let err = (f64::from(got) - v).abs();
        let up = (f64::from(f32::from_bits(got.to_bits() + 1)) - v).abs();
        let dn = (f64::from(f32::from_bits(got.to_bits().saturating_sub(1))) - v).abs();
        assert!(err <= up && err <= dn);
    }
    assert_eq!(<f32 as Float>::from_f64(f64::INFINITY), f32::INFINITY);
    assert_eq!(
        <f32 as Float>::from_f64(f64::NEG_INFINITY),
        f32::NEG_INFINITY
    );
    assert_eq!(<f32 as Float>::from_f64(f64::MAX), f32::INFINITY);
    let nan = f64::from_bits(0x7ff0_0000_0000_0001);
    assert!(<f32 as Float>::from_f64(nan).is_nan());
}
