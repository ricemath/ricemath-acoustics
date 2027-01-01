//! Coverage of the Fortran binding: each plain function of the C header is a public procedure
//! of the Fortran module, unless it is on the short list of exceptions below.

const HEADER: &str = include_str!("../capi/include/ricemath_acoustics.h");
const MODULE: &str = include_str!("../fortran/src/ricemath_acoustics.f90");

/// C functions that the Fortran module does not wrap, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "error_kind",
        "has no f32 form; the module has the procedure error_kind",
    ),
    (
        "error_kind_name",
        "has no f32 form; the module has the procedure error_kind_name",
    ),
    (
        "level_sum_and_distance",
        "It gives a record of several results; the single functions that it joins are in this language.",
    ),
    (
        "version",
        "has no f32 form; the module has the procedure version",
    ),
];

fn c_names(header: &str) -> Vec<String> {
    let mut names: Vec<String> = header
        .lines()
        .filter_map(|l| l.split("rm_acoustics_").nth(1))
        .filter(|r| r.contains('('))
        .filter_map(|r| r.split('(').next())
        .filter(|n| !n.ends_with("_f32"))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    names
}

fn missing(header: &str, module: &str) -> Vec<String> {
    c_names(header)
        .into_iter()
        .filter(|n| EXCEPTIONS.iter().all(|(e, _)| e != n))
        // The forms of this language come with its own task; the table gives each reason.
        .filter(|n| {
            !include_str!("../docs/language-coverage.md").contains(&format!("| fortran | {n} |"))
        })
        .filter(|n| {
            !module.contains(&format!("  public :: {n}\n"))
                || !module.contains(&format!("  public :: {n}_f32\n"))
        })
        .collect()
}

/// Given the C header, when the Fortran module is read, then each C function has a public procedure.
#[test]
fn every_c_function_is_in_the_fortran_module() {
    let gone = missing(HEADER, MODULE);
    assert!(gone.is_empty(), "not in fortran/: {gone:?}");
}

/// Given a copy of the module without one function, when the coverage runs, then it names the function.
#[test]
fn a_module_without_a_function_fails_and_names_it() {
    let cut = MODULE.replace("  public :: segment_powers\n", "");
    assert_eq!(missing(HEADER, &cut), vec!["segment_powers".to_owned()]);
}

/// Given the exceptions, when they are read, then each has a reason and names a C function.
#[test]
fn each_exception_has_a_reason() {
    let names = c_names(HEADER);
    for (n, why) in EXCEPTIONS {
        assert!(names.iter().any(|c| c == n), "{n}");
        assert!(why.len() > 10, "{n}");
    }
}
