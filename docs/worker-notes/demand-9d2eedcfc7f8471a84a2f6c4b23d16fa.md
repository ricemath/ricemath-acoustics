# Worker notes: ACOUSTICS-PYTHON-PYO3-PYRMACOUSTICS-2

Plan: add the public functions of the ctypes layer (python/pyrmacoustics/_functions.py) to
python/pyo3/src as pyo3 functions, f64 and f32 forms, with text_signature, buffer inputs, GIL
release, same exception classes. Work one core source module at a time; if time runs out, stop at
a module boundary and list the remaining modules. Tests: plain pytest in python/tests (project has no
pytest-bdd, owner rule 0).

- read lib.rs, _functions.py, _native.py, _errors.py; next: read capi wrappers and core signatures.
- 2026-12-07T20:15:20Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-9d2eedcfc7f8471a84a2f6c4b23d16fa.md.
- 2026-12-07T20:16:20Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-9d2eedcfc7f8471a84a2f6c4b23d16fa.md.
- 2026-12-07T20:17:20Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-9d2eedcfc7f8471a84a2f6c4b23d16fa.md.
- built pyo3 functions (clippy clean), wrote python/tests/test_pyo3_parity.py; next: run it
- 2026-12-07T20:21:53Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/worker-notes/demand-9d2eedcfc7f8471a84a2f6c4b23d16fa.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/tests/test_pyo3_parity.py.
- 2026-12-07T20:22:53Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: docs/worker-notes/demand-9d2eedcfc7f8471a84a2f6c4b23d16fa.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/tests/test_pyo3_parity.py.
- 2026-12-07T20:23:54Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: docs/worker-notes/demand-9d2eedcfc7f8471a84a2f6c4b23d16fa.md, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/tests/test_pyo3_parity.py.
