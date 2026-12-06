Verify release statements within the revision 2 allowed test paths.
Read repository rules, definitions of done, and existing replay helpers before editing.
Keep report, follow-ups, and generator deferred per the recorded owner scope decision.
Add independent verification tests, run focused tests, and run the project gate.
Read D1-D7 and shared helpers; revision 2 excludes the report and generator, so fresh oracle data awaits a reproducible generator in the continuation. Next add generic nonfinite/error-order and property tests without changing protected paths.
Added the first failing-test candidate: generic probes for NaN, both infinities, and each pair of invalid float inputs across the 35 release functions (integer-only band functions handled separately next). Focused test compilation started.
Initial focused tests exposed a test-control issue: the chosen decay range contained only one sample. Widened it to contain two samples; added slice/buffer/error reachability, nearest-rank permutations, and 100 round-trip points. Fixing type inference before rerunning.
Focused suite passes: six tests, both float types, 0.01 seconds, zero ignored tests. Rustdoc section check passes and src has no todo/unimplemented/panic matches. Starting the declared gate with run-local temp/cache folders.
Gate reached Clippy and rejected the long test dispatcher plus a string assertion. Splitting probes by module group and using assert_ne; no lint exceptions or baseline changes.
Clippy now passes with no exceptions; restarted the full gate. Fresh oracle points, the per-statement report/grade, and follow-up rows remain deferred because their generator/document paths are excluded by revision 2.
Full gate has passed lint, Rust workspace tests, all 66 doctests, fixture/spec checks, and validation-report comparison; continuing through no_std and bindings. No production or shared-helper path changed.
No ignored tests were added: --ignored executes zero tests successfully. Gate has also passed no_std host tests, microcontroller builds, C export/header checks and 484 C smoke checks; waiting on remaining binding steps.
Go race tests and cgo tests pass; gate is building the Go cross-target matrix. Only tests/sverif.rs and the required worker notes differ from the starting head.
