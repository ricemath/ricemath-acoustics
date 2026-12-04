# ACOUSTICS-PYTHON-4 thread test, example, and docs

Intent: prove concurrent calls match serial bits, write docs/python.md with a checked example, and add the README, CHANGELOG, and PLAN lines this row owns.

Plan: read the C example, the Python public API, and test_replay helpers, then add test_threads.py, python/examples/example.py, test_example.py, and docs/python.md, then the three doc lines, then ruff, pytest, and tools/gate.sh.

Limits: only the named files; standard library only; no gate edit; no package edit.

Tried: read AGENTS.md, PLAN.md, the C example, the Python public API, and test_replay helpers. The release library is not built yet.
Next: build the C library, write the example so its text matches the C block, then the thread test and docs/python.md.
Built the release C library and `target/python/fixture_results.tsv` (5365 rows). Python `.15g` matches the C example text. One serial replay took 1.975 s.
Next: write the thread test, the example test, and `docs/python.md`, then ruff and pytest.
- 2026-12-04T22:03:59Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:05:00Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:06:00Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:07:01Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:08:01Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:09:02Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:11:04Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:12:05Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:13:07Z launcher: no commit for 61 s; 637 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md.
- 2026-12-04T22:15:08Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md, python/examples/example.py.
- 2026-12-04T22:16:08Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md, python/examples/example.py.
- 2026-12-04T22:17:09Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md, python/examples/example.py.
- 2026-12-04T22:18:39Z launcher: no commit for 60 s; 970 s elapsed. Files changed so far: docs/worker-notes/demand-ce88d5d7cf314d3d9a6dbd50b9ca0531.md, python/examples/example.py.
