# demand-6baea81f notes
Fix pyright reportInvalidTypeForm at tools/sverif/fresh_points.py:89 (local var mp.mpf used as type).
Plan: TYPE_CHECKING import of mpmath.mpf, quoted annotation; run ruff, pyright, gate.
- switched annotation to TYPE_CHECKING mpnumeric; max key wraps in mp.mpf; checking pyright/ruff/gate
- 2026-12-07T10:12:00Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-6baea81f1d834b0fa66ffcb967abfffa.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- gate exit 0, GATE GREEN; ruff and pyright clean on fresh_points.py. Done.
