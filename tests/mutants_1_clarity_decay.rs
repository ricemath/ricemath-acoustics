//! Tests that kill mutants of clarity, db, decay and partition code. See
//! `docs/mutants/1-clarity-decay.md`.

use ricemath_acoustics::{Error, clarity, db_difference, mass_law_diffuse, schroeder_decay};

fn reason(result: Result<f64, Error>) -> &'static str {
    match result {
        Err(Error::NoValue { reason }) => reason,
        _ => "not a NoValue error",
    }
}

#[test]
fn clarity_split_exactly_at_limit_is_late() {
    // Limit 2.5: sample 2 has i + 1/2 == limit, so it is late. Early 1, late 1: 0 dB.
    let impulse = [1.0_f64, 0.0, 1.0];
    let c = clarity(&impulse, 5.0, 0.5).unwrap();
    assert_eq!(c.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn clarity_scaling_survives_extreme_amplitudes() {
    // Huge and tiny amplitudes: the scaled energies stay finite and nonzero.
    for amplitude in [1.0e200_f64, 1.0e-200] {
        let impulse = [amplitude, 0.0, amplitude];
        let c = clarity(&impulse, 5.0, 0.5).unwrap();
        assert_eq!(c.to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn clarity_zero_energy_side_gives_the_split_error() {
    let want = "the early energy or the late energy is zero";
    // No late energy.
    assert_eq!(reason(clarity(&[1.0_f64, 1.0, 0.0, 0.0], 4.0, 1.0)), want);
    // No early energy.
    assert_eq!(reason(clarity(&[0.0_f64, 0.0, 1.0, 1.0], 4.0, 0.5)), want);
}

#[test]
fn db_difference_equal_or_lower_total_gives_the_order_error() {
    let want = "the total level must be greater than the background level";
    assert_eq!(reason(db_difference(60.0_f64, 60.0)), want);
    assert_eq!(reason(db_difference(50.0_f64, 60.0)), want);
}

#[test]
fn schroeder_decay_survives_extreme_amplitudes() {
    for amplitude in [1.0e200_f64, 1.0e-200] {
        let impulse = [amplitude, amplitude];
        let mut out = [0.0_f64; 2];
        schroeder_decay(&impulse, &mut out).unwrap();
        // Energy 2 then 1 (scaled): 10 log10(2/2) = 0 and 10 log10(1/2).
        assert_eq!(out[0].to_bits(), 0.0_f64.to_bits());
        assert!((out[1] - 10.0 * 0.5_f64.log10()).abs() <= 1.0e-12);
    }
}

#[test]
fn mass_law_diffuse_at_the_smallest_normal_square_is_computed() {
    // a = 2^-511 exactly, so (a sin(pi/2))^2 is exactly the smallest normal value.
    let a = 2.0_f64.powi(-511);
    let impedance = core::f64::consts::PI * 2.0_f64.powi(511);
    let loss = mass_law_diffuse(1.0, 1.0, impedance, core::f64::consts::FRAC_PI_2).unwrap();
    // The computed path gives -10 log10(1) = -0.0; the shortcut for smaller values gives +0.0.
    assert!(a > 0.0);
    assert_eq!(loss.to_bits(), (-0.0_f64).to_bits());
}
