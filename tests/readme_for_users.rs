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

/// Given the README, when the first paragraph is read, then it describes what the crate calculates.
#[test]
fn readme_intro_describes_the_crate() {
    let intro = README
        .lines()
        .skip(1)
        .skip_while(|l| l.trim().is_empty())
        .take_while(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(intro.contains("calculates"), "intro: {intro}");
    assert!(!intro.starts_with('#'));
}

/// Given the README, when the headings are found, then Install, Example and Citations come in order.
#[test]
fn readme_user_headings_in_order() {
    let install = heading(README, "## Install").expect("## Install");
    let example = heading(README, "## Example").expect("## Example");
    let citations = heading(README, "## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let add = README
        .find("cargo add ricemath-acoustics")
        .expect("cargo add line");
    assert!(install < add && add < example);
    if let Some(other) = heading(README, "## Other languages") {
        assert!(example < other);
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
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

/// Given the README, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn readme_other_languages_have_status_and_link() {
    let start = heading(README, "## Other languages").expect("## Other languages");
    let section = &README[start..];
    let end = section[3..].find("\n## ").map_or(section.len(), |e| e + 3);
    let section = &section[..end];
    let mut last = 0;
    for (title, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
    ] {
        let at = heading(section, title).unwrap_or_else(|| panic!("missing {title}"));
        assert!(last < at, "{title} out of order");
        last = at;
        let body = &section[at + title.len()..];
        let body = body.split("\n### ").next().unwrap_or("");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{title} status"
        );
        assert!(body.contains(&format!("]({document})")), "{title} link");
    }
}
