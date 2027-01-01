//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement its private supertrait.
///
/// ```compile_fail,E0603
/// struct Other;
/// impl ricemath_acoustics::float::private::Sealed for Other {}
/// ```
pub trait Float:
    num_core::measured::MeasuredFloat
    + Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// 10.
    const TEN: Self;
    /// The circle constant pi.
    const PI: Self;
    /// The natural logarithm of 10.
    const LN_10: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// Negative infinity.
    const NEG_INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value of an integer (exact for `f64`; nearest for `f32` when `|v| > 2^24`).
    fn from_i32(v: i32) -> Self;
    /// The value of an unsigned integer (exact for `f64`; nearest for `f32` when `v > 2^24`).
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The largest integer at most `self`, when it fits in `i32`; `None` for NaN, an infinite
    /// value or an integer out of the range of `i32`. Exact: no rounding.
    fn floor_to_i32(self) -> Option<i32>;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The largest integer value at most `self` (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The base-10 logarithm (libm).
    #[must_use]
    fn log10(self) -> Self;
    /// 10 raised to the power `self` (libm).
    #[must_use]
    fn exp10(self) -> Self;
    /// `self` raised to the power `y` (libm).
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// The sine (libm; radians).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm; radians).
    #[must_use]
    fn cos(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

/// The largest integer at most `v` in the range of `i32`, by bisection on exact `f64`
/// comparisons (no cast).
fn floor_i32(v: f64) -> Option<i32> {
    let (lo_limit, hi_limit) = (f64::from(i32::MIN), f64::from(i32::MAX) + 1.0);
    if !(v >= lo_limit && v < hi_limit) {
        return None;
    }
    // Invariant: lo <= v < hi + 1, with lo <= hi; i64 holds every difference.
    let (mut lo, mut hi) = (i64::from(i32::MIN), i64::from(i32::MAX));
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if f64::from(i32::try_from(mid).ok()?) <= v {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    i32::try_from(lo).ok()
}

macro_rules! impl_common {
    ($t:ty, $bits:ty, $consts:ident) => {
        const ZERO: Self = 0.0;
        const ONE: Self = 1.0;
        const TWO: Self = 2.0;
        const HALF: Self = 0.5;
        const TEN: Self = 10.0;
        const PI: Self = core::$consts::consts::PI;
        const LN_10: Self = core::$consts::consts::LN_10;
        const NAN: Self = <$t>::NAN;
        const INFINITY: Self = <$t>::INFINITY;
        const NEG_INFINITY: Self = <$t>::NEG_INFINITY;
        const EPSILON: Self = <$t>::EPSILON;
        const MAX: Self = <$t>::MAX;
        const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
        const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

        #[inline]
        fn floor_to_i32(self) -> Option<i32> {
            floor_i32(self.to_f64())
        }
        #[inline]
        fn abs(self) -> Self {
            <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
        }
        #[inline]
        fn min(self, other: Self) -> Self {
            if self < other { self } else { other }
        }
        #[inline]
        fn max(self, other: Self) -> Self {
            if self > other { self } else { other }
        }
        #[inline]
        fn is_nan(self) -> bool {
            <$t>::is_nan(self)
        }
        #[inline]
        fn is_finite(self) -> bool {
            <$t>::is_finite(self)
        }
    };
}

macro_rules! impl_libm {
    ($floor:path, $sqrt:path, $exp:path, $expm1:path, $ln:path, $ln1p:path, $log10:path,
     $exp10:path, $pow:path, $sin:path, $cos:path) => {
        #[inline]
        fn floor(self) -> Self {
            $floor(self)
        }
        #[inline]
        fn sqrt(self) -> Self {
            $sqrt(self)
        }
        #[inline]
        fn exp(self) -> Self {
            $exp(self)
        }
        #[inline]
        fn exp_m1(self) -> Self {
            $expm1(self)
        }
        #[inline]
        fn ln(self) -> Self {
            $ln(self)
        }
        #[inline]
        fn ln_1p(self) -> Self {
            $ln1p(self)
        }
        #[inline]
        fn log10(self) -> Self {
            $log10(self)
        }
        #[inline]
        fn exp10(self) -> Self {
            $exp10(self)
        }
        #[inline]
        fn powf(self, y: Self) -> Self {
            $pow(self, y)
        }
        #[inline]
        fn sin(self) -> Self {
            $sin(self)
        }
        #[inline]
        fn cos(self) -> Self {
            $cos(self)
        }
    };
}

impl Float for f32 {
    impl_common!(f32, u32, f32);
    impl_libm!(
        libm::floorf,
        libm::sqrtf,
        libm::expf,
        libm::expm1f,
        libm::logf,
        libm::log1pf,
        libm::log10f,
        libm::exp10f,
        libm::powf,
        libm::sinf,
        libm::cosf
    );

    #[inline]
    fn from_f64(v: f64) -> Self {
        let bits = v.to_bits();
        let sign = (bits >> 32) & 0x8000_0000;
        let magnitude = bits & 0x7fff_ffff_ffff_ffff;
        let exponent = magnitude >> 52;
        let fraction = magnitude & 0x000f_ffff_ffff_ffff;
        let rounded = if exponent == 0x7ff {
            // Preserve infinity, or the NaN sign and high payload bits; quiet signaling NaNs.
            0x7f80_0000
                | if fraction == 0 {
                    0
                } else {
                    (fraction >> 29) | 0x0040_0000
                }
        } else if magnitude >= 0x47f0_0000_0000_0000 {
            // Magnitudes at least 2^128 overflow even before significand rounding.
            0x7f80_0000
        } else if magnitude <= 0x3690_0000_0000_0000 {
            // At most 2^-150: round to signed zero, including the halfway tie.
            0
        } else {
            // A normal f32 discards 29 significand bits. Subnormals discard more:
            // their fixed quantum is 2^-149; the f64 exponent bias is 1023.
            let shift = if exponent < 897 { 926 - exponent } else { 29 };
            let significand = (1_u64 << 52) | fraction;
            let retained = significand >> shift;
            let remainder = significand & ((1_u64 << shift) - 1);
            let halfway = 1_u64 << (shift - 1);
            let increment = remainder > halfway || (remainder == halfway && retained & 1 != 0);
            let significand = retained + u64::from(increment);
            // Adding the hidden bit also carries rounding into the next exponent,
            // including subnormal-to-normal and finite-to-infinite transitions.
            if exponent < 897 {
                significand
            } else {
                ((exponent - 897) << 23) + significand
            }
        };
        // The encoded result occupies exactly four bytes; no numeric narrowing cast.
        let [a, b, c, d, _, _, _, _] = (sign | rounded).to_le_bytes();
        Self::from_bits(u32::from_le_bytes([a, b, c, d]))
    }
    #[inline]
    fn from_i32(v: i32) -> Self {
        Self::from_f64(f64::from(v))
    }
    #[inline]
    fn from_u32(v: u32) -> Self {
        Self::from_f64(f64::from(v))
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl Float for f64 {
    impl_common!(f64, u64, f64);
    impl_libm!(
        libm::floor,
        libm::sqrt,
        libm::exp,
        libm::expm1,
        libm::log,
        libm::log1p,
        libm::log10,
        libm::exp10,
        libm::pow,
        libm::sin,
        libm::cos
    );

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn from_i32(v: i32) -> Self {
        f64::from(v)
    }
    #[inline]
    fn from_u32(v: u32) -> Self {
        f64::from(v)
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn narrowing_rounds_ties_and_neighbors_to_even() {
        // Given adjacent f32 values, when their midpoint and its f64 neighbors
        // are narrowed, then ties select the even significand on either sign.
        for exponent in -149..128 {
            let base = libm::scalbnf(1.0, exponent);
            for offset in 0..4 {
                let lower = f32::from_bits(base.to_bits() + offset);
                let upper = f32::from_bits(lower.to_bits() + 1);
                if !upper.is_finite() {
                    continue;
                }
                let midpoint = f64::midpoint(f64::from(lower), f64::from(upper));
                let even = if lower.to_bits() & 1 == 0 {
                    lower
                } else {
                    upper
                };
                for (input, expected) in [
                    (f64::from(lower), lower),
                    (f64::from(upper), upper),
                    (f64::from_bits(midpoint.to_bits() - 1), lower),
                    (midpoint, even),
                    (f64::from_bits(midpoint.to_bits() + 1), upper),
                ] {
                    assert_eq!(
                        <f32 as Float>::from_f64(input).to_bits(),
                        expected.to_bits()
                    );
                    assert_eq!(
                        <f32 as Float>::from_f64(-input).to_bits(),
                        (-expected).to_bits()
                    );
                }
            }
        }
    }

    #[test]
    fn narrowing_preserves_extreme_values() {
        // Given underflow, normal-transition and overflow boundaries, when narrowed,
        // then results retain the cast's signed zero and round-to-even behavior.
        let half_min = libm::scalbn(1.0, -150);
        let normal_mid = f64::from(f32::MIN_POSITIVE) - half_min;
        let overflow_mid = libm::scalbn(1.0, 128) - libm::scalbn(1.0, 103);
        for (input, expected) in [
            (0.0, 0.0_f32),
            (f64::from_bits(1), 0.0),
            (half_min, 0.0),
            (f64::from_bits(half_min.to_bits() + 1), f32::from_bits(1)),
            (
                f64::from_bits(normal_mid.to_bits() - 1),
                f32::from_bits(0x007f_ffff),
            ),
            (normal_mid, f32::MIN_POSITIVE),
            (f64::from_bits(overflow_mid.to_bits() - 1), f32::MAX),
            (overflow_mid, f32::INFINITY),
            (f64::MAX, f32::INFINITY),
            (f64::INFINITY, f32::INFINITY),
        ] {
            assert_eq!(
                <f32 as Float>::from_f64(input).to_bits(),
                expected.to_bits()
            );
            assert_eq!(
                <f32 as Float>::from_f64(-input).to_bits(),
                (-expected).to_bits()
            );
        }
        for payload in [1, 1_u64 << 29, 0x000f_ffff_ffff_ffff] {
            for sign in [0, 1_u64 << 63] {
                let input = f64::from_bits(sign | 0x7ff0_0000_0000_0000 | payload);
                let output = <f32 as Float>::from_f64(input);
                assert!(output.is_nan());
                assert_eq!(output.is_sign_negative(), input.is_sign_negative());
            }
        }
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::log10(1000.0_f64), 3.0));
        assert!(same(Float::exp10(2.0_f32), 100.0));
        assert!(same(Float::powf(2.0_f64, 10.0), 1024.0));
    }

    #[test]
    fn libm_functions_are_used_more() {
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::floor(-2.5_f64), -3.0));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f32 as Float>::from_i32(-7), -7.0));
        assert!(same(<f64 as Float>::from_u32(7), 7.0));
        assert!(same(<f64 as Float>::from_i32(-7), -7.0));
        assert!(same(<f32 as Float>::from_u32(3), 3.0));
        assert!(same(<f64 as Float>::from_f64(0.25), 0.25));
        assert!(same(Float::to_f64(0.5_f32), 0.5));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert!(!Float::is_finite(<f32 as Float>::NEG_INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
    }

    #[test]
    fn constants() {
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::TEN, 10.0));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
        assert!(same(<f32 as Float>::LN_10, core::f32::consts::LN_10));
        assert!(same(<f32 as Float>::MAX, f32::MAX));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(<f64 as Float>::EPSILON, f64::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
    }

    #[test]
    fn floor_to_i32_is_exact() {
        assert_eq!(Float::floor_to_i32(2.5_f64), Some(2));
        assert_eq!(Float::floor_to_i32(-2.5_f32), Some(-3));
        assert_eq!(Float::floor_to_i32(-3.0_f64), Some(-3));
        assert_eq!(Float::floor_to_i32(0.0_f64), Some(0));
        assert_eq!(Float::floor_to_i32(-1e-300_f64), Some(-1));
        assert_eq!(Float::floor_to_i32(2_147_483_647.9_f64), Some(i32::MAX));
        assert_eq!(Float::floor_to_i32(-2_147_483_648.0_f64), Some(i32::MIN));
        assert_eq!(Float::floor_to_i32(2_147_483_648.0_f64), None);
        assert_eq!(Float::floor_to_i32(-2_147_483_648.5_f64), None);
        assert_eq!(Float::floor_to_i32(f64::NAN), None);
        assert_eq!(Float::floor_to_i32(f32::INFINITY), None);
    }
}
