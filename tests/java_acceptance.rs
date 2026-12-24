//! Java acceptance: the README shows plain calls first, then an uncertainty section with both call
//! forms, and the gate runs the Java compatibility and reference tests.

const README: &str = include_str!("../java/README.md");
const GATE: &str = include_str!("../tools/gate.sh");

fn position(text: &str, needle: &str) -> usize {
    text.find(needle)
        .unwrap_or_else(|| panic!("missing: {needle}"))
}

#[test]
fn documentation_introduces_plain_calls_first() {
    let section = position(README, "\n## Uncertainty\n");
    let before = &README[..section];
    // Plain usage comes first and uses no uncertainty term.
    assert!(position(before, "## Quick start") < section);
    assert!(position(before, "## Functions") < section);
    for word in ["uncertain", "Measured", "stdDev", "propagat"] {
        // "measured" in ordinary prose is allowed; the type names and the terms are not.
        let text = if word == "Measured" {
            before.to_string()
        } else {
            before.to_lowercase()
        };
        assert!(
            !text.contains(&word.to_lowercase().replace("measured", "Measured")),
            "plain part mentions {word}"
        );
    }
    // The later section shows both call forms and states that plain calls do not change.
    let after = &README[section..];
    assert!(after.contains("Plain calls do not change."));
    assert!(after.contains("// plain call") && after.contains("// measured call"));
    assert!(position(after, "// plain call") < position(after, "// measured call"));
}

#[test]
fn gate_runs_the_java_acceptance_tests() {
    for name in [
        "CompatTest",
        "ReferenceTest tests/data/uncertain_reference.tsv",
    ] {
        assert!(
            GATE.contains(&format!("com.ricemath.acoustics.{name}")),
            "{name}"
        );
    }
}
