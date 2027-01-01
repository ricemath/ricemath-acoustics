//! Repository gate prerequisites fail explicitly; package tests need no gate scripts.

#[cfg(test)]
mod common;

use std::path::Path;
use std::process::Command;

fn repository_file(relative: &str) -> Option<std::path::PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    if path.is_file() {
        return Some(path);
    }
    assert_ne!(
        std::env::var("RICEMATH_REPO_TESTS").as_deref(),
        Ok("1"),
        "required repository file is missing: {relative}"
    );
    println!("no {relative} here (unpacked crate file): repository check omitted");
    None
}

fn run_check(path: &str, items: &str) -> Option<(i32, String)> {
    let helper = repository_file("tools/gate_tools.sh")?;
    let script = format!(". \"$1\"; check_tools {items}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script, "gate-tools"])
        .arg(helper)
        .env("PATH", path)
        .output()
        .expect("bash runs");
    Some((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
fn missing_tools_are_all_named() {
    let Some((code, err)) = run_check("/nonexistent", "no-such-tool-a no-such-tool-b") else {
        return;
    };
    assert_eq!(code, 1);
    assert!(err.contains("MISSING TOOL: no-such-tool-a"));
    assert!(err.contains("MISSING TOOL: no-such-tool-b"));
}

#[test]
fn present_tool_passes() {
    // A shell builtin is present even with an empty PATH.
    let Some((code, err)) = run_check("/nonexistent", "printf") else {
        return;
    };
    assert_eq!(code, 0, "{err}");
}

#[test]
fn gate_has_no_skipped_line_for_a_tool() {
    let Some(path) = repository_file("tools/gate.sh") else {
        return;
    };
    let gate = std::fs::read_to_string(path).expect("repository gate is readable");
    assert!(!gate.lines().any(|l| l.contains("SKIPPED")));
}
