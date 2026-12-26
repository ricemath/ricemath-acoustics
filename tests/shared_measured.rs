//! The shared `ricemath-core` measured-value type works with the `_u` functions of this library.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_acoustics::air::speed_of_sound_air_u;
use ricemath_acoustics::uncertain::{Measured as OwnMeasured, UncertainError};

fn bad_sd() -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, -1.0)?)
}

#[test]
fn shared_measured_goes_into_a_u_function() {
    let shared: Measured<f64> = Measured::new(293.15, 0.5).unwrap();
    let own: OwnMeasured<f64> = shared;
    let r = speed_of_sound_air_u(shared).unwrap();
    assert_eq!(
        r.value.to_bits(),
        speed_of_sound_air_u(own).unwrap().value.to_bits()
    );
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_an_exact_input() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    let r = speed_of_sound_air_u(
        Measured::<f64>::from_fraction(Fraction::new(293, 1).unwrap()).unwrap(),
    );
    assert_eq!(r.unwrap().std_dev, 0.0);
}

#[test]
fn bad_std_dev_error_text_is_unchanged() {
    let e = bad_sd().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
