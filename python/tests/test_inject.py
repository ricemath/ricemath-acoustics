# Copyright (c) 2026 Kevin J. Rice
"""Inject the six C status kinds and replay the fresh points table through the Python binding."""

from __future__ import annotations

import math
import struct
from pathlib import Path

import pytest

import pyrmathacoustics as ra
from pyrmathacoustics import _errors
from pyrmathacoustics._native import ErrorDetail

from .test_replay import FUNCTIONS, require

ROOT = Path(__file__).resolve().parents[2]
FRESH = ROOT / "tests/sverif/generated/fresh_points.tsv"
MIN_POINTS = 12
MIN_BAD = 10
NAME_EXPECTED = 7
NAME_INDEX = 2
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
    return ErrorDetail(
        code=code,
        set=1 | 4,
        expected=NAME_EXPECTED,
        index=NAME_INDEX,
        field=b"pressure",
        reason=b"injected",
    )


@pytest.mark.parametrize(("kind", "cls", "kind_name"), INJECTED)
@pytest.mark.parametrize("position", [None, 0, 2])
def test_injected_status_raises_mapped_class(
    kind: int,
    cls: type[ra.AcousticsError] | None,
    kind_name: str | None,
    position: int | None,
) -> None:
    """Given a status of each kind, when checked, then the class follows `_errors.KINDS`."""
    code = kind if position is None else kind | ((position + 1) << 8)
    if cls is None:
        if position is None:
            _errors.check(code, detail(code))
        return
    with pytest.raises(ra.AcousticsError) as raised:
        _errors.check(code, detail(code))
    error = raised.value
    require(type(error) is cls, "type(error) is cls")
    require(
        type(error) is _errors.KINDS.get(kind, _errors.UnknownError),
        "type(error) is _errors.KINDS.get(kind, _errors.UnknownError)",
    )
    require(error.status == code, "error.status == code")
    require(error.kind == kind, "error.kind == kind")
    require(error.kind_name == kind_name, "error.kind_name == kind_name")
    require(error.name == "pressure", 'error.name == "pressure"')
    require(error.reason == "injected", 'error.reason == "injected"')
    require(error.position == position, "error.position == position")
    require(error.expected == NAME_EXPECTED, "error.expected == NAME_EXPECTED")
    require(error.index == NAME_INDEX, "error.index == NAME_INDEX")
    require(error.found is None, "error.found is None")
    require(error.expected_value is None, "error.expected_value is None")


def test_injected_classes_keep_builtin_bases() -> None:
    """Given the mapping, when read, then each class keeps its standard library base."""
    require(
        issubclass(ra.InvalidInputError, ValueError),
        "issubclass(ra.InvalidInputError, ValueError)",
    )
    require(
        issubclass(ra.NoValueError, ArithmeticError),
        "issubclass(ra.NoValueError, ArithmeticError)",
    )
    require(
        issubclass(ra.NullPointerError, ValueError),
        "issubclass(ra.NullPointerError, ValueError)",
    )
    require(
        issubclass(ra.PanicError, RuntimeError),
        "issubclass(ra.PanicError, RuntimeError)",
    )
    require(set(_errors.KINDS) == {1, 2, 3, 4}, "set(_errors.KINDS) == {1, 2, 3, 4}")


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
        require(
            abs(result - float(row["o"])) <= bound,
            f"{name} {row['args']}: {result} vs {row['o']}",
        )
        if typ == "float32":
            require(result == f32(result), "result == f32(result)")
        points += 1
        if bad < MIN_BAD:
            position = bad % len(args)
            broken = [*args]
            broken[position] = math.nan
            with pytest.raises(ra.InvalidInputError) as raised:
                function(*broken)
            require(
                raised.value.name == names[position],
                "raised.value.name == names[position]",
            )
            require(raised.value.kind == 1, "raised.value.kind == 1")
            bad += 1
    require(points >= MIN_POINTS, "points >= MIN_POINTS")
    require(bad >= MIN_BAD, "bad >= MIN_BAD")
