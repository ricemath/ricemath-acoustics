//! Checks that README.md (the crates.io page) is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Returns the byte position of a heading line, or `None` when the heading is absent.
fn heading(text: &str, title: &str) -> Option<usize> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end() == title {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

/// Given the README, when the first line is read, then it is the crate name heading.
#[test]
fn readme_starts_with_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-acoustics"));
}

/// Given the README, when its start is read, then the Languages line and a description come before Install.
#[test]
fn readme_intro_describes_the_crate() {
    let install = heading(README, "## Install").expect("## Install");
    let start = &README[..install];
    let languages = start.find("**Languages:**").expect("Languages line");
    let describes = start.find("sound math").expect("description");
    assert!(languages < describes);
    assert!(!README.contains("## Other languages"));
}

/// Given the README, when the headings are found, then they come in the user order.
#[test]
fn readme_user_headings_in_order() {
    let mut last = 0;
    for title in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading(README, title).unwrap_or_else(|| panic!("missing {title}"));
        assert!(last < at, "{title} out of order");
        last = at;
    }
    let install = heading(README, "## Install").unwrap();
    let quick = heading(README, "## Quick start").unwrap();
    let add = README
        .find("cargo add ricemath-acoustics")
        .expect("cargo add line");
    assert!(install < add && add < quick);
}

/// Given the README, when searched, then it has no text about the development of the repository.
#[test]
fn readme_has_no_factory_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
