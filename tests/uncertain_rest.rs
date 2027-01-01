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
