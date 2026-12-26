//! Coverage of the MATLAB measured calls against the uncertain reference table and the docs.

use std::collections::BTreeSet;

const TABLE: &str = include_str!("../matlab/generated/ricemath_acoustics_mex_table.h");
const REFERENCE: &str = include_str!("data/uncertain_reference.tsv");
const DOC: &str = include_str!("../docs/matlab.md");

fn reference_names() -> BTreeSet<&'static str> {
    REFERENCE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| l.split('\t').next())
        .collect()
}

#[test]
fn every_reference_function_has_a_measured_binding() {
    let names = reference_names();
    assert!(names.len() >= 30);
    for name in names {
        let entry = format!("static int32_t prop_{name}(");
        assert!(
            TABLE.contains(&entry),
            "no MATLAB measured binding for {name}"
        );
    }
}

#[test]
fn every_measured_binding_has_reference_rows() {
    let reference = reference_names();
    let prefix = "static int32_t prop_";
    for line in TABLE.lines().filter(|l| l.starts_with(prefix)) {
        let name = line[prefix.len()..].split('(').next().unwrap();
        // The withdrawn weighting calls keep their binding but have no reference rows
        // (docs/WITHDRAWN.md): every call returns the withdrawn error.
        let withdrawn = ["a_weighting", "c_weighting", "frequency_weighting"];
        assert!(
            reference.contains(name) || withdrawn.contains(&name),
            "{name} has no reference rows"
        );
    }
}

#[test]
fn matlab_doc_has_the_uncertainty_section_after_the_plain_example() {
    let quick = DOC.find("## Quick start").unwrap();
    let section = DOC.find("## Uncertainty").unwrap();
    assert!(quick < section);
    let text = &DOC[section..];
    assert!(text.contains("Uncertain handle"));
    assert!(text.contains("independent"));
    assert!(text.contains("near_limit"));
}
