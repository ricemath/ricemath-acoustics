//! Tests of tools/lint.sh in a temporary git repository, with a small PATH that has false linters.
//! The unpacked crate file has no tools/ folder: then the test prints a message and passes.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
const UTILITIES: &[&str] = &[
    "git", "sh", "mktemp", "grep", "sort", "cut", "dirname", "cat", "touch", "rm", "tee", "sed",
    "printf",
];

#[cfg(unix)]
fn find_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

#[cfg(unix)]
struct Fixture {
    root: PathBuf,
    bin: PathBuf,
}

#[cfg(unix)]
impl Fixture {
    fn run(&self, args: &[&str]) -> (i32, String) {
        let output = Command::new(self.bin.join("sh"))
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.root)
            .env_clear()
            .env("PATH", &self.bin)
            .env("HOME", &self.root)
            .output()
            .expect("run tools/lint.sh");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        (output.status.code().unwrap_or(-1), text)
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new(self.bin.join("git"))
            .args(args)
            .current_dir(&self.root)
            .env("PATH", &self.bin)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("create folder");
        fs::write(path, text).expect("write file");
    }
}

#[cfg(unix)]
fn fixture(script: &Path) -> Option<Fixture> {
    let root = std::env::temp_dir().join(format!("lint-script-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let bin = root.join("bin");
    fs::create_dir_all(&bin).ok()?;
    for name in UTILITIES {
        let target = find_tool(name)?;
        std::os::unix::fs::symlink(target, bin.join(name)).ok()?;
    }
    // A false linter: it fails when the last file argument holds the word BAD.
    let false_linter = "#!/bin/sh\nfor a; do f=$a; done\n! grep -q BAD \"$f\"\n";
    for name in ["gfortran", "cobc"] {
        let path = bin.join(name);
        fs::write(&path, false_linter).ok()?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).ok()?;
    }
    let fixture = Fixture { root, bin };
    fixture.write("tools/lint.sh", &fs::read_to_string(script).ok()?);
    fixture.write("fortran/src/a.f90", "program a\nend program a\n");
    fixture.write("cobol/a.cob", "       IDENTIFICATION DIVISION.\n");
    fixture.git(&["init", "-q"]);
    fixture.git(&["add", "-A"]);
    fixture.git(&["commit", "-q", "-m", "start"]);
    fixture.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(fixture)
}

#[cfg(unix)]
#[test]
fn lint_script_selects_languages_and_reports_findings() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        println!("no tools/ folder here (unpacked crate file): test skipped");
        return;
    }
    assert!(script.is_file(), "tools/lint.sh is absent");
    let Some(fx) = fixture(&script) else {
        panic!("cannot build the temporary repository");
    };

    // Given a clean branch, when the script runs, then it names no language.
    let (code, text) = fx.run(&[]);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("lint:"), "{text}");

    // Given a new file of one language, when the script runs, then it lints this language only.
    fx.write("cobol/b.cob", "       IDENTIFICATION DIVISION.\n");
    let (code, text) = fx.run(&[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: cobol is done"), "{text}");
    assert!(!text.contains("fortran"), "{text}");

    // Given a finding, when the script runs, then it exits 1 and names the language.
    fx.write("cobol/b.cob", "BAD\n");
    fx.git(&["add", "-A"]);
    let (code, text) = fx.run(&[]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: cobol has findings"), "{text}");

    // Given a tool that is not installed, when the script needs it, then it fails.
    fs::remove_file(fx.bin.join("cobc")).expect("remove false linter");
    fx.write("cobol/b.cob", "ok\n");
    let (code, text) = fx.run(&["cobol"]);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains("required tool cobc is not installed"),
        "{text}"
    );

    let _ = fs::remove_dir_all(&fx.root);
}

#[test]
fn gate_keeps_the_excel_eslint_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("no tools/ folder here (unpacked crate file): test skipped");
        return;
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate script");
    let excel_step = gate
        .split("step \"Excel: eslint (typescript-eslint strict) and prettier --check\"")
        .nth(1)
        .expect("Excel lint step")
        .split("\nstep ")
        .next()
        .expect("Excel lint step body");
    assert!(
        excel_step.lines().any(|line| line
            == "node \"$JS_TOOLS/node_modules/eslint/bin/eslint.js\" --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"),
        "Excel gate step must run ESLint with the existing configuration and strict options"
    );
}
