KEY_TAIL: SVERIF-FIX-R4-1-FILTER-EXTENSION-FRESH-POINTS
TITLE: Draw fresh route O points for the 6 filter and weighted-band functions
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D2.28, D3.34). No ignored test belongs to this row. `tools/sverif/fresh_points.py` draws fresh rows for 57 of the 63 functions; `band_filter`, `weighting_filter`, `sos_response_db`, `sos_filter`, `weighted_band_levels` and `weighted_total_level` have none. Add them with their spec formula in mpmath (5 fresh points each at least), their range ends and regime switches with 1 ulp neighbours, and the edge matrix of D3.34 (NaN, infinity, 0, negative, subnormal, largest finite), and replay them in `tests/sverif.rs` in f64 and f32. Use installed oracle packages only; read no upstream source.
Limits: tests only.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the sverif oracle environment, when tools/sverif/fresh_points.py runs, then the generated table has rows for all 63 functions in both types, with at least 5 fresh points for each of the 6 functions.
2. Given the generated table, when `cargo test --offline --test sverif` runs, then every row of the 6 functions meets the route O bound in f64 and f32 and each test finishes in under 5 seconds.
3. Given each of the 6 functions, when its edge inputs (NaN, infinity, 0, negative, subnormal, largest finite) are replayed, then the result or error matches the range note of its spec.
4. Given docs/sverif/report.md, when D2.28 and D3.34 are read, then each is yes with a test name.

KEY_TAIL: SVERIF-FIX-R4-2-WASM-PYTHON-FRESH-REPLAY
TITLE: Replay fresh points through the wasm and Python bindings
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statement D5.16). No ignored test belongs to this row. The C, cgo and pure-Go bindings replay `tests/sverif/generated/fresh_points.tsv` with 20 fresh points and 5 bad inputs per function; the wasm binding replays no fresh points, and the Python binding replays the scalar functions only, not the 18 array functions.
Limits: tests only.
Files it may change: wasm/tests/, python/tests/, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the fresh points table, when the wasm replay test runs, then results have the bits of the Rust crate for 20 fresh points and 5 bad inputs per function in f64 and f32.
2. Given the fresh points table, when the Python replay test runs, then the 18 array functions match the Rust crate for 20 fresh points and 5 bad inputs each.
3. Given each bad input, when it goes through the wasm and Python bindings, then the error kind and the argument name match the Rust crate.
4. Given docs/sverif/report.md, when D5.16 is read, then it is yes with the test names.

