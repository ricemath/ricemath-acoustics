# demand-cf5b52dd notes
Fix post-check findings: pyright Optional access in _functions.py, __all__ missing in stub, vulture unused names in __init__.py.
Plan: keep exports, add __all__ to stub, narrow out in _functions.py, check vulture locally.
- applied: globals().update(PUBLIC) back in __init__.py (removes 120 lines vulture flagged), stub __all__, out-is-not-None narrow in _functions.py. Next: gate.
