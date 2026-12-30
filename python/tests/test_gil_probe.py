# Copyright (c) 2026 Kevin J. Rice
"""The compiled module says gil_used = false: the import keeps the GIL state."""

from __future__ import annotations

import importlib
import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pytest

from . import gil_probe

PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_the_gil_state_in_a_fresh_process() -> None:
    """Given a fresh process, when it imports the package, then the GIL state is the same."""
    module = importlib.import_module("pyrmathacoustics")
    folder = str(Path(str(module.__file__)).resolve().parent.parent)
    env = os.environ | {"PYTHONPATH": folder}
    done = subprocess.run(
        [sys.executable, "gil_probe.py"],
        cwd=PROBE.parent,
        capture_output=True,
        text=True,
        env=env,
        check=False,
    )
    if done.returncode != 0:
        pytest.fail(f"probe failed: {done.stderr}")
    state = json.loads(done.stdout.strip().splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    fault = gil_probe.compare(before=state["before"], after=state["after"], free_threaded=free)
    if fault is not None:
        pytest.fail(fault)
    if free and state != {"before": False, "after": False}:
        pytest.fail(f"free-threaded Python has the GIL on: {state}")


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compare runs, then it names the fault."""
    wrong = (
        gil_probe.compare(before=False, after=True, free_threaded=False),
        gil_probe.compare(before=True, after=True, free_threaded=True),
    )
    right = (
        gil_probe.compare(before=True, after=True, free_threaded=False),
        gil_probe.compare(before=False, after=False, free_threaded=True),
    )
    if None in wrong or any(right):
        pytest.fail(f"compare is wrong: {wrong} {right}")
