KEY_TAIL: SVERIF-FIX-R3-1-BANDS-FRESH-BOUND-MISSES
TITLE: Make exact_centre_frequency and band_index meet the fresh route O bound
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F6 (statements D2.8, D2.10, D3.12, D3.13). This row turns on the ignored test `tests/sverif.rs::f6_bands_fresh_route_o_no_pinned_rows`. `exact_centre_frequency` with fraction 1 and |index| above 120 misses the bound (k 16) in f64; `band_index` 1 ulp from a rounded band edge returns the neighbour index (1 row in f64, 6 rows in f32). Keep the formulas of `spec/bands.yaml` and the canonical fixtures unchanged; remove the `fresh_finding` pin when no row misses.
Files it may change: src/bands.rs, tests/sverif.rs, tests/bands.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the fresh bands rows of tests/sverif/generated/fresh_points.tsv, when `cargo test --offline --test sverif f6_bands_fresh_route_o_no_pinned_rows` runs without the ignore, then it passes in f64 and f32.
2. Given tests/sverif.rs, when `fresh_finding` is read, then it pins no `exact_centre_frequency` or `band_index` row, and `f4_fresh_points_route_o_both_types` passes.
3. Given the canonical band fixtures, when `cargo test --offline --test bands` runs, then every fixture row passes in both types.

KEY_TAIL: SVERIF-FIX-R3-2-EXTENSION-FRESH-POINTS
TITLE: Draw fresh route O points for the 28 extension functions
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D2.1 to D2.28, D3.3, D3.6, D3.15, D3.27, D3.34). No ignored test belongs to this row. Limits: tests only. `tools/sverif/fresh_points.py` draws rows for the 35 release functions only. Add the humid air, band filter, weighting filter, weighted band, time weighting, noise dose, room field, room inverse and room modes functions with their spec formula in mpmath, range ends and regime switches with 1 ulp neighbours, and replay them in `tests/sverif.rs`. Use installed oracle packages only; read no upstream source. Route X stays `-` while the package acoustics is absent.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the sverif oracle environment, when tools/sverif/fresh_points.py runs, then the generated table has rows for all 63 functions in both types with the counts of docs/sverif/dod.md D2.
2. Given the generated table, when `cargo test --offline --test sverif` runs, then every extension row meets the route O bound in f64 and f32 and each test finishes in under 5 seconds.
3. Given an extension with a regime switch or a range end, when its fresh rows are read, then the table has the point and 1 ulp on each side.
4. Given docs/sverif/report.md, when D2.1 to D2.28 are read, then each is yes with a test name or SKIPPED with a named source limit.

KEY_TAIL: SVERIF-FIX-R3-3-ORACLE-PROPERTY-BOUNDS
TITLE: Check the D4 property bounds against fresh oracle values and audit tolerances
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D4.12, D4.23, D4.28, D4.31, D7.3). No ignored test belongs to this row. Limits: tests only. The R4 property tests run as route P; the weighting maximum, the exponential-decay response counts and the 90-degree mass-law quadrature need route O values from the generator, and the per-function k of D2.27 is not mapped to the k of the canonical fixture rows.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given generated oracle values for the A and C weighting maximum, when `cargo test --offline --test sverif` runs, then the scan maximum meets the bound against them in both types.
2. Given generated route O decay responses and the 90-degree quadrature, when the D4.23 and D4.28 tests run, then each meets its bound in f64 and f32.
3. Given each route P test of tests/sverif.rs, when its k is compared with the fixture k of the same function, then the test k is not larger, and a test checks this mapping.

KEY_TAIL: SVERIF-FIX-R3-4-BINDING-FRESH-REPLAY-DOC-AUDIT
TITLE: Replay fresh points through every binding and audit the binding documents
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D5.16, D6.7). No ignored test belongs to this row. Limits: tests only. Only the cgo binding replays fresh rows, and only for the 35 release functions with 6 rows each; the C, wasm, pure-Go and Python bindings replay no fresh points. No test audits the ABI, error and function inventory of the binding documents.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, tests/sverif.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the fresh points table, when the C, wasm, pure-Go, cgo and Python replay tests run, then results match the Rust crate for 20 fresh points and 5 bad inputs per function.
2. Given each bad input, when it goes through each binding, then the error kind and the argument name match the Rust crate.
3. Given the binding documents, when a test reads them, then every function, status kind and ABI rule they name exists in the binding, and every binding function is named.
