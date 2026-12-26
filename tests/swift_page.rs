//! Regression checks for the Swift page's C API coverage.

#[cfg(test)]
mod common;

use std::process::Command;

#[test]
fn swift_page_requires_c_exports_and_ignores_rust_only_functions() {
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import sys
sys.path.insert(0, 'tools')
from check_swift_page import ROOT, table_problems

page = (ROOT / 'swift/README.md').read_text(encoding='utf-8')
problems, count = table_problems(page)
assert not problems, problems
assert count > 0, 'empty C API coverage'

missing = page.replace('`Acoustics.dbSum`', '`Removed.dbSum`')
problems, missing_count = table_problems(missing)
assert problems == ['no table line for db_sum'], problems
assert missing_count == count, (missing_count, count)
"#,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the Swift page coverage check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
