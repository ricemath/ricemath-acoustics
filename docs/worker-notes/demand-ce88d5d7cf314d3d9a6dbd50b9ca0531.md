# ACOUSTICS-PYTHON-4 thread test, example, and docs

Intent: prove concurrent calls match serial bits, write docs/python.md with a checked example, and add the README, CHANGELOG, and PLAN lines this row owns.

Plan: read the C example, the Python public API, and test_replay helpers, then add test_threads.py, python/examples/example.py, test_example.py, and docs/python.md, then the three doc lines, then ruff, pytest, and tools/gate.sh.

Limits: only the named files; standard library only; no gate edit; no package edit.
