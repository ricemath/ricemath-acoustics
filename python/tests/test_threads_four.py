# Copyright (c) 2026 Kevin J. Rice
"""Four threads replay the fixture rows with the same bits as one thread."""

from __future__ import annotations

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest

GIL_CHECK = getattr(sys, "_is_gil_enabled", None)
GIL_BEFORE = GIL_CHECK() if GIL_CHECK is not None else None
THREADS = 4


def test_four_threads_match_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the one-thread bits."""
    api = importlib.import_module("pyrmathacoustics")
    replay = importlib.import_module(".test_replay", __package__)
    rows, _ = replay.fixture_rows()
    withdrawn = replay.withdrawn_names()
    rows = [row for row in rows if row.precision in {"f32", "f64"} and row.name not in withdrawn]
    replay.require(rows, "no f32 or f64 rows")

    def run_rows(_: int) -> list[tuple[int, str, str]]:
        return [replay.call_row(row, api) for row in rows]

    single = run_rows(0)
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        results = list(pool.map(run_rows, range(THREADS)))
    replay.require(all(result == single for result in results), "thread result differs")


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the module loads, then it is still off."""
    if GIL_CHECK is None or GIL_BEFORE:
        pytest.skip("this Python has no GIL switch, or runs with the GIL on")
    importlib.import_module("pyrmathacoustics")
    require = importlib.import_module(".test_replay", __package__).require
    require(GIL_CHECK() is False, "the import turned the GIL on")
