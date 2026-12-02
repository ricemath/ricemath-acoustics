Implement the Go float helpers, replay support, shared types, and eight air functions.
Read the Rust definitions and fixture rules first; preserve operation and error-check order.
Write the tests first, verify the replay mutation is detected, then run the configured gate.
Only the six authorized Go files and these required worker notes will be changed.
The six files already exist; found replay empty-argument parsing and nonfinite-report differences, and calculation before input validation. Added regression tests before fixes.
Regression tests are compiling with the installed Go toolchain. The replay tolerance formulas match Rust; fixes will preserve those bounds and all fixture files.
Both new replay regressions failed as expected: empty arguments panicked and NaN results poisoned Worst. Fixed both without changing tolerances; air functions now validate before calculation.
Added shared scalar, slice, band, weighting, and impulse-response adapters with tests. Both precisions are checked for signed zero, NaN selection, conversions, and input helper domains.
All 434 air fixture rows passed under the race detector. Expanded adapter tests to verify argument order and exact signal samples; added zero-scale and error-name replay guards.
Lint found an unchecked integer conversion in an adapter test; replaced it with explicit argument checks. Using a temporary lint cache because the default cache is read-only.
Mutation experiment: multiplying SpeedOfSoundAir by 1 + 2^-40 made TestReplayAirF64 fail with failed rows (route O and X). Restored the original source; include this result in the launcher commit message.
The requested source mutation was rejected by all eight successful speed rows and undone. The project gate is running; fixture provenance and specs checks passed, with no fixture edits.
Final scope check: six Go files total 651 lines; only the required worker notes are outside that file set. Full gate is still compiling the Rust test targets.
Full Rust workspace tests and validation-report comparison passed. The gate is now building/running no_std tests; no code changes are pending.
Waiting for the no_std build in the full gate. Focused race tests already passed; remaining gate steps include documentation, C checks, Go lint/race tests, and cross builds.
- 2026-12-02T18:42:57Z launcher: no commit for 60 s; 564 s elapsed. Files changed so far: docs/worker-notes/demand-6f924f9d4fdc4dbaa64e3e450244d2d0.md, go/air.go, go/air_test.go, go/replay_test.go, go/types.go, go/types_test.go.
no_std tests, Rust documentation, microcontroller build, C release build, symbol comparison, and C/C++ header validation passed. Gate continues to Go steps.
Gate stopped at Staticcheck because its default cache directory is read-only. Rerunning unchanged gate with temporary Staticcheck and lint caches; all earlier checks passed.
Gate rerun passed every Rust/C check and Go build, vet, and formatting. Go lint is running with writable caches; source mutation remains restored.
Go lint completed with zero issues, and all race tests passed in the full gate. Waiting for the configured cross builds, including big-endian vet.
Completed: tools/gate.sh exited 0 with final line GATE GREEN, including Go lint, race tests, cross builds, and big-endian vet. All 434 fixture rows pass; the 1 + 2^-40 mutation was rejected and restored. No git writes, push, or publish performed.
