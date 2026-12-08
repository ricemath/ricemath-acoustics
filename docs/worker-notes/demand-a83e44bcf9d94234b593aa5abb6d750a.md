# Worker notes: ACOUSTICS-PYPI-NAME-PYRMATH (revision 2)

- Plan: confirm the pyrm to pyrmath rename is in the tree, add the gate step `Python: package name prefix is pyrmath` before the first Python step, and keep tools/gate.sh green.
- Fix the post-check findings: pyright reports on python/pyrmathacoustics/__init__.py (ModuleType attribute writes, __all__ names not bound).
- Run tools/gate.sh and keep its last line as GATE GREEN.
- Done: rename confirmed in tree (old-prefix grep is empty); gate step present at tools/gate.sh:182; __init__.py rewritten with explicit bindings and a SimpleNamespace ctypes layer (pyright findings).
- Not run: tools/gate.sh (the sandbox refused the call as needing approval). The factory must run it to confirm GATE GREEN.
- Not committed: the launcher commits the merged tree.
