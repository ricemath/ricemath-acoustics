//! Structural checks for the proposed music arithmetic catalogue.
#![cfg(test)]

#[cfg(test)]
mod common;

use core::error::Error;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn check_block(name: &str, lines: &[&str]) -> Result<(), String> {
    let inputs: Vec<_> = lines
        .iter()
        .filter(|line| line.starts_with("- Input:"))
        .collect();
    if inputs.is_empty()
        || inputs.iter().any(|line| {
            ["- Input:", "; unit:", "; range:"].iter().any(|marker| {
                !line.split_once(marker).is_some_and(|(_, value)| {
                    !value
                        .split(';')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .trim_end_matches('.')
                        .is_empty()
                })
            })
        })
    {
        return Err(format!("{name}: missing input range or unit"));
    }
    for field in ["Formula:", "Result:", "Errors:"] {
        if !lines.iter().any(|line| {
            line.strip_prefix(field)
                .is_some_and(|s| !s.trim().is_empty())
        }) {
            return Err(format!("{name}: missing {field}"));
        }
    }
    if lines
        .iter()
        .filter(|line| {
            line.starts_with("- Worked:") && line.contains(" -> ") && line.contains("; check:")
        })
        .count()
        < 3
    {
        return Err(format!("{name}: fewer than three checked worked values"));
    }
    if !lines.iter().any(|line| {
        ["Source:", "Derivation:", "Definition:"]
            .iter()
            .any(|prefix| {
                line.strip_prefix(prefix)
                    .is_some_and(|s| !s.trim().is_empty())
            })
    }) {
        return Err(format!("{name}: missing source, derivation or definition"));
    }
    Ok(())
}

fn check_catalogue(text: &str, public: &BTreeSet<String>) -> Result<usize, String> {
    let mut names = BTreeSet::new();
    let mut part_counts: Vec<usize> = Vec::new();
    let mut in_part = false;
    let mut block: Option<(&str, Vec<&str>)> = None;
    for line in text.lines().chain(core::iter::once("## End")) {
        if line.starts_with("## ") || line.starts_with("### ") {
            if let Some((name, lines)) = block.take() {
                check_block(name, &lines)?;
            }
        }
        if line.starts_with("## ") {
            in_part = line.starts_with("## Part ");
            if in_part {
                part_counts.push(0);
            }
        } else if let Some(name) = line.strip_prefix("### ") {
            if !names.insert(name.to_owned()) {
                return Err(format!("{name}: duplicate name"));
            }
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
                || !name.starts_with(|c: char| c.is_ascii_lowercase())
            {
                return Err(format!("{name}: invalid snake_case name"));
            }
            if !in_part {
                return Err(format!("{name}: function outside a part"));
            }
            if public.contains(name) {
                return Err(format!("{name}: already public in src/"));
            }
            if let Some(count) = part_counts.last_mut() {
                *count += 1;
            }
            block = Some((name, Vec::new()));
        } else if let Some((_, lines)) = &mut block {
            lines.push(line);
        }
    }
    if names.is_empty() {
        return Err("no proposed functions".to_owned());
    }
    for (index, count) in part_counts.iter().enumerate() {
        if *count > 14 || (*count < 10 && index + 1 < part_counts.len()) || *count == 0 {
            return Err(format!(
                "part {}: invalid function count {count}",
                index + 1
            ));
        }
    }
    Ok(names.len())
}

fn read_catalogue(root: &Path) -> Result<Option<String>, Box<dyn Error>> {
    let path = root.join("docs/expansion/music.md");
    match fs::read_to_string(&path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!(
                "catalogue absent from unpacked package: {}; skipping repository check",
                path.display()
            );
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

fn public_names(directory: &Path) -> Result<BTreeSet<String>, Box<dyn Error>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            names.extend(public_names(&path)?);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(path)?;
            for line in text.lines() {
                let Some(declaration) = line.trim().strip_prefix("pub ") else {
                    continue;
                };
                let mut words = declaration.split_whitespace();
                if words.any(|word| word == "fn") {
                    if let Some(signature) = words.next() {
                        let name: String = signature
                            .chars()
                            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                            .collect();
                        names.insert(name);
                    }
                }
            }
        }
    }
    Ok(names)
}

#[test]
fn catalogue_blocks_have_ranges_formulas_examples_and_derivations() -> Result<(), Box<dyn Error>> {
    let root = std::env::var("CARGO_MANIFEST_DIR")?;
    if let Some(text) = read_catalogue(Path::new(&root))? {
        assert!(
            check_catalogue(&text, &BTreeSet::new()).is_ok(),
            "{:?}",
            check_catalogue(&text, &BTreeSet::new())
        );
    }
    Ok(())
}

