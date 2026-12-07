# demand-6baea81f notes
Fix pyright reportInvalidTypeForm at tools/sverif/fresh_points.py:89 (local var mp.mpf used as type).
Plan: TYPE_CHECKING import of mpmath.mpf, quoted annotation; run ruff, pyright, gate.
