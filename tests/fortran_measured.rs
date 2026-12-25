//! Checks the Fortran measured binding: coverage of the scope table, the generated files, the user page
//! and, when gfortran and the C library are present, the Fortran test program.

use std::path::Path;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const MODULE: &str = include_str!("../fortran/src/ricemath_acoustics_measured.f90");
const PAGE: &str = include_str!("../fortran/README.md");
const GATE: &str = include_str!("../fortran/gate.sh");

/// Names of the functions that the scope table marks `in scope` and that have a plain Fortran call.
fn in_scope() -> Vec<String> {
    SCOPE
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1))
        .filter_map(|p| p.rsplit("::").next())
        .map(str::to_owned)
        .collect()
}

/// Given the scope table, when the Fortran module is read, then every in-scope procedure has a same-name generic
/// interface that keeps the plain procedure as a specific one and calls the C `_propagate` function.
#[test]
fn every_in_scope_procedure_has_a_generic_interface() {
    let names = in_scope();
    assert!(names.len() >= 30, "found {} in-scope rows", names.len());
    for name in names {
        assert!(
            MODULE.contains(&format!("  interface {name}\n")),
            "interface {name}"
        );
        assert!(
            MODULE.contains(&format!("module procedure {name}_m, p_{name}")),
            "specific procedures of {name}"
        );
        assert!(
            MODULE.contains(&format!("rm_acoustics_{name}_propagate")),
            "C call of {name}"
        );
    }
}

/// Given the generator, when it runs with --check, then the generated Fortran files are current.
#[cfg(unix)]
#[test]
fn generated_fortran_files_are_current() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "tools/gen_fortran_measured.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3");
    assert!(status.success());
}

/// Given the user page, when it is read, then the plain example comes first and a later section shows paired
/// calls, note access and the statement that plain calls do not change.
#[test]
fn page_shows_plain_example_before_uncertainty() {
    let plain = PAGE.find("## Plain example").expect("plain section");
    let later = PAGE
        .find("## Measured inputs and uncertainty notes")
        .expect("measured section");
    assert!(plain < later);
    assert!(!PAGE[..later].contains("measured"));
    let section = &PAGE[later..];
    assert!(section.contains("Plain calls do not change"));
    assert!(section.contains("call air_density(293.15_c_double"));
    assert!(section.contains("call air_density(measured("));
    assert!(section.contains("note_text(r)"));
}

/// Given the Fortran gate script, when it is read, then it builds and runs the measured test program.
#[test]
fn fortran_gate_runs_the_measured_tests() {
    assert!(GATE.contains("check_measured"));
    assert!(GATE.contains("gen_fortran_measured.py --check"));
}

/// Given gfortran and the C library, when the measured program is built and run, then it passes.
/// It covers references, covariance, exact inputs, invalid input, notes, corners and jumps.
#[cfg(unix)]
#[test]
fn fortran_measured_program_passes() {
    if !tool_present::tool_present("bash", "--version")
        || !tool_present::tool_present("python3", "--version")
        || !tool_present::tool_present("gfortran", "--version")
    {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("target/release/libricemath_acoustics_capi.a");
    if !lib.exists() {
        return;
    }
    let status = Command::new("bash")
        .arg("fortran/gate.sh")
        .current_dir(root)
        .status()
        .expect("bash");
    assert!(status.success());
}
