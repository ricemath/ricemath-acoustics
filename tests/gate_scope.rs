//! Regression check: the review gate shortener answers its own self-test.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    let required = std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1");
    if !script.is_file() {
        assert!(
            !required,
            "required repository file is missing: tools/gate_scope.py"
        );
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let output = match Command::new("python3")
        .args(["-I", script.to_str().unwrap(), "--self-test"])
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            assert!(!required, "MISSING TOOL: python3: {error}");
            eprintln!("skipped: python3 is not available: {error}");
            return;
        }
    };
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{text}"
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}
