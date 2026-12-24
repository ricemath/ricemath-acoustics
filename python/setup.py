# Copyright (c) 2026 Kevin J. Rice
"""Build hooks: put the C library of `capi/` in the wheel and tag the wheel for the platform."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_acoustics_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_acoustics_capi.dll"
    return "libricemath_acoustics_capi.so"


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it to `pyrmathacoustics/_lib/` of the build copy."""

    def run(self) -> None:
        """Copy the Python files, then build and copy the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH; it is needed to build the C library"
            raise RuntimeError(msg)
        manifest = str(ROOT / "Cargo.toml")
        package = ["-p", "ricemath-acoustics-capi"]
        self.spawn(
            [
                cargo,
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                manifest,
                *package,
            ],
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = (
            ROOT / "target" / triple / "release"
            if triple
            else ROOT / "target" / "release"
        )
        target = Path(self.build_lib) / "pyrmathacoustics" / "_lib"
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), target / library_name())


class PlatformDistribution(Distribution):
    """A distribution with a native part, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the C library in `_lib/`."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


# The licence files live in the repository root; the metadata needs them next to this file.
for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
    copy = Path(__file__).resolve().parent / licence
    if not copy.is_file() or copy.read_bytes() != (ROOT / licence).read_bytes():
        shutil.copyfile(ROOT / licence, copy)

setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
