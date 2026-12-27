# Copyright (c) 2026 Kevin J. Rice
"""Copy the C library of `capi/` to `python/pyrmathacoustics/_lib/` before a wheel build.

Build the library first with `cargo build --release --locked -p ricemath-acoustics-capi`. If
`CARGO_BUILD_TARGET` is set, the library is read from `target/<triple>/release/`.
"""

from __future__ import annotations

import os
import shutil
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


def main() -> None:
    """Copy the built C library and the licence files into the package folder."""
    triple = os.environ.get("CARGO_BUILD_TARGET")
    release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
    target = ROOT / "python" / "pyrmathacoustics" / "_lib"
    target.mkdir(parents=True, exist_ok=True)
    shutil.copy2(release / library_name(), target / library_name())
    # Licence files and NOTICE live in the repository root; the package metadata needs them
    # next to pyproject.toml.
    for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        shutil.copyfile(ROOT / licence, ROOT / "python" / licence)


if __name__ == "__main__":
    main()
