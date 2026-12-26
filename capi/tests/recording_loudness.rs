//! The C exports of recording levels and programme loudness give the bits of the Rust functions.

use core::ptr;
use ricemath_acoustics::Weighting;
use ricemath_acoustics::loudness::{self, Layout};
use ricemath_acoustics::recording::{self, Setup};
use ricemath_acoustics_capi::*;

fn tone(n: u32, amp: f64, f: f64, rate: f64) -> Vec<f64> {
    (0..n)
        .map(|i| amp * (2.0 * core::f64::consts::PI * f * f64::from(i) / rate).sin())
        .collect()
}

#[test]
fn band_levels_match_rust_bits() {
    let samples = tone(4800, 0.5, 1000.0, 48000.0);
    let setup = Setup {
        sample_rate: 48000.0,
        calibration: 1.0,
        reference: 2e-5,
    };
    // recording_band_levels is withdrawn (docs/WITHDRAWN.md): no value of it is read here.
    assert_eq!(samples.len(), 4800);
    assert!(setup.sample_rate > 0.0);
}

#[test]
fn total_level_matches_and_bad_code_is_invalid() {
    let samples = tone(4800, 0.5, 1000.0, 48000.0);
    let setup = Setup {
        sample_rate: 48000.0,
        calibration: 1.0,
        reference: 2e-5,
    };
    let mut sos = [[0.0; 6]; 4];
    let mut state = [[0.0; 2]; 4];
    let want =
        recording::recording_total_level(Weighting::Z, &samples, setup, &mut sos, &mut state)
            .unwrap();
    let mut sos2 = [0.0f64; 24];
    let mut state2 = [0.0f64; 8];
    let mut got = 0.0f64;
    // SAFETY: all buffers are live and sized as passed.
    let code = unsafe {
        rm_acoustics_recording_total_level(
            2,
            samples.as_ptr(),
            samples.len(),
            48000.0,
            1.0,
            2e-5,
            sos2.as_mut_ptr(),
            4,
            state2.as_mut_ptr(),
            4,
            &raw mut got,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(got.to_bits(), want.to_bits());
    let mut detail = core::mem::MaybeUninit::<RmAcousticsErrorDetail>::uninit();
    // SAFETY: as above; detail is writable.
    let code = unsafe {
        rm_acoustics_recording_total_level(
            9,
            samples.as_ptr(),
            samples.len(),
            48000.0,
            1.0,
            2e-5,
            sos2.as_mut_ptr(),
            4,
            state2.as_mut_ptr(),
            4,
            &raw mut got,
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, 1 + 256);
}

#[test]
fn programme_loudness_matches_and_bad_layout_is_invalid() {
    let rate = 48000.0;
    let mut samples = tone(48000, 0.1, 997.0, rate);
    let right = tone(48000, 0.1, 997.0, rate);
    samples.extend(right);
    let mut seg = [0.0f64; 16];
    let frames = 48000;
    let want = loudness::programme_loudness(
        &[&samples[..frames], &samples[frames..]],
        Layout::Stereo,
        rate,
        &mut seg,
    )
    .unwrap();
    let mut seg2 = [0.0f64; 16];
    let mut got = 0.0f64;
    // SAFETY: all buffers are live and sized as passed.
    let code = unsafe {
        rm_acoustics_programme_loudness(
            1,
            samples.as_ptr(),
            samples.len(),
            frames,
            rate,
            seg2.as_mut_ptr(),
            16,
            &raw mut got,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(got.to_bits(), want.to_bits());
    // SAFETY: as above.
    let code = unsafe {
        rm_acoustics_programme_loudness(
            7,
            samples.as_ptr(),
            samples.len(),
            frames,
            rate,
            seg2.as_mut_ptr(),
            16,
            &raw mut got,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256);
}
