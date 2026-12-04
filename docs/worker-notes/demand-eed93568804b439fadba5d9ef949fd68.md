Implement the Python fixture replay in python/tests/test_replay.py only, plus this required work record.
Read the native fixture protocol and binding argument layouts; compare exact output bits and error details.
Validate missing-input failure, coverage, ruff, focused pytest timing, and the declared project gate.
Keep fixture data, bindings, and project configuration unchanged; launcher handles commits.
Native replay uses widened f64 hex for both precisions and optional output/state capacities; Python needs explicit flat-layout decoding for all 63 functions.
