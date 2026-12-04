This attempt fixes the reported static type errors in the Python fixture replay tests.
I will preserve replay behavior and restrict code changes to python/tests/test_replay.py.
I will run type checks, focused replay tests, and tools/gate.sh, recording results here.
Reproduced all nine Pyright errors; replaced opaque optional checks with explicit failure branches and narrowed output buffer types.
Ruff flagged added decoder complexity; moved SOS state sizing into its existing decode branch, where the section count is already an integer.
Pyright now reports zero errors; Ruff lint and format checks pass. Missing-results check fails as required with the variable name.
Initial package run: 159 passed, replay failed with 56 error-code differences against existing native artifacts in 18.15 s. The gate is running to rebuild native artifacts and verify fresh results.
Gate passed Rust and C checks, then stopped because staticcheck tried to write its cache outside the writable checkout. Retrying with XDG_CACHE_HOME under /tmp.
Writable cache retry passed Go lint, race tests, and cross builds; the gate has reached WebAssembly replay. Awaiting regenerated Python fixture replay.
The gate regenerated native fixture results but still found the same 56 status mismatches (159 passed, 1 failed, 13.52 s). The mismatch is outside the optional-type changes: status encodes different C parameter positions between the WASM runner and C binding.
Final: all nine reported Pyright errors are fixed; Pyright and Ruff pass. Fresh gate results: 159 Python tests passed, 1 failed in 13.52 s; native results contain 5365 replay rows.
Stopped at the protected-file conflict: WASM fixed-triple error tables omit C array-length parameter positions. NEEDS_OWNER.json requests a separate authorized follow-up; exact replay checks remain intact.
