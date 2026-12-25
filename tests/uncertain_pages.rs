//! Checks the order of the plain and uncertain sections on the Python and R pages.

const PAGES: [(&str, &str); 2] = [
    ("python/README.md", include_str!("../python/README.md")),
    ("r/README.md", include_str!("../r/README.md")),
];

const SECTION: &str = "## Numbers with a known spread";

/// Given each binding page, when it is read, then the text before the uncertainty section omits uncertainty.
#[test]
fn plain_usage_comes_first() {
    for (name, text) in PAGES {
        let at = text
            .find(SECTION)
            .unwrap_or_else(|| panic!("{name}: section missing"));
        let before = text[..at].to_lowercase();
        assert!(
            !before.contains("uncertain"),
            "{name}: uncertainty before the section"
        );
        assert!(
            !before.contains("std_dev"),
            "{name}: std_dev before the section"
        );
    }
}

/// Given each binding page, when the section is read, then it shows both calls and says plain calls do not change.
#[test]
fn later_section_shows_both_calls() {
    for (name, text) in PAGES {
        let at = text.find(SECTION).expect("section");
        let end = text[at + 3..]
            .find("\n## ")
            .map_or(text.len(), |n| at + 3 + n);
        let body = &text[at..end];
        assert!(
            body.contains("plain <-") || body.contains("plain = "),
            "{name}: plain call"
        );
        assert!(body.contains("spread"), "{name}: uncertain call");
        assert!(
            body.contains("Plain calls do not change"),
            "{name}: statement"
        );
    }
}
