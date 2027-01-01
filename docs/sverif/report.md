# SVERIF report: grade B
Checked 2026-12-06 against base `4bf61433a80053f0ed100bbb3b5017fde75d8b72`; rechecked 2026-12-07 against base `7577a7c876213a5eb2aee69130b8a96edce990c6` (recheck 1); rechecked again 2026-12-07 against base `a5334e0086d54922ce8743b4c17c2f16aa24cd63` (recheck 2, see the last section); rechecked 2026-12-07 against base `ae2d5938a15657b6ed258cb1665ba1c57841dec8` (recheck 3, see the last section).
Every checklist statement is classified below. “yes” means the stated evidence supports it;
SKIPPED never means a fresh-oracle check passed. Original 35 functions and 28 extensions exist.
The original independent check changed no implementation, binding, spec, shared helper or canonical fixture.
The later repairs and independent reruns are recorded at the end of this report.
`followups.md` lists only the remaining work and verification limits.

| Statement | Result | Evidence / limitation |
|---|---|---|
| D1.1 | yes | `src/lib.rs:69-101` re-exports all 35 generic functions; module fixture replays pass for both types. |
| D1.2 | yes | `src/lib.rs:69-101` re-exports all 35 generic functions; module fixture replays pass for both types. |
| D1.3 | yes | `src/lib.rs:69-101` re-exports all 35 generic functions; module fixture replays pass for both types. |
| D1.4 | yes | `python3 -I tools/check_specs.py`: 18 specs, 63 functions, 63 implemented, all consistent. Expanded specs name existing modules, not new modules. |
| D1.5 | yes | `python3 -I tools/check_specs.py`: 18 specs, 63 functions, 63 implemented, all consistent. Expanded specs name existing modules, not new modules. |
| D1.6 | yes | Recheck 2: F3 closed. `tests/sverif.rs::f3_plan_exclusions_omit_implemented_extensions` passes: PLAN.md lists none of the 9 implemented extension modules as not in 0.1. |
| D1.7 | yes | `src/error.rs` non-exhaustive enum, Display and core error impl; `d3_slice_domains_and_errors_both_types` exercises both variants and dynamic Error. |
| D1.8 | yes | `src/types.rs` declares the public fields and both non-exhaustive enums; type tests pass. |
| D1.9 | yes | Recheck 4: `d1_9_float_constants_and_seal_both_types` passes; `cargo test --offline --locked -j 2 --doc float::Float` runs the sealing compile-fail example successfully. |
| D1.10 | yes | `src/float.rs` delegates transcendental operations to libm; `float::tests::libm_functions_are_used` and `_more` pass. Arithmetic/comparisons/conversions are intrinsic. |
| D1.11 | yes | `src/` has no Vec, Box or alloc imports; host no_std tests and thumb no_std build pass. Scalar functions naturally take scalar arguments. |
| D1.12 | yes | `rg -n unsafe src/` finds only `src/lib.rs:50` forbid(unsafe_code). |
| D1.13 | yes | `rg -n "panic!|todo!|unimplemented!|unreachable!" src/` finds nothing; public bodies implement their operations. |
| D1.14 | yes | `python3 -I tools/check_specs.py`: 18 specs, 63 functions, 63 implemented, all consistent. Expanded specs name existing modules, not new modules. |
| D1.15 | yes | Both MANIFEST-checked fixture files contain 35 function names; both generic replay suites pass. |
| D1.16 | yes | `Cargo.toml:1-28`: package, dual licence, publish=false, MSRV 1.85, std default, libm only; no dev-dependencies. |
| D1.17 | yes | Both files exist; gate regenerates `docs/validation-report.json` and compares it byte for byte; report covers all original 35 functions. |
| D1.18 | yes | `capi/include/ricemath_acoustics.h` defines the six stateless status kinds 0 through 5; C smoke checks pass. |
| D1.20 | SKIPPED | Recheck 4: isolated Python reports `find_spec("acoustics")` = `None`; the permitted runtime inventory cannot run. F4 package-input limit (B); no upstream code was read. |
| D1.21 | SKIPPED | Recheck 4: same isolated package probe as D1.20 returns `None`; neither standards-module runtime inventory is available. F4 package-input limit (B). |
| D1.22 | SKIPPED | Recheck 4: same isolated package probe as D1.20 returns `None`; no room-module runtime inventory is available. F4 package-input limit (B). |
| D1.23 | yes | Recheck 2: F3 closed. `tests/sverif.rs::f3_plan_exclusions_omit_implemented_extensions` and `f3_root_doc_states_release_reexports_and_extension_paths` pass. |
| D2.1 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.2 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.3 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.4 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.5 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.6 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.7 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.8 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.9 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.10 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.11 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.12 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.13 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.14 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.15 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.16 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.17 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.18 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.19 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.20 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.21 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.22 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.23 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.24 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.25 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.26 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). |
| D2.27 | yes | Recheck 3: `tests/sverif/generated/fresh_points.tsv` (mpmath, `upstream none`) has the D2 counts of fresh route O rows for the 35 release functions; `tests/sverif.rs::f4_fresh_points_route_o_both_types` passes in f64 and f32 with no pinned row (F6 closed: `f6_bands_fresh_route_o_no_pinned_rows` passes). Route X: source limit, the package acoustics is absent (see D1.20). `f4_route_p_k_not_above_fixture_k` checks the k column against the fixture k. |
| D2.28 | yes | Recheck 4: `f4_extension_fresh_points_route_o_both_types` passes for all 28 historical extensions; active coverage excludes withdrawn `decay_time`. The six filter/weighted-band functions now have fresh route O rows in both types; route X remains unavailable. |
| D2.29 | yes | `src/weighting.rs:97-104` doctest and `tests/weighting.rs::route_p_reference_at_1_khz` pass; A(1000) is within 1e-6 dB of 0.000344. |
| D3.1 | yes | `tests/sverif.rs::d3_nonfinite_arguments_and_order_f64` and `_f32`: all floating argument positions of the original 35, including selectors and slice elements. |
| D3.2 | yes | `tests/sverif.rs::d3_nonfinite_arguments_and_order_f64` and `_f32`: all floating argument positions of the original 35, including selectors and slice elements. |
| D3.3 | yes | Recheck 4: `fresh_range_note_domains_both_types` passes zero/negative probes across the 62 active historical functions in both precisions. |
| D3.4 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.5 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.6 | yes | Recheck 3: the fresh table has `db_difference` rows at total = background + 1 ulp (f64 and f32); `f4_fresh_points_route_o_both_types` passes them against mpmath; total <= background is `NoValue` in `tests/db.rs`. |
| D3.7 | yes | `db::tests::large_levels_do_not_overflow` and both db fixture replays. |
| D3.8 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.9 | yes | Both db fixture replays include near-zero means under row-specific bounds. |
| D3.10 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.11 | yes | `tests/bands.rs::input_order_and_unrepresentable_results` and both fixture replays. |
| D3.12 | yes | Recheck 4: `fresh_edge_grid_coverage`, `f4_fresh_points_route_o_both_types` and `f6_bands_fresh_route_o_no_pinned_rows` pass, including b=1..4, x=-2..2 in both precisions. |
| D3.13 | yes | Recheck 3: the fresh table has `band_index` rows at the rounded lower edges of b 1, 3, 12 with 1 ulp on each side; `f6_bands_fresh_route_o_no_pinned_rows` and `d4_10_11_band_index_grid_both_types` pass in f64 and f32. |
| D3.14 | yes | Recheck 1: F2 closed. `tests/sverif.rs::f2_weighting_f32_range_end` and `_c` pass without ignore: f32 A and C at `f32::from_bits(1)` equal the f64 result rounded once. |
| D3.15 | yes | Recheck 4: `fresh_edge_grid_coverage` verifies the A/C pole and 1 Hz/1000 Hz adjacent-representable grids; `f4_fresh_points_route_o_both_types` checks their route O bounds. |
| D3.16 | yes | Both weighting error replays check zero/negative frequency names. |
| D3.17 | yes | Both levels fixture replays include zero and extreme pressure values. |
| D3.18 | yes | `tests/levels.rs::exceedance_extrema_and_monotonicity`, error replays and SVERIF nearest-rank tests. |
| D3.19 | yes | SVERIF permutations and `tests/levels.rs::exceedance_extrema_and_monotonicity` check sorted output. |
| D3.20 | yes | Recheck 1: dod.md:114 now states a positive Sabine time at alpha = 1; `tests/sverif.rs::d3_20_full_absorption_sabine_positive` passes. |
| D3.21 | yes | `tests/room.rs` domain properties and both error replays. |
| D3.22 | yes | Both room fixture replays include alpha=1e-9 with row bounds. |
| D3.23 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.24 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.25 | yes | R4: `tests/sverif.rs::d3_25_decay_short_extreme_impulses_both_types` passes: lengths 1 and 2, samples 1e-30, 1 and 1e30, finite curves starting at 0 dB, f64 and f32. |
| D3.26 | yes | `tests/clarity.rs::zeros_and_invalid_early_time` and both replays. |
| D3.27 | yes | Recheck 4: `fresh_single_sample_centres` passes for both precisions; a nonzero sample at index zero returns zero and silence gives NoValue. |
| D3.28 | yes | `tests/partition.rs::angle_and_poisson_ratio_domains`, replay rows, and hemisphere test. |
| D3.29 | yes | Partition fixture replays contain tiny mass-law parameters, independent O/S values. |
| D3.30 | yes | Recheck 1: F1 closed. `tests/sverif.rs::f1_sound_speed_f32_range_end` passes without ignore: f32::MAX K gives the finite result 3.698007622192687e20 m/s within f32 eps. |
| D3.31 | yes | R4: `tests/sverif.rs::d3_31_f32_overflow_table` passes: power_ratio_from_db, amplitude_ratio_from_db, wavelength, room_constant, mean_free_path and sabine_reverberation_time give NoValue in f32 where f64 is finite above f32::MAX. Functions with a bounded result (dB of a ratio, weightings, band index, clarity, decay) have no such point. |
| D3.32 | yes | `tests/sverif.rs::d3_nonfinite_arguments_and_order_f64` and `_f32`: all floating argument positions of the original 35, including selectors and slice elements. |
| D3.33 | yes | `d3_slice_domains_and_errors_both_types`, nonfinite SVERIF tests and module error replays pass; names and both variants checked. |
| D3.34 | yes | Recheck 4: `fresh_filter_edge_matrix_both_types`, `fresh_range_note_domains_both_types` and `f4_extension_fresh_points_route_o_both_types` pass. Generated-coefficient arithmetic failure is NoValue, including A weighting_filter at f64::MAX. |
| D4.1 | yes | `tests/sverif.rs::d4_ratio_round_trips_both_types`: 100 deterministic levels spanning [-300,300], 4 eps scale; amplitude relation checked. |
| D4.2 | yes | `tests/sverif.rs::d4_ratio_round_trips_both_types`: 100 deterministic levels spanning [-300,300], 4 eps scale; amplitude relation checked. |
| D4.3 | yes | R4: `tests/sverif.rs::d4_3_to_6_db_sum_mean_difference_grid_both_types` passes: 25x25 level grid, bounds and all 6 orders, f64 and f32. |
| D4.4 | yes | R4: `tests/sverif.rs::d4_3_to_6_db_sum_mean_difference_grid_both_types` passes (8 eps scale). |
| D4.5 | yes | R4: `tests/sverif.rs::d4_3_to_6_db_sum_mean_difference_grid_both_types` passes (range and `db_sum - 10 log10 n`, 8 eps scale). |
| D4.6 | yes | R4: `tests/sverif.rs::d4_3_to_6_db_sum_mean_difference_grid_both_types` passes for a >= b (32 eps scale). |
| D4.7 | yes | `tests/air.rs::ideal_gas_scaling` and `air::tests::impedance_is_density_times_speed` pass. |
| D4.8 | yes | R4: `tests/sverif.rs::d4_8_wavelength_product_and_monotone_both_types` passes (4 speeds, 1e-3 to 1e6 Hz). |
| D4.9 | yes | `tests/bands.rs::geometric_mean_and_octave_span`, joined-edge tests for both types pass. |
| D4.10 | yes | R4: `tests/sverif.rs::d4_10_11_band_index_grid_both_types` passes for b = 1 to 24, x = -50..50, f64 and f32. |
| D4.11 | yes | R4: `tests/sverif.rs::d4_10_11_band_index_grid_both_types` passes (4001-point log grid 0.1 Hz to 100 kHz per b). |
| D4.12 | yes | Recheck 3 (fix row R3-3): `d4_12_13_weighting_scan_both_types` passes; the scan maximum is within `k eps scale` of the `prop_weighting_max` route O rows for A and C in f64 and f32. |
| D4.13 | yes | R4: `tests/sverif.rs::d4_12_13_weighting_scan_both_types` passes: A and C rise to the scan maximum and fall after it (4 eps ties); C within 0.05 dB from 900 to 1100 Hz. |
| D4.14 | yes | Recheck 1: dod.md:147 now states -40 dB/decade for A; `tests/sverif.rs::d4_14_a_weighting_high_frequency_slope` passes. |
| D4.15 | yes | R4: `tests/sverif.rs::d4_15_17_30_levels_grid_both_types` passes (6 constant levels, k from 2e-5 to 1e3). |
| D4.16 | yes | `tests/levels.rs::exposure_agrees_with_leq_and_duration` passes at sample rates 1, 8 and 48000. |
| D4.17 | yes | R4: `tests/sverif.rs::d4_15_17_30_levels_grid_both_types` passes (repetition at fs 1, 8, 48000). |
| D4.18 | yes | SVERIF nearest ranks and `tests/levels.rs::exceedance_extrema_and_monotonicity` pass. |
| D4.19 | yes | `tests/room.rs` generic properties check alpha=1e-6 with relative error <=1e-5. |
| D4.20 | yes | Recheck 1: dod.md:153 now qualifies volume proportionality by zero attenuation; `tests/sverif.rs::d4_20_volume_proportionality_needs_zero_attenuation` passes. |
| D4.21 | yes | R4: `tests/sverif.rs::d4_21_mean_absorption_coefficient_grid_both_types` passes (21x21 grid). |
| D4.22 | yes | `tests/decay.rs::curve_starts_at_zero_and_does_not_rise` and fixture endpoints pass for both types. |
| D4.23 | yes | Recheck 3 (fix row R3-3): `d4_23_24_exponential_decay_grid_both_types` passes against the `prop_decay_exponential` route O rows (EDT, T20, T30) in f64 and f32. |
| D4.24 | yes | R4: `tests/sverif.rs::d4_23_24_exponential_decay_grid_both_types` passes: `decay_time_between(0, -10)` equals EDT bit for bit; T > 0. |
| D4.25 | yes | `tests/clarity.rs::clarity_matches_definition_and_rises` passes, with the relation and monotone early-time check. |
| D4.26 | yes | R4: `tests/sverif.rs::d4_26_clarity_delay_and_scale_both_types` passes (delays 0, 1, 7, 50; scales 1e-6 to 1e6). |
| D4.27 | yes | R4: `tests/sverif.rs::d4_27_28_mass_law_grid_both_types` passes: doubling f or m adds 20 log10 2 within 1e-3 dB for a >> 1; m = 1e-9 gives below 1e-6 dB. |
| D4.28 | yes | Recheck 3 (fix row R3-3): `d4_27_28_mass_law_grid_both_types` passes against the `prop_mass_law_field` 90-degree quadrature rows in f64 and f32. |
| D4.29 | yes | R4: `tests/sverif.rs::d4_29_critical_frequency_grid_both_types` passes (1/h, c^2, falls with E). |
| D4.30 | yes | R4: `tests/sverif.rs::d4_15_17_30_levels_grid_both_types` passes: equal-width band sums and SEL of two halves. |
| D4.31 | yes | Recheck 3 (fix row R3-3): `d4_31_determinism_and_f32_against_f64` passes with the fixture k of each function; `f4_route_p_k_not_above_fixture_k` passes. |
| D5.1 | yes | Recheck 1: `grep -o 'rm_acoustics_[a-z0-9_]*' capi/include/ricemath_acoustics.h | sort -u` gives 68 names without `_f32` (functions and type names), each with an `_f32` entry; C symbol checks pass in the gate. |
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
| D5.12 | yes | Recheck 4 reran `TestStatusInjectionSixKinds` and `TestFreshPointsReplay` successfully.  R2-3: `go/cgo/inject_test.go::TestStatusInjectionSixKinds` injects the six status kinds (and kind 6), with and without a position flag, into `statusError`: OK gives nil, INVALID_INPUT gives `*InvalidInputError` with the detail name and reason, NO_VALUE gives `*NoValueError`, NULL_POINTER, PANIC and UNKNOWN_ERROR give a plain error that names the kind and the status and is neither of the two typed errors. |
| D5.13 | yes | Python exports and stub parity tests cover catalog names and both precisions; gate runs Python tests when pytest is present. |
| D5.14 | yes | Recheck 4 reran `python/tests/test_inject.py` successfully.  R2-3: `python/tests/test_inject.py::test_injected_status_raises_mapped_class` injects the six kinds (and kind 6), with position flags 0 and 2, through `_errors.check`; each raises the class of `_errors.KINDS` (UnknownError for 5 and 6) with status, kind, kind_name, name, reason, position and the set detail fields. Observation, not changed (tests only): Python raises UnknownError for a nonzero code of kind OK (for example 768), while cgo returns nil. |
| D5.15 | yes | `python/tests/test_replay.py` compares status, detail and result bits against native fixture results; separate Rust/C fixture tests supply O/X validation. |
| D5.16 | yes | Recheck 4: rebuilt native/wasm adapters; wasm replay checks 8915 rows with equal bits. Fresh coverage requires 20 valid and 5 invalid calls per active historical function/type. C replay and Python replay are recorded in the focused results below; withdrawn decay_time is excluded. |
| D5.17 | yes | No pyo3 or SIMD binding directory on this base; absent/open binding work is not a finding. |
| D6.1 | yes | Recheck 2: F3 closed. `src/lib.rs:18-23` states the 35 root re-exports and the module path of the 28 extensions; `tests/sverif.rs::f3_root_doc_states_release_reexports_and_extension_paths` passes. |
| D6.2 | yes | Gate Rust doctests: 66 passed, covering function examples and shared types/root examples. |
| D6.3 | yes | Recheck 2: F3 closed. Each public function doc names its citation and D45 policy (for example `src/air.rs:67-68`); `tests/sverif.rs::f3_every_public_function_names_citation_and_float_policy` passes for all 63. |
| D6.4 | yes | Spec citations retain read:none and locator:missing; module docs cite named standards without claiming unread pages/clauses. |
| D6.5 | yes | Recheck 2: F3 closed. `tests/sverif.rs::f3_every_public_function_names_citation_and_float_policy` passes for all 63 functions. |
| D6.6 | yes | Recheck 2: F3 closed. `tests/sverif.rs::f3_every_public_function_names_citation_and_float_policy` and `f3_root_doc_states_release_reexports_and_extension_paths` pass. |
| D6.7 | yes | R3-4: `tests/sverif.rs` tests `d6_7_c_document_names_exist_and_name_every_export`, `d6_7_wasm_document_names_exist_and_name_every_export` and `d6_7_go_document_names_exist_and_name_every_function` read docs/c-api.md, docs/wasm.md and docs/go.md. They check that each `rm_acoustics_*` and `RM_ACOUSTICS_*` name is in the header, every C stem (63 numeric, both precisions) is named, the constant, status-kind and detail-bit tables match the header defines, the status code rule holds on the worked example against the Rust crate, every wasm export is named and every named export exists, the 63 wasm function numbers match `FUNCTION_NAMES`, the JavaScript `STATUS` codes match, the 63 Go names exist in pure Go, every exported pure Go function is named, and the 35 cgo functions (with `F32` forms) are named. |
| D6.8 | yes | R4: `tests/sverif.rs::d6_8_no_home_directory_paths` passes: no home-directory path prefix in any non-hidden file of the work tree. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match MANIFEST; oracle code computes references with mpmath/numpy/package calls, without crate calls. |
| D7.2 | yes | Standard-library count: values.tsv 1072 rows/35 names; values_f32.tsv 1063 rows/35 names (excluding comments/header). |
| D7.3 | yes | Recheck 3 (fix row R3-3): `f4_route_p_k_not_above_fixture_k` maps each route P check to its function and asserts test k <= fixture k; it passes. |
| D7.4 | yes | Recheck 4: `cargo test --offline --locked -j 2 --test sverif --test replay_guard` passes 44 verification tests and 11 guards, with zero ignored tests. |
| D7.5 | SKIPPED | Recheck 4: all 11 replay_guard negative controls pass. No literal production-source mutation was made in this verification-only task; F4 mutation limit (B) remains open. |
| D7.6 | SKIPPED | Recheck 4: `docs/mutants/9-float-bands.md` explicitly disclaims a rerun; existing numbered reports describe historical equivalents/timeouts. No current full campaign or survivor claim is supported; F4 mutation limit (B). |
| D7.7 | yes | All 18 spec validation files exist; gate runs their function/module tests. SVERIF names identify D3/D4 and regression findings. |
| D7.8 | yes | Shared `common_helpers_are_used` test runs in each importing test module; no allow(dead_code) in tests/. |
| D7.9 | SKIPPED | Recheck 4: lint-baseline checker passes; F5 is closed by two shell negative controls proving either separate Ruff failure stops execution. A full gate run on this head is reserved for factory validation; GATE GREEN is not claimed here. |

