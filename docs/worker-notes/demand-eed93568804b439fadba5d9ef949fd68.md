Implement the Python fixture replay in python/tests/test_replay.py only, plus this required work record.
Read the native fixture protocol and binding argument layouts; compare exact output bits and error details.
Validate missing-input failure, coverage, ruff, focused pytest timing, and the declared project gate.
Keep fixture data, bindings, and project configuration unchanged; launcher handles commits.
Native replay uses widened f64 hex for both precisions and optional output/state capacities; Python needs explicit flat-layout decoding for all 63 functions.
Added the complete independent layout table and reusable decode/call/compare helpers; ruff passes after replacing assertions with explicit pytest failures.
Building the release C binding before exercising the required missing-variable failure and all native fixture rows.
Unset RICEMATH_ACOUSTICS_RESULTS correctly fails both tests with the variable named (2 expected failures, 0.06 s); full Python suite is running against generated native results.
Full pytest step: 159 passed, 1 failed in 13.95 s, replaying 5365 R lines. Replay exposes 56 native-versus-C status-position mismatches; names match, but fixed-array C parameters shift positions. Exact status comparisons remain intact; protected implementation paths cannot be changed by this tests-only task.
Confirmed all 56 mismatches are fixed-array parameter positions in two Wasm mappings; C export declarations and existing C contract tests establish the Python statuses. Added the owner-question artifact because the only faithful fix touches protected paths; no status normalization or exclusions added.
Gate reached Go lint after Rust, no_std, docs, C header and smoke checks passed, then staticcheck failed writing its read-only default cache. Rerunning the unchanged gate with writable temporary cache environment variables.
Coverage-only check passes in 0.21 s: both precisions cover all 63 catalog entries and all 5365 R lines match END. Ruff check and format remain clean; waiting for the gate rerun with writable caches.
Writable-cache gate rerun passed Go lint and race tests and is performing its declared cross builds; the protected status-mapping blocker remains unchanged.
Final gate rerun exited 1 at Python replay: 159 passed, 1 failed in 13.96 s, with the same 56 status mismatches across 5365 rows. Earlier Wasm replay passed all 5365 rows, isolating the disagreement to native-versus-C error positions; GATE GREEN was not reached.
Suggested launcher commit summary: Add Python replay of 5365 fixture rows; pytest 13.96 s; expose 56 protected Wasm/C status-position mismatches.
Stopped with all requested replay code written (284 lines), lint and coverage passing, and NEEDS_OWNER.json recording the protected-path decision required to make exact replay and the gate pass.
