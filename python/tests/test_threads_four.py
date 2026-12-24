# Copyright (c) 2026 Kevin J. Rice
"""Four threads replay the fixture rows with the same bits as one thread."""

from __future__ import annotations

import sys
from concurrent.futures import ThreadPoolExecutor

GIL_CHECK = getattr(sys, "_is_gil_enabled", None)
GIL_BEFORE = GIL_CHECK() if GIL_CHECK is not None else None

import pyrmathacoustics as ra  # noqa: E402 - the GIL state is read before this import
import pytest  # noqa: E402
from test_replay import call_row, fixture_rows  # noqa: E402

THREADS = 4


def run_rows(rows: list) -> list[tuple[int, str, str]]:
    """Return the outcome of every row, in order."""
    return [call_row(row, ra) for row in rows]


def test_four_threads_match_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the one-thread bits."""
    rows, _ = fixture_rows()
    rows = [row for row in rows if row.precision in {"f32", "f64"}]
    assert rows
    single = run_rows(rows)
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        results = list(pool.map(run_rows, [rows] * THREADS))
    assert all(result == single for result in results)


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the module loads, then it is still off."""
    if GIL_CHECK is None or GIL_BEFORE:
        pytest.skip("this Python has no GIL switch, or runs with the GIL on")
    assert GIL_CHECK() is False
