//! Tests of the batch functions: each lane has the bits or the error of the scalar function.

#[cfg(test)]
mod common;

use ricemath_acoustics::batch::{
    BatchError, air_density_batch, batch_kernel, characteristic_impedance_air_batch,
    speed_of_sound_air_batch, wavelength_batch,
};
use ricemath_acoustics::{Error, Float, air};

fn same<T: Float>(a: &Result<T, Error>, b: &Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

fn inputs<T: Float>(n: usize) -> (Vec<T>, Vec<T>) {
    let mut a: Vec<T> = (0..u32::try_from(n).unwrap())
        .map(|i| T::from_f64(200.0 + 1.37 * f64::from(i)))
        .collect();
    let b: Vec<T> = (0..u32::try_from(n).unwrap())
        .map(|i| T::from_f64(90_000.0 + 53.1 * f64::from(i)))
        .collect();
    // One lane only is bad: NaN, infinity, invalid.
    if n > 2 {
        a[1] = T::from_f64(f64::NAN);
    }
    if n > 63 {
        a[63] = T::from_f64(f64::INFINITY);
    }
    if n > 64 {
        a[64] = T::from_f64(-5.0);
    }
    (a, b)
}

fn run<T: Float>() {
    for n in [0_usize, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
        let (a, b) = inputs::<T>(n);
        check(&a, &b);
    }
}

fn check<T: Float>(a: &[T], b: &[T]) {
    let n = a.len();
    let mut out = vec![Ok(T::ZERO); n];
    speed_of_sound_air_batch(a, &mut out).unwrap();
    for i in 0..n {
        assert!(same(&out[i], &air::speed_of_sound_air(a[i])));
    }
    air_density_batch(a, b, &mut out).unwrap();
    for i in 0..n {
        assert!(same(&out[i], &air::air_density(a[i], b[i])));
    }
    characteristic_impedance_air_batch(a, b, &mut out).unwrap();
    for i in 0..n {
        assert!(same(
            &out[i],
            &air::characteristic_impedance_air(a[i], b[i])
        ));
    }
    wavelength_batch(b, a, &mut out).unwrap();
    for i in 0..n {
        assert!(same(&out[i], &air::wavelength(b[i], a[i])));
    }
}

#[test]
fn lanes_match_scalar_f64() {
    run::<f64>();
}

#[test]
fn lanes_match_scalar_f32() {
    run::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let a = [300.0_f64; 3];
    let mut out = [Ok(7.0_f64); 3];
    let mut short = [Ok(7.0_f64); 2];
    let e = BatchError::LengthMismatch {
        expected: 3,
        found: 2,
    };
    assert_eq!(speed_of_sound_air_batch(&a, &mut short), Err(e));
    assert_eq!(air_density_batch(&a, &a, &mut short), Err(e));
    assert_eq!(
        characteristic_impedance_air_batch(&a, &a, &mut short),
        Err(e)
    );
    assert_eq!(wavelength_batch(&a, &a, &mut short), Err(e));
    assert_eq!(air_density_batch(&a, &a[..2], &mut out), Err(e));
    assert_eq!(
        wavelength_batch(&a[..2], &a, &mut out),
        Err(BatchError::LengthMismatch {
            expected: 2,
            found: 3
        })
    );
    assert!(short.iter().chain(out.iter()).all(|r| *r == Ok(7.0)));
}

#[test]
fn kernel_matches_runtime_dispatch() {
    #[cfg(not(all(feature = "simd", target_arch = "aarch64")))]
    let expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let expected = if std::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        expected
    };
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let expected = "neon";
    assert_eq!(batch_kernel(), expected);
}

// Given edge values in full vectors and tails, when all batch functions run,
// then each value and error equals its scalar result, including argument order.
#[test]
fn edge_lanes_and_rounding_both_types() {
    fn edges<T: Float>() {
        let values = [
            T::ZERO,
            -T::ZERO,
            -T::ONE,
            T::NAN,
            T::INFINITY,
            T::NEG_INFINITY,
            T::MAX,
            T::MIN_POSITIVE,
            T::MIN_POSITIVE * T::EPSILON,
            T::ONE,
            T::from_f64(293.15),
        ];
        let mut a = Vec::new();
        let mut b = Vec::new();
        for &x in &values {
            for &y in &values {
                a.push(x);
                b.push(y);
            }
        }
        // Spread mantissas and exponents without external data or an RNG dependency.
        for i in 1..2048_u64 {
            a.push(T::from_f64(f64::from_bits(
                i.wrapping_mul(0x9e37_79b9_7f4a_7c15),
            )));
            b.push(T::from_f64(f64::from_bits(
                i.wrapping_mul(0x517c_c1b7_2722_0a95),
            )));
        }
        check(&a, &b);
    }
    edges::<f32>();
    edges::<f64>();
}

// Given a thread-local scalar override, when the batch cases run, then scalar bits agree.
#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn forced_scalar() {
    use ricemath_acoustics::batch::force_scalar_for_current_thread;
    force_scalar_for_current_thread(true);
    assert_eq!(batch_kernel(), "scalar");
    run::<f32>();
    run::<f64>();
    edge_lanes_and_rounding_both_types();
    force_scalar_for_current_thread(false);
    kernel_matches_runtime_dispatch();
}

// Given ARM64 SIMD, when dispatch and vector boundaries run, then NEON matches scalar bits.
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
#[test]
fn neon_dispatch_and_lane_boundaries() {
    assert_eq!(batch_kernel(), "neon");
    for n in 0..=17 {
        let (a, b) = inputs::<f64>(n);
        check(&a, &b);
        let (a, b) = inputs::<f32>(n);
        check(&a, &b);
    }
    edge_lanes_and_rounding_both_types();
}
