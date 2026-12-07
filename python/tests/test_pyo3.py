# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 module pyrmacoustics._native_pyo3: package settings and the exception classes.

Each test is named after its scenario in the definition of done (pyo3_package and pyo3_errors).
"""

from __future__ import annotations

import importlib
import importlib.util
import inspect
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from pyrmacoustics import _errors
from pyrmacoustics._native import LIB, ErrorDetail

from .test_replay import require

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
PYO3 = ROOT / "python/pyo3"
MODULE = "pyrmacoustics._native_pyo3"
# Statuses: each kind 0 to 5, kinds with a parameter position, and unknown kinds.
NO_VALUE = 2
STATUSES = (1, 2, 3, 4, 5, 1 + 3 * 256, 3 + 1 * 256, 2 + 9 * 256, 6, 77, 255, 256, -1)


def native() -> ModuleType:
    """Import the compiled module; RICEMATH_ACOUSTICS_PYO3 names a build of it outside a wheel."""
    try:
        return importlib.import_module(MODULE)
    except ImportError:
        path = os.environ.get("RICEMATH_ACOUSTICS_PYO3")
        if not path:
            pytest.skip("the pyo3 module is not built (set RICEMATH_ACOUSTICS_PYO3)")
        spec = importlib.util.spec_from_file_location(MODULE, path)
        require(spec is not None, "spec is not None")
        require(spec.loader is not None, "spec.loader is not None")
        module = importlib.util.module_from_spec(spec)
        sys.modules[MODULE] = module
        spec.loader.exec_module(module)
        return importlib.import_module(MODULE)


def ctypes_classes() -> dict[str, type[BaseException]]:
    """Return the exception classes that python/pyrmacoustics/_errors.py defines."""
    return {
        name: value
        for name, value in vars(_errors).items()
        if inspect.isclass(value)
        and issubclass(value, BaseException)
        and value.__module__ == _errors.__name__
    }


def ctypes_class_name(status: int) -> str:
    """Return the name of the class that the ctypes function check raises for `status`."""
    with pytest.raises(_errors.AcousticsError) as raised:
        _errors.check(status, ErrorDetail())
    return type(raised.value).__name__


def test_pyo3_package_is_outside_the_root_workspace() -> None:
    """Scenario: pyo3 package is outside the root workspace."""
    cargo = shutil.which("cargo")
    if cargo is None:
        pytest.skip("cargo is not installed")
    run = subprocess.run(  # noqa: S603 - fixed arguments, cargo from PATH
        [cargo, "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    metadata = json.loads(run.stdout)
    manifests = [Path(package["manifest_path"]) for package in metadata["packages"]]
    require(PYO3 / "Cargo.toml" not in manifests, "PYO3 / 'Cargo.toml' not in manifests")
    require(
        all(PYO3 not in path.parents for path in manifests),
        "all(PYO3 not in path.parents for path in manifests)",
    )
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    require(workspace["members"] == ["capi", "wasm"], "workspace['members'] == ['capi', 'wasm']")
    require(workspace["exclude"] == ["python/pyo3"], "workspace['exclude'] == ['python/pyo3']")
    require(
        set(workspace) == {"members", "exclude", "lints"},
        "set(workspace) == {'members', 'exclude', 'lints'}",
    )


def test_pyo3_manifest_has_the_required_settings() -> None:
    """Scenario: pyo3 manifest has the required settings."""
    manifest = tomllib.loads((PYO3 / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    require(
        manifest["lib"]["crate-type"] == ["cdylib"], "manifest['lib']['crate-type'] == ['cdylib']"
    )
    pyo3 = manifest["dependencies"]["pyo3"]
    require(
        re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]),
        "re.fullmatch(r'=\\d+\\.\\d+\\.\\d+', pyo3['version'])",
    )
    require(
        set(pyo3["features"]) == {"abi3-py311", "extension-module"},
        "set(pyo3['features']) == {'abi3-py311', 'extension-module'}",
    )
    require(
        manifest["dependencies"]["ricemath-acoustics"] == {"path": "../.."},
        "manifest['dependencies']['ricemath-acoustics'] == {'path': '../..'}",
    )
    require((PYO3 / "Cargo.lock").is_file(), "(PYO3 / 'Cargo.lock').is_file()")
    require(
        manifest["lints"] == root["workspace"]["lints"],
        "manifest['lints'] == root['workspace']['lints']",
    )


def test_compiled_module_imports() -> None:
    """Scenario: compiled module imports."""
    module = native()
    require(module.__name__ == MODULE, "module.__name__ == MODULE")
    require(importlib.import_module(MODULE) is module, "importlib.import_module(MODULE) is module")


def test_no_unsafe_code() -> None:
    """Scenario: no unsafe code."""
    files = sorted((PYO3 / "src").rglob("*"))
    require(files, "files")
    for path in files:
        if path.is_file():
            require(not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), str(path))


def test_exception_classes_match_the_ctypes_layer() -> None:
    """Scenario: exception classes match the ctypes layer."""
    module = native()
    classes = ctypes_classes()
    names = {
        "AcousticsError",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
    }
    require(set(classes) == names, f"ctypes classes: {sorted(classes)}")
    for name, ctypes_class in classes.items():
        pyo3_class = getattr(module, name)
        require(pyo3_class.__module__ == MODULE, f"{name}: module {pyo3_class.__module__}")
        ours = [base.__name__ for base in pyo3_class.__bases__]
        theirs = [base.__name__ for base in ctypes_class.__bases__]
        require(ours == theirs, f"{name}: bases {ours} != {theirs}")
    ours_kinds = {kind: cls.__name__ for kind, cls in module.KINDS.items()}
    theirs_kinds = {kind: cls.__name__ for kind, cls in _errors.KINDS.items()}
    require(ours_kinds == theirs_kinds, f"status numbers {ours_kinds} != {theirs_kinds}")
    for status in STATUSES:
        theirs_error = classes["AcousticsError"](status, ErrorDetail())
        ours_error = module.AcousticsError(status)
        require(vars(ours_error).keys() == vars(theirs_error).keys(), f"fields of {status}")
        for field in ("status", "kind", "kind_name", "position", "expected", "index"):
            same = getattr(ours_error, field) == getattr(theirs_error, field)
            require(same, f"status {status}: field {field}")


def test_rust_errors_map_to_the_ctypes_classes() -> None:
    """Scenario: Rust errors map to the ctypes classes (an unknown status is an edge case)."""
    module = native()
    for status in STATUSES:
        with pytest.raises(module.AcousticsError) as raised:
            module._raise_status(status, "field", "reason")  # noqa: SLF001 - test hook
        require(type(raised.value).__name__ == ctypes_class_name(status), str(status))
        require(raised.value.status == status, "raised.value.status == status")
        require(
            raised.value.kind == LIB.rm_acoustics_error_kind(status),
            "raised.value.kind == LIB.rm_acoustics_error_kind(status)",
        )
    with pytest.raises(module.InvalidInputError) as invalid:
        module._raise_core_error(-1.0)  # noqa: SLF001 - test hook
    require(invalid.value.status == 1, "invalid.value.status == 1")
    require(
        type(invalid.value).__name__ == ctypes_class_name(1),
        "type(invalid.value).__name__ == ctypes_class_name(1)",
    )
    require(invalid.value.name, "invalid.value.name")
    require(isinstance(invalid.value, ValueError), "isinstance(invalid.value, ValueError)")
    with pytest.raises(module.NoValueError) as no_value:
        module._raise_core_error(0.0)  # noqa: SLF001 - test hook
    require(no_value.value.status == NO_VALUE, "no_value.value.status == 2")
    require(
        type(no_value.value).__name__ == ctypes_class_name(2),
        "type(no_value.value).__name__ == ctypes_class_name(2)",
    )
    require(
        isinstance(no_value.value, ArithmeticError), "isinstance(no_value.value, ArithmeticError)"
    )
    require(module._raise_core_error(1.0) == 0.0, "module._raise_core_error(1.0) == 0.0")  # noqa: SLF001 - test hook
