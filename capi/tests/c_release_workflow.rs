//! Static checks of the C release workflow and its documentation.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

/// Return every problem found in a workflow text.
fn problems(wf: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for want in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !wf.contains(want) {
            bad.push(format!("missing {want}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !wf.contains(t) {
            bad.push(format!("missing target {t}"));
        }
    }
    for line in wf.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            bad.push(format!("unpinned: {line}"));
        }
    }
    let release = wf.split("\n  release:").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") {
        bad.push("release job is not gated on push".into());
    }
    bad
}

#[test]
fn workflow_is_valid() {
    assert_eq!(
        problems(&read(".github/workflows/c-release.yml")),
        Vec::<String>::new()
    );
}

#[test]
fn removed_gate_or_pin_is_detected() {
    let wf = read(".github/workflows/c-release.yml");
    let ungated = wf.replace("github.event_name == 'push'", "true");
    assert_ne!(problems(&ungated).len(), 0);
    let sha = "3d3c42e5aac5ba805825da76410c181273ba90b1";
    assert_ne!(problems(&wf.replace(sha, "v7")).len(), 0);
}

#[test]
fn docs_have_prebuilt_section() {
    let doc = read("docs/c-api.md");
    for want in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-acoustics/releases",
        "ricemath-acoustics-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(doc.contains(want), "{want}");
    }
}

#[test]
fn matrix_has_ten_entries_and_level_flags() {
    let wf = read(".github/workflows/c-release.yml");
    let build = wf.split("\n  release:").next().unwrap_or("");
    assert_eq!(build.matches("- target: ").count(), 10);
    for want in [
        "target: aarch64-pc-windows-msvc",
        "os: windows-11-arm",
        "level: x86-64-v3",
        "level: x86-64-v4",
        "-C target-cpu=${LEVEL} -C target-feature=-fma",
        "-arch=$arch -host_arch=$arch",
        "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
        "RICEMATH_ACOUSTICS_LIB",
        "built and not run",
        "test \"${#archives[@]}\" -eq 10",
    ] {
        assert!(wf.contains(want), "{want}");
    }
    assert_eq!(build.matches("level: baseline").count(), 6);
    assert_eq!(build.matches("level: x86-64-v3").count(), 2);
    assert_eq!(build.matches("level: x86-64-v4").count(), 2);
    assert!(!wf.contains("target-cpu=native"));
}

#[test]
fn docs_list_the_archives_normal_first() {
    let doc = read("docs/c-api.md");
    let table = doc.split("| Archive |").nth(1).unwrap_or("");
    let first = table.lines().nth(2).unwrap_or("");
    assert!(first.contains("normal (recommended)"), "{first}");
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