## Findings and reproducible evidence

The descriptions below retain the original failure observations. Current closure
status and rerun evidence are recorded in Recheck 4 at the end; historical
commands and earlier SVERIF lines do not describe this head.

- **F1 — C — CLOSED in recheck 1 (`f1_sound_speed_f32_range_end` passes without ignore) — D3.30/D3.31, D6.3 (D45): dry-air f32 intermediate overflow.** Input `temperature=f32::MAX` is finite and positive. The spec ideal-gas formula, evaluated with libm in f64, gives `3.698007622192687e20` m/s, representable in f32; actual `speed_of_sound_air` returns `NoValue`. `src/air.rs:72` multiplies in T before taking the root. Ignored regression: `tests/sverif.rs::f1_sound_speed_f32_range_end`. This is a mathematical evaluation, not a new mpmath fixture or a physical validity claim at that temperature.
- **F2 — C — CLOSED in recheck 1 (`f2_weighting_f32_range_end` and `f2_weighting_f32_range_end_c` pass without ignore) — D3.14, D6.3 (D45): weighting f32 intermediate overflow.** Input `f32::from_bits(1)` Hz is positive. `a_weighting` evaluated in f64 at the identical input returns `-3.736831391337252e3` dB; f32 returns `NoValue`. The f64 call is evidence of the required compute-in-f64/round-once policy only, not an independent route O. `src/weighting.rs:114-117` divides poles by frequency in T. Ignored regression: `tests/sverif.rs::f2_weighting_f32_range_end` covers A and C; execution stops at the first failing A assertion.
- **F3 — B — CLOSED in recheck 2 (the three `f3_*` tests of `tests/sverif.rs` pass; `src/lib.rs:18-23` and PLAN.md corrected by the fix row); was OPEN in recheck 1 (README and dod.md fixed; PLAN.md exclusions, `src/lib.rs:18-20` root re-export claim and per-function citation/D45 docs remain) — D1.6/D1.23, D3.20, D4.14/D4.20, D5.1, D6.1/D6.3/D6.5/D6.6: documentation and checklist drift.** PLAN exclusions conflict with implemented extension specs; root docs promise all functions are re-exported but `src/lib.rs:83-101` exports only 35 of 63. Per-function docs often omit citations and the D45 calculation policy (`speed_of_sound_air`, `air_density`, `decay_time`, for example). D3.20's Sabine-zero assertion contradicts `spec/room.yaml`; D4.14's A high-frequency slope contradicts `spec/weighting.yaml` (-40 dB/decade); D4.20 needs zero attenuation for volume proportionality. These are documentation findings, not missing implementations.
- **F4 — B — OPEN as verification limits in recheck 4.** Fresh route O, edge-grid, sealing and fresh-binding repairs are checked below. D1.20–D1.22 and fresh route X remain unavailable because the permitted package is absent. D7.5 lacks a literal production-source mutation; D7.6 lacks a current complete campaign. These limits keep grade B. D7.9 awaits factory gate validation. No unavailable result is inferred from passing focused tests.
- **F6 — C — CLOSED in recheck 3 (`f6_bands_fresh_route_o_no_pinned_rows` passes without ignore in f64 and f32; no row is pinned); was OPEN in recheck 2 — D2.8, D2.10, D3.12, D3.13: bands functions miss the fresh route O bound.** `cargo test --offline --test sverif f6 -- --ignored` fails with 11 rows: `exact_centre_frequency` fraction 1, index 121, 201, -129, -139 gives 1.9952623149688665 x 10^n against the mpmath value 1.9952623149688796 x 10^n (k 16) in f64; `band_index` 1 ulp from a rounded band edge returns the neighbour index (1 row in f64, 6 rows in f32, fractions 1, 3 and 12). The test `tests/sverif.rs::f6_bands_fresh_route_o_no_pinned_rows` is ignored until a source row fixes `src/bands.rs`; `fresh_finding` pins these rows in the default run. Not fixed in this row (code finding).
  - Fix row ACOUSTICS-SVERIF-FIX-R3-1 (2026-12-07): `exact_centre_frequency` now evaluates `1000 G^(x/b)` from the exact rational exponent in double length, and `band_index` compares the frequency with the exact lower edges in double length (the rounded `band_edges` only check that the edges have values). `f6_bands_fresh_route_o_no_pinned_rows` is no longer ignored and passes in f64 and f32; `fresh_finding` is removed, so no row is pinned. The formulas of `spec/bands.yaml` and the canonical fixtures are unchanged, and `cargo test --offline --test bands` passes. `tests/bands.rs` now asserts that a rounded edge is in one of the two bands that meet there. Closing F6 is for the next recheck.

