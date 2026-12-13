//! Given the C page, when each C example block is compiled and run, then its output is the text block after it.

use std::path::{Path, PathBuf};
use std::process::Command;

const WRAP_HEAD: &str = "#include \"ricemath_acoustics.h\"\n#include <math.h>\n#include <stdio.h>\n\nint main(void) {\n";
const WRAP_TAIL: &str = "    return 0;\n}\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// Pairs of (C block, expected text block) in the page, before the technical notes.
fn example_pairs(page: &str) -> Vec<(String, String)> {
    let user = page.split("\n## Technical notes").next().expect("page");
    let mut pairs = Vec::new();
    let mut rest = user;
    while let Some(at) = rest.find("```c\n") {
        let after = &rest[at + 5..];
        let end = after.find("\n```").expect("end of C block");
        let code = &after[..end];
        let tail = &after[end + 4..];
        rest = tail;
        let Some(next) = tail.strip_prefix("\n\n```text\n") else {
            continue;
        };
        let stop = next.find("\n```").expect("end of text block");
        pairs.push((code.to_owned(), next[..stop].to_owned()));
    }
    pairs
}

/// The static library of the C crate, built when it is missing.
fn library() -> PathBuf {
    let lib = root().join("target/release/libricemath_acoustics_capi.a");
    if !lib.is_file() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-acoustics-capi",
            ])
            .current_dir(root())
            .status()
            .expect("run cargo");
        assert!(status.success(), "cargo build of the C library");
    }
    lib
}

#[test]
fn c_page_examples_print_what_the_page_shows() {
    let page = std::fs::read_to_string(root().join("docs/c-api.md")).expect("docs/c-api.md");
    let pairs = example_pairs(&page);
    // Two programs of the quick start and one example for each of the 35 functions.
    assert!(pairs.len() >= 37, "found {} examples", pairs.len());
    let lib = library();
    let dir = root().join("target/c-page-test");
    std::fs::create_dir_all(&dir).expect("temp directory");
    for (n, (code, expected)) in pairs.iter().enumerate() {
        let source = if code.contains("int main") {
            format!("{code}\n")
        } else {
            format!("{WRAP_HEAD}{code}\n{WRAP_TAIL}")
        };
        let c_file = dir.join(format!("example{n}.c"));
        let exe = dir.join(format!("example{n}"));
        std::fs::write(&c_file, source).expect("write example");
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&c_file)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("run cc");
        assert!(
            build.status.success(),
            "example {n} does not compile:\n{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output().expect("run example");
        let printed = String::from_utf8_lossy(&run.stdout);
        assert_eq!(
            printed.trim_end(),
            expected.trim_end(),
            "example {n}:\n{code}"
        );
    }
}
