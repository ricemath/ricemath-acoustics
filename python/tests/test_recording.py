# Copyright (c) 2026 Kevin J. Rice
"""Recording levels and programme loudness replay the reference rows of tests/data in place."""

from __future__ import annotations

from array import array
from pathlib import Path

import pyrmathacoustics as ra
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"


def require(condition: object, message: str = "") -> None:
    """Fail the test unless the condition holds."""
    if not condition:
        pytest.fail(message)


def near(got: float, want: float) -> bool:
    """Return whether got is within 1e-9 relative (floor 1) of want."""
    return abs(got - want) <= 1e-9 * max(1.0, abs(want))


def rows(file: str, name: str) -> list[tuple[list[float], float]]:
    """Return the argument list and oracle value of each row of a function."""
    found = []
    for line in (DATA / file).read_text().splitlines():
        parts = line.split("\t")
        if parts[0] == name and not line.startswith("#"):
            found.append(([float(v) for v in parts[1].split(";")], float(parts[2])))
    return found


def test_highest_band_index_rows() -> None:
    """Given the rows, when called, then the index is the oracle index."""
    chosen = rows("recording.tsv", "highest_band_index")
    require(len(chosen) > 5)
    for args, want in chosen:
        require(ra.highest_band_index(int(args[0]), args[1]) == int(want))


def test_band_level_rows() -> None:
    """Given the rows, when called, then the level is within 1e-9 of the oracle."""
    chosen = rows("recording.tsv", "recording_band_levels")
    require(len(chosen) > 5)
    for a, want in chosen:
        order = int(a[2])
        out = array("d", [0.0])
        ra.recording_band_levels(
            int(a[0]), int(a[1]), order, a[6:], a[3], a[4], a[5],
            array("d", [0.0] * (6 * order)), array("d", [0.0] * (2 * order)), out,
        )  # fmt: skip
        require(near(out[0], want))


def test_total_level_rows() -> None:
    """Given Z weighting rows, when called, then the level is within 1e-9."""
    for a, want in rows("recording.tsv", "recording_total_level"):
        got = ra.recording_total_level(
            2, a[3:], a[0], a[1], a[2], array("d", [0.0] * 18), array("d", [0.0] * 6),
        )  # fmt: skip
        require(near(got, want))


def test_integrated_loudness_rows() -> None:
    """Given segment powers, when called, then the loudness is within 1e-9."""
    chosen = rows("loudness.tsv", "integrated_loudness")
    require(len(chosen) > 0)
    for a, want in chosen:
        require(near(ra.integrated_loudness(a), want))


def test_invalid_input_is_an_error() -> None:
    """Given a bad weighting code, when called, then InvalidInputError is raised."""
    with pytest.raises(ra.InvalidInputError):
        ra.recording_total_level(
            7, [1.0], 48000.0, 1.0, 2e-5, array("d", [0.0] * 18), array("d", [0.0] * 6),
        )  # fmt: skip
