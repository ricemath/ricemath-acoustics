"""Part 1 of the Python package: stubs, version, loader, fixture bits and error details."""

from __future__ import annotations

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from array import array
from pathlib import Path

import pytest

import ricemath_acoustics as ra

ROOT = Path(__file__).resolve().parents[2]
# Expected bits are not typed here: they come from one run of the Rust core on the fixtures
# (`fixture_results` example, hex of f64 bits; f32 values widened to f64).
TSV = Path(os.environ.get("RICEMATH_ACOUSTICS_RESULTS", ROOT / "target/python/fixture_results.tsv"))
NAMES = re.findall(r'c"(\w+)"', re.search(r"FUNCTION_NAMES.*?\];", (ROOT / "wasm/src/lib.rs").read_text(), re.S)[0])
LAYOUT = {
    n: s.split()
    for n, s in re.findall(r"\['\w+', '(\w+)', '([^']*)'\]", (ROOT / "wasm/js/acoustics.js").read_text())
}
BUFFERS = {"out", "scratch", "sos"}
MODULES = ["db_from_power_ratio", "speed_of_sound_air", "exact_centre_frequency", "decay_time_between", "clarity", "equivalent_level"]


def bits(value: float) -> str:
    return f"{struct.unpack('<Q', struct.pack('<d', value))[0]:016x}"


def rows(name: str, *, single: bool, ok: bool) -> list[list[str]]:
    kind = "f32" if single else "f64"
    ident = NAMES.index(name)
    found = [
        line.split("\t")
        for line in TSV.read_text().splitlines()
        if line.startswith(f"R\t{kind}\t{ident}\t")
    ]
    return [r for r in found if (r[6] == "0") == ok]


def call(name: str, row: list[str], *, single: bool) -> tuple[object, list[float]]:
    flat = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in row[4].split(",") if h != "-"]
    params = [p.lstrip("^") for p in LAYOUT[name]]
    scalars = [p for p in params if not p.endswith("[]")]
    offset = len(scalars) + int("^" in " ".join(LAYOUT[name]))
    rest = flat[offset:]
    half = len(rest) // 2
    arrays = [p for p in params if p.endswith("[]")]
    kwargs = dict(zip(scalars, flat, strict=False))
    for i, p in enumerate(arrays):
        kwargs[p[:-2]] = rest[:half] if len(arrays) == 2 and i == 0 else rest[half:] if len(arrays) == 2 else rest
    size = len(row[5].split(",")) if row[5] != "-" else 0
    code = "f" if single else "d"
    for buf in BUFFERS & set(ra.__dict__[name].__signature__.parameters):
        kwargs[buf] = array(code, [0.0] * (size if buf != "scratch" else len(kwargs["impulse"])))
    result = ra.__dict__[name + ("_f32" if single else "")](**{k: kwargs[k] for k in ra.__dict__[name].__signature__.parameters})
    if isinstance(result, ra.Band):
        result = [result.lower, result.centre, result.upper]
    elif name == "band_filter" or isinstance(result, array):
        result = list(kwargs["sos" if name == "band_filter" else "out"])
    else:
        result = [float(result)]
    return result, flat


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", [n for n in ra.__all__ if n.islower() and not n.endswith("_f32")])
def test_function_returns_core_bits(name: str, *, single: bool) -> None:
    chosen = rows(name, single=single, ok=True)[:2]
    assert len(chosen) == 2
    for row in chosen:
        got, _ = call(name, row, single=single)
        assert ",".join(bits(v) for v in got) == row[5]


@pytest.mark.parametrize("name", MODULES)
def test_error_has_status_name_position(name: str) -> None:
    row = rows(name, single=False, ok=False)[0]
    with pytest.raises(ra.AcousticsError) as info:
        call(name, row, single=False)
    assert info.value.status == int(row[6])
    assert info.value.name == row[7]
    assert info.value.position == ((int(row[6]) >> 8) - 1 if int(row[6]) >= 256 else None)
    assert isinstance(info.value, ValueError)


def test_stub_names_and_parameters() -> None:
    tree = ast.parse((ROOT / "python/ricemath_acoustics/__init__.pyi").read_text())
    stub = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef | ast.ClassDef)}
    for name in ra.__all__:
        assert name in stub
        if isinstance(stub[name], ast.FunctionDef):
            assert [a.arg for a in stub[name].args.args] == list(inspect.signature(getattr(ra, name)).parameters)


def test_version_is_cargo_version() -> None:
    text = (ROOT / "Cargo.toml").read_text()
    assert ra.__version__ == re.search(r'^version = "([^"]+)"', text, re.M)[1]


def test_missing_library_fails_import() -> None:
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python"), "RICEMATH_ACOUSTICS_LIB": str(ROOT / "none.so")}
    run = subprocess.run([sys.executable, "-c", "import ricemath_acoustics"], env=env, capture_output=True, text=True, check=False)
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
