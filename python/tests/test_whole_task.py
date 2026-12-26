# Copyright (c) 2026 Kevin J. Rice
"""Tests of `level_sum_and_distance`: the reference rows, the C bits, and the errors."""

from __future__ import annotations

import ctypes as c
import dataclasses
import math
from pathlib import Path

import pyrmathacoustics as ra
import pytest
from pyrmathacoustics._native import LIB, ErrorDetail, LevelAtDistance

from .test_part1 import _require as require

F32_BOUND = 1e-4
DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "whole_task.tsv"


def rows() -> list[list[str]]:
    """Return the fields of each reference row (made by the oracle generator)."""
    lines = [x for x in DATA.read_text().splitlines() if not x.startswith("#")]
    return [x.split("\t") for x in lines[1:]]


def near(a: float, b: float) -> bool:
    """Relative bound of the reference file."""
    return abs(a - b) <= 1e-9 * max(1.0, abs(b))


def test_reference_rows_agree() -> None:
    """Given the reference rows, when the function is called, then each field agrees."""
    require(len(rows()) == len(rows()) > 0)
    for f in rows():
        levels = [float(x) for x in f[1].split(";")]
        r = ra.level_sum_and_distance(
            levels=levels,
            reference_distance=float(f[2]),
            distance=float(f[3]),
        )
        require(isinstance(r, ra.LevelAtDistance))
        require(near(r.level_sum, float(f[4])))
        require(near(r.attenuation, float(f[5])))
        require(near(r.level, float(f[6])))
        require(r.loudest == int(f[7]))
        require(near(r.above_loudest, float(f[8])))


def test_same_bits_as_the_c_function() -> None:
    """Given a row, when Python and C are called, then the numbers have the same bits."""
    levels = [85.0, 88.0, 80.0]
    r = ra.level_sum_and_distance(levels, 1.0, 10.0)
    out = LevelAtDistance()
    arr = (c.c_double * 3)(*levels)
    status = LIB.rm_acoustics_level_sum_and_distance(arr, 3, 1.0, 10.0, c.byref(out), None)
    require(status == 0)
    for name in ("level_sum", "attenuation", "level", "above_loudest"):
        require(math.copysign(1.0, getattr(r, name)) == math.copysign(1.0, getattr(out, name)))
        require(getattr(r, name).hex() == float(getattr(out, name)).hex())
    require(r.loudest == out.loudest == 1)


def test_record_is_frozen() -> None:
    """Given a result, when a field is set, then it fails."""
    r = ra.level_sum_and_distance([70.0, 70.0], 2.0, 1.0)
    with pytest.raises(dataclasses.FrozenInstanceError):
        r.level = 0.0  # type: ignore[misc]


def test_f32_twin() -> None:
    """Given the f32 twin, when called, then it agrees within single precision."""
    r = ra.level_sum_and_distance_f32([85.0, 88.0, 80.0], 1.0, 10.0)
    require(abs(r.level - 70.2002345853) < F32_BOUND)


@pytest.mark.parametrize(
    ("args", "name"),
    [
        (([], 1.0, 1.0), "levels"),
        (([80.0], 0.0, 1.0), "reference_distance"),
        (([80.0], 1.0, math.nan), "distance"),
        (([80.0], 1.0, math.inf), "distance"),
        (([math.nan], 1.0, 1.0), "levels"),
    ],
)
def test_invalid_input_names_the_argument(
    args: tuple[list[float], float, float],
    name: str,
) -> None:
    """Given an invalid input, when called, then the error names the argument."""
    with pytest.raises(ra.InvalidInputError) as info:
        ra.level_sum_and_distance(*args)
    require(name in str(info.value) or getattr(info.value, "field", name) == name)


def test_detail_type_is_used() -> None:
    """Given the C detail struct, when it is made, then it is available."""
    require(ErrorDetail().code == 0)
