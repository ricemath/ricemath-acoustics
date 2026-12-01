//! Executable README examples and checks of the documentation acceptance criteria.

#[cfg(test)]
mod common;

#[test]
fn readme_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, db_difference, db_mean, db_sum};
    let levels = [90.0_f64, 90.0];
    let total = db_sum(&levels)?;
    let mean = db_mean(&levels)?;
    assert!((mean - levels[0]).abs() < 1e-11);
    assert!(total > mean);
    let source = db_difference(total, levels[0])?;
    assert!((source - levels[1]).abs() < 1e-11);
    assert!(db_sum::<f64>(&[]).is_err());
    Ok::<(), Error>(())
}

/// Given the public exports, when reading the README, then each function has one index row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let Some((module, names)) = export.split_once("::{") else {
            continue;
        };
        if module == "types" {
            continue;
        }
        let Some((names, _)) = names.split_once('}') else {
            continue;
        };
        for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let row = format!("| `{name}` |");
            assert_eq!(readme.matches(&row).count(), 1, "index entry for {name}");
        }
    }
    let headings = [
        "## What you can compute",
        "## Install and combine sound levels",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Citations",
    ];
    let mut remaining = readme;
    for heading in headings {
        let Some((_, rest)) = remaining.split_once(heading) else {
            panic!("missing or out-of-order heading: {heading}");
        };
        remaining = rest;
    }
}

/// Given the README, when its Rust blocks change, then each body must still match its test.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut count = 0;
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        let Some((body, _)) = block.split_once("```") else {
            panic!("unclosed Rust block");
        };
        let signature = format!("fn readme_block_{}()", index + 1);
        let Some((_, test)) = tests.split_once(&signature) else {
            panic!("missing executable test: {signature}");
        };
        let normalized = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        let normalized_test = test.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        assert!(normalized_test.contains(&normalized));
        count += 1;
    }
    assert_eq!(count, 1);
}

/// Given search metadata, when checked, then descriptions and lists fit the requested limits.
#[test]
fn package_and_repository_metadata_limits() {
    fn value<'a>(document: &'a str, key: &str) -> &'a str {
        document
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{key} = ")))
            .unwrap_or("")
    }
    fn strings(value: &str) -> Vec<&str> {
        value.split('"').skip(1).step_by(2).collect()
    }
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (doc, limit) in [(cargo, 200), (metadata, 350)] {
        let description = value(doc, "description").trim_matches('"');
        assert_ne!(description, "");
        assert!(description.chars().count() <= limit);
    }
    let keywords = strings(value(cargo, "keywords"));
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    let categories = strings(value(cargo, "categories"));
    let empty_categories: [&str; 0] = [];
    assert_ne!(categories, empty_categories);
    assert!(
        categories
            .iter()
            .all(|c| ["science", "mathematics", "no-std"].contains(c))
    );
    let topics = strings(value(metadata, "topics"));
    assert!(!topics.is_empty() && topics.len() <= 20);
    for term in keywords.iter().chain(&topics) {
        assert!(
            term.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        );
    }
    assert!((10..=20).contains(&strings(value(metadata, "search_phrases")).len()));
}
