# Worker notes: ACOUSTICS-PYTHON-WHEEL-PYRMACOUSTICS

Plan: rename python/ricemath_acoustics to python/pyrmacoustics, add the _lib/ search to _native.load(),
add python/pyproject.toml and python/setup.py (cargo build + copy of the C library, platform wheel),
add a gate step that builds, installs and replays the wheel, add .github/workflows/wheels.yml,
docs/python.md Install section and one README line. Why: an installed package must find its library.

- next: git mv of the package and the import changes, then ruff on python/.
- added the gate wheel step; gate now fails in .github/workflows/gate-prerequisites.mjs tests 31 and 33 (fixed list of optional SKIPPED steps; the Python sandbox test runs the step with a stub PATH without find and fail).
- last: out of turns. Remaining: update gate-prerequisites.mjs (optional-step list, sandbox), run the wheel step, write .github/workflows/wheels.yml (cibuildwheel and upload-artifact commit pins need upstream reading; no network here), docs/python.md Install, README line.
