I will read the verification report and retained findings, then check current implementations.
I will repair remaining findings with focused regression tests and update their evidence.
I will preserve generated-file provenance and run the relevant focused gate checks.
The full gate is reserved for factory validation under the session instructions.
- 2027-01-01T06:05:06Z launcher: no commit for 61 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-5be2041ae85b41ada5fcbcb9559c158b.md.
The current report leaves F4 open: six extension oracles, edge grids and binding fresh replay; historical F1/F2/F3/F5/F6 are closed. Existing independent oracle helpers can supply the missing filter values without new sources.
Added a regression requiring all 28 extension functions and independent supplemental filter/grid generators. mw-test selected the Rust file but filtered every test; direct focused Cargo invocations are needed here. Generation and compiler checks are running.
Confirmed the regression fails before repair: f4_extension_fresh_points_route_o_both_types reports float64 band_filter: 0 rows. Added fresh native binding output and coverage assertions to existing wasm/Python replay tests; fixing generator imports and lint diagnostics next.
Fresh oracle rows now expose two test-model mistakes: Z design returns no sections, and centre_time uses index/sample_rate (the half-sample rule applies to the early/late split). I will correct those independent expectations, then rerun; production behavior matches the specs.
The fresh regression ran and caught missing rows as intended. Existing replay_guard tests pass (11). Core sverif currently has expectation failures only in the two newly added Z/one-sample cases; native fresh calls already run successfully. Building wasm/C artifacts for binding parity checks.
Added a real-input domain matrix for the 62 active historical functions (the withdrawn decay_time is excluded), plus six-function nonfinite/extreme probes. The existing binding replay now requires fresh values and five errors per function and precision; focused wasm/Python parity runs are underway.
