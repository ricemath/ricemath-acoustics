//! Language gaps stay separate, shrink safely and merge without a conflict.

#[cfg(test)]
mod common;

use std::path::Path;
use std::process::Command;

#[test]
fn gap_files_shrink_independently_and_merge() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/check_language_functions.py");
    if !script.is_file() {
        assert!(!root.join(".git").exists(), "language checker is missing");
        return;
    }
    if Command::new("python3").arg("--version").output().is_err() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "the gate needs python3"
        );
        return;
    }
    let output = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn gap_conflict_instructions_name_the_recovery_command() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["AGENTS.md", "docs/language-coverage.md"] {
        let path = root.join(name);
        if !path.is_file() {
            assert!(!root.join(".git").exists(), "{name} is missing");
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        for instruction in [
            "tools/language_gaps/LANGUAGE.txt",
            "python3 -I tools/check_language_functions.py --write",
            "take the version of the base",
            "`git rm`",
            "Never join both sides",
        ] {
            assert!(text.contains(instruction), "{name}: missing {instruction}");
        }
    }
}
