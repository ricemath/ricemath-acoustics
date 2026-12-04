This attempt fixes the reported static type errors in the Python fixture replay tests.
I will preserve replay behavior and restrict code changes to python/tests/test_replay.py.
I will run type checks, focused replay tests, and tools/gate.sh, recording results here.
Reproduced all nine Pyright errors; replaced opaque optional checks with explicit failure branches and narrowed output buffer types.
Ruff flagged added decoder complexity; moved SOS state sizing into its existing decode branch, where the section count is already an integer.
