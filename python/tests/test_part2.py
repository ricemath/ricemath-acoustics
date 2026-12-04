# Copyright (c) 2026 Kevin J. Rice
"""Partition, room and weighting bindings preserve native core bits and C errors."""

from __future__ import annotations

import ctypes as c
import struct
from array import array

import pytest
import ricemath_acoustics as ra
from ricemath_acoustics._native import LIB, ErrorDetail

from .test_part1 import call, rows

CASES = 2
NAMES = [
    "mass_law_normal",
    "mass_law_diffuse",
    "critical_frequency",
    "absorption_area",
    "mean_absorption_coefficient",
    "sabine_reverberation_time",
    "eyring_reverberation_time",
    "sabine_absorption_area",
    "eyring_mean_coefficient",
    "millington_reverberation_time",
    "room_constant",
    "critical_distance",
    "direct_reverberant_level",
    "schroeder_frequency",
    "rectangular_mode_frequency",
    "mode_count",
    "modal_density",
    "mean_free_path",
    "fitzroy_reverberation_time",
    "a_weighting",
    "c_weighting",
    "frequency_weighting",
    "weighting_filter",
    "sos_response_db",
    "weighted_band_levels",
    "weighted_total_level",
]


def require(condition: object) -> None:
    """Report a contract mismatch without a removable assertion."""
    if not condition:
        pytest.fail("Python binding did not preserve the C/core contract")


def replay(name: str, row: list[str], *, single: bool) -> list[float]:
    """Decode the fixed arrays and row-counted buffers of the additional C functions."""
    flat = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in row[4].split(",")]
    code = "f" if single else "d"
    func = getattr(ra, name + ("_f32" if single else ""))
    if name == "rectangular_mode_frequency":
        return [func(flat[1:4], [int(v) for v in flat[4:]], flat[0])]
    if name == "fitzroy_reverberation_time":
        return [func(flat[0], flat[2:5], flat[5:8], flat[1])]
    if name == "weighting_filter":
        sos = array(code, [0.0] * len(row[5].split(",")))
        require(func(int(flat[0]), flat[1], sos) * 6 == len(sos))
        return list(sos)
    if name == "sos_response_db":
        return [func(flat[2:], flat[0], flat[1])]
    result, _ = call(name, row, single=single)
    return result


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", NAMES)
def test_function_returns_core_bits(name: str, *, single: bool) -> None:
    """Given two valid inputs, when called, then return the Rust core bits."""
    # Hex patterns come from one Rust core fixture_results run, never typed here.
    # The runner widens f32; pack it back with '<f' to compare its original bits.
    chosen = rows(name, single=single, ok=True)[:2]
    require(len(chosen) == CASES)
    for row in chosen:
        expected = [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in row[5].split(",")]
        fmt = "<f" if single else "<d"
        require(
            [struct.pack(fmt, v) for v in replay(name, row, single=single)]
            == [struct.pack(fmt, v) for v in expected],
        )


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("mass_law_normal", (0.0, 100.0, 400.0)),
        ("room_constant", (1.0, 2.0)),
        ("frequency_weighting", (9, 100.0)),
    ],
)
def test_error_matches_c_detail(name: str, args: tuple, *, single: bool) -> None:
    """Given an invalid input, when called, then preserve C status and error detail."""
    real = c.c_float if single else c.c_double
    suffix = "_f32" if single else ""
    detail, out = ErrorDetail(), real()
    status = getattr(LIB, "rm_acoustics_" + name + suffix)(*args, c.byref(out), c.byref(detail))
    with pytest.raises(ra.InvalidInputError) as info:
        getattr(ra, name + suffix)(*args)
    error = info.value
    require(error.status == status)
    require(error.kind_name == LIB.rm_acoustics_error_kind_name(status).decode())
    require(error.name == detail.field.decode())
    require(error.reason == detail.reason.decode())
    require(error.position == (status >> 8) - 1)
    for field, bit in {
        "expected": 1,
        "found": 2,
        "index": 4,
        "expected_value": 8,
        "found_value": 16,
    }.items():
        require(getattr(error, field) == (getattr(detail, field) if detail.set & bit else None))


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    ("samples", "double_hex", "single_hex"),
    [
        (
            [1.0, 1.0],
            "3fe4000000000000 3fe5000000000000 3fdd800000000000 3fa6000000000000",
            "3f200000 3f280000 3eec0000 3d300000",
        ),
        (
            [-1.0, 0.25],
            "bfd8000000000000 bfde000000000000 bfc1000000000000 3fb7000000000000",
            "bec00000 bef00000 be080000 3db80000",
        ),
    ],
)
def test_sos_filter_core_bits(
    samples: list[float],
    double_hex: str,
    single_hex: str,
    *,
    single: bool,
) -> None:
    """Given two signals and nonzero state, when filtered, then preserve core output/state bits."""
    # Hex output and final state from one direct Rust sos_filter run at both precisions.
    state = array("f" if single else "d", [0.125, -0.25])
    out = array(state.typecode, [0.0, 0.0])
    func = ra.sos_filter_f32 if single else ra.sos_filter
    require(func([0.5, 0.25, 0.125, 1.0, -0.25, 0.125], state, samples, out) is out)
    fmt = "<f" if single else "<d"
    require(
        [struct.pack(fmt, v)[::-1].hex() for v in [*out, *state]]
        == (single_hex if single else double_hex).split(),
    )