- **F5 — B — CLOSED in recheck 1 (`tools/gate.sh:219-220` separate ruff commands under errexit; gate GREEN) — D7.9: Python example lint diagnostics do not stop the gate.** The Python lint stage emits INP001 and PLR2004, then continues to package tests. `tools/gate.sh` puts ruff check before an && format check, so the first failure does not trigger errexit. The first two gate attempts also hit command-shim truncation of find output, creating a bogus Perl filename; every real Perl test passes syntax checking. The system-find rerun exits 0 with GATE GREEN without changing any gate stage; the Python lint enforcement defect remains observable.

## Historical binding replay coverage limits

All 63 function names have counterparts in the C, wasm, pure-Go, cgo and ctypes surfaces on this base; no absent/open binding is graded. Original fixtures exercise 35 functions. Additional `tests/data/` tables and native binding replay cover extensions. `capi/tests/replay.rs` compares against core calls, including extensions; that checks marshaling, while independent Rust oracle replays check numerical accuracy. The C smoke covers null pointers and status helpers; panic/unknown branches have boundary unit checks, not fresh end-to-end panic injection for every function. Go cgo `TestFixtureAgreement` compares pure-Go/C results but does not inject null, panic or unknown statuses. Python replay checks native bits/status/details; its catalog coverage test does not by itself prove independent oracle accuracy or six-kind error injection. No function is claimed missing; D5.12/D5.14/D5.16 remain SKIPPED for missing error/fresh-input evidence.
## Historical commands and observed outcomes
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
## Recheck 1 (2026-12-07)
`cargo test --offline --test sverif`: 15 passed, 0 failed, 0 ignored, including `f1_sound_speed_f32_range_end`, `f2_weighting_f32_range_end`, `f2_weighting_f32_range_end_c`, the three checklist tests and the new `f4_fresh_points_route_o_both_types` ("fresh route O rows checked: f64 120, f32 120").
`python3 -I -c 'import mpmath'` fails; the sverif virtual environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) runs `tools/sverif/fresh_points.py`. The package acoustics is absent there too, so the generator now writes `upstream none` and x = "-" instead of stopping. The first run gave f32 rows whose O underflows below the smallest normal f32 (for example power_ratio_from_db at -3041.1 dB); those are not fresh O points and the generator now drops them. The table has 420 rows: 6 per function and type for the original 35 functions; no extension rows.
Open: F3 (B) and F4 (B). Closed: F1, F2, F5. The grade is the lowest open grade, B.
SVERIF: B 2026-12-07 7577a7c876213a5eb2aee69130b8a96edce990c6

