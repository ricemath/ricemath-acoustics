# Copyright (c) 2026 Kevin J. Rice
"""The wheel and the import switch (pyo3_wheel), and the stubs (pyo3_parity).

Each test is named after its scenario in the definition of done. Plain pytest (owner rule 0).
"""

from __future__ import annotations

import ast
import inspect
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathacoustics as ra
import pytest

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
MODULE = "pyrmathacoustics._native_pyo3"
# The template matrix covers Linux (glibc and musl), macOS and Windows.
PLATFORMS = (
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
)


def probe(mode: str) -> dict[str, object]:
    """Import the package in a fresh interpreter with the given switch mode."""
    run = subprocess.run(
        [
            sys.executable,
            "-c",
            # Print the switch outcome and the public names of a fresh import.
            """
import importlib.util, inspect, json, os, sys
mode = os.environ["RICEMATH_ACOUSTICS_PROBE"]
if mode == "blocked":
    sys.modules["pyrmathacoustics._native_pyo3"] = None
elif mode == "pyo3" and "RICEMATH_ACOUSTICS_PYO3" in os.environ:
    name = "pyrmathacoustics._native_pyo3"
    spec = importlib.util.spec_from_file_location(name, os.environ["RICEMATH_ACOUSTICS_PYO3"])
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
import pyrmathacoustics as p
names = sorted(p.__all__)
same = all(inspect.unwrap(getattr(p, n)) is getattr(sys.modules.get(name or "x", None), n, None)
           for name in ["pyrmathacoustics._native_pyo3"] for n in names
           if n[0].islower() and hasattr(sys.modules.get(name), n))
print(json.dumps({"backend": p._BACKEND, "names": names, "pyo3_functions": same}))
""",
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=50,
        env=os.environ
        | {
            "PYTHONPATH": str(Path(ra.__file__).resolve().parents[1]),
            "RICEMATH_ACOUSTICS_PROBE": mode,
        },
    )
    require(run.returncode == 0, run.stderr)
    return json.loads(run.stdout)


def test_installed_wheel_uses_the_compiled_module() -> None:
    """Given the installed wheel, when the package is imported, then the pyo3 module is in use."""
    if not os.environ.get("RICEMATH_ACOUSTICS_WHEEL"):
        pytest.skip("runs in the gate wheel step (RICEMATH_ACOUSTICS_WHEEL=1)")
    backend = vars(ra)["_BACKEND"]
    require(backend == "pyo3", f"backend is {backend}")
    native = sys.modules[MODULE]
    require(
        Path(native.__file__).parent == Path(ra.__file__).parent,
        "pyo3 module not in the wheel",
    )
    for name in ra.__all__:
        # The recording and loudness functions come from the ctypes layer.
        if name[0].islower() and hasattr(native, name):
            require(
                inspect.unwrap(getattr(ra, name)) is getattr(native, name),
                f"{name} is not the pyo3 function",
            )
    require(
        ra.AcousticsError is native.AcousticsError,
        "AcousticsError is not the pyo3 class",
    )


def test_fallback_to_the_ctypes_layer() -> None:
    """Given no compiled module, when imported, then the ctypes layer with the same names."""
    blocked = probe("blocked")
    require(blocked["backend"] == "ctypes", f"blocked import uses {blocked['backend']}")
    compiled = probe("pyo3")
    if compiled["backend"] != "pyo3":
        pytest.skip("the pyo3 module is not built (set RICEMATH_ACOUSTICS_PYO3)")
    require(compiled["pyo3_functions"], "a public function is not the pyo3 function")
    require(
        blocked["names"] == compiled["names"],
        "public names differ between pyo3 and ctypes",
    )


def test_stubs_have_the_same_names_and_signatures() -> None:
    """Given the .pyi stubs, when compared with the package, then names and parameters are equal."""
    tree = ast.parse(
        (ROOT / "python/pyrmathacoustics/__init__.pyi").read_text(encoding="utf-8"),
    )
    stub_all: list[str] = []
    stubs: dict[str, list[str]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            arguments = node.args
            stubs[node.name] = [a.arg for a in (*arguments.args, *arguments.kwonlyargs)]
        elif isinstance(node, (ast.Assign, ast.AugAssign)):
            target = node.targets[0] if isinstance(node, ast.Assign) else node.target
            if isinstance(target, ast.Name) and target.id == "__all__":
                stub_all += ast.literal_eval(node.value)
    require(
        sorted(stub_all) == sorted(ra.__all__),
        "stub __all__ differs from the package",
    )
    for name in ra.__all__:
        if name[0].islower():
            got = list(inspect.signature(getattr(ra, name)).parameters)
            require(stubs.get(name) == got, f"{name}: stub {stubs.get(name)} != {got}")


def test_maturin_build_settings() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the pyo3 module with abi3."""
    data = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    require(
        data["build-system"]["build-backend"] == "maturin",
        "backend is not maturin",
    )
    maturin = data["tool"]["maturin"]
    require(maturin["bindings"] == "pyo3", "bindings is not pyo3")
    require(maturin["module-name"] == MODULE, "module-name")
    crate = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    features = [
        *maturin.get("features", []),
        *crate["dependencies"]["pyo3"]["features"],
        *crate["features"]["abi3"],
    ]
    require(any(f.endswith("abi3-py311") for f in features), "no abi3 feature")


def test_wheels_workflow_builds_and_publishes_by_trusted_publishing() -> None:
    """Given wheels.yml, when read, then maturin builds and publish uses no token."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    require(
        '"$py/python" -m maturin build --release --locked --out ../wheelhouse' in text,
        "no maturin build in the Linux image",
    )
    require(
        "python -m maturin build --release --locked --out ../wheelhouse" in text,
        "no maturin build on macOS and Windows",
    )
    require("cibuildwheel" not in text, "cibuildwheel is still used")
    for platform in PLATFORMS:
        require(platform in text, f"platform {platform} is missing")
    require("secrets" not in text, "the workflow names secrets")
    require(
        not re.search(r"twine|gh release|password:", text),
        "token or twine in the workflow",
    )
    require(
        "pypa/gh-action-pypi-publish@" in text,
        "no trusted-publishing publish step",
    )
    require("id-token: write" in text, "no id-token permission for publish")
    for uses in re.findall(r"uses:\s*(\S+)", text):
        require(
            re.fullmatch(r"[\w.-]+/[\w.-]+@[0-9a-f]{40}", uses),
            f"unpinned action {uses}",
        )
