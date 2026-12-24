"""Check the Python source package: Rust sources, both licence files, no compiled library."""

import pathlib
import sys
import tarfile

COMPILED = (".so", ".dylib", ".dll", ".pyd", ".a", ".lib")


def problems(names: list[str]) -> list[str]:
    """Return the errors for the member names of one source package."""
    errors = []
    if not any(n.endswith("pyo3/src/lib.rs") for n in names):
        errors.append("no pyo3/src/lib.rs")
    if not any(n.endswith("pyo3/Cargo.toml") for n in names):
        errors.append("no pyo3/Cargo.toml")
    if not any("/src/" in n and n.endswith(".rs") and "pyo3/" not in n for n in names):
        errors.append("no Rust source of the core crate")
    errors.extend(
        f"no {need}"
        for need in (
            "capi/Cargo.toml",
            "capi/src/lib.rs",
            "python/pyo3/src/keep.rs",
            "python/pyo3/Cargo.lock",
        )
        if not any(n.endswith(need) for n in names)
    )
    errors.extend(
        f"no {lic}"
        for lic in ("LICENSE-MIT", "LICENSE-APACHE")
        if not any(n.rsplit("/", 1)[-1] == lic for n in names)
    )
    errors.extend(f"compiled file: {n}" for n in names if n.endswith(COMPILED))
    return errors


def main() -> int:
    """Check the one .tar.gz in the folder named by the argument."""
    files = sorted(pathlib.Path(sys.argv[1]).glob("*.tar.gz"))
    if len(files) != 1:
        print(f"check_sdist: expected one source package, found {len(files)}", file=sys.stderr)
        return 1
    with tarfile.open(files[0]) as archive:
        names = archive.getnames()
    errors = problems(names)
    for error in errors:
        print(f"check_sdist: {files[0].name}: {error}", file=sys.stderr)
    if not errors:
        print(f"check_sdist: {files[0].name}: {len(names)} files, content correct")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