const SAMPLE: &str = "## Part 1: Intervals\n### example_interval\n- Input: ratio; unit: dimensionless; range: finite > 0\nResult: cents\nFormula: 1200 log2(ratio)\nErrors: nonpositive or nonfinite ratio\n- Worked: 1 -> 0; check: unison\n- Worked: 2 -> 1200; check: octave\n- Worked: 4 -> 2400; check: two octaves\nDefinition: 1200 cents per octave.\n";

#[test]
fn missing_worked_value_names_the_function() {
    let bad = SAMPLE.replace("- Worked: 4 -> 2400; check: two octaves\n", "");
    assert_eq!(
        check_catalogue(&bad, &BTreeSet::new()),
        Err("example_interval: fewer than three checked worked values".to_owned())
    );
}

#[test]
fn proposed_names_are_not_existing_public_functions() -> Result<(), Box<dyn Error>> {
    let root = std::env::var("CARGO_MANIFEST_DIR")?;
    let root = Path::new(&root);
    if let Some(text) = read_catalogue(root)? {
        let names = public_names(&root.join("src"))?;
        assert!(
            names.contains("wavelength"),
            "source scanner must recognize existing functions"
        );
        let result = check_catalogue(&text, &names);
        assert!(result.is_ok(), "{result:?}");
    }
    Ok(())
}

#[test]
fn malformed_catalogues_are_rejected() {
    assert_eq!(check_catalogue(SAMPLE, &BTreeSet::new()), Ok(1));
    for marker in [
        "Formula:",
        "Definition:",
        "; range:",
        "; unit:",
        "Result:",
        "Errors:",
    ] {
        let bad = SAMPLE.replace(marker, "omitted:");
        assert!(
            check_catalogue(&bad, &BTreeSet::new()).is_err(),
            "missing {marker}"
        );
    }
    let duplicate = format!("{SAMPLE}\n{}", SAMPLE.replace("## Part 1: Intervals\n", ""));
    assert!(check_catalogue(&duplicate, &BTreeSet::new()).is_err());
    let mut crowded = String::from("## Part 1: Intervals\n");
    for index in 0..15 {
        crowded.push_str(
            &SAMPLE
                .replace("## Part 1: Intervals\n", "")
                .replace("example_interval", &format!("interval_{index}")),
        );
    }
    assert!(check_catalogue(&crowded, &BTreeSet::new()).is_err());
    let public = BTreeSet::from(["example_interval".to_owned()]);
    assert!(check_catalogue(SAMPLE, &public).is_err());
    assert!(check_catalogue("", &BTreeSet::new()).is_err());
}

#[test]
fn empty_fields_invalid_names_and_part_boundaries_are_rejected() {
    for (old, new) in [
        ("range: finite > 0", "range:"),
        ("unit: dimensionless", "unit:"),
        ("Input: ratio", "Input:"),
        ("Formula: 1200 log2(ratio)", "Formula:"),
        ("Definition: 1200 cents per octave.", "Definition:"),
        ("example_interval", "BadName"),
        ("## Part 1: Intervals", "## Already here"),
    ] {
        assert!(
            check_catalogue(&SAMPLE.replace(old, new), &BTreeSet::new()).is_err(),
            "accepted {new}"
        );
    }
    let mut full = String::from("## Part 1: Intervals\n");
    for index in 0..14 {
        full.push_str(
            &SAMPLE
                .replace("## Part 1: Intervals\n", "")
                .replace("example_interval", &format!("interval_{index}")),
        );
    }
    assert_eq!(check_catalogue(&full, &BTreeSet::new()), Ok(14));
    full.push_str(&SAMPLE.replace("## Part 1: Intervals", "## Part 2: Final"));
    assert_eq!(check_catalogue(&full, &BTreeSet::new()), Ok(15));
    let short_first = format!(
        "{SAMPLE}\n{}",
        SAMPLE.replace("example_interval", "another_interval")
    );
    assert!(check_catalogue(&short_first, &BTreeSet::new()).is_err());
}

#[test]
fn package_without_catalogue_skips_with_a_message() -> Result<(), Box<dyn Error>> {
    let root = std::env::var("CARGO_MANIFEST_DIR")?;
    assert!(read_catalogue(&Path::new(&root).join("tests/fixtures"))?.is_none());
    Ok(())
}
