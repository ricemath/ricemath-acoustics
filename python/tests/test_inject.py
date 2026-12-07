# Copyright (c) 2026 Kevin J. Rice
"""Inject the six C status kinds and replay the fresh points table through the Python binding."""

from __future__ import annotations

import math
import struct
from pathlib import Path

import pytest
import ricemath_acoustics as ra
from ricemath_acoustics import _errors
from ricemath_acoustics._native import ErrorDetail

from .test_replay import FUNCTIONS

ROOT = Path(__file__).resolve().parents[2]
FRESH = ROOT / "tests/sverif/generated/fresh_points.tsv"
EPS = {"float64": 2.0**-52, "float32": 2.0**-23}
# Functions whose fixture arguments are the positional scalar arguments of the binding.
SCALAR = [
    name
    for name in (
        "db_from_power_ratio",
        "db_from_amplitude_ratio",
        "power_ratio_from_db",
        "amplitude_ratio_from_db",
        "db_difference",
        "speed_of_sound_air",
        "air_density",
        "characteristic_impedance_air",
        "wavelength",
        "mass_law_normal",
        "mass_law_diffuse",
        "critical_frequency",
        "a_weighting",
        "c_weighting",
        "exposure_level_from_leq",
        "sabine_reverberation_time",
        "eyring_reverberation_time",
    )
    if not FUNCTIONS[name][1]
]
INJECTED = [
    (0, None, None),
    (1, ra.InvalidInputError, "invalid_input"),
    (2, ra.NoValueError, "no_value"),
    (3, ra.NullPointerError, "null_pointer"),
    (4, ra.PanicError, "panic"),
    (5, ra.UnknownError, "unknown_error"),
    (6, ra.UnknownError, "unknown"),
]


def detail(code: int) -> ErrorDetail:
    """Build a detail record as the C library fills it for an invalid argument."""
    d = ErrorDetail()
    d.code = code
    d.set = 1 | 4
    d.expected = 7
    d.index = 2
    d.field = b"pressure"
    d.reason = b"injected"
    return d


@pytest.mark.parametrize(("kind", "cls", "kind_name"), INJECTED)
@pytest.mark.parametrize("position", [None, 0, 2])
def test_injected_status_raises_mapped_class(
    kind: int, cls: type[ra.AcousticsError] | None, kind_name: str | None, position: int | None
) -> None:
    """Given a status of each kind, when checked, then the class follows `_errors.KINDS`."""
    code = kind if position is None else kind | ((position + 1) << 8)
    if cls is None:
        _errors.check(code, detail(code))
        return
    with pytest.raises(ra.AcousticsError) as raised:
        _errors.check(code, detail(code))
    error = raised.value
    assert type(error) is cls
    assert type(error) is _errors.KINDS.get(kind, _errors.UnknownError)
    assert error.status == code
    assert error.kind == kind
    assert error.kind_name == kind_name
    assert error.name == "pressure"
    assert error.reason == "injected"
    assert error.position == position
    assert error.expected == 7
    assert error.index == 2
    assert error.found is None
    assert error.expected_value is None


def test_injected_classes_keep_builtin_bases() -> None:
    """Given the mapping, when read, then each class keeps its standard library base."""
    assert issubclass(ra.InvalidInputError, ValueError)
    assert issubclass(ra.NoValueError, ArithmeticError)
    assert issubclass(ra.NullPointerError, ValueError)
    assert issubclass(ra.PanicError, RuntimeError)
    assert set(_errors.KINDS) == {1, 2, 3, 4}


def f32(x: float) -> float:
    """Round a float to the nearest binary32 value."""
    return struct.unpack("f", struct.pack("f", x))[0]


def fresh_rows(name: str) -> list[dict[str, str]]:
    """Read the rows of one function from the fresh points table."""
    if not FRESH.exists():
        pytest.skip("SKIPPED: fresh points table absent")
    lines = [line for line in FRESH.read_text(encoding="utf-8").splitlines() if line]
    header = lines[1].split("\t")
    rows = [dict(zip(header, line.split("\t"), strict=True)) for line in lines[2:]]
    return [row for row in rows if row["function"] == name]


@pytest.mark.parametrize("name", SCALAR)
def test_fresh_points_replay(name: str) -> None:
    """Given fresh points, when replayed, then results and bad-input names match the crate."""
    names = FUNCTIONS[name][0].split()
    points = bad = 0
    for row in fresh_rows(name):
        typ = row["type"]
        function = getattr(ra, name + ("_f32" if typ == "float32" else ""))
        args = [float(a) for a in row["args"].split(";")]
        result = function(*args)
        bound = float(row["k"]) * EPS[typ] * float(row["scale"])
        assert abs(result - float(row["o"])) <= bound, (name, row["args"], result, row["o"])
        if typ == "float32":
            assert result == f32(result)
        points += 1
        if bad < 10:
            position = bad % len(args)
            broken = [*args]
            broken[position] = math.nan
            with pytest.raises(ra.InvalidInputError) as raised:
                function(*broken)
            assert raised.value.name == names[position]
            assert raised.value.kind == 1
            bad += 1
    assert points >= 12
    assert bad >= 10