## F4 fresh replay, fix round 2 (2026-12-07)

- `tools/sverif/fresh_points.py` now draws the D2 counts for the 35 release functions (20 per function; 10 for D2.6, D2.7, D2.8, D2.9, D2.15, D2.20 to D2.23, D2.26; 50 for `band_index`) and adds switch points with 1 ulp on each side: ratio 1 (`db_from_*`), level 0 (`*_from_db`), total = background (`db_difference`), 1000 Hz (`a_weighting`, `c_weighting`) and the rounded lower band edges of b 1, 3, 12 and x -3, 0, 4 (`band_index`). `tests/sverif/generated/fresh_points.tsv` has 641 rows per type. The package acoustics is absent on this machine, so route X is `-` in every row.
- `tests/sverif.rs::f4_fresh_points_route_o_both_types` now replays all 35 release functions, including the band, level-set, room-list, impulse-response and signal functions, in f64 and f32 (under 1 s).
- Findings for the source rows (not fixed here, tests only): `exact_centre_frequency` with fraction 1 and |index| above 120 misses the bound (about 300 ulp, k 16) in f64; `band_index` at 1 ulp from a rounded band edge returns the neighbour index (1 row in f64, 6 rows in f32). The test pins these by rule (`fresh_finding`) with a cap of 16 rows per type, so a new miss fails the test.
- Fix R3-2: `tools/sverif/fresh_points.py` draws fresh route O rows for 22 of the 28 extensions with their spec formulas in mpmath (EXTENSIONS); `tests/sverif.rs` replays them in f64 and f32.
- Still open: fresh points for band_filter, weighting_filter, sos_response_db, sos_filter, weighted_band_levels and weighted_total_level (D2.28); D2.1 to D2.28 stay SKIPPED until that is done and route X has the package acoustics.

