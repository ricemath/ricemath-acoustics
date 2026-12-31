//! A gate run with a PATH that lacks a tool fails and names it.
use std::process::Command;

fn run_check(path: &str, items: &str) -> (i32, String) {
    let script = format!(". tools/gate_tools.sh; check_tools {items}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("bash runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn missing_tools_are_all_named() {
    let (code, err) = run_check("/nonexistent", "no-such-tool-a no-such-tool-b");
    assert_eq!(code, 1);
    assert!(err.contains("MISSING TOOL: no-such-tool-a"));
    assert!(err.contains("MISSING TOOL: no-such-tool-b"));
}

#[test]
fn present_tool_passes() {
    let (code, _) = run_check("/usr/bin:/bin", "ls");
    assert_eq!(code, 0);
}

#[test]
fn gate_has_no_skipped_line_for_a_tool() {
    let gate =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh")).unwrap();
    assert!(!gate.lines().any(|l| l.contains("SKIPPED")));
}