KEY_TAIL: SVERIF-FIX-R4-3-EDGE-GRIDS-BANDS-WEIGHTING-CLARITY
TITLE: Check the band, weighting, clarity and range-note edge grids against route O
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D3.3, D3.12, D3.15, D3.27). No ignored test belongs to this row. The fresh table has no grid of b 1, 2, 3, 4 at x -2 to 2 for `exact_centre_frequency` and `band_edges`, no rows at the weighting branch `x = 1` -/+ 1 ulp of `10 log10(1 + x^2)`, no one-sample impulse rows for `centre_time`, and no table of the range-note ends (0, negative) for all 63 functions.
Limits: tests only.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given generated rows for b 1, 2, 3, 4 at x -2 to 2, when `cargo test --offline --test sverif` runs, then `exact_centre_frequency` and `band_edges` meet the route O bound in f64 and f32.
2. Given generated rows at the weighting branch x = 1 and 1 ulp on each side, when the test runs, then the values meet the route O bound and agree across the branch.
3. Given one-sample impulses and an all-zero impulse, when `centre_time` runs, then it returns the route O value or `NoValue` for all zeros.
4. Given the range notes of spec/*.yaml, when a test reads them, then 0 and a negative value give `InvalidInput` for "> 0" and a valid result for ">= 0" for every function.
5. Given docs/sverif/report.md, when D3.3, D3.12, D3.15 and D3.27 are read, then each is yes with a test name.

PREVIOUS STATUS (before this repair; retained task definitions above are unchanged)
- SVERIF-FIX-R4-1-FILTER-EXTENSION-FRESH-POINTS (D2.28, D3.34): not repaired. It needs new mpmath formulas in tools/sverif/fresh_points.py for 6 functions, a regenerated tests/sverif/generated/fresh_points.tsv and f64/f32 replay in tests/sverif.rs. This row stays as its own task with its 4 criteria.
- SVERIF-FIX-R4-2-WASM-PYTHON-FRESH-REPLAY (D5.16): not repaired. It needs wasm and Python replay tests that are run with the wasm and Python tool chains. Own task.
- SVERIF-FIX-R4-3-EDGE-GRIDS-BANDS-WEIGHTING-CLARITY (D3.3, D3.12, D3.15, D3.27): not repaired. It needs new generated grids. Own task.
No `#[ignore]` exists in src/ or tests/ on this base, so none was removed. No code is wrong in the findings above, so no change log entry is needed.


## Repair evidence for this head

- **F4 / SVERIF-FIX-R4-1-FILTER-EXTENSION-FRESH-POINTS: repaired.**
  `python3 -I tools/sverif/fresh_points.py` now computes at least 20 fresh points
  per active function and precision, including all six missing functions. The supplemental
  `tools/sverif/filter_points.py` uses the existing independent mpmath oracle definitions;
  neither generator calls Rust. `tests/sverif.rs::f4_extension_fresh_points_route_o_both_types`
  and `fresh_filter_edge_matrix_both_types` prove the numerical and edge checks.
  The extension regression failed before regeneration with `float64 band_filter: 0 rows`.
  The coefficient/response bounds retain the canonical table k; band_filters stores
  separate k64/k32 columns. No canonical fixture or tolerance was changed.
- **F4 / SVERIF-FIX-R4-2-WASM-PYTHON-FRESH-REPLAY: repaired.**
  `wasm/examples/fixture_results.rs` now emits native Rust adapter outcomes for the
  fresh table and five bad calls per function/type. `wasm/tests/replay.mjs` requires
  at least 20 fresh calls and five errors for every active function in both types,
  and compares all output bits, status and field names. Python's
  `test_fixture_rows_replay` uses those same independent native outcomes for scalars
  and arrays, and `test_fresh_binding_coverage` requires the counts.
  Commands: `cargo run --offline --locked -j 2 -p ricemath-acoustics-wasm --example fixture_results`,
  `node wasm/tests/replay.mjs target/wasm/acoustics.wasm target/sverif-native.tsv`,
  and `python3 -m pytest -q python/tests/test_replay.py` with the gate's native-library
  and results environment variables. Removing fresh output makes the new coverage checks fail.
- **F4 / SVERIF-FIX-R4-3-EDGE-GRIDS-BANDS-WEIGHTING-CLARITY: repaired.**
  `fresh_edge_grid_coverage` requires the complete b=1..4, x=-2..2 centre/edge grid;
  `f4_fresh_points_route_o_both_types` checks its independent values. The generator
  now probes each analog pole, 1 Hz and 1000 Hz with both adjacent representable
  frequencies. `fresh_single_sample_centres` checks fresh single-sample values in
  both precisions and rejects silence. The spec's centre-time formula uses i/fs,
  so the single sample at index zero has centre time zero. `fresh_range_note_domains_both_types`
  checks zero/negative domain probes for the 62 active historical functions.
  `fresh_filter_edge_matrix_both_types` adds NaN, infinity, zero, negative,
  smallest subnormal and largest finite inputs for the six missing functions.
- **D1.9: repaired.** The existing constant/supertrait check and
  `cargo test --offline --locked -j 2 --doc float::Float` now combine with a
  compile-fail example proving the required sealing trait is private. No test dependency is needed.
- **D1.20, D1.21, D1.22 and upstream route X: cannot be closed with this checkout's inputs.**
  `python3 -I -c 'import importlib.util; print(importlib.util.find_spec("acoustics"))'`
  returns `None`. No installed package is available for the permitted runtime
  inventory or value calls. The run is offline; no upstream source or missing value was invented.
  The generated header explicitly says `upstream none`; route O success is not route X proof.
- **D7.5: partial proof retained; literal production-source mutation not performed.**
  `cargo test --offline --locked -j 2 --test replay_guard` passes all 11 tests,
  including textbook overflow/cancellation, wrong error names and missing validation.
  These deliberately wrong implementations are rejected by the actual fixture helper.
  A fresh production-source mutation campaign remains a separate verification run;
  no claim about unexecuted mutations is made here.
- **D7.6: cannot certify a fresh complete mutation campaign in this session.**
  The existing reports in `docs/mutants/` remain historical and do not prove the
  current head has no survivor. The session requires focused checks and reserves
  broad validation for the factory; no mutation percentage or survivor count is invented.
- **Other historical limits:** the paid standards remain unread under the source rules;
  no standards-conformance claim is added. `decay_time` is withdrawn by
  `docs/withdrawn.txt`: it is excluded from new binding/domain coverage and its
  generated rows are omitted. Its active replacement is
  `decay_time_between`. Historical F1/F2/F3/F5/F6 remain covered by their existing
  regression tests. No ignored test remains in src/ or tests/ to remove.

No new grade is assigned. Full-gate execution belongs to factory validation under
this session's explicit instructions; focused evidence is recorded above.


### Arithmetic repair found by the edge matrix

`fresh_filter_edge_matrix_both_types` failed before the code repair at
`weighting_filter(A, f64::MAX)`: the core returned `InvalidInput { name: "sos" }`
for its own generated coefficients. `src/weighting.rs` now checks generated
coefficients with the result validator before normalization, and checks their
conversion into the caller's precision. Arithmetic failure now gives `NoValue`,
as `spec/weighting_filters.yaml` requires. The change is recorded in
`CHANGELOG.d/sverif-fix-open-findings.md`. Ordinary valid filter outputs keep
their existing oracle bounds. C fresh replay now understands the six new
argument layouts and compares complete coefficient buffers, sample output,
state, statuses and parameter details with Rust.

### Focused validation results

- Rust: `--test sverif` 44 passed, zero ignored; `--test replay_guard` 11 passed.
- Weighting dependencies: band_filters 5, weighting 10, weighting_filters 5,
  weighted_bands 4, recording 11 and loudness 17 tests passed.
- C: `-p ricemath-acoustics-capi --test replay` 3 passed, including all active
  fresh functions in both precisions and their invalid inputs.
- wasm: `node wasm/tests/replay.mjs target/wasm/acoustics.wasm target/sverif-native.tsv`
  reports 8915 fixture rows with equal bits.
- Python: `python3 -m pytest -q python/tests/test_replay.py` with the gate's native
  results, C library and pyo3 paths reports 6 passed, including both pyo3 precisions.
- Go: `go test -tags ricemath_capi ./cgo -run 'TestFreshPointsReplay|TestStatusInjectionSixKinds' -count=1`
  passes against the rebuilt C static library.
- no_std weighting unit tests: 7 passed. The sealing compile-fail doctest passed.
- Targeted Clippy checks for the core verification tests, C replay and native wasm
  runner passed. Rustfmt, Python lint/format, specs, exact numbers, bibliography,
  fixture MANIFEST and lint-baseline checks passed without new exceptions.
- The complete project gate was not invoked: the session explicitly reserves it
  for factory validation. Criterion 3 requires that subsequent factory result.
- Negative control: removing the fresh R rows from the native results makes the
  wasm replay fail with `fresh coverage` diagnostics; the new check rejects the
  pre-repair absence of fresh binding evidence.

### Retained generator post-check findings

- **Pyright `reportArgumentType`: repaired.** The supplemental filter oracle
  result is converted to an mpmath real before `abs`; `_ext_centre` declares its
  actual numeric-or-named input domain as `str | float`.
- **Refurb FURB109 in both generators: repaired.** Fixed iteration sequences use
  tuples. `pyright tools/sverif/filter_points.py tools/sverif/fresh_points.py`
  reports zero errors; `refurb` on those files exits zero, as does
  `ruff check --config tools/lint/ruff-baseline.toml` on those files.
- A 60-digit in-memory comparison with the pre-edit generator forms produced
  identical text for all 440 supplemental rows in both precisions, identical
  A/C switch grids, and identical numeric and named extension centres.
  `cargo test --offline --locked -j 2 --test sverif --test replay_guard`
  passes 44 verification tests and 11 replay guards, with zero ignored tests.
  The Python findings were reproduced before repair; no numerical bounds,
  generated references or lint exceptions changed.

### Retained XLL fresh SOS replay findings

- **Fresh SOS replay size and state differences: repaired.** All 20 retained
  failures came from `excel-xll/tests/replay.h`, whose omitted-capacity default
  supplied three state rows even for one-section fresh cases. The adapter now
  defaults to the serialized SOS section count. An explicitly larger state
  capacity is zero-filled beyond the serialized state instead of copying input
  samples into those slots. The XLL and core numerical implementations required
  no changes, and no rows, bounds or skips were added or weakened.
- **Regression proof:** `sos_capacity_contract` in the existing XLL harness
  compares complete output/state bits and error mapping with direct C calls for
  one, two and three implicit state rows, explicitly short and surplus state,
  and short output. Before repair it failed three cases; the existing fresh
  replay independently reported 20 differences. The gate's focused XLL cross
  build and Wine harness now exit zero with `XLL replay: 4462 rows, 4453 skipped
  (f32/unregistered/integer >2^53), 0 differences` and `XLL: 118 registrations,
  numeric bits, invalid inputs, registration failure: 0 failures`.
- **Commands:** run the declared gate's XLL cross-build commands (including
  `cargo rustc --offline --locked -j 2 --release --target
  x86_64-pc-windows-gnu -p ricemath-acoustics-capi --lib --crate-type staticlib
  -- --print native-static-libs` for linker inputs), then
  `wine target/xll/harness.exe target/xll/ricemath_acoustics.xll
  target/xll/fixture_results.tsv` with the gate's Wine environment. Generate the
  results with `cargo run --offline --locked -j 2 --quiet
  -p ricemath-acoustics-wasm --example fixture_results`.
- **Acceptance evidence:** criterion 1 is mapped by the repair entries and
  explicit source/mutation limits above. Criterion 2 is proved by the failing
  then passing `sos_capacity_contract` and complete fresh XLL replay. Re-running
  `cargo test --offline --locked -j 2 --test sverif --test replay_guard` passes
  44 and 11 tests, respectively, with none ignored and each test under a minute.
  Criterion 3 remains the factory's full-gate check; no full-gate result is
  claimed from this focused session.
