//! Checks the SONAME of the shared C library and the NEEDED entry of a program linked with its full path.

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
mod capi_build;

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
mod linux {
    use super::capi_build;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// Run `readelf -d` on a file and return its text.
    fn readelf(file: &Path) -> String {
        let out = Command::new("readelf")
            .arg("-d")
            .arg(file)
            .output()
            .expect("readelf");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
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
    fn shared_library() -> PathBuf {
        let archive = capi_build::library().unwrap_or_else(|error| panic!("{error}"));
        let folder = archive
            .parent()
            .expect("folder of the archive")
            .to_path_buf();
        folder.join("libricemath_acoustics_capi.so")
    }

    /// Given a Linux build, when the shared library is read, then its SONAME is libricemath_acoustics_capi.so.
    #[test]
    fn soname_is_the_short_name() {
        let so = shared_library();
        assert!(so.is_file(), "missing {}", so.display());
        assert_eq!(
            tags(&readelf(&so), "(SONAME)"),
            vec!["libricemath_acoustics_capi.so".to_string()]
        );
    }

    /// Given a program linked with the full path of the library, when its NEEDED list is read, then the entry is the short name only.
    #[test]
    fn program_needs_the_short_name() {
        let so = shared_library();
        let folder = so.parent().expect("folder").join("soname-test");
        std::fs::create_dir_all(&folder).expect("test folder");
        let src = folder.join("prog.c");
        std::fs::write(&src, "int main(void) { return 0; }\n").expect("source");
        let prog = folder.join("prog");
        let out = Command::new("cc")
            .args(["-std=c99", "-Wl,--no-as-needed"])
            .arg(&src)
            .arg(&so)
            .arg("-lm")
            .arg("-o")
            .arg(&prog)
            .output()
            .expect("cc");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let needed = tags(&readelf(&prog), "(NEEDED)");
        assert!(
            needed.contains(&"libricemath_acoustics_capi.so".to_string()),
            "{needed:?}"
        );
        assert!(needed.iter().all(|name| !name.contains('/')), "{needed:?}");
    }
}
