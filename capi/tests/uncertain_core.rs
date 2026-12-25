//! Tests of the C measured types, notes and the shared propagation machinery.

use core::ffi::{CStr, c_char};
use core::mem::{offset_of, size_of};
use ricemath_acoustics_capi::uncertain::{
    Failure, Limit, RM_ACOUSTICS_ALL_UNAVAILABLE, RM_ACOUSTICS_BAD_CORRELATION,
    RM_ACOUSTICS_BAD_STD_DEV, RmMeasured, RmMeasuredOut, Seam, Side, Spec, code, measured_out,
    nominal_error, propagate, read_std_devs, rm_acoustics_note_text, stage,
};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn text(p: *const c_char) -> String {
    // SAFETY: the function returns a static nul-terminated string.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

fn spec<const N: usize>(
    values: [f64; N],
    std_devs: [f64; N],
    r: Option<&[[f64; N]; N]>,
) -> Spec<'_, N> {
    let mut positions = [0; N];
    for (i, p) in positions.iter_mut().enumerate() {
        *p = i;
    }
    Spec {
        values,
        std_devs,
        correlation: r,
        limits: [Limit::NONE; N],
        positions,
    }
}

fn cc(compiler: &str, std: &str, lang: &str, file: &str, extra: &[&str]) -> bool {
    let root = env!("CARGO_MANIFEST_DIR");
    let inc = format!("{root}/include");
    let dir = format!("{root}/tests/c_headers");
    let path = format!("{dir}/{file}");
    Command::new(compiler)
        .args([
            std,
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
        ])
        .args(["-x", lang, "-I", &inc, "-I", &dir])
        .args(extra)
        .arg(&path)
        .status()
        .is_ok_and(|s| s.success())
}

#[test]
fn frozen_layouts_in_rust_and_c99() {
    assert_eq!(
        (
            size_of::<RmMeasured<f64>>(),
            offset_of!(RmMeasured<f64>, std_dev)
        ),
        (16, 8)
    );
    assert_eq!(
        (
            size_of::<RmMeasuredOut<f64>>(),
            offset_of!(RmMeasuredOut<f64>, note)
        ),
        (24, 16)
    );
    assert_eq!(
        (
            size_of::<RmMeasured<f32>>(),
            offset_of!(RmMeasured<f32>, std_dev)
        ),
        (8, 4)
    );
    assert_eq!(
        (
            size_of::<RmMeasuredOut<f32>>(),
            offset_of!(RmMeasuredOut<f32>, note)
        ),
        (12, 8)
    );
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/include/ricemath_acoustics_uncertain.h"
    );
    let header = std::fs::read_to_string(path).unwrap_or_default();
    assert!(header.contains("FROZEN LAYOUTS"));
    if !tool_present("cc", "--version") {
        return;
    }
    assert!(cc("cc", "-std=c99", "c", "layout.c", &[]));
}

#[test]
fn note_text_decodes_every_form() {
    assert_eq!(text(rm_acoustics_note_text(0)), "nothing to report");
    assert_eq!(text(rm_acoustics_note_text(code(1, Some(2)))), "near_limit");
    assert_eq!(
        text(rm_acoustics_note_text(code(2, Some(0)))),
        "unavailable"
    );
    assert_eq!(text(rm_acoustics_note_text(1)), "near_limit");
    assert_eq!(text(rm_acoustics_note_text(2)), "unavailable");
    assert_eq!(code(1, Some(2)), 1 + 256 * 3);
}

#[test]
fn shared_types_compile_in_both_orders_in_c_and_cpp() {
    if tool_present("cc", "--version") {
        assert!(cc("cc", "-std=c99", "c", "shared.c", &[]));
        assert!(cc("cc", "-std=c99", "c", "shared.c", &["-DOTHER_FIRST"]));
    }
    if !tool_present("c++", "--version") {
        return;
    }
    assert!(cc("c++", "-std=c++11", "c++", "shared.c", &[]));
    assert!(cc(
        "c++",
        "-std=c++11",
        "c++",
        "shared.c",
        &["-DOTHER_FIRST"]
    ));
}

#[test]
fn covariance_sum_identity_and_exact_inputs() {
    let g = [1.0, -2.0, 3.0];
    let sd = [0.5, 0.25, 0.0];
    let side = |_| Side {
        value: 7.0,
        gradient: g,
    };
    let o = propagate(&spec([1.0; 3], sd, None), &[], side).unwrap();
    let want = (g[0] * sd[0]).powi(2) + (g[1] * sd[1]).powi(2);
    assert!((o.std_dev - want.sqrt()).abs() < 1e-15);
    assert_eq!(o.gradient, g);
    assert_eq!(o.note, 0);
    let r = [[1.0, 0.5, 0.2], [0.5, 1.0, 0.1], [0.2, 0.1, 1.0]];
    let u = [0.5, 0.25, 0.1];
    let o = propagate(&spec([1.0; 3], u, Some(&r)), &[], side).unwrap();
    let mut var = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            var += g[i] * g[j] * u[i] * u[j] * r[i][j];
        }
    }
    assert!((o.std_dev - var.sqrt()).abs() < 1e-14);
    let exact = propagate(&spec([1.0; 3], [0.0; 3], None), &[], side).unwrap();
    assert_eq!(exact.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(exact.gradient, g);
    let bad = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let e = propagate(&spec([1.0; 3], sd, Some(&bad)), &[], side).unwrap_err();
    assert_eq!(e, Failure::Error(RM_ACOUSTICS_BAD_CORRELATION));
}

