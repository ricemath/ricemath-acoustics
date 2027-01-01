//! Executable C user-page examples and function-reference acceptance checks.

#[cfg(test)]
mod common {
    /// Check process success and show compiler or runtime diagnostics on failure.
    pub(super) fn succeeded(output: &std::process::Output) {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

use core::fmt::Write as _;
use std::path::Path;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod capi_build;
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

const PAGE: &str = include_str!("../../docs/c-api.md");
const HEADER: &str = include_str!("../include/ricemath_acoustics.h");
const WITHDRAWN_NOTE: &str =
    "Withdrawn: this function gives an error and no value. See docs/WITHDRAWN.md.";

/// Given the C header, when reading the page, then every function has a complete section.
#[test]
fn every_c_function_has_a_user_section() {
    let mut count = 0;
    for declaration in HEADER.lines().filter(|line| {
        (line.starts_with("int32_t ") || line.starts_with("const char *"))
            && !line.contains("_f32(")
            && !["_ratio", "_i64"].iter().any(|ending| {
                line.split("rm_acoustics_")
                    .nth(1)
                    .and_then(|rest| rest.split('(').next())
                    .and_then(|name| name.strip_suffix(ending))
                    .is_some_and(|base| HEADER.contains(&format!("rm_acoustics_{base}(")))
            })
    }) {
        let name = declaration.split("rm_acoustics_").nth(1).expect("name");
        let name = name.split('(').next().expect("function");
        let stem = format!("### {name}\n");
        let section = PAGE.split(&stem).nth(1).unwrap_or_else(|| panic!("{name}"));
        let section = section.split("\n### ").next().expect("body");
        // A withdrawn function gives an error and no value, so its page
        // section states that instead of showing an example call.
        let withdrawn = section.contains(WITHDRAWN_NOTE);
        for field in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            if withdrawn && field == "Example" {
                assert!(section.contains(WITHDRAWN_NOTE), "{name}: withdrawn note");
                continue;
            }
            assert!(
                section.contains(&format!("**{field}:**")),
                "{name}: {field}"
            );
        }
        assert!(section.contains(declaration), "exact declaration of {name}");
        assert!(PAGE.contains(&format!("](#{name})")), "index of {name}");
        count += 1;
    }
    assert_eq!(count, 88);
}

/// Given the page, when read in order, then installation precedes the complete user reference.
#[test]
fn user_sections_are_in_order() {
    let mut rest = PAGE;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
        "## Technical notes",
    ] {
        rest = rest
            .split_once(heading)
            .unwrap_or_else(|| panic!("{heading}"))
            .1;
    }
    assert!(PAGE.trim_end().ends_with("<!-- user-page -->"));
    assert!(!PAGE.contains("](../"));
}

/// Given each C example, when compiled and run, then its output equals the following text block.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c_examples_print_the_documented_results() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("root");
    let mut source =
        String::from("#include <stdio.h>\n#include <math.h>\n#include \"ricemath_acoustics.h\"\n");
    let mut expected = String::new();
    let mut count = 0;
    for block in PAGE.split("```c\n").skip(1) {
        let (body, tail) = block.split_once("```").expect("closed example");
        let output = tail
            .strip_prefix("\n\n```text\n")
            .expect("output after example");
        expected.push_str(output.split_once("```").expect("closed output").0);
        if body.contains("int main(void)") {
            writeln!(source, "#define main example_{count}\n{body}\n#undef main").expect("source");
        } else {
            writeln!(
                source,
                "static int example_{count}(void) {{\n{body}\nreturn 0;\n}}"
            )
            .expect("source");
        }
        count += 1;
    }
    assert_eq!(count, 91, "four complete programs and 87 function examples");
    source.push_str("int main(void) {\n");
    for index in 0..count {
        writeln!(source, "if (example_{index}() != 0) return 1;").expect("call");
    }
    source.push_str("return 0;\n}\n");
    let directory = root.join("target/capi-doc-page");
    std::fs::create_dir_all(&directory).expect("example directory");
    let program = directory.join("examples.c");
    let binary = directory.join("examples");
    std::fs::write(&program, source).expect("example source");
    let library = capi_build::library().expect("C library");
    let compiled = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&program)
        .arg(&library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&binary)
        .output()
        .expect("C compiler");
    common::succeeded(&compiled);
    let run = Command::new(&binary).output().expect("run C examples");
    common::succeeded(&run);
    assert_eq!(
        String::from_utf8(run.stdout).expect("UTF-8 output"),
        expected
    );
}
