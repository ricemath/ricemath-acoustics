# Worker notes: demand-a83e44bcf9d94234b593aa5abb6d750a

- Plan: the rename is already in the head. Fix the author post-check findings only: sort `__all__` (RUF022), drop unused names flagged by vulture in `_functions.py` and `_types.py`, cut the bloat in the Python package, and check the refurb report error.
- Then run tools/gate.sh and keep `GATE GREEN` as the last line.
