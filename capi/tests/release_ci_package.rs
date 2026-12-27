//! Static checks that release-ci.yml tests the unpacked crate package in each of its three jobs.
#![cfg(test)]

use std::fs;

fn workflow() -> String {
    fs::read_to_string(format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default()
}

/// The text of one job: from its header line to the next job header (a line with two spaces).
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let header = format!("\n  {name}:\n");
    let Some(at) = text.find(&header) else {
        return "";
    };
    let rest = &text[at + header.len()..];
    let mut end = rest.len();
    let mut pos = 0;
    for line in rest.split_inclusive('\n') {
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            end = pos;
            break;
        }
        pos += line.len();
    }
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "job {name} not found");
        assert!(
            body.contains("cargo package --no-verify"),
            "{name}: no cargo package"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(body.contains("unpacked"), "{name}: no unpacked folder");
        if name != "emulated" {
            assert!(
                body.contains("package-test"),
                "{name}: no separate target folder"
            );
        }
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
    assert!(job(&text, "native").contains("cargo test --release --config"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}: no check for one .crate file"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let native = workflow();
    let body = job(&native, "native");
    assert!(body.contains("RUNNER_OS\" = Windows"));
    assert!(body.contains("cygpath -u"));
}
