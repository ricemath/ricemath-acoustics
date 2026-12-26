//! Given the owner's decision of 2026-12-25 (docs/WITHDRAWN.md), when a withdrawn function is
//! called, then it returns `Error::NoValue` with the withdrawn reason, also for a wrong input;
//! the functions that stay still give a value.

use ricemath_acoustics::bands::band_filter;
use ricemath_acoustics::recording::{
    Setup, band_bank_design, highest_band_index, recording_band_levels, recording_level_series,
    recording_total_level,
};
use ricemath_acoustics::uncertain::Measured;
use ricemath_acoustics::weighting::{
    a_weighting_propagate, a_weighting_u, c_weighting_propagate, c_weighting_u,
    frequency_weighting_propagate, frequency_weighting_u, weighted_band_levels,
    weighted_total_level, weighting_filter,
};
use ricemath_acoustics::{
    DecayRange, Error, Weighting, a_weighting, band_edges, band_index, c_weighting, centre_time,
    decay_time, decay_time_between, exact_centre_frequency, frequency_weighting,
};

const REASON: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

fn refused<T: core::fmt::Debug, E: core::fmt::Debug>(r: Result<T, E>) {
    let text = format!("{:?}", r.expect_err("a withdrawn function must refuse"));
    assert!(text.contains(REASON), "{text}");
}

fn plain<T: core::fmt::Debug>(r: Result<T, Error>) {
    assert_eq!(r.unwrap_err(), Error::NoValue { reason: REASON });
}

#[test]
fn band_and_weighting_functions_refuse_every_input() {
    // Given valid and wrong inputs, when called, then each gives the withdrawn error.
    for (fraction, index) in [(3_u32, 0_i32), (0, 0), (2, -7), (1, i32::MAX)] {
        plain(exact_centre_frequency::<f64>(fraction, index));
        plain(band_edges::<f64>(fraction, index));
    }
    plain(band_index(3, 1000.0_f64));
    plain(band_index(0, -1.0_f64));
    plain(a_weighting(1000.0_f64));
    plain(a_weighting(-1.0_f64));
    plain(c_weighting(1000.0_f64));
    plain(c_weighting(f64::NAN));
    for w in [Weighting::A, Weighting::C, Weighting::Z] {
        plain(frequency_weighting(w, 1000.0_f64));
        plain(frequency_weighting(w, 0.0_f64));
    }
    let mut out = [0.0_f64; 4];
    plain(weighted_total_level(Weighting::Z, 1, 0, &[1.0_f64]));
    plain(weighted_band_levels(
        Weighting::A,
        1,
        0,
        &[1.0_f64],
        &mut out,
    ));
    plain(weighted_total_level::<f64>(Weighting::A, 0, 0, &[]));
}

#[test]
fn decay_time_refuses_and_decay_time_between_stays() {
    // Given an impulse response, when the fixed range is used, then it refuses; the caller's
    // range still gives a value.
    let impulse = [4.0_f64, 2.0, 1.0];
    let mut scratch = [0.0_f64; 3];
    for range in [DecayRange::EarlyDecay, DecayRange::T20, DecayRange::T30] {
        plain(decay_time(&impulse, 48_000.0, range, &mut scratch));
    }
    plain(decay_time(&[], 0.0_f64, DecayRange::T20, &mut scratch));
    let t = decay_time_between(&impulse, 48_000.0, 0.0, -10.0, &mut scratch).unwrap();
    assert!(t.is_finite() && t > 0.0);
    assert!(centre_time(&impulse, 48_000.0_f64).unwrap() > 0.0);
}

#[test]
fn filters_and_recording_functions_refuse() {
    // Given the band and weighting filters, when called, then the band ones always refuse and
    // the weighting ones refuse for A and C; the weighting Z has no filter and stays.
    let mut sos = [[0.0_f64; 6]; 3];
    let mut state = [[0.0_f64; 2]; 3];
    let mut out = [0.0_f64; 8];
    let setup = Setup {
        sample_rate: 48_000.0,
        calibration: 1.0,
        reference: 1.0,
    };
    plain(band_filter(3, 0, 2, 48_000.0_f64, &mut sos));
    plain(band_filter(0, 0, 9, -1.0_f64, &mut sos));
    plain(highest_band_index(1, 48_000.0_f64));
    plain(band_bank_design(1, 0, 3, 48_000.0_f64, &mut sos));
    plain(recording_band_levels(
        1,
        0,
        3,
        &[1.0_f64; 8],
        setup,
        &mut sos,
        &mut state,
        &mut out[..1],
    ));
    plain(weighting_filter(Weighting::A, 48_000.0_f64, &mut sos));
    plain(weighting_filter(Weighting::C, 48_000.0_f64, &mut sos));
    assert_eq!(
        weighting_filter(Weighting::Z, 48_000.0_f64, &mut sos),
        Ok(0)
    );
    for w in [Weighting::A, Weighting::C] {
        plain(recording_total_level(
            w,
            &[1.0_f64; 8],
            setup,
            &mut sos,
            &mut state,
        ));
        plain(recording_level_series(
            w,
            &[1.0_f64; 8],
            setup,
            0.125,
            &mut sos,
            &mut state,
            &mut out,
        ));
    }
    let z = recording_total_level(Weighting::Z, &[1.0_f64; 8], setup, &mut sos, &mut state);
    assert_eq!(z, Ok(0.0));
}

#[test]
fn uncertain_forms_of_withdrawn_functions_refuse() {
    // Given a measured frequency, when a dependent uncertain form is called, then it refuses.
    let f = Measured::new(1000.0_f64, 10.0).unwrap();
    refused(frequency_weighting_u(Weighting::A, f));
    refused(frequency_weighting_propagate(
        Weighting::Z,
        [1000.0_f64],
        [10.0],
        None,
    ));
    refused(a_weighting_u(f));
    refused(c_weighting_u(f));
    refused(a_weighting_propagate([1000.0_f64], [10.0], None));
    refused(c_weighting_propagate([1000.0_f64], [10.0], None));
}
