//! Independent analytic checks for the remaining uncertainty forms.
#[cfg(test)]
mod common;

use ricemath_acoustics::uncertain::Measured;
use ricemath_acoustics::{clarity, levels, recording, room};

fn m(value: f64, std_dev: f64) -> Measured<f64> {
    Measured::new(value, std_dev).unwrap()
}

#[test]
fn fixed_arrays_match_analytic_scaling() {
    let r = room::rectangular_mode_frequency_u([m(5.0, 0.0); 3], [1, 0, 0], m(340.0, 1.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        room::rectangular_mode_frequency([5.0; 3], [1, 0, 0], 340.0_f64)
            .unwrap()
            .to_bits()
    );
    assert!((r.std_dev - 0.1).abs() < 1e-7);
    let r = room::fitzroy_reverberation_time_u(
        m(100.0, 1.0),
        [m(40.0, 0.0); 3],
        [m(0.2, 0.0); 3],
        m(343.0, 0.0),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        room::fitzroy_reverberation_time(100.0_f64, [40.0; 3], [0.2; 3], 343.0)
            .unwrap()
            .to_bits()
    );
    assert!((r.std_dev / (r.value / 100.0) - 1.0).abs() < 1e-6);
}

#[test]
fn list_forms_match_independent_derivatives() {
    let p = [m(2.0, 0.1), m(-2.0, 0.1)];
    let mut work = [0.0; 2];
    let k = 10.0 / core::f64::consts::LN_10;
    let r = levels::equivalent_level_u(&p, m(1.0, 0.0), &mut work).unwrap();
    assert_eq!(
        r.value.to_bits(),
        levels::equivalent_level(&[2.0, -2.0], 1.0_f64)
            .unwrap()
            .to_bits()
    );
    assert!((r.std_dev - k * 0.1 / 2.0_f64.sqrt()).abs() < 1e-10);
    let r = levels::exposure_level_u(&p, m(10.0, 0.0), m(1.0, 0.0), &mut work).unwrap();
    assert_eq!(
        r.value.to_bits(),
        levels::exposure_level(&[2.0, -2.0], 10.0_f64, 1.0)
            .unwrap()
            .to_bits()
    );
    assert!((r.std_dev - k * 0.1 / 2.0_f64.sqrt()).abs() < 1e-10);
    let r = recording::calibration_factor_u(&p, m(1.0, 0.0), &mut work).unwrap();
    assert_eq!(
        r.value.to_bits(),
        recording::calibration_factor(&[2.0, -2.0], 1.0_f64)
            .unwrap()
            .to_bits()
    );
    assert!((r.std_dev - 0.5 * 0.1 / 8.0_f64.sqrt()).abs() < 1e-10);
    let r = clarity::centre_time_u(&p, m(10.0, 0.0), &mut work).unwrap();
    assert_eq!(
        r.value.to_bits(),
        clarity::centre_time(&[2.0, -2.0], 10.0_f64)
            .unwrap()
            .to_bits()
    );
    assert!((r.std_dev - 0.0025 * 2.0_f64.sqrt()).abs() < 1e-10);
    let r = levels::daily_exposure_level_u(
        &[m(85.0, 1.0); 2],
        &[m(4.0, 0.0); 2],
        m(8.0, 0.0),
        &mut work,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        levels::daily_exposure_level(&[85.0; 2], &[4.0; 2], 8.0_f64)
            .unwrap()
            .to_bits()
    );
    assert!((r.std_dev - 0.5_f64.sqrt()).abs() < 1e-10);
}

#[test]
fn fixed_array_full_gradients_match_analytic_derivatives() {
    let lengths = [4.0, 5.0, 6.0];
    let orders = [1, 2, 3];
    let speed = 343.0_f64;
    let f = room::rectangular_mode_frequency(lengths, orders, speed).unwrap();
    let mut expected = (f / speed * 0.5).powi(2);
    for (l, n) in lengths.into_iter().zip(orders) {
        let component = speed * f64::from(n) / (2.0 * l);
        expected += (component * component / (f * l) * 0.01).powi(2);
    }
    let r = room::rectangular_mode_frequency_u(lengths.map(|v| m(v, 0.01)), orders, m(speed, 0.5))
        .unwrap();
    assert!((r.std_dev / expected.sqrt() - 1.0).abs() < 1e-6);
    let areas = [30.0, 40.0, 50.0];
    let alphas = [0.1, 0.2, 0.3];
    let total: f64 = areas.iter().sum();
    let q = alphas.map(|a: f64| -(1.0 - a).ln());
    let weighted: f64 = areas.into_iter().zip(q).map(|(a, q)| a / q).sum();
    let f = room::fitzroy_reverberation_time(100.0, areas, alphas, speed).unwrap();
    let mut expected = (f / 100.0 * 0.5).powi(2) + (f / speed * 0.5).powi(2);
    for ((area, alpha), q) in areas.into_iter().zip(alphas).zip(q) {
        expected += (f * (1.0 / (q * weighted) - 2.0 / total) * 0.01).powi(2);
        expected += (f * area / weighted / ((1.0 - alpha) * q * q) * 0.001).powi(2);
    }
    let r = room::fitzroy_reverberation_time_u(
        m(100.0, 0.5),
        areas.map(|v| m(v, 0.01)),
        alphas.map(|v| m(v, 0.001)),
        m(speed, 0.5),
    )
    .unwrap();
    assert!((r.std_dev / expected.sqrt() - 1.0).abs() < 1e-6);
}

#[test]
fn errors_exact_inputs_and_single_precision() {
    let samples = [m(1.0, 0.0); 2];
    assert!(levels::equivalent_level_u(&samples, m(1.0, 0.0), &mut [0.0; 1]).is_err());
    assert!(recording::calibration_factor_u(&[m(0.0, 0.1)], m(1.0, 0.0), &mut [0.0]).is_err());
    assert!(clarity::centre_time_u(&samples, m(0.0, 0.0), &mut [0.0; 2]).is_err());
    assert!(
        levels::daily_exposure_level_u(&samples, &[], m(1.0, 0.0), &mut [0.0; 2], &mut []).is_err()
    );
    assert!(room::rectangular_mode_frequency_u([m(5.0, 0.0); 3], [0; 3], m(343.0, 0.0)).is_err());
    let exact = room::fitzroy_reverberation_time_u(
        m(100.0, 0.0),
        [m(40.0, 0.0); 3],
        [m(1.0, 0.0); 3],
        m(343.0, 0.0),
    )
    .unwrap();
    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert!(
        room::fitzroy_reverberation_time_u(
            m(100.0, 0.0),
            [m(40.0, 0.0); 3],
            [m(1.0, 0.001); 3],
            m(343.0, 0.0)
        )
        .is_err()
    );
    let p = [Measured::new(2.0_f32, 0.1).unwrap(); 2];
    let r = levels::exposure_level_u(
        &p,
        Measured::new(1000.0, 0.0).unwrap(),
        Measured::new(1.0, 0.0).unwrap(),
        &mut [0.0; 2],
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        levels::exposure_level(&[2.0_f32; 2], 1000.0, 1.0)
            .unwrap()
            .to_bits()
    );
    assert!(r.std_dev > 0.0);
}

#[test]
fn scalar_and_duration_contributions_match_analytic_derivatives() {
    let mut work = [0.0; 1];
    let p = [m(2.0, 0.1)];
    let k = 10.0 / core::f64::consts::LN_10;
    let leq = levels::equivalent_level_u(&p, m(1.0, 0.1), &mut work).unwrap();
    let leq_sd = (k * 0.1).hypot(2.0 * k * 0.1);
    assert!((leq.std_dev / leq_sd - 1.0).abs() < 1e-6);
    let sel = levels::exposure_level_u(&p, m(10.0, 0.5), m(1.0, 0.1), &mut work).unwrap();
    assert!((sel.std_dev / leq_sd.hypot(k * 0.05) - 1.0).abs() < 1e-6);
    let calibration = recording::calibration_factor_u(&p, m(1.0, 0.1), &mut work).unwrap();
    assert!((calibration.std_dev / 0.025_f64.hypot(0.05) - 1.0).abs() < 1e-6);
    let centre = clarity::centre_time_u(&[m(2.0, 0.0); 2], m(10.0, 1.0), &mut [0.0; 2]).unwrap();
    assert!((centre.std_dev - 0.005).abs() < 1e-10);
    let day = levels::daily_exposure_level_u(
        &[m(85.0, 1.0)],
        &[m(4.0, 0.2)],
        m(8.0, 0.4),
        &mut work,
        &mut [0.0],
    )
    .unwrap();
    let expected = 1.0_f64.hypot(k * 0.05).hypot(k * 0.05);
    assert!((day.std_dev / expected - 1.0).abs() < 1e-6);
    let boundary = room::fitzroy_reverberation_time_u(
        m(100.0, 0.0),
        [m(40.0, 0.0); 3],
        [m(0.99, 0.01); 3],
        m(343.0, 0.0),
    )
    .unwrap();
    assert!(boundary.warning.is_some());
}
