//! Check the release workflow's package folder discovery on bash and sh.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const WORKFLOW: &str = ".github/workflows/release-ci.yml";
const BASH_GLOB: &str = r#"dirs=("$pkg_dir/${LIB_CRATE}"-*/)"#;
const BASH_CHECK: &str = r#"if [ "${#dirs[@]}" -ne 1 ] || [ ! -f "${dirs[0]}Cargo.toml" ]; then echo "expected exactly one unpacked package with Cargo.toml"; exit 1; fi"#;
const BASH_MKDIR: &str = r#"mkdir -p "${dirs[0]}vendor/generated""#;
const BASH_COPY: &str = r#"cp -R vendor/generated/num-core "${dirs[0]}vendor/generated/""#;
const SH_GLOB: &str = r#"set -- /tmp/unpacked/"$LIB_CRATE"-*/"#;
const SH_CHECK: &str = r#"if [ "$#" -ne 1 ] || [ ! -f "$1/Cargo.toml" ]; then echo "expected exactly one unpacked package with Cargo.toml"; exit 1; fi"#;
const SH_MKDIR: &str = r#"mkdir -p "$1/vendor/generated""#;
const SH_COPY: &str = r#"cp -R vendor/generated/num-core "$1/vendor/generated/""#;

fn temporary_root() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    std::env::temp_dir().join(format!(
        "acoustics-package-folder-{}-{nanos}",
        std::process::id()
    ))
}

fn run_shell(shell: &str, script: &str, root: &Path) -> Result<(), String> {
    let result = Command::new(shell)
        .arg("-eu")
        .arg("-c")
        .arg(script)
        .env("TEST_ROOT", root)
        .env("LIB_CRATE", "ricemath-acoustics")
        .output()
        .map_err(|error| format!("could not start {shell}: {error}"))?;
    if result.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{shell} failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ))
    }
}

fn check_workflow(workflow: &str) -> Result<(), String> {
    if [BASH_GLOB, BASH_CHECK, BASH_MKDIR, BASH_COPY]
        .iter()
        .any(|line| workflow.matches(line).count() != 2)
        || [SH_GLOB, SH_CHECK, SH_MKDIR, SH_COPY]
            .iter()
            .any(|line| workflow.matches(line).count() != 1)
    {
        return Err(
            "expected package folder discovery in the native, musl, and emulated jobs".to_owned(),
        );
    }
    for line in workflow.lines() {
        let command = line.trim();
        if command.starts_with("mkdir ") && command.contains('*') {
            return Err(format!("mkdir path must not contain a wildcard: {command}"));
        }
    }
    Ok(())
}

fn make_archive(root: &Path) -> Result<(), String> {
    let package = root.join("source/ricemath-acoustics-0.1.2");
    fs::create_dir_all(package.join("vendor/generated/num-core"))
        .map_err(|error| error.to_string())?;
    fs::write(package.join("Cargo.toml"), "[package]\nname = \"probe\"\n")
        .map_err(|error| error.to_string())?;
    let vendor_core = root.join("vendor/generated/num-core");
    fs::create_dir_all(&vendor_core).map_err(|error| error.to_string())?;
    fs::write(
        vendor_core.join("Cargo.toml"),
        "[package]\nname = \"probe-core\"\n",
    )
    .map_err(|error| error.to_string())?;
    let result = Command::new("tar")
        .args(["-czf"])
        .arg(root.join("package.tar.gz"))
        .arg("-C")
        .arg(root.join("source"))
        .arg("ricemath-acoustics-0.1.2")
        .status()
        .map_err(|error| format!("could not start tar: {error}"))?;
    if result.success() {
        Ok(())
    } else {
        Err("could not create package archive".to_owned())
    }
}

fn run_bash(root: &Path) -> Result<(), String> {
    let script = format!(
        "cd \"$TEST_ROOT\"\nmkdir -p \"$TEST_ROOT/bash-unpacked\"\ntar -xzf \"$TEST_ROOT/package.tar.gz\" -C \"$TEST_ROOT/bash-unpacked\"\npkg_dir=\"$TEST_ROOT/bash-unpacked\"\n{BASH_GLOB}\n{BASH_CHECK}\n{BASH_MKDIR}\n{BASH_COPY}\n(cd \"${{dirs[0]}}\" && pwd -P > \"$TEST_ROOT/bash-cd\")\n"
    );
    run_shell("bash", &script, root)?;
    check_package_and_cd(root, "bash")
}

fn run_sh(root: &Path) -> Result<(), String> {
    let glob = SH_GLOB.replace("/tmp/unpacked", "$TEST_ROOT/sh-unpacked");
    let script = format!(
        "cd \"$TEST_ROOT\"\nmkdir -p \"$TEST_ROOT/sh-unpacked\"\ntar -xzf \"$TEST_ROOT/package.tar.gz\" -C \"$TEST_ROOT/sh-unpacked\"\n{glob}\n{SH_CHECK}\n{SH_MKDIR}\n{SH_COPY}\ncd \"$1\"\npwd -P > \"$TEST_ROOT/sh-cd\"\n"
    );
    run_shell("sh", &script, root)?;
    check_package_and_cd(root, "sh")
}

fn check_package_and_cd(root: &Path, shell: &str) -> Result<(), String> {
    let unpacked = root.join(format!("{shell}-unpacked"));
    let paths = fs::read_dir(unpacked)
        .map_err(|error| error.to_string())?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    if paths.len() != 1
        || !paths
            .first()
            .is_some_and(|path| path.join("Cargo.toml").is_file())
    {
        return Err(format!(
            "{shell}: expected exactly one package folder, found {paths:?}"
        ));
    }
    let entered =
        fs::read_to_string(root.join(format!("{shell}-cd"))).map_err(|error| error.to_string())?;
    if !entered.trim_end().ends_with("ricemath-acoustics-0.1.2") {
        return Err(format!("{shell}: cd did not enter the unpacked package"));
    }
    Ok(())
}

#[test]
fn workflow_package_folder_lines_work_in_bash_and_sh() -> Result<(), String> {
    let workflow_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKFLOW);
    if !workflow_path.is_file() {
        println!("{WORKFLOW} is absent from the unpacked crate; skipping workflow check");
        return Ok(());
    }
    check_workflow(&fs::read_to_string(workflow_path).map_err(|error| error.to_string())?)?;
    let root = temporary_root();
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    make_archive(&root)?;
    run_bash(&root)?;
    run_sh(&root)
}
