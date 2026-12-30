//! Checks the documented weighting design and measures its curve error.
#[cfg(test)]
mod common;

use ricemath_acoustics::Weighting;
use ricemath_acoustics::weighting::{frequency_weighting, sos_response_db, weighting_filter};

/// Given the documented rates, when swept, then both filters meet the published bounds.
#[test]
fn measured_curve_error_table() {
    for fs in [
        8000.0_f64, 16000.0, 22050.0, 32000.0, 44100.0, 48000.0, 96000.0, 192_000.0,
    ] {
        let top = 20000.0_f64.min(0.45 * fs);
        let mut maxima = [0.0_f64; 2];
        for (weight, worst) in [Weighting::A, Weighting::C].into_iter().zip(&mut maxima) {
            let mut sos = [[0.0_f64; 6]; 3];
            let n = weighting_filter(weight, fs, &mut sos).unwrap();
            for i in 0..=20000 {
                let f = 10.0 * (top / 10.0).powf(f64::from(i) / 20000.0);
                let delta = sos_response_db(&sos[..n], f, fs).unwrap()
                    - frequency_weighting(weight, f).unwrap();
                *worst = worst.max(delta.abs());
            }
            let bound = if fs >= 96000.0 { 0.001 } else { 0.21 };
            assert!(common::within(*worst, bound), "{weight:?} {fs}: {worst}");
            if fs <= 32000.0 {
                let mut tail = 0.0_f64;
                for i in 0..1000 {
                    let f = fs * (0.45 + 0.05 * f64::from(i) / 1000.0);
                    let delta = sos_response_db(&sos[..n], f, fs).unwrap()
                        - frequency_weighting(weight, f).unwrap();
                    tail = tail.max(delta.abs());
                }
                println!("{weight:?} {fs:.0} Hz: upper tail {tail:.6} dB");
                assert!(common::within(tail, 0.75));
            }
        }
        println!("| {fs:.0} | {:.6} | {:.6} |", maxima[0], maxima[1]);
        let shown = maxima.map(|error| {
            if error < 0.001 {
                "<0.001".to_owned()
            } else {
                format!("{error:.3}")
            }
        });
        let row = format!("| {fs:.0} | {} | {} |", shown[0], shown[1]);
        for document in [
            include_str!("../src/weighting.rs"),
            include_str!("../docs/methods/weighting.md"),
            include_str!("../spec/weighting_filters.yaml"),
            include_str!("../docs/ada.md"),
            include_str!("../docs/c-api.md"),
            include_str!("../docs/excel.md"),
            include_str!("../python/README.md"),
        ] {
            assert!(document.contains(&row), "missing measured row: {row}");
        }
    }
}

/// Given the design docs, when read, then they give the method, measured table and disclaimer.
#[test]
fn design_docs_preserve_method_bounds_and_disclaimer() {
    for text in [
        include_str!("../src/weighting.rs"),
        include_str!("../docs/methods/weighting.md"),
        include_str!("../spec/weighting_filters.yaml"),
    ] {
        for required in [
            "0.32", "0.45", "1000", "8000", "16000", "22050", "32000", "44100", "48000", "96000",
            "192000", "0.069", "0.081", "0.130", "0.131", "0.156", "0.181", "0.196", "0.199",
        ] {
            assert!(text.contains(required), "missing {required}");
        }
        assert!(!text.contains("1.2 dB"));
        assert!(!text.contains("6.2 dB"));
    }
    for text in [
        include_str!("../src/weighting.rs"),
        include_str!("../docs/methods/weighting.md"),
    ] {
        assert!(text.contains("not claimed to meet a class of IEC 61672-1"));
    }
    for text in [
        include_str!("../docs/ada.md"),
        include_str!("../docs/c-api.md"),
        include_str!("../docs/excel.md"),
        include_str!("../python/README.md"),
    ] {
        assert!(text.contains("0.199"));
        assert!(!text.contains("Bilinear frequency weighting filter"));
        assert!(!text.contains("1.2 dB"));
        assert!(!text.contains("6.2 dB"));
    }
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success());
    let changelog = String::from_utf8(shown.stdout).unwrap();
    assert!(changelog.contains("A and C levels from recordings change, most at high frequencies"));
}
