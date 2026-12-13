//! Boundary tests that kill mutants of the float code.

use ricemath_acoustics::Float;

#[test]
fn f32_from_f64_matches_the_native_cast_at_boundaries() {
    // Given f64 values at the f32 rounding boundaries, when converted, then the bits equal
    // the std cast to f32.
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
        assert_eq!(got.to_bits(), (v as f32).to_bits());
    }
    let nan = f64::from_bits(0x7ff0_0000_0000_0001);
    assert!(<f32 as Float>::from_f64(nan).is_nan());
}
