//! Room modes: independent oracle replay and physical identities.
#[cfg(test)]
mod common;
use ricemath_acoustics::room::{rectangular_mode_frequency, mode_count, modal_density, mean_free_path, fitzroy_reverberation_time, eyring_reverberation_time};
use ricemath_acoustics::{Error, Float};

#[test]
fn properties_both_types() {
    properties::<f64>();
    properties::<f32>();
}
fn properties<T: Float>() {
    let t = T::from_f64;
    for alpha in [1e-9, 0.2, 0.9, 1.0] {
        let fit = fitzroy_reverberation_time(t(105.0), [t(30.0), t(42.0), t(70.0)], [t(alpha); 3], t(343.0)).unwrap();
        let eyring = eyring_reverberation_time(t(105.0), t(142.0), t(alpha), t(343.0), T::ZERO).unwrap();
        assert!(common::close(fit, eyring, 32.0));
    }
    let count = |f| mode_count(t(105.0), t(142.0), t(60.0), f, t(343.0)).unwrap();
    let h = t(0.5);
    let slope = (count(t(500.0) + h) - count(t(500.0) - h)) / (T::TWO * h);
    let density = modal_density(t(105.0), t(142.0), t(60.0), t(500.0), t(343.0)).unwrap().to_f64();
    assert!(common::within((slope.to_f64()-density).abs(), (1e-5 + 128.0*common::eps::<T>())*density));
    let mut exact = 0_u32;
    for x in 0..22 {
        for y in 0..16 {
            for z in 0..10 {
                if [x,y,z] != [0;3] && rectangular_mode_frequency([t(7.0),t(5.0),t(3.0)], [x,y,z], t(343.0)).unwrap() <= t(500.0) { exact += 1; }
            }
        }
    }
    assert!(common::within((count(t(500.0)).to_f64() - f64::from(exact)).abs(), 0.05 * f64::from(exact)));
    assert!(common::close(mean_free_path(t(105.0), t(142.0)).unwrap(), t(420.0/142.0), 16.0));
    let tiny = T::MIN_POSITIVE;
    assert!(common::close(rectangular_mode_frequency([tiny;3], [1,0,0], tiny).unwrap(), T::HALF, 16.0));
}
