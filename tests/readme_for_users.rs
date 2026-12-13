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

/// Given the README, when its start is read, then the Languages line and the plain description come before Install.
#[test]
fn readme_intro_describes_the_crate() {
    let languages = README.find("\n**Languages:** ").expect("Languages line");
    let description = README
        .find("This library does the sound math for you.")
        .expect("plain description");
    let install = heading(README, "## Install").expect("## Install");
    assert!(languages < description && description < install);
}

/// Given the README, when the headings are found, then they come in the order of the user page.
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
    assert!(heading(README, "## Other languages").is_none());
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

/// Given the README, when each function section is read, then it has the seven parts in order.
#[test]
fn readme_function_sections_have_all_parts() {
    let functions = README
        .split("\n## Functions\n")
        .nth(1)
        .expect("## Functions");
    let functions = functions.split("\n## Errors\n").next().expect("## Errors");
    let sections: Vec<&str> = functions.split("\n### `").skip(1).collect();
    assert_eq!(sections.len(), 35);
    for section in sections {
        let mut last = 0;
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            let at = section
                .find(part)
                .unwrap_or_else(|| panic!("{part} missing in {}", &section[..20]));
            assert!(last <= at, "{part} out of order in {}", &section[..20]);
            last = at;
        }
        assert!(section.contains("| Name | Type | Unit | Meaning | Limits |"));
    }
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
        "not yet published",
        "## Other languages",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