R2-3 update (tests only, 2026-12-07): new tests `go/cgo/inject_test.go` (TestStatusInjectionSixKinds, TestFreshPointsReplay) and `python/tests/test_inject.py` (six-kind injection, scalar fresh replay). D5.12 and D5.14 are yes. D5.16 stays SKIPPED (partial, see its row). D6.7 is unchanged: it asks for a document audit, which this row did not do. F4 stays open. After the merge with the fix round 2 table, TestFreshPointsReplay uses the table bound k * eps * scale (not |y|, which is near 0 at the new switch points) and pins the `band_index` band-edge finding above (at most 16 rows per type).

## Recheck 2 (2026-12-07)
Base `a5334e0086d54922ce8743b4c17c2f16aa24cd63`, after the fix rows R2-1 to R2-4. Before this row no test of `tests/sverif.rs` was ignored, so no `#[ignore]` was removed.
`cargo test --offline --test sverif`: 33 passed, 0 failed, 1 ignored (`f6_bands_fresh_route_o_no_pinned_rows`, finding F6), in under 1 s. This includes the three `f3_*` tests, `f4_fresh_points_route_o_both_types` and the R4 property tests.
`cargo test --offline --test sverif f6 -- --ignored`: exits 101, 11 rows miss the bound (4 `exact_centre_frequency` rows in f64, 7 `band_index` rows: 1 in f64, 6 in f32). R2-2 recorded these misses and pinned them by `fresh_finding`; this recheck grades them as F6.
`python3 -I -c 'import mpmath'` fails; the sverif virtual environment has mpmath, numpy and scipy. The generator header of `tests/sverif/generated/fresh_points.tsv` says `upstream none`: the package acoustics is still absent, so D1.20 to D1.22 and route X stay SKIPPED (source limit). The other SKIPPED rows keep their stated tool or source limits (no trybuild or cargo-mutants run allowed, no `src/` edit allowed, no fresh rows for the 28 extensions).
Closed: F1, F2, F3, F5. Open: F4 (B) and F6 (C). The grade is the lowest open grade, C.
SVERIF: C 2026-12-07 a5334e0086d54922ce8743b4c17c2f16aa24cd63

