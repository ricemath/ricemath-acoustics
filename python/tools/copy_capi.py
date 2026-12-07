# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of `capi/` and copy it to `python/pyrmacoustics/_lib/` before a wheel build.

Arguments are passed on to cargo (for example `--offline`). If `CARGO_BUILD_TARGET` is set, the
library is read from `target/<triple>/release/`.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_acoustics_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_acoustics_capi.dll"
    return "libricemath_acoustics_capi.so"


def main(arguments: list[str]) -> None:
    """Build the C library with cargo and copy it into the package folder."""
    cargo = shutil.which("cargo")
    if cargo is None:
        msg = "cargo is not on PATH; it is needed to build the C library"
        raise SystemExit(msg)
    manifest = str(ROOT / "Cargo.toml")
    subprocess.run(
        [
            cargo,
            "build",
            "--release",
            "--locked",
            "--manifest-path",
            manifest,
            *arguments,
            "-p",
            "ricemath-acoustics-capi",
        ],
        check=True,
    )
    triple = os.environ.get("CARGO_BUILD_TARGET")
    release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
    target = ROOT / "python" / "pyrmacoustics" / "_lib"
    target.mkdir(parents=True, exist_ok=True)
    shutil.copy2(release / library_name(), target / library_name())
    # The licence files live in the repository root; the metadata needs them next to pyproject.toml.
    for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
        shutil.copyfile(ROOT / licence, ROOT / "python" / licence)


if __name__ == "__main__":
    main(sys.argv[1:])
