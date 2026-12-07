# Worker notes: ACOUSTICS-PYTHON-WHEEL-PYRMACOUSTICS

Plan: rename python/ricemath_acoustics to python/pyrmacoustics, add the _lib/ search to _native.load(),
add python/pyproject.toml and python/setup.py (cargo build + copy of the C library, platform wheel),
add a gate step that builds, installs and replays the wheel, add .github/workflows/wheels.yml,
docs/python.md Install section and one README line. Why: an installed package must find its library.

- next: git mv of the package and the import changes, then ruff on python/.
