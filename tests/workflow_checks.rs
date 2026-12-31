//! Checks of the release workflows: names, installed tools, Java set-up and the tag check step.
//! The unpacked crate file has no `.github/`: then the test prints a message and passes.

use std::path::{Path, PathBuf};
use std::process::Command;

fn workflow_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("skipped: .github/workflows is not in this package");
        None
    }
}

fn read_all(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = std::fs::read_to_string(&path).expect("read workflow");
            out.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                text,
            ));
        }
    }
    out.sort();
    out
}

/// Splits a workflow into jobs (text of each job, name).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while i + 4 <= b.len() {
        if &b[i..i + 4] == b"LIB_"
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let mut j = i;
            while j < b.len()
                && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            names.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

/// Returns the undefined `$LIB_` names of a workflow text.
fn undefined_lib(text: &str) -> Vec<String> {
    let defined: Vec<String> = text
        .lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let (k, _) = t.split_once(':')?;
            (k.starts_with("LIB_")
                && k.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
            .then(|| k.to_string())
        })
        .collect();
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !defined.contains(n))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

#[test]
fn every_lib_name_is_defined() {
    let Some(dir) = workflow_dir() else { return };
    for (name, text) in read_all(&dir) {
        let bad = undefined_lib(&text);
        assert!(bad.is_empty(), "{name}: undefined names {bad:?}");
    }
}

#[test]
fn undefined_lib_name_is_reported() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib(text), vec!["LIB_B".to_string()]);
}

fn installs_before(job: &str, tool_line: &str, installers: &[&str]) -> bool {
    let pos = job.find(tool_line).expect("tool line");
    let head = &job[..pos];
    installers.iter().any(|i| head.contains(i))
}

#[test]
fn cpanm_and_pytest_are_installed_in_the_job() {
    let Some(dir) = workflow_dir() else { return };
    for (name, text) in read_all(&dir) {
        for (job, body) in jobs(&text) {
            if let Some(p) = body.find("run: cpanm ").or_else(|| body.find("  cpanm ")) {
                let head = &body[..p];
                assert!(
                    head.contains("install -y cpanminus")
                        && head.contains("PERL5LIB=")
                        && head.contains("GITHUB_ENV"),
                    "{name}/{job}: cpanm is used with no earlier install step with PERL5LIB"
                );
            }
            if body.contains("pytest -q") {
                assert!(
                    installs_before(
                        &body,
                        "pytest -q",
                        &["install pytest", "pytest\"", "pytest\n", " pytest "]
                    ),
                    "{name}/{job}: pytest is not installed before use"
                );
            }
        }
    }
}

#[test]
fn java_jobs_have_setup_java() {
    let Some(dir) = workflow_dir() else { return };
    for (name, text) in read_all(&dir) {
        for (job, body) in jobs(&text) {
            let uses_java = body.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with("javac ")
                    || t.starts_with("java ")
                    || t.starts_with("mvn ")
                    || t.contains("run: mvn ")
            });
            if uses_java {
                let setup = body
                    .find("actions/setup-java@")
                    .unwrap_or_else(|| panic!("{name}/{job}: no setup-java step"));
                let first = body
                    .lines()
                    .position(|l| {
                        let t = l.trim_start();
                        t.starts_with("javac ")
                            || t.starts_with("java ")
                            || t.starts_with("mvn ")
                            || t.contains("run: mvn ")
                    })
                    .unwrap();
                let setup_line = body[..setup].lines().count();
                assert!(
                    setup_line < first,
                    "{name}/{job}: setup-java comes after the first use"
                );
            }
        }
        assert!(
            !text.contains("JAVA_HOME_"),
            "{name}: names a JAVA_HOME with an architecture"
        );
    }
}

fn step_run(text: &str, step_name: &str) -> String {
    let start = text.find(&format!("- name: {step_name}")).expect("step");
    let rest = &text[start..];
    let run = rest.find("run: |\n").expect("run") + "run: |\n".len();
    let mut out = String::new();
    for line in rest[run..].lines() {
        if !line.starts_with("          ") {
            break;
        }
        out.push_str(&line[10..]);
        out.push('\n');
    }
    out
}

fn run_tag_check(tag: &str, tarball: &str) -> bool {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/cpan.yml");
    let text = std::fs::read_to_string(dir).expect("cpan.yml");
    let script = step_run(&text, "Verify the tag version matches the tarball");
    let work = std::env::temp_dir().join(format!("tagcheck-{}-{}", std::process::id(), tag));
    std::fs::create_dir_all(work.join("dist")).expect("mkdir");
    std::fs::write(work.join("dist").join(tarball), b"").expect("tarball");
    let env_file = work.join("env.txt");
    let status = Command::new("bash")
        .arg("-c")
        .arg(&script)
        .current_dir(&work)
        .env("TAG", tag)
        .env("GITHUB_ENV", &env_file)
        .status();
    let ok = match status {
        Ok(s) => s.success(),
        Err(e) => {
            eprintln!("skipped: bash is not available: {e}");
            std::fs::remove_dir_all(&work).ok();
            return true;
        }
    };
    if ok {
        let written = std::fs::read_to_string(&env_file).unwrap_or_default();
        assert!(
            written.contains("VERSION=v0.2.0"),
            "VERSION line: {written}"
        );
    }
    std::fs::remove_dir_all(&work).ok();
    ok
}

#[test]
fn tag_check_step_compares_the_version_with_its_v() {
    if workflow_dir().is_none() {
        return;
    }
    let tarball = "Math-RiceMath-Acoustics-v0.2.0.tar.gz";
    assert!(run_tag_check("v0.2.0", tarball));
    assert!(run_tag_check("perl-v0.2.0", tarball));
    assert!(!run_tag_check("v0.2.1", tarball));
}
