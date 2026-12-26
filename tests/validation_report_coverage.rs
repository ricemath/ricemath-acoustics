//! Each documented function is in `docs/validation-report.json` or in `NOT_IN_REPORT`.

/// Documented functions with no reference rows, each with the reason. The withdrawn functions
/// are listed. Every other documented function has rows in `tests/fixtures/values.tsv`, `tests/data/loudness.tsv` or
/// `tests/data/recording.tsv`. An open fault is listed here with the words "open fault".
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("a_weighting", "withdrawn: see docs/WITHDRAWN.md"),
    ("band_bank_accumulate", "withdrawn: see docs/WITHDRAWN.md"),
    ("band_bank_design", "withdrawn: see docs/WITHDRAWN.md"),
    ("highest_band_index", "withdrawn: see docs/WITHDRAWN.md"),
    ("recording_band_levels", "withdrawn: see docs/WITHDRAWN.md"),
    ("band_edges", "withdrawn: see docs/WITHDRAWN.md"),
    ("band_index", "withdrawn: see docs/WITHDRAWN.md"),
    ("c_weighting", "withdrawn: see docs/WITHDRAWN.md"),
    ("decay_time", "withdrawn: see docs/WITHDRAWN.md"),
    ("exact_centre_frequency", "withdrawn: see docs/WITHDRAWN.md"),
    ("frequency_weighting", "withdrawn: see docs/WITHDRAWN.md"),
];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn documented() -> Vec<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

/// The names of one number type section of the report (`f64` or `f32`).
fn reported(ty: &str) -> Vec<String> {
    let text = read("docs/validation-report.json");
    let mut inside = false;
    let mut names = Vec::new();
    for line in text.lines() {
        if line.starts_with("  \"") {
            inside = line.trim_start().starts_with(&format!("\"{ty}\""));
        } else if inside && line.starts_with("    \"") {
            if let Some(n) = line
                .trim_start()
                .strip_prefix('"')
                .and_then(|r| r.split('"').next())
            {
                names.push(n.to_string());
            }
        }
    }
    names
}

#[test]
fn every_documented_function_is_in_the_report_or_in_the_list() {
    let report = reported("f64");
    let docs = documented();
    assert!(docs.len() > 50, "{} sections", docs.len());
    for name in &docs {
        let listed = NOT_IN_REPORT.iter().find(|(n, _)| n == name);
        match (report.contains(name), listed) {
            (false, None) => panic!("{name}: not in the report and not in NOT_IN_REPORT"),
            (true, Some(_)) => panic!("{name}: in the report and in NOT_IN_REPORT"),
            (false, Some((_, why))) => assert!(!why.is_empty(), "{name}: no reason"),
            (true, None) => {}
        }
    }
}

#[test]
fn the_report_and_the_list_name_only_documented_functions() {
    let docs = documented();
    for ty in ["f64", "f32"] {
        for name in reported(ty) {
            assert!(
                docs.contains(&name),
                "{ty} {name}: no section in functions.md"
            );
        }
    }
    for (name, _) in NOT_IN_REPORT {
        assert!(
            docs.iter().any(|d| d == name),
            "{name}: no section in functions.md"
        );
    }
}

#[test]
fn the_f32_entries_are_a_subset_of_the_f64_entries() {
    let double = reported("f64");
    for name in reported("f32") {
        assert!(double.contains(&name), "{name}");
    }
}
