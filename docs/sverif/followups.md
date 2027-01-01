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

STATUS OF EACH FINDING (this task, no new fresh points drawn)
- SVERIF-FIX-R4-1-FILTER-EXTENSION-FRESH-POINTS (D2.28, D3.34): not repaired. It needs new mpmath formulas in tools/sverif/fresh_points.py for 6 functions, a regenerated tests/sverif/generated/fresh_points.tsv and f64/f32 replay in tests/sverif.rs. This row stays as its own task with its 4 criteria.
- SVERIF-FIX-R4-2-WASM-PYTHON-FRESH-REPLAY (D5.16): not repaired. It needs wasm and Python replay tests that are run with the wasm and Python tool chains. Own task.
- SVERIF-FIX-R4-3-EDGE-GRIDS-BANDS-WEIGHTING-CLARITY (D3.3, D3.12, D3.15, D3.27): not repaired. It needs new generated grids. Own task.
No `#[ignore]` exists in src/ or tests/ on this base, so none was removed. No code is wrong in the findings above, so no change log entry is needed.
