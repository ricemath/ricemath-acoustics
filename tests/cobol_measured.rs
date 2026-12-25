//! Checks the COBOL measured binding: coverage of the scope table, the generated files, the user page
//! and, when cobc and the C library are present, the COBOL test program and the example.

use std::path::Path;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const COPYBOOK: &str = include_str!("../cobol/copy/ricemath-measured.cpy");
const PAGE: &str = include_str!("../cobol/README.md");
const GATE: &str = include_str!("../cobol/gate.sh");
const REFERENCE: &str = include_str!("data/uncertain_reference.tsv");

/// Names of the functions that the scope table marks `in scope`.
fn in_scope() -> Vec<String> {
    SCOPE
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1))
        .filter_map(|p| p.rsplit("::").next())
        .map(str::to_owned)
        .collect()
}

/// Given the scope table, when the copybook is read, then every in-scope function has a `-U` paragraph that
/// calls the C `_propagate` function.
#[test]
fn every_in_scope_function_has_a_u_paragraph() {
    let names = in_scope();
    assert!(names.len() >= 30, "found {} in-scope rows", names.len());
    for name in names {
        let word = name.to_uppercase().replace('_', "-");
        assert!(
            COPYBOOK.contains(&format!("       {word}-U.\n")),
            "paragraph {word}-U"
        );
        assert!(
            COPYBOOK.contains(&format!("\"rm_acoustics_{name}_propagate\"")),
            "C call of {name}"
        );
    }
}

/// Given the reference table, when its rows are read, then every function of a row has a `-U` paragraph.
#[test]
fn every_reference_function_is_covered() {
    for line in REFERENCE.lines().filter(|l| !l.starts_with('#')) {
        let name = line.split('\t').next().unwrap_or("");
        let word = name.to_uppercase().replace('_', "-");
        assert!(
            COPYBOOK.contains(&format!("       {word}-U.\n")),
            "reference {name}"
        );
    }
}

/// Given the generator, when it runs with --check, then the generated COBOL files are current.
#[cfg(unix)]
#[test]
fn generated_cobol_files_are_current() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "tools/gen_cobol_measured.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3");
    assert!(status.success());
}

/// Given the user page, when it is read, then the plain example comes first and a later section shows paired
/// calls, note access and the statement that plain calls do not change.
#[test]
fn page_shows_plain_example_before_uncertainty() {
    let plain = PAGE.find("## Example").expect("plain section");
    let later = PAGE
        .find("## Measured inputs and uncertainty notes")
        .expect("measured section");
    assert!(plain < later);
    assert!(!PAGE[..later].contains("measured"));
    assert!(!PAGE[..later].contains("uncertain"));
    let section = &PAGE[later..];
    assert!(section.contains("Plain calls do not change"));
    assert!(section.contains("PERFORM SPEED-OF-SOUND-AIR-U"));
    assert!(section.contains("RM-U-NOTE-TEXT"));
    assert!(section.contains("rm_acoustics_note_text"));
}

/// Given the COBOL gate script, when it is read, then it builds and runs the measured test and the example.
#[test]
fn cobol_gate_runs_the_measured_tests() {
    assert!(GATE.contains("check_measured"));
    assert!(GATE.contains("gen_cobol_measured.py --check"));
    assert!(GATE.contains("example_measured"));
}

/// Given cobc and the C library, when the gate script runs, then the plain example, the measured test
/// program and the measured example pass. It covers references, covariance, exact inputs, invalid input,
/// notes, corners and jumps.
#[cfg(unix)]
#[test]
fn cobol_measured_program_passes() {
    if !tool_present::tool_present("bash", "--version")
        || !tool_present::tool_present("python3", "--version")
        || !tool_present::tool_present("cobc", "--version")
    {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("target/release/libricemath_acoustics_capi.a");
    if !lib.exists() {
        return;
    }
    let status = Command::new("bash")
        .arg("cobol/gate.sh")
        .current_dir(root)
        .status()
        .expect("bash");
    assert!(status.success());
}
