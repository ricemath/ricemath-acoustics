I will inspect the weighting spec and D45 single-rounding policy.
I will enable the range-end regression and demonstrate its failure before changing evaluation.
I will preserve validation order, normalization constants, and generated fixtures.
I will run focused Rust tests and the configured gate, then report the result.
Enabled separate A and C subnormal regressions with exact single-rounding bit checks; running them against the existing implementation before the fix.
Both independent range-end tests failed with NoValue before the change. A/C now evaluate in f64 and convert once; added rounding coverage across ordinary/extreme f32 inputs and invalid-input checks for all entry points.
Focused regressions and both fixture replays passed. Explicit Float calls preserve libm dispatch for concrete f64; the first gate rejected test locators in the spec, so retained its required test-file format and recorded scenario names in the description.
The gate now passes fixture integrity and spec checks and is running workspace clippy. No fixture, shared helper, dependency, validation order, or normalization constant changed.
Workspace clippy, lint baselines, rustdoc sections, C lint, JavaScript/Python/shell lint passed; the gate is compiling the workspace test suite.
Workspace Rust/core/C/Wasm tests passed. Gate stopped at the validation report comparison: three f32 weighting worst_error measurements improved, but docs/validation-report.json is outside the allowed paths. Recording an owner scope decision instead of changing the report or weakening the gate; checking no_std next.
Final: independent A/C regressions, weighting replays, workspace tests, focused no_std tests, clippy, and thumbv7em-none-eabihf build pass. NEEDS_OWNER.json requests report-refresh scope; docs/validation-report.json and tools/gate.sh remain unchanged, and GATE GREEN is pending that authorization and the remaining gate checks.
