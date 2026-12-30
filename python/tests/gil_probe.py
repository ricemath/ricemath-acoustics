# Copyright (c) 2026 Kevin J. Rice
"""Print the GIL state before and after the import of the package, in a fresh process."""

from __future__ import annotations

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when the GIL is on; a Python with no switch has the GIL."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> str | None:
    """Return the fault of a pair of states, or None when the pair is right."""
    if before != after:
        return f"the import changed the GIL state: {before} then {after}"
    if free_threaded and after:
        return "free-threaded Python: the import turned the GIL on"
    return None


def main() -> None:
    """Read the state, import the package, read the state again, print both as JSON."""
    before = gil_enabled()
    importlib.import_module("pyrmathacoustics")
    sys.stdout.write(json.dumps({"before": before, "after": gil_enabled()}) + "\n")


if __name__ == "__main__":
    main()
