Start: run failing python tests (test_part1, test_part2, pyo3_parity, pyo3_wheel, pypi_docs) to find cause.
- 2026-12-25T16:59:05Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4ab0bcc4142841dbb71a0b6040fcbeb2.md.
Fixed _convert int() regression; rerunning pytest.
- 2026-12-25T17:00:36Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-4ab0bcc4142841dbb71a0b6040fcbeb2.md, python/pyrmathacoustics/_functions.py.
part2 NAMES slice fixed; now pyo3 parity (new fns not in pyo3 module, come from ctypes).
All python tests pass (321); ruff clean. Done.
