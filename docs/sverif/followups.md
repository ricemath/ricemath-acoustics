KEY_TAIL: SVERIF-FIX-R2-1-ROOT-PLAN-CITATION-DOCS
TITLE: Correct the root re-export claim, PLAN exclusions and per-function policy docs
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (statements D1.6, D1.23, D6.1, D6.3, D6.5, D6.6). No ignored test belongs to this row. `src/lib.rs:18-20` says every public function is re-exported at the root, but the root re-exports 35 of 63. `PLAN.md` still lists band filters, time weighting and humidity as not in 0.1 while extension specs implement them. Per-function docs such as `speed_of_sound_air` name no citation provenance and no D45 calculation policy. Write no citation locator that was not read; implementation expressions and fixtures stay unchanged.
Files it may change: PLAN.md, src/*.rs (doc comments only), tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given src/lib.rs, when the crate doc is read, then it states that the root re-exports the 35 release functions and that the 28 extensions are reached by module path; a test in tests/sverif.rs checks the text.
2. Given PLAN.md, when its exclusion list is read, then no implemented extension function is listed as not in the crate; a test in tests/sverif.rs checks each extension module name.
3. Given each of the 63 public functions, when its rustdoc is read, then it names its citation provenance and its float evaluation policy; a test in tests/sverif.rs checks every function.

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-REPLAY-ALL-FUNCTIONS
TITLE: Extend fresh route O replay to all 63 functions and the requested counts
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D2.1 to D2.28, D3.3, D3.6, D3.12, D3.13, D3.15, D3.27, D3.34). No ignored test belongs to this row. Limits: tests only. `tools/sverif/fresh_points.py` gives 6 route O points per type for the original 35 functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` replays 20 of them. Add the 28 extensions, the requested sampling counts, range ends, poles +/- 1 ulp and regime switches to the generator, and replay the band, impulse-response and signal functions. Use installed oracle packages only; read no upstream source. Where the package acoustics is absent, route X stays "-" and the report says so.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the sverif oracle environment, when tools/sverif/fresh_points.py runs, then tests/sverif/generated/fresh_points.tsv has rows for all 63 functions in both types with the counts of docs/sverif/dod.md D2.
2. Given the generated table, when `cargo test --offline --test sverif` runs, then every row of every function meets the route O bound in f64 and f32 and each test finishes in under 5 seconds.
3. Given a function with a pole or a regime switch, when its fresh rows are read, then the table has points at the switch and 1 ulp on each side.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-ERROR-INJECTION
TITLE: Inject every status kind and fresh inputs through the bindings
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D5.12, D5.14, D5.16, D6.7). No ignored test belongs to this row. Limits: tests only. Go cgo tests do not inject NULL_POINTER, PANIC or UNKNOWN_ERROR statuses; Python has no complete six-status injection test; no binding replays 20 fresh points and 5 fresh bad inputs per function.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the cgo binding, when each of the six status kinds is injected, then the Go error kind matches the status.
2. Given the Python binding, when each of the six status kinds is injected, then the raised exception matches the mapping of `_errors.py`.
3. Given each binding and the fresh points table, when its replay runs, then results, error kinds and argument names match the Rust crate for every function.

KEY_TAIL: SVERIF-FIX-R2-4-PROPERTY-MATRICES
TITLE: Add the skipped D4 property sweeps and the tolerance audit
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 (statements D1.9, D3.25, D3.31, D4.3 to D4.6, D4.8, D4.10 to D4.13, D4.15, D4.17, D4.21, D4.23, D4.24, D4.26 to D4.31, D6.8, D7.3, D7.5, D7.6). No ignored test belongs to this row. Limits: tests only. Add the property grids of docs/sverif/dod.md D4 for both types, the f32 overflow table of D3.31, and a sealed-trait compile-fail check of D1.9 where the toolchain allows it; state each remaining tool limit as SKIPPED with its reason.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the decibel, band and weighting grids of D4.3 to D4.13, when `cargo test --offline --test sverif` runs, then each property holds in f64 and f32.
2. Given the levels, room, decay, clarity and partition properties of D4.15 to D4.31, when the same tests run, then each property holds in both types and each test finishes in under 5 seconds.
3. Given docs/sverif/report.md, when it is read, then each statement of this row is yes with a test name or SKIPPED with a named tool or source limit.
