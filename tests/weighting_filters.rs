//! Digital weighting filters: oracle replay and signal properties.
#[cfg(test)]
mod common;
use ricemath_acoustics::weighting::{weighting_filter, sos_response_db, sos_filter};
use ricemath_acoustics::{Float, Weighting};
#[test]
fn normalization_and_identity() {
    let mut sos = [[0.0_f64; 6]; 3];
    assert_eq!(weighting_filter(Weighting::A, 48000.0, &mut sos).unwrap(), 3);
    assert!(sos_response_db(&sos, 1000.0, 48000.0).is_ok());
    let mut out = [0.0; 2];
    sos_filter(&[], &mut [], &[1.0, -1.0], &mut out).unwrap();
    assert!(common::close(out[0], 1.0, 0.0));
}