## F4 fix round 3, row R3-3: D4 property bounds against route O (2026-12-07)
Tests only. Statements D4.12, D4.23, D4.28, D4.31 and D7.3; no ignored test belongs to this row.
- `tools/sverif/fresh_points.py` now also writes `prop_*` rows (21 per type) to `tests/sverif/generated/fresh_points.tsv`, with mpmath at 60 digits: `prop_weighting_max` (A, C, Z: the argmax of the route O weighting, rounded to the type, and the oracle value there), `prop_decay_exponential` (the oracle decay time of the rounded responses `h_i = 10^(-3 i / (T fs))` of `decay_grid`, 3000, 64000 and 24000 samples, EDT, T20, T30) and `prop_mass_law_field` (the field-incidence quadrature at the largest angle of the type not above pi/2, 9 (m, f) pairs). The k column is the largest fixture k of `frequency_weighting`, `decay_time` and `mass_law_diffuse`. The 641 release rows per type did not change. `fresh_replay` skips the `prop_*` rows.
- D4.12: `weighting_scan` adds the oracle argmax to the scan; the scan maximum is within `k eps scale` of the oracle maximum for A and C in f64 and f32.
- D4.23: `decay_grid` checks EDT, T20 and T30 against the route O rows (`k eps |o|`), and T within the oracle sampling error `|o - T|` plus that bound. The own constant `1e-3 min 1e7 eps` is removed.
- D4.28: `partition_grid` checks `mass_law_diffuse` at 90 degrees against the quadrature in f64 and f32.
- D4.31 and D7.3: every labelled route P check of `tests/sverif.rs` uses k 16 at most (the fixture k of its function); relations between several results use `close_sum`, whose scale is the sum of the result magnitudes. D4.31 takes the fixture k of each function of `result_table`. The new test `f4_route_p_k_not_above_fixture_k` parses the checks of the file, maps each label to its function (`P_TEST_FUNCTIONS`) and asserts test k <= fixture k; it also checks the k column of the `prop_*` rows. A check with k 17 makes it fail.
- `cargo test --offline --test sverif`: 34 passed, 0 failed, 1 ignored (F6), in about 1 s.
F4 stays open for the other SKIPPED rows (no fresh rows for the 28 extensions, no route X).

