//! Release archive layout and documentation of the optional uncertainty header.

use std::path::{Path, PathBuf};
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod capi_build;
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

const PAGE: &str = include_str!("../../docs/c-api.md");
const WORKFLOW: &str = include_str!("../../.github/workflows/c-release.yml");
const HEADER: &str = include_str!("../include/ricemath_acoustics_uncertain.h");
const SECTION: &str = "## Numbers with an uncertainty";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Compile one C file against an include folder and a library, run it and return its output.
#[cfg(all(unix, not(target_env = "musl")))]
fn compile_and_run(
    source: &str,
    include: &Path,
    library: &Path,
    name: &str,
) -> Result<String, String> {
    let binary = root().join("target/capi-release-check").join(name);
    let compiled = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(include)
        .arg(root().join(source))
        .arg(library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&binary)
        .output()
        .map_err(|error| error.to_string())?;
    if !compiled.status.success() {
        return Err(String::from_utf8_lossy(&compiled.stderr).into_owned());
    }
    let run = Command::new(&binary)
        .output()
        .map_err(|error| error.to_string())?;
    if !run.status.success() {
        return Err(format!("{name} failed"));
    }
    String::from_utf8(run.stdout).map_err(|error| error.to_string())
}

/// Given a locally assembled archive layout, when examples compile against it, then both headers are
/// present, the plain smoke test needs only the plain header and the uncertainty example runs.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn optional_header_in_release_archive() {
    assert!(WORKFLOW.contains("LIB_UNCERTAIN_HEADER: ricemath_acoustics_uncertain.h"));
    assert!(WORKFLOW.contains("capi/include/\"$LIB_UNCERTAIN_HEADER\" \"$package/include/\""));
    assert!(WORKFLOW.contains("grep -q \"include/$LIB_UNCERTAIN_HEADER\" listing.txt"));
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let package = root().join("target/capi-release-check/package");
    let include = package.join("include");
    std::fs::create_dir_all(&include).expect("include dir");
    for header in ["ricemath_acoustics.h", "ricemath_acoustics_uncertain.h"] {
        std::fs::copy(
            root().join("capi/include").join(header),
            include.join(header),
        )
        .expect("copy header");
        assert!(include.join(header).is_file());
    }
    let library = capi_build::library().expect("C library");
    compile_and_run("capi/tests/smoke.c", &include, &library, "plain").expect("plain smoke");
    let out = compile_and_run(
        "capi/examples/uncertain_example.c",
        &include,
        &library,
        "measured",
    )
    .expect("measured example");
    assert!(out.contains("ordinary: "));
    let out = compile_and_run(
        "capi/examples/uncertain_linked.c",
        &include,
        &library,
        "linked",
    )
    .expect("linked example");
    assert!(out.starts_with("air_density: "));
}

/// Given the page, when compared with the plain section, then the new section follows the plain
/// sections and ends with the linked-input form.
#[test]
fn plain_documentation_stays_first() {
    let plain = PAGE.find("## Functions").expect("plain functions");
    let errors = PAGE.find("## Errors").expect("errors");
    let section = PAGE.find(SECTION).expect("new section");
    assert!(plain < errors && errors < section);
    let body = PAGE[section..].split("\n## ").next().expect("body");
    assert!(
        body.find("rm_acoustics_speed_of_sound_air(")
            .expect("plain call")
            < body.find("_u(").expect("measured call")
    );
    assert!(body.find("### Linked inputs").expect("linked") > body.find("```c").expect("example"));
    assert!(
        body.rfind("_propagate").expect("propagate")
            > body.rfind("rm_acoustics_note_text").expect("note")
    );
}

/// Given the header and the section, when read, then both tell the caller to inspect note and the
/// page explains the unavailable output, errors, row-major arrays and optional NULL arguments.
#[test]
fn document_linked_inputs_and_availability() {
    assert!(HEADER.contains("always inspect note"));
    let section = PAGE.split(SECTION).nth(1).expect("section");
    let section = section.split("\n## ").next().expect("body");
    for want in [
        "Always read `note`",
        "`unavailable`",
        "`all_unavailable`",
        "`bad_std_dev`",
        "BAD_CORRELATION",
        "row-major",
        "Pass NULL for `correlation`",
        "Pass NULL for `out_grad`",
        "The detail pointer can also be NULL",
        "same unit as the value",
        "standard deviation of 0 means an exact input",
    ] {
        assert!(
            section.contains(want)
                || section.contains(&want.replace("`bad_std_dev`", "BAD_STD_DEV")),
            "{want}"
        );
    }
}
