//! The C exports of recording levels and programme loudness give the bits of the Rust functions.

use core::ptr;
use ricemath_acoustics::Weighting;
use ricemath_acoustics::loudness::{self, Layout};
use ricemath_acoustics::recording::{self, Setup};
use ricemath_acoustics_capi::*;

fn tone(n: usize, amp: f64, f: f64, rate: f64) -> Vec<f64> {
    (0..n)
        .map(|i| amp * libm_sin(2.0 * core::f64::consts::PI * f * i as f64 / rate))
        .collect()
}

fn libm_sin(x: f64) -> f64 {
    x.sin()
}

#[test]
fn band_levels_match_rust_bits() {
    let samples = tone(4800, 0.5, 1000.0, 48000.0);
    let setup = Setup {
        sample_rate: 48000.0,
        calibration: 1.0,
        reference: 2e-5,
    };
    let mut sos = [[0.0; 6]; 12];
    let mut state = [[0.0; 2]; 12];
    let mut want = [0.0; 3];
    recording::recording_band_levels(1, 0, 4, &samples, setup, &mut sos, &mut state, &mut want)
        .unwrap();
    let mut sos2 = [0.0f64; 72];
    let mut state2 = [0.0f64; 24];
    let mut got = [0.0f64; 3];
    // SAFETY: all buffers are live and sized as passed.
    let code = unsafe {
        rm_acoustics_recording_band_levels(
            1,
            0,
            4,
            samples.as_ptr(),
            samples.len(),
            48000.0,
            1.0,
            2e-5,
            sos2.as_mut_ptr(),
            12,
            state2.as_mut_ptr(),
            12,
            got.as_mut_ptr(),
            3,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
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
        recording::recording_total_level(Weighting::A, &samples, setup, &mut sos, &mut state)
            .unwrap();
    let mut sos2 = [0.0f64; 24];
    let mut state2 = [0.0f64; 8];
    let mut got = 0.0f64;
    // SAFETY: all buffers are live and sized as passed.
    let code = unsafe {
        rm_acoustics_recording_total_level(
            0,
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