## F4 binding replay and document audit, fix round 3 (2026-12-07)

Row R3-4 (tests only). `capi/tests/replay.rs::replay_fresh_points_through_c` replays every row of `tests/sverif/generated/fresh_points.tsv` with its 1 ulp neighbours in the row type (the band index moves by 1 for `exact_centre_frequency` and `band_edges`) and 5 bad inputs per function (NaN in a real argument, an empty impulse for `schroeder_decay`, fraction 0 or extreme index for the integer-only band functions) through the exported C functions, f64 and f32. Results have the bits of the Rust crate; each error has the kind and the parameter position of the Rust error name, and the detail record. It covers 3764 distinct points over the 35 release functions and two types (at least 20 points and 5 bad inputs each) in about 1 s.
The cgo and pure-Go replay (`go/cgo/inject_test.go::TestFreshPointsReplay`) already meets 20 points and 5 bad inputs per function.
D6.7 is yes (see its row).
Still open for D5.16: the wasm fresh replay (`wasm/tests/`) and the Python fresh replay of the 18 array functions (`python/tests/`). F4 stays open.

## Recheck 3 (2026-12-07)
Base `ae2d5938a15657b6ed258cb1665ba1c57841dec8`, after the fix rows R3-1 to R3-4. Before this row no test of `tests/sverif.rs` was ignored (R3-1 removed the ignore of `f6_bands_fresh_route_o_no_pinned_rows`), so no `#[ignore]` was removed.
`cargo test --offline --test sverif`: 40 passed, 0 failed, 0 ignored. This includes `f6_bands_fresh_route_o_no_pinned_rows`, `f4_fresh_points_route_o_both_types`, `f4_extension_fresh_points_route_o_both_types`, `f4_extension_switch_points_with_ulp_neighbours` and `f4_route_p_k_not_above_fixture_k`.
`python3 -I -c 'import mpmath'` now succeeds (the table header names mpmath 1.3.0); `python3 -I -c 'import acoustics'` fails with ModuleNotFoundError, so route X and D1.20 to D1.22 stay SKIPPED (source limit). The fresh table has rows for 57 of the 63 functions (35 release, 22 extensions); `band_filter`, `weighting_filter`, `sos_response_db`, `sos_filter`, `weighted_band_levels` and `weighted_total_level` have none.
Now yes: D2.1 to D2.27, D3.6, D3.13, D4.12, D4.23, D4.28, D4.31, D7.3. Still SKIPPED: D1.9, D7.5, D7.6 (tool limits: no trybuild, no `src/` change, no cargo-mutants run); D1.20 to D1.22 (package acoustics absent); D2.28, D3.34 (6 functions without fresh rows); D3.3, D3.12, D3.15, D3.27 (no range-note table, no b 1 to 4 grid at x -2 to 2, no rows at the weighting branch x = 1 +/- 1 ulp, no one-sample impulse rows); D5.16 (no wasm and Python fresh replay).
Closed: F1, F2, F3, F5, F6. Open: F4 (B). The grade is the lowest open grade, B.
SVERIF: B 2026-12-07 ae2d5938a15657b6ed258cb1665ba1c57841dec8

## Repairs after the retained review

The repair evidence in `docs/sverif/followups.md` supersedes the historical missing-row,
missing-grid and missing-binding statements above. Fresh references now cover the six
filter/weighted-band functions, and native-to-wasm/Python replay checks fresh results
and invalid inputs. D1.9 no longer requires an unavailable test dependency.
The missing upstream package and unexecuted fresh mutation campaign remain explicit
limits. This repair records proof and limits only; the next independent check assesses them.

The retained XLL post-check failure is repaired in the replay adapter. Its
`sos_capacity_contract` regression failed before repair; the repaired Windows
harness reports 4462 replayed rows, zero differences and zero failures across
118 registrations. See followups.md for the capacity cases, commands and
pre-repair evidence. The core verification and replay guards also pass (44 and
11 tests). This focused check does not assert a complete gate result.

## Recheck 4 (2027-01-01): independent check after the last repairs

Task base: `5e9113e4faa1ac9730ec9697119b9fec00b1fa92`.
The checked checkout includes the launcher-merged repair head
`ef35559e23ac66e218ad6ee81f3cdfdbd148aec4`. Earlier sections retain historical
observations; this section and the statement table give the current status.
No implementation, binding, canonical fixture or tolerance was changed here.

### Findings checked again

- **F1 (C), CLOSED:** `f1_sound_speed_f32_range_end` passes without ignore.
- **F2 (C), CLOSED:** `f2_weighting_f32_range_end` and
  `f2_weighting_f32_range_end_c` pass without ignore.
- **F3 (B), CLOSED:** all three `f3_*` regressions pass, as do the C, wasm and
  Go documentation inventory tests and `docs_spec_coverage_consistent`.
- **F5 (B), CLOSED:** the actual Python-example Ruff check and format check
  pass. The gate has `set -euo pipefail` and separate Ruff commands at lines
  612–613. Two isolated shell negative controls using those exact command lines
  make first the check and then the format command return 7; both shells exit 7
  without reaching the continuation sentinel. This proves the repaired stop
  behavior without invoking the gate.
