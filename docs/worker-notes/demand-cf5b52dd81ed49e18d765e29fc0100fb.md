# Worker notes demand-cf5b52dd
- Round 2: fix pyright reportUnsupportedDunderAll in python/pyrmacoustics/__init__.py.
- Plan: replace globals().update(PUBLIC) with explicit name = PUBLIC["name"] lines, run pyright, ruff, tests, then gate.
