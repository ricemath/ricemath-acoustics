//! Checks the SONAME of the shared C library and the NEEDED entry of a program linked with its full path.

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
mod capi_build;

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
mod linux {
    use super::capi_build;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    type TestResult = Result<(), String>;

    /// Run `readelf -d` on a file and return its text.
    fn readelf(file: &Path) -> Result<String, String> {
        let out = Command::new("readelf")
            .arg("-d")
            .arg(file)
            .output()
            .map_err(|error| format!("readelf: {error}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// The names in brackets on the lines of `readelf -d` that carry `kind`.
    fn tags(text: &str, kind: &str) -> Vec<String> {
        text.lines()
            .filter(|line| line.contains(kind))
            .filter_map(|line| {
                line.split('[')
                    .nth(1)
                    .and_then(|rest| rest.split(']').next())
                    .map(str::to_string)
            })
            .collect()
    }

    /// The shared library next to the static library of the C build.
    fn shared_library() -> Result<PathBuf, String> {
        let archive = capi_build::library().map_err(|error| error.to_string())?;
        let folder = archive
            .parent()
            .ok_or_else(|| "no folder for the archive".to_string())?
            .to_path_buf();
        Ok(folder.join("libricemath_acoustics_capi.so"))
    }

    /// Given a Linux build, when the shared library is read, then its SONAME is `libricemath_acoustics_capi.so`.
    #[test]
    fn soname_is_the_short_name() -> TestResult {
        let so = shared_library()?;
        if !so.is_file() {
            return Err(format!("missing {}", so.display()));
        }
        let names = tags(&readelf(&so)?, "(SONAME)");
        if names != ["libricemath_acoustics_capi.so"] {
            return Err(format!("SONAME is {names:?}"));
        }
        Ok(())
    }

    /// Given a program linked with the full path of the library, when its NEEDED list is read, then the entry is the short name only.
    #[test]
    fn program_needs_the_short_name() -> TestResult {
        let so = shared_library()?;
        let folder = so
            .parent()
            .ok_or_else(|| "no folder for the library".to_string())?
            .join("soname-test");
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let src = folder.join("prog.c");
        std::fs::write(&src, "int main(void) { return 0; }\n")
            .map_err(|error| error.to_string())?;
        let prog = folder.join("prog");
        let out = Command::new("cc")
            .args(["-std=c99", "-Wl,--no-as-needed"])
            .arg(&src)
            .arg(&so)
            .arg("-lm")
            .arg("-o")
            .arg(&prog)
            .output()
            .map_err(|error| format!("cc: {error}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        let needed = tags(&readelf(&prog)?, "(NEEDED)");
        if !needed.iter().any(|name| name == "libricemath_acoustics_capi.so") {
            return Err(format!("NEEDED is {needed:?}"));
        }
        if needed.iter().any(|name| name.contains('/')) {
            return Err(format!("NEEDED has a path: {needed:?}"));
        }
        Ok(())
    }
}
