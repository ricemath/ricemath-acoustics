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

/// The record of `level_sum_and_distance` has the bits of the Rust result, in both precisions.
#[test]
fn level_sum_and_distance_matches_rust_bits() {
    use ricemath_acoustics::whole_task::level_sum_and_distance;
    let levels = [85.0_f64, 88.0, 80.0];
    let want = level_sum_and_distance(&levels, 1.0, 10.0).unwrap();
    let mut got = core::mem::MaybeUninit::<RmAcousticsLevelAtDistance<f64>>::zeroed();
    // SAFETY: the levels and the output are live; detail may be null.
    let code = unsafe {
        rm_acoustics_level_sum_and_distance(
            levels.as_ptr(),
            levels.len(),
            1.0,
            10.0,
            got.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    // SAFETY: the call succeeded and wrote the record.
    let got = unsafe { got.assume_init() };
    assert_eq!(got.level_sum.to_bits(), want.level_sum.to_bits());
    assert_eq!(got.attenuation.to_bits(), want.attenuation.to_bits());
    assert_eq!(got.level.to_bits(), want.level.to_bits());
    assert_eq!(got.loudest, 1);
    assert_eq!(got.above_loudest.to_bits(), want.above_loudest.to_bits());
    let single = [70.0_f32, 70.0];
    let want = level_sum_and_distance(&single, 2.0, 1.0).unwrap();
    let mut got = core::mem::MaybeUninit::<RmAcousticsLevelAtDistance<f32>>::zeroed();
    // SAFETY: as above, in single precision.
    let code = unsafe {
        rm_acoustics_level_sum_and_distance_f32(
            single.as_ptr(),
            2,
            2.0,
            1.0,
            got.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    // SAFETY: the call succeeded and wrote the record.
    let got = unsafe { got.assume_init() };
    assert_eq!(got.level.to_bits(), want.level.to_bits());
    assert_eq!(got.loudest, 0);
}

/// An invalid input gives the error of the package with the argument name; a null pointer gives
/// the null-pointer code at its position.
#[test]
fn level_sum_and_distance_errors_and_null_pointer() {
    let levels = [80.0_f64];
    let mut out = core::mem::MaybeUninit::<RmAcousticsLevelAtDistance<f64>>::zeroed();
    // SAFETY: all pointers are live or null as the test intends.
    // SAFETY: a zeroed plain-data error record is valid.
    let mut d = unsafe { core::mem::zeroed::<RmAcousticsErrorDetail>() };
    {
        // SAFETY: the pointers are valid or null, as the test intends.
        let code = unsafe {
            rm_acoustics_level_sum_and_distance(
                levels.as_ptr(),
                1,
                f64::NAN,
                1.0,
                out.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(code & 255, RM_ACOUSTICS_INVALID_INPUT);
        let name: Vec<u8> = d
            .field
            .iter()
            .map(|c| c.to_ne_bytes()[0])
            .take_while(|c| *c != 0)
            .collect();
        assert_eq!(name, b"reference_distance");
        // SAFETY: the pointers are valid or null, as the test intends.
        let code = unsafe {
            rm_acoustics_level_sum_and_distance(
                levels.as_ptr(),
                1,
                1.0,
                f64::INFINITY,
                out.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(code & 255, RM_ACOUSTICS_INVALID_INPUT);
        // SAFETY: the pointers are valid or null, as the test intends.
        let code = unsafe {
            rm_acoustics_level_sum_and_distance(
                ptr::null(),
                1,
                1.0,
                1.0,
                out.as_mut_ptr(),
                ptr::null_mut(),
            )
        };
        assert_eq!(code, RM_ACOUSTICS_NULL_POINTER + 256);
        // SAFETY: the pointers are valid or null, as the test intends.
        let code = unsafe {
            rm_acoustics_level_sum_and_distance(
                levels.as_ptr(),
                1,
                1.0,
                1.0,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        assert_eq!(code, RM_ACOUSTICS_NULL_POINTER + 256 * 5);
    }
}