#[test]
fn interval_note_and_nominal_error() {
    let mut s = spec([1.0, 5.0], [0.0, 0.6], None);
    s.limits[1] = Limit {
        lo: Some(4.0),
        hi: None,
        lo_open: false,
        hi_open: false,
    };
    let side = |_| Side {
        value: 1.0,
        gradient: [1.0, 1.0],
    };
    let o = propagate(&s, &[], side).unwrap();
    assert_eq!(o.note, code(1, Some(1)));
    assert_eq!(nominal_error(&s), None);
    s.values[1] = 3.0;
    assert_eq!(nominal_error(&s), Some(1 + 256 * 2));
    s.limits[1].lo_open = true;
    s.values[1] = 4.0;
    assert_eq!(nominal_error(&s), Some(1 + 256 * 2));
}

#[test]
fn coincident_seams_use_the_largest_whole_side() {
    let s = spec([1.0, 1.0], [0.1, 0.1], None);
    let seam = |input| Seam {
        input: Some(input),
        quantity: 1.0,
        threshold: 1.0,
        quantity_std_dev: 0.1,
    };
    let seams = [seam(0), seam(1)];
    // Four side combinations; the gradient grows with the mask; the values differ by 1e-6 steps.
    let side = |m: u32| Side {
        value: 5.0 + f64::from(m) * 1e-6,
        gradient: [f64::from(m) + 1.0, 0.5],
    };
    let o = propagate(&s, &seams, side).unwrap();
    let u = (16.0_f64 * 0.01 + 0.25 * 0.01).sqrt();
    let step = 3e-6;
    assert!((o.std_dev - (u + step)).abs() < 1e-12);
    let scale = (u + step) / u;
    assert!((o.gradient[0] - 4.0 * scale).abs() < 1e-12);
    assert!((o.gradient[1] - 0.5 * scale).abs() < 1e-12);
    assert_eq!(o.note, code(1, Some(0)));
    // Exact inputs: u is 0 and nothing divides by zero.
    let exact = spec([1.0, 1.0], [0.0, 0.0], None);
    let z = propagate(&exact, &seams, |_| Side {
        value: 5.0,
        gradient: [1.0, 1.0],
    })
    .unwrap();
    assert_eq!(z.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!(z.gradient, [1.0, 1.0]);
    // A far seam keeps its nominal side: only that mask is asked.
    let far = [Seam {
        input: None,
        quantity: 9.0,
        threshold: 1.0,
        quantity_std_dev: 0.1,
    }];
    let o = propagate(&s, &far, |m| {
        assert_eq!(m, 1);
        Side {
            value: 1.0,
            gradient: [1.0, 1.0],
        }
    })
    .unwrap();
    assert_eq!(o.note, 0);
}

#[test]
fn a_jump_makes_the_output_unavailable() {
    let s = spec([1.0], [0.1], None);
    let seam = [Seam {
        input: Some(0),
        quantity: 1.0,
        threshold: 1.0,
        quantity_std_dev: 0.1,
    }];
    let jump = |m: u32| Side {
        value: f64::from(m),
        gradient: [1.0],
    };
    let r = propagate(&s, &seam, jump);
    assert_eq!(r, Err(Failure::Unavailable(code(2, Some(0)))));
    let out = measured_out(4.0_f64, r).unwrap();
    assert!(out.value.is_nan() && out.std_dev.is_nan());
    assert_eq!(out.note, code(2, Some(0)));
    let plain = propagate(&s, &[], |_| Side {
        value: 1.0,
        gradient: [1.0],
    });
    let ok = measured_out(4.0_f64, plain).unwrap();
    // Only the affected output is lost; the other stays.
    let staged = stage([Ok(out), Ok(ok)]).unwrap();
    assert!(staged[0].value.is_nan());
    assert_eq!(staged[1].value.to_bits(), 4.0_f64.to_bits());
    // Every output lost: an error naming the input.
    let all = stage([Ok(out), Ok(out)]).unwrap_err();
    assert_eq!(all, RM_ACOUSTICS_ALL_UNAVAILABLE + 256);
    // A jump with u = 0 is unavailable too: s > 0.01 * 0.
    let z = propagate(&spec([1.0], [0.0], None), &seam, jump);
    assert!(matches!(z, Err(Failure::Unavailable(_))));
    // The f32 output narrows.
    let two = propagate(&s, &[], |_| Side {
        value: 1.0,
        gradient: [2.0],
    });
    let o32 = measured_out(1.5_f32, two).unwrap();
    assert_eq!(o32.std_dev.to_bits(), 0.2_f32.to_bits());
}

#[test]
fn invalid_std_dev_names_the_input_and_keeps_memory() {
    for bad in [-1.0_f64, f64::INFINITY, f64::NAN] {
        let e = read_std_devs([0.1, bad], [3, 4]).unwrap_err();
        assert_eq!(e, code(RM_ACOUSTICS_BAD_STD_DEV, Some(4)));
        assert_eq!(e & 255, 16);
        let sentinel = RmMeasuredOut {
            value: 123.0_f64,
            std_dev: 456.0,
            note: 789,
        };
        let before = sentinel;
        let r = propagate(&spec([1.0, 1.0], [0.1, bad], None), &[], |_| Side {
            value: 1.0,
            gradient: [1.0, 1.0],
        });
        let staged = measured_out(1.0, r).and_then(|o| stage([Ok(o)]));
        assert_eq!(staged.unwrap_err(), code(RM_ACOUSTICS_BAD_STD_DEV, Some(1)));
        assert_eq!(sentinel, before);
    }
    assert!(read_std_devs([0.0_f32, 1.0], [0, 1]).is_ok());
    assert!(read_std_devs([f32::NAN], [0]).is_err());
}
