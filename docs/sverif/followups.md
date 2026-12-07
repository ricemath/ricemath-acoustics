KEY_TAIL: SVERIF-FIX-1-AIR-ROUNDING
TITLE: Preserve representable dry-air f32 results with the D45 calculation policy
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1. Enable tests/sverif.rs::f1_sound_speed_f32_range_end. Audit published-coefficient dry-air formulas for f64 evaluation and a single final rounding, preserving validation order. May change src/air.rs, tests/air.rs, tests/sverif.rs and spec/air.yaml. Do not change canonical fixtures, shared helpers, dependencies or unrelated functions.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given f32::MAX kelvin, when speed_of_sound_air runs, then the finite ideal-gas result satisfies the bound in tests/sverif.rs::f1_sound_speed_f32_range_end with its ignore removed.
2. Given ordinary dry-air inputs and invalid arguments, when tests/air.rs and existing nonfinite SVERIF tests run for both types, then fixture bounds and first-invalid-argument behavior pass.

KEY_TAIL: SVERIF-FIX-2-WEIGHTING-ROUNDING
TITLE: Apply D45 to A and C weighting evaluation
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2. Enable tests/sverif.rs::f2_weighting_f32_range_end; test A and C independently so neither assertion hides the other. May change src/weighting.rs, tests/weighting.rs, tests/sverif.rs and spec/weighting.yaml. Preserve rounded normalization constants, validation order and canonical fixtures.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the smallest positive f32 frequency, when A and C are evaluated, then both return finite results matching the single-rounding policy in tests/sverif.rs::f2_weighting_f32_range_end with its ignore removed.
2. Given zero, negative and nonfinite frequencies and ordinary fixtures, when tests/weighting.rs runs, then error names, normalization and both float replay bounds pass.

KEY_TAIL: SVERIF-FIX-3-DOC-CONSISTENCY
TITLE: Reconcile the implemented API and calculation policy in documentation
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3. No ignored numerical test is enabled by this documentation row. May change PLAN.md, README.md, src/ module and item documentation, docs/sverif/dod.md, tests/sverif.rs and tests/doc_examples.rs; implementation expressions and fixtures must stay unchanged. Clarify the 35 release functions versus 28 extensions, root re-export limits, citation provenance and per-function D45 policy without inventing unread locators. Correct the three mathematical checklist claims identified in F3.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 63 spec functions, when documentation coverage is checked in tests/sverif.rs, then each has a consistent module/root path and documented units, range, citation provenance and float evaluation policy.
2. Given the room and weighting formulas, when corrected checklist assertions run in tests/sverif.rs, then full-absorption Sabine time is positive, A has -40 dB/decade high-frequency slope and volume proportionality is qualified by zero attenuation.

KEY_TAIL: SVERIF-FIX-4-VERIFICATION-GAPS
TITLE: Complete independent fresh-point and boundary verification
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4. No ignored C-grade regression belongs to this tests-only row. Limits: tests only. May change tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, binding test files under capi/tests/, wasm/tests/, go/ and python/tests/, and docs/sverif/report.md. Use installed approved oracle packages as value sources, never upstream source code. Extend the supplemental generator to all 63 functions and requested counts, ends and regime switches; add both-precision replay with shared route bounds, binding error injection and the explicitly SKIPPED property matrices. If writing exceeds 40 minutes, stop at the independent Rust replay boundary and request a dependent continuation with remaining binding/mutation details; do not silently claim those checks passed. No source implementation, canonical fixtures, dependencies or shared helpers may change.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given approved oracle dependencies, when the generator runs, then tests/sverif.rs verifies the dated/versioned header, coverage of all functions, requested sampling counts and no rounded-input collision with canonical fixtures.
2. Given generated independent O/X values, when tests/sverif.rs runs for f32 and f64, then each value meets the shared route bound and each new test finishes in under 5 seconds.
3. Given each present binding and fresh invalid inputs, when its existing replay suite runs, then function coverage, error kind and argument names match the core, with explicit null/panic/unknown injections where supported; unavailable checks remain SKIPPED.
4. Given the F4 statement list, when the report is regenerated, then each former SKIPPED property, tolerance, inventory and tool check has new reproducible evidence or an explicit remaining source/tool limitation.

KEY_TAIL: SVERIF-FIX-5-GATE-LINT
TITLE: Make Python example lint failures stop the gate
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F5. No ignored numerical test is enabled. May change tools/gate.sh, .github/workflows/gate-prerequisites.mjs and python/examples/; preserve every mandatory gate stage and lint setting. Correct the example INP001/PLR2004 diagnostics and make either Python lint command fail the gate independently. The find-output truncation is an external command-shim issue, not a Perl source defect.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given failing Python ruff check or format, when the Python gate stage runs, then either failure stops the gate; prove in .github/workflows/gate-prerequisites.mjs.
2. Given the Python example, when configured ruff checks run, then INP001 and PLR2004 no longer occur; prove by tools/gate.sh.
