//! Build the C library into a folder of its own, so that the tests find it whatever the
//! target folder of the outer `cargo test` is.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Path of the static C library built by `cargo build --release -p ricemath-acoustics-capi`
/// into `<repository>/target/capi-tests`. The build runs once per test process. A failing
/// build returns its error text, so the calling test fails with it.
pub(crate) fn library() -> Result<PathBuf, String> {
    static BUILT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BUILT.get_or_init(build).clone()
}

fn repository() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "the capi manifest folder has no parent (repository root)".to_string())
}

fn build() -> Result<PathBuf, String> {
    let root = repository()?;
    let target = root.join("target/capi-tests");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(&root)
        .env_remove("CARGO_BUILD_TARGET")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-acoustics-capi",
            "--target-dir",
        ])
        .arg(&target)
        .output()
        .map_err(|error| format!("cannot start cargo: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo build of the C library failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let library = target.join("release/libricemath_acoustics_capi.a");
    if !library.is_file() {
        return Err(format!("missing {}", library.display()));
    }
    Ok(library)
}
