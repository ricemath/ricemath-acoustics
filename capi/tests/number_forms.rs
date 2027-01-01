//! Coverage of generated C number forms and exact input edges.

#[cfg(test)]
mod common {
    pub(super) fn root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf()
    }
}

#[test]
fn each_index_form_has_a_binding_or_a_documented_reason() {
    for script in ["tools/gen_c_number_forms.py", "tools/gen_capi.py"] {
        let output = std::process::Command::new("python3")
            .args(["-I", script, "--check"])
            .current_dir(common::root())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn rounded_forms_refuse_large_integers_and_zero_denominators() {
    use ricemath_acoustics_capi::{number_forms::*, *};
    let mut out = -7.0;
    let mut detail = core::mem::MaybeUninit::<RmAcousticsErrorDetail>::uninit();
    // SAFETY: Both output objects are aligned, live, writable and disjoint.
    {
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_db_from_power_ratio_i64(
                9_007_199_254_740_993,
                &raw mut out,
                detail.as_mut_ptr(),
            )
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_INVALID_INPUT);
        assert_eq!(out.to_bits(), (-7.0_f64).to_bits());
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        assert_eq!(unsafe { detail.assume_init() }.code, status);
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_db_from_power_ratio_ratio(
                RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1,
                },
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_INVALID_INPUT);
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_db_from_power_ratio_ratio(
                RmRatio { num: 1, den: 0 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_INVALID_INPUT);
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_db_from_power_ratio_ratio(
                RmRatio { num: 1, den: 0 },
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_NULL_POINTER);
    }
}

#[test]
fn exact_forms_preserve_large_integers_and_reject_output_overflow() {
    use ricemath_acoustics_capi::{number_forms::*, *};
    let mut out = RmRatio { num: -7, den: 1 };
    // SAFETY: The output is aligned, writable and live; detail is optional.
    {
        // SAFETY: Each pointer is live, aligned and disjoint.
        assert_eq!(
            // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
            unsafe {
                rm_acoustics_wavelength_i64(
                    9_007_199_254_740_993,
                    1,
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert_eq!(
            out,
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1
            }
        );
        // SAFETY: Each pointer is live, aligned and disjoint.
        assert_eq!(
            // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
            unsafe {
                rm_acoustics_wavelength_ratio(
                    RmRatio { num: 2, den: -4 },
                    RmRatio { num: -1, den: 1 },
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            257
        );
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_mean_free_path_i64(i64::MAX, 1, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_NO_VALUE);
        assert_eq!(
            out,
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1
            }
        );
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_wavelength_ratio(
                RmRatio { num: 1, den: 0 },
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_INVALID_INPUT);
        // SAFETY: Each pointer is live, aligned and disjoint.
        assert_eq!(
            // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
            unsafe {
                rm_acoustics_wavelength_ratio(
                    RmRatio { num: 340, den: -1 },
                    RmRatio { num: 1000, den: -1 },
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            257
        );
    }
}

#[test]
fn f32_overflow_returns_an_error_without_writing_output() {
    use ricemath_acoustics_capi::*;
    let mut out = -7.0_f32;
    // SAFETY: The output is aligned, writable and live; detail is optional.
    {
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_power_ratio_from_db_f32(400.0, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_NO_VALUE);
        assert_eq!(out.to_bits(), (-7.0_f32).to_bits());
        // SAFETY: Each pointer is live, aligned and disjoint.
        // SAFETY: Output pointers are live, aligned and disjoint; detail was initialized by the call.
        let status = unsafe {
            rm_acoustics_db_from_power_ratio_f32(f32::INFINITY, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(rm_acoustics_error_kind(status), RM_ACOUSTICS_INVALID_INPUT);
    }
}

#[test]
fn exact_ratios_normalize_negative_denominators() {
    use ricemath_acoustics_capi::number_forms::{RmRatio, rm_acoustics_wavelength_ratio};
    let mut out = RmRatio { num: 0, den: 1 };
    // SAFETY: out is live, aligned, writable and disjoint from the by-value inputs.
    let status = unsafe {
        rm_acoustics_wavelength_ratio(
            RmRatio { num: -340, den: -1 },
            RmRatio {
                num: -1000,
                den: -1,
            },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out, RmRatio { num: 17, den: 50 });
}
