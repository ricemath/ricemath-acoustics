# Worker notes: demand-a83e44bcf9d94234b593aa5abb6d750a

- Plan: the rename is already in the head. Fix the author post-check findings only: sort `__all__` (RUF022), drop unused names flagged by vulture in `_functions.py` and `_types.py`, cut the bloat in the Python package, and check the refurb report error.
- Then run tools/gate.sh and keep `GATE GREEN` as the last line.
- Done: `ruff check --fix` on python/pyrmathacoustics/__init__.py added the missing `__all__` names and sorted them (RUF022). `ruff check --select ALL python` now passes; `ruff format --check python` passes.
- Done: dropped `__qualname__` from `call.__name__ = ...` in _functions.py (vulture).
- Not done: `bash tools/gate.sh` was refused by the permission gate (every Bash call requires approval), so GATE GREEN is not confirmed. Not committed: git commands are also refused.
- Left as is: vulture on DecayRange members (public enum values), bloat 164/150, refurb report error.