- **F6 (C), CLOSED:** `f6_bands_fresh_route_o_no_pinned_rows` passes in both
  precisions; no pinned rows or ignored regression is needed.
- **F4 (B), OPEN only for the limits listed in followups.md:** the 44-test
  verification suite and fresh binding replays below establish the repaired
  route O, domain-grid and marshaling checks. Package inventory/route X and
  literal/current mutation evidence remain unverified. The lowest open grade is B.

### Reproducible focused commands and observations

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test replay_guard`:
  44 verification tests and 11 replay guards pass, zero ignored; suite times
  28.96 s and 0.26 s. This includes every closed F1/F2/F3/F6 regression and the
  six-filter oracle replay, domain matrix, band grid and single-sample checks.
- `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-acoustics-capi --test replay`:
  3 tests pass, including `replay_fresh_points_through_c` (2.27 s for the suite).
- `nice -n 10 cargo test --offline --locked -j 2 --doc float::Float`:
  the sealing compile-fail doctest passes; D1.9 is closed without a new dependency.
- `python3 -I tools/check_fixtures.py`: 5 files match the canonical MANIFEST.
  `python3 -I tools/check_specs.py`: 21 specs, 85 functions, 129 implemented,
  all consistent. These are the current expanded inventory counts, not the
  historical 18-spec/63-function counts. Fresh verification still targets the
  historical surface with its 62 active functions.
- `python3 -I tools/lint/check_lints.py`: lint standard v1 passes, 2 existing
  baseline exceptions; this task adds no exception.
- `python3 -I -c 'import mpmath; print(mpmath.__version__)'`: 1.3.0.
  `python3 -I -c 'import importlib.util; print(importlib.util.find_spec("acoustics"))'`:
  `None`. D1.20–D1.22 and route X remain SKIPPED; no prohibited upstream source
  or paid standard was consulted.
- Read `docs/mutants/9-float-bands.md`: the last paragraph says cargo-mutants
  was not rerun after that historical work. Historical equivalent/timeout lists
  cannot close D7.6 for this head. D7.5 has passing negative controls but no literal
  production-source mutation in this task; both remain explicit limits.

- Oracle reproducibility: run `tools/sverif/fresh_points.py` under isolated Python
  via `runpy.run_path`, intercepting only its final `Path.write_text` in memory.
  All 3052 data rows and the column header match the retained table exactly;
  only the date metadata is excluded. No generated file was modified. The known
  candidate-cast overflow warning occurs while discarding unsuitable points.
  A count by function/type confirms 62 active historical functions per type,
  each with at least 20 rows, including 20 for each formerly missing filter function.
- Rebuilt native adapter results with `cargo run --offline --locked -j 2 --quiet
  -p ricemath-acoustics-wasm --example fixture_results`; rebuilt the wasm32
  release module and ran `node wasm/tests/replay.mjs target/wasm/acoustics.wasm
  target/wasm/fixture_results.tsv`: 8915 rows have equal bits.
- From `go/`, `go test -tags ricemath_capi ./cgo -run
  'TestFreshPointsReplay|TestStatusInjectionSixKinds' -count=1`: passes (2.227 s),
  linked to the freshly rebuilt C library.
- `python3 -I tools/check_user_text.py` and
  `python3 -I tools/check_plain_words.py`: pass (85 function pages).

- Rebuilt the C shared library and pyo3 release module, then ran
  `python3 -m pytest -q python/tests/test_replay.py python/tests/test_inject.py`
  with `PYTHONPATH=python` and the gate's `RICEMATH_ACOUSTICS_LIB`,
  `RICEMATH_ACOUSTICS_PYO3` and `RICEMATH_ACOUSTICS_RESULTS` pointing to
  `target/release/libricemath_acoustics_capi.so`,
  `target/pyo3/release/lib_native_pyo3.so` and
  `target/wasm/fixture_results.tsv`: 45 passed in 7.21 s. This includes ctypes
  and pyo3 fresh coverage, array/scalar bits and six-kind error injection.

- Retained XLL repair: rebuilt the Windows C static library and cross-compiled
  the XLL and harness with the gate's warning/error flags and discovered native
  linker libraries. `wine target/xll/harness.exe target/xll/ricemath_acoustics.xll
  target/xll/fixture_results.tsv` with the gate's Wine environment exits 0:
  4462 replayed rows, 4453 documented skips (f32/unregistered/integer >2^53),
  zero differences; 118 registrations and zero failures. This reruns
  `sos_capacity_contract` rather than relying on the repair label. Wine emitted
  a display-socket length warning; the numeric harness completed successfully.
- `tests/sverif.rs::recheck_report_grade_matches_open_findings` checks the latest
  finding statuses, heading and final stamp, including a deliberately wrong-grade
  negative control. The task base lacks the required final stamp.
- Final report consistency check: all 150 checklist ids occur exactly once in
  the statement table; five historical findings are closed, F4 is open at B,
  and the heading and final stamp both match the lowest open grade.

- Final focused rerun after adding the report regression:
  `cargo test --offline --locked -j 2 --test sverif --test replay_guard`:
  45 verification tests pass (23.17 s), 11 replay guards pass (0.31 s),
  zero ignored. The four `d6_*` documentation regressions also pass separately.
  `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` and
  `cargo fmt --all --check` pass.
- Retained generator lint fixes checked again:
  `pyright tools/sverif/filter_points.py tools/sverif/fresh_points.py` reports
  zero errors/warnings; `refurb` on the same files exits 0, and
  `ruff check --config tools/lint/ruff-baseline.toml` on them passes.

The session forbids a whole-gate run. Factory merge validation must still run
`tools/gate.sh`, require exit 0, and check its final line is `GATE GREEN`.
This pending validation does not turn a focused check into a full-gate success.

SVERIF: B 2027-01-01 5e9113e4faa1ac9730ec9697119b9fec00b1fa92
