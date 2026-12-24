# Copyright (c) 2026 Kevin J. Rice
"""Four threads replay the fixture rows with the same bits as one thread."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pyrmathacoustics as ra
import pytest
from test_replay import call_row, fixture_rows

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
    """Given a Python that reports the GIL state, when the module loads, then the state is unchanged."""
    if not hasattr(sys, "_is_gil_enabled"):
        pytest.skip("this Python has no sys._is_gil_enabled")
    code = (
        "import sys\n"
        "before = sys._is_gil_enabled()\n"
        "import pyrmathacoustics\n"
        "assert sys._is_gil_enabled() == before or before, 'the import turned the GIL on'\n"
    )
    if sys._is_gil_enabled():
        pytest.skip("this Python runs with the GIL on")
    subprocess.run([sys.executable, "-c", code], check=True)
