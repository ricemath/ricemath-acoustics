# SVERIF report: grade C
Checked 2026-12-06 against base `4bf61433a80053f0ed100bbb3b5017fde75d8b72`.
Every checklist statement is classified below. “yes” means the stated evidence supports it;
SKIPPED never means a fresh-oracle check passed. Original 35 functions and 28 extensions exist.
No implementation, binding, spec, shared helper or canonical fixture was changed.

| Statement | Result | Evidence / limitation |
|---|---|---|
| D1.1 | yes | `src/lib.rs:69-101` re-exports all 35 generic functions; module fixture replays pass for both types. |
| D1.2 | yes | `src/lib.rs:69-101` re-exports all 35 generic functions; module fixture replays pass for both types. |
| D1.3 | yes | `src/lib.rs:69-101` re-exports all 35 generic functions; module fixture replays pass for both types. |
| D1.4 | yes | `python3 -I tools/check_specs.py`: 18 specs, 63 functions, 63 implemented, all consistent. Expanded specs name existing modules, not new modules. |
| D1.5 | yes | `python3 -I tools/check_specs.py`: 18 specs, 63 functions, 63 implemented, all consistent. Expanded specs name existing modules, not new modules. |
| D1.6 | no | F3: `PLAN.md:33-62` excludes implemented humid air, time weighting and filters; see spec module mappings and public definitions. |
| D1.7 | yes | `src/error.rs` non-exhaustive enum, Display and core error impl; `d3_slice_domains_and_errors_both_types` exercises both variants and dynamic Error. |
| D1.8 | yes | `src/types.rs` declares the public fields and both non-exhaustive enums; type tests pass. |
| D1.9 | SKIPPED | F4: sealed trait and 14 constants read in `src/float.rs`; no fresh downstream compile-fail experiment. |
| D1.10 | yes | `src/float.rs` delegates transcendental operations to libm; `float::tests::libm_functions_are_used` and `_more` pass. Arithmetic/comparisons/conversions are intrinsic. |
| D1.11 | yes | `src/` has no Vec, Box or alloc imports; host no_std tests and thumb no_std build pass. Scalar functions naturally take scalar arguments. |
| D1.12 | yes | `rg -n unsafe src/` finds only `src/lib.rs:50` forbid(unsafe_code). |
| D1.13 | yes | `rg -n "panic!|todo!|unimplemented!|unreachable!" src/` finds nothing; public bodies implement their operations. |
| D1.14 | yes | `python3 -I tools/check_specs.py`: 18 specs, 63 functions, 63 implemented, all consistent. Expanded specs name existing modules, not new modules. |
| D1.15 | yes | Both MANIFEST-checked fixture files contain 35 function names; both generic replay suites pass. |
| D1.16 | yes | `Cargo.toml:1-28`: package, dual licence, publish=false, MSRV 1.85, std default, libm only; no dev-dependencies. |
| D1.17 | yes | Both files exist; gate regenerates `docs/validation-report.json` and compares it byte for byte; report covers all original 35 functions. |
| D1.18 | yes | `capi/include/ricemath_acoustics.h` defines the six stateless status kinds 0 through 5; C smoke checks pass. |
| D1.20 | SKIPPED | F4: acoustics package unavailable; upstream dir() inventory not executed. No upstream source was read. |
| D1.21 | SKIPPED | F4: acoustics package unavailable; upstream dir() inventory not executed. No upstream source was read. |
| D1.22 | SKIPPED | F4: acoustics package unavailable; upstream dir() inventory not executed. No upstream source was read. |
| D1.23 | no | F3: `PLAN.md:33-62` excludes implemented humid air, time weighting and filters; see spec module mappings and public definitions. |
| D2.1 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.2 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.3 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.4 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.5 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.6 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.7 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.8 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.9 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.10 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.11 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.12 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.13 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.14 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.15 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.16 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.17 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.18 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.19 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.20 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.21 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.22 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.23 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.24 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.25 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.26 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.27 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.28 | SKIPPED | F4: no mpmath/numpy/scipy/acoustics environment; no fresh oracle TSV or fresh replay. Existing module O/X fixture replays pass, but do not satisfy fresh-input counts. |
| D2.29 | yes | `src/weighting.rs:97-104` doctest and `tests/weighting.rs::route_p_reference_at_1_khz` pass; A(1000) is within 1e-6 dB of 0.000344. |
| D3.1 | yes | `tests/sverif.rs::d3_nonfinite_arguments_and_order_f64` and `_f32`: all floating argument positions of the original 35, including selectors and slice elements. |
| D3.2 | yes | `tests/sverif.rs::d3_nonfinite_arguments_and_order_f64` and `_f32`: all floating argument positions of the original 35, including selectors and slice elements. |
| D3.3 | SKIPPED | F4: fixture domain rows pass, but no exhaustive independent range_note table for all 63 functions was completed. |
| D3.4 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.5 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.6 | SKIPPED | F4: `tests/db.rs` fixture replay includes tiny gaps; SVERIF checks total <= background. Fresh 1-ulp oracle check unavailable. |
| D3.7 | yes | `db::tests::large_levels_do_not_overflow` and both db fixture replays. |
| D3.8 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.9 | yes | Both db fixture replays include near-zero means under row-specific bounds. |
| D3.10 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.11 | yes | `tests/bands.rs::input_order_and_unrepresentable_results` and both fixture replays. |
| D3.12 | SKIPPED | F4: Both band fixture replays check odd/even formulas; requested complete fresh x grid unavailable. |
| D3.13 | SKIPPED | F4: `tests/bands.rs` joined-edge round trips and `tests/mutants_2_bands_room.rs` edge tests; fresh exhaustive 1-ulp grid unavailable. |
| D3.14 | no | Both weighting fixture replays cover extreme frequencies; subnormal D45 failure is F2. |
| D3.15 | SKIPPED | F4: No fresh oracle evaluation at every pole +/-1 ulp. |
| D3.16 | yes | Both weighting error replays check zero/negative frequency names. |
| D3.17 | yes | Both levels fixture replays include zero and extreme pressure values. |
| D3.18 | yes | `tests/levels.rs::exceedance_extrema_and_monotonicity`, error replays and SVERIF nearest-rank tests. |
| D3.19 | yes | SVERIF permutations and `tests/levels.rs::exceedance_extrema_and_monotonicity` check sorted output. |
| D3.20 | no | F3: statement incorrectly says Sabine at alpha=1 gives time 0. Its formula with A=S>0, m=0 is positive. Eyring/Millington return 0, as domain tests show. |
| D3.21 | yes | `tests/room.rs` domain properties and both error replays. |
| D3.22 | yes | Both room fixture replays include alpha=1e-9 with row bounds. |
| D3.23 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.24 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.25 | SKIPPED | F4: `tests/mutants_1_clarity_decay.rs` extreme amplitudes; exact lengths 1/2 not exhaustively combined with all scales. |
| D3.26 | yes | `tests/clarity.rs::zeros_and_invalid_early_time` and both replays. |
| D3.27 | SKIPPED | F4: `tests/clarity.rs` fixtures include one-sample responses; fresh one-sample oracle unavailable. |
| D3.28 | yes | `tests/partition.rs::angle_and_poisson_ratio_domains`, replay rows, and hemisphere test. |
| D3.29 | yes | Partition fixture replays contain tiny mass-law parameters, independent O/S values. |
| D3.30 | yes | Temperature errors pass; F1 demonstrates a nonfinite intermediate despite a representable mathematical result. |
| D3.31 | SKIPPED | F4: inverse ratio overflow checked, but not every function has a meaningful f32 overflow counterpart (e.g. Z weighting). No exhaustive table. |
| D3.32 | yes | `tests/sverif.rs::d3_nonfinite_arguments_and_order_f64` and `_f32`: all floating argument positions of the original 35, including selectors and slice elements. |
| D3.33 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.34 | SKIPPED | F4: expanded functions exist and their module suites pass; complete new range-end matrix unavailable. |
| D4.1 | yes | `tests/sverif.rs::d4_ratio_round_trips_both_types`: 100 deterministic levels spanning [-300,300], 4 eps scale; amplitude relation checked. |
| D4.2 | yes | `tests/sverif.rs::d4_ratio_round_trips_both_types`: 100 deterministic levels spanning [-300,300], 4 eps scale; amplitude relation checked. |
| D4.3 | SKIPPED | F4: `tests/db.rs::sum_mean_and_difference` checks order, equal means and inversion; the full requested property grid and bound audit are not established. |
| D4.4 | SKIPPED | F4: `tests/db.rs::sum_mean_and_difference` checks order, equal means and inversion; the full requested property grid and bound audit are not established. |
| D4.5 | SKIPPED | F4: `tests/db.rs::sum_mean_and_difference` checks order, equal means and inversion; the full requested property grid and bound audit are not established. |
| D4.6 | SKIPPED | F4: `tests/db.rs::sum_mean_and_difference` checks order, equal means and inversion; the full requested property grid and bound audit are not established. |
| D4.7 | yes | `tests/air.rs::ideal_gas_scaling` and `air::tests::impedance_is_density_times_speed` pass. |
| D4.8 | SKIPPED | F4: wavelength fixture replay passes; no separate new monotonicity/product sweep. |
| D4.9 | yes | `tests/bands.rs::geometric_mean_and_octave_span`, joined-edge tests for both types pass. |
| D4.10 | SKIPPED | F4: band round trips pass on existing inputs; full b=1..24, x=-50..50 and monotonic frequency grid not run. |
| D4.11 | SKIPPED | F4: band round trips pass on existing inputs; full b=1..24, x=-50..50 and monotonic frequency grid not run. |
| D4.12 | SKIPPED | F4: reference tests pass; fresh independent oracle maximum scan and monotonicity proof not run. |
| D4.13 | SKIPPED | F4: reference tests pass; fresh independent oracle maximum scan and monotonicity proof not run. |
| D4.14 | no | F3: spec A formula has high-frequency amplitude response proportional to f^-2, hence -40 dB/decade, not the stated -20. No code failure follows from this checklist error. |
| D4.15 | SKIPPED | F4: constant pressure and repetition tested in `tests/levels.rs`; arbitrary k scaling sweep not completed. |
| D4.16 | yes | `tests/levels.rs::exposure_agrees_with_leq_and_duration` passes at sample rates 1, 8 and 48000. |
| D4.17 | SKIPPED | F4: Leq repetition tested; no separate new SEL doubling test. |
| D4.18 | yes | SVERIF nearest ranks and `tests/levels.rs::exceedance_extrema_and_monotonicity` pass. |
| D4.19 | yes | `tests/room.rs` generic properties check alpha=1e-6 with relative error <=1e-5. |
| D4.20 | no | F3: fixed-A volume proportionality requires zero attenuation; 4*m*V in the denominator prevents it for m>0. Existing tests cover m=0, not the unqualified statement. |
| D4.21 | SKIPPED | F4: room replays/properties pass; complete independent convex-bound sweep not run. |
| D4.22 | yes | `tests/decay.rs::curve_starts_at_zero_and_does_not_rise` and fixture endpoints pass for both types. |
| D4.23 | SKIPPED | F4: existing exponential T20/T30 sampling checks pass; fresh oracle response counts and EDT sweep not run. |
| D4.24 | SKIPPED | F4: decay fixture replays pass; no new explicit EDT/between equality sweep. |
| D4.25 | yes | `tests/clarity.rs::clarity_matches_definition_and_rises` passes, with the relation and monotone early-time check. |
| D4.26 | SKIPPED | F4: scaled impulse invariance tested; no full explicit delay/range property suite. |
| D4.27 | SKIPPED | F4: `tests/partition.rs` doubling mass/frequency, hemisphere and thickness checks pass; requested complete asymptotic/angle/E/c grids and fresh quadrature not run. |
| D4.28 | SKIPPED | F4: `tests/partition.rs` doubling mass/frequency, hemisphere and thickness checks pass; requested complete asymptotic/angle/E/c grids and fresh quadrature not run. |
| D4.29 | SKIPPED | F4: `tests/partition.rs` doubling mass/frequency, hemisphere and thickness checks pass; requested complete asymptotic/angle/E/c grids and fresh quadrature not run. |
| D4.30 | SKIPPED | F4: no new cross-module conservation sweep or per-function determinism/rounding matrix; F1/F2 independently limit D45 compliance. |
| D4.31 | SKIPPED | F4: no new cross-module conservation sweep or per-function determinism/rounding matrix; F1/F2 independently limit D45 compliance. |
| D5.1 | no | F3: all 63 implemented functions have both C precisions and symbol/header checks pass; the checklist count of 68 f64 function names is stale, not a missing API. |
| D5.2 | yes | C header/generated symbol check, `capi/tests/replay.rs` and C smoke pass; mappings, details and original fixtures checked for both types. |
| D5.3 | yes | C header/generated symbol check, `capi/tests/replay.rs` and C smoke pass; mappings, details and original fixtures checked for both types. |
| D5.4 | yes | C header/generated symbol check, `capi/tests/replay.rs` and C smoke pass; mappings, details and original fixtures checked for both types. |
| D5.5 | yes | Wasm exports/JS/types present; gate builds module and runs type checks and native-bit fixture replay (also checks oracle tolerances). |
| D5.6 | yes | Wasm exports/JS/types present; gate builds module and runs type checks and native-bit fixture replay (also checks oracle tolerances). |
| D5.7 | yes | Wasm exports/JS/types present; gate builds module and runs type checks and native-bit fixture replay (also checks oracle tolerances). |
| D5.8 | yes | Go public-name parity test, errors.Is/As tests and both float fixture replays in go/*_test.go; gate runs race tests. |
| D5.9 | yes | Go public-name parity test, errors.Is/As tests and both float fixture replays in go/*_test.go; gate runs race tests. |
| D5.10 | yes | Go public-name parity test, errors.Is/As tests and both float fixture replays in go/*_test.go; gate runs race tests. |
| D5.11 | yes | `go/cgo/acousticscgo.go` has both precisions; `TestFixtureAgreement` compares against pure Go at fixture bounds. |
| D5.12 | SKIPPED | F4: statusError maps INVALID_INPUT/NO_VALUE and other kinds to Go errors, but cgo tests do not inject NULL_POINTER, PANIC or UNKNOWN_ERROR. |
| D5.13 | yes | Python exports and stub parity tests cover catalog names and both precisions; gate runs Python tests when pytest is present. |
| D5.14 | SKIPPED | F4: mappings exist in `_errors.py`; no complete injected six-status test was established in the read replay suites. |
| D5.15 | yes | `python/tests/test_replay.py` compares status, detail and result bits against native fixture results; separate Rust/C fixture tests supply O/X validation. |
| D5.16 | SKIPPED | F4: existing fixture replay is not the required 20 fresh values and five fresh bad inputs per function across every binding. |
| D5.17 | yes | No pyo3 or SIMD binding directory on this base; absent/open binding work is not a finding. |
| D6.1 | no | F3: rustdoc sections pass the structural checker, but many functions lack a per-item citation/f32 policy; README/root overview and PLAN remain focused on 35 functions despite 63 implementations. |
| D6.2 | yes | Gate Rust doctests: 66 passed, covering function examples and shared types/root examples. |
| D6.3 | no | F3: rustdoc sections pass the structural checker, but many functions lack a per-item citation/f32 policy; README/root overview and PLAN remain focused on 35 functions despite 63 implementations. |
| D6.4 | yes | Spec citations retain read:none and locator:missing; module docs cite named standards without claiming unread pages/clauses. |
| D6.5 | no | F3: rustdoc sections pass the structural checker, but many functions lack a per-item citation/f32 policy; README/root overview and PLAN remain focused on 35 functions despite 63 implementations. |
| D6.6 | no | F3: rustdoc sections pass the structural checker, but many functions lack a per-item citation/f32 policy; README/root overview and PLAN remain focused on 35 functions despite 63 implementations. |
| D6.7 | SKIPPED | F4: C/wasm examples pass and Go docs-name test passes; complete prose ABI/error/function inventory across all three documents not independently audited. |
| D6.8 | SKIPPED | F4: new documents/tests use repository-relative paths only; no exhaustive tracked-file identity/path audit completed. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match MANIFEST; oracle code computes references with mpmath/numpy/package calls, without crate calls. |
| D7.2 | yes | Standard-library count: values.tsv 1072 rows/35 names; values_f32.tsv 1063 rows/35 names (excluding comments/header). |
| D7.3 | SKIPPED | F4: fixture replays apply row bounds, but global property tolerances are not necessarily expressed in row units; exhaustive tolerance audit not completed. |
| D7.4 | yes | Only ignored tests in src/tests are F1/F2 SVERIF regressions, both with reason strings. |
| D7.5 | SKIPPED | F4: replay_guard passes and rejects textbook/wrong outputs; no src mutation performed because this row forbids changing src/. |
| D7.6 | SKIPPED | F4: docs/mutants/1-clarity-decay.md and 2-bands-room.md explicitly disclaim complete reruns; some kills are read-only claims and seven equivalents remain. No fresh mutation-score evidence. |
| D7.7 | yes | All 18 spec validation files exist; gate runs their function/module tests. SVERIF names identify D3/D4 and regression findings. |
| D7.8 | yes | Shared `common_helpers_are_used` test runs in each importing test module; no allow(dead_code) in tests/. |
| D7.9 | no | F5: Python example lint reports INP001/PLR2004 but the gate continues; see F5. Lint tables and baseline remain unchanged. |

## Findings and reproducible evidence

- **F1 — C — D3.30/D3.31, D6.3 (D45): dry-air f32 intermediate overflow.** Input `temperature=f32::MAX` is finite and positive. The spec ideal-gas formula, evaluated with libm in f64, gives `3.698007622192687e20` m/s, representable in f32; actual `speed_of_sound_air` returns `NoValue`. `src/air.rs:72` multiplies in T before taking the root. Ignored regression: `tests/sverif.rs::f1_sound_speed_f32_range_end`. This is a mathematical evaluation, not a new mpmath fixture or a physical validity claim at that temperature.
- **F2 — C — D3.14, D6.3 (D45): weighting f32 intermediate overflow.** Input `f32::from_bits(1)` Hz is positive. `a_weighting` evaluated in f64 at the identical input returns `-3.736831391337252e3` dB; f32 returns `NoValue`. The f64 call is evidence of the required compute-in-f64/round-once policy only, not an independent route O. `src/weighting.rs:114-117` divides poles by frequency in T. Ignored regression: `tests/sverif.rs::f2_weighting_f32_range_end` covers A and C; execution stops at the first failing A assertion.
- **F3 — B — D1.6/D1.23, D3.20, D4.14/D4.20, D5.1, D6.1/D6.3/D6.5/D6.6: documentation and checklist drift.** PLAN exclusions conflict with implemented extension specs; root docs promise all functions are re-exported but `src/lib.rs:83-101` exports only 35 of 63. Per-function docs often omit citations and the D45 calculation policy (`speed_of_sound_air`, `air_density`, `decay_time`, for example). D3.20's Sabine-zero assertion contradicts `spec/room.yaml`; D4.14's A high-frequency slope contradicts `spec/weighting.yaml` (-40 dB/decade); D4.20 needs zero attenuation for volume proportionality. These are documentation findings, not missing implementations.
- **F4 — B — every SKIPPED entry in the table: incomplete verification evidence.** No fresh O/X points or generated TSV are available. Default Python and the local venv lack mpmath; an offline local-cache install reports “mpmath was not found in the cache”. No oracle package download was attempted under this session's no-network rule. `python3 tools/sverif/fresh_points.py` exits with `SKIPPED: fresh O/X generation needs mpmath`. The new supplemental generator targets the original 35 functions; it has not run with dependencies and does not yet cover expanded functions, every regime/range end, the larger checklist counts, or fresh Rust/binding replay. Existing fixtures are reused as explicitly limited evidence. Upstream function inventory is unavailable; no upstream code was read. `cargo public-api` is absent, so source public declarations/re-exports and spec checks were used. `cargo llvm-cov --summary-only` cannot run: llvm-tools-preview is missing; its automatic installer fails on read-only toolchain storage. Coverage is not correctness evidence. Mutation reports explicitly disclaim complete reruns; src mutation was forbidden. Remaining property, docs and binding error-injection gaps are identified individually above.

- **F5 — B — D7.9: Python example lint diagnostics do not stop the gate.** The Python lint stage emits INP001 and PLR2004, then continues to package tests. `tools/gate.sh` puts ruff check before an && format check, so the first failure does not trigger errexit. The first two gate attempts also hit command-shim truncation of find output, creating a bogus Perl filename; every real Perl test passes syntax checking. The system-find rerun exits 0 with GATE GREEN without changing any gate stage; the Python lint enforcement defect remains observable.

## Binding replay coverage limits

All 63 function names have counterparts in the C, wasm, pure-Go, cgo and ctypes surfaces on this base; no absent/open binding is graded. Original fixtures exercise 35 functions. Additional `tests/data/` tables and native binding replay cover extensions. `capi/tests/replay.rs` compares against core calls, including extensions; that checks marshaling, while independent Rust oracle replays check numerical accuracy. The C smoke covers null pointers and status helpers; panic/unknown branches have boundary unit checks, not fresh end-to-end panic injection for every function. Go cgo `TestFixtureAgreement` compares pure-Go/C results but does not inject null, panic or unknown statuses. Python replay checks native bits/status/details; its catalog coverage test does not by itself prove independent oracle accuracy or six-kind error injection. No function is claimed missing; D5.12/D5.14/D5.16 remain SKIPPED for missing error/fresh-input evidence.
## Commands and observed outcomes
`nice -n 10 cargo test --offline --locked -j 2 --test sverif`: original six tests pass; F1/F2 are ignored in ordinary runs. `cargo test --offline --test sverif -- --ignored` (also run locked, with -j 2) exits 101:
```text
running 2 tests
f1_sound_speed_f32_range_end ... FAILED
expected finite sound speed 3.698007622192687e20 m/s; got Err(NoValue { reason: "the result is not a finite value of the type" })
f2_weighting_f32_range_end ... FAILED
D45 expects -3.736831391337252e3 dB after one rounding; got Err(NoValue { reason: "the result is not a finite value of the type" })
test result: FAILED. 0 passed; 2 failed; 0 ignored; 6 filtered out; finished in 0.00s
```
The first two gate attempts exited 2 after passing Rust, C, Go and wasm checks (5365 native-bit rows) and Python tests (161 passed). Python example lint also reported pre-existing INP001 and PLR2004 diagnostics; the shell continued. A truncating command shim corrupts find output into a bogus Perl script name. Direct syntax checks of all six real Perl test files pass. The final run used system find with the identical gate and local cache/temp environment: exit 0, last line GATE GREEN; all six Perl files passed 3485 tests. The shell exported a find function delegating to the system executable, avoiding only output truncation by the command shim. No protected gate or binding file was changed.
The minimum finding grade is C. No conclusion about unchecked fresh points is inferred from the green fixture replays.
Post-check revalidation (2026-12-06): `refurb tools/sverif/fresh_points.py`, `vulture tools/sverif/fresh_points.py` and the configured Ruff check pass after tuple iteration and a scoped 60-digit mpmath context replaced the flagged forms. The six active SVERIF tests pass; both ignored F1/F2 tests still fail as above. A standard-library inventory check confirms all 150 checklist ids are classified and all five follow-up keys have the required form. Generator `--help` passes; fresh generation still reports `SKIPPED: fresh O/X generation needs mpmath`.
The post-check gate initially reproduced the documented find-shim truncation failure. With the same system-find delegation described above, the unchanged gate exited 0 and ended with `GATE GREEN`, including all 3485 Perl tests. Pre-existing Python example lint diagnostics remain covered by F5.
F4 update (tests-only row): `tests/sverif.rs` now has `f4_fresh_points_table_shape_or_skipped`. When `tests/sverif/generated/fresh_points.tsv` exists, it checks the dated header, the columns and at least three points per function. When the table is absent, it prints SKIPPED. The oracle packages (mpmath, numpy, scipy, acoustics) are not installed on this machine. The table was not generated and no fresh O/X replay ran, so all D2 SKIPPED rows stay SKIPPED. Remaining: generator run, both-precision replay with shared route bounds, binding error injection and the property matrices.
SVERIF: C 2026-12-06 4bf61433a80053f0ed100bbb3b5017fde75d8b72
