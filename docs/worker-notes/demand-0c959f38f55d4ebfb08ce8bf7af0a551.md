# demand-0c959f38 notes

Fix run: gate reports one failing Rust test (2 passed, 1 failed). Find which test binary, reproduce, fix source or regenerate via tools/oracle generators.
- targeted test binaries (air, fixtures, humid_air, weighted_bands, sverif) pass; running full gate
- 2026-12-07T10:27:48Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-0c959f38f55d4ebfb08ce8bf7af0a551.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- cause: fresh rows of daily_exposure_level/noise_dose use halves layout, C replay intervals() expects nl,nd prefix; fixing in capi/tests/replay.rs
- converted extension rows to C text layout; excluded mode orders from stepping; rerunning replay
- clippy cast_precision_loss fixed with u32 conversion; rerunning gate
- 2026-12-07T10:30:50Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-0c959f38f55d4ebfb08ce8bf7af0a551.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- 2026-12-07T10:31:51Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-0c959f38f55d4ebfb08ce8bf7af0a551.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- 2026-12-07T10:32:52Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-0c959f38f55d4ebfb08ce8bf7af0a551.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- 2026-12-07T10:33:52Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-0c959f38f55d4ebfb08ce8bf7af0a551.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- 2026-12-07T10:34:52Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-0c959f38f55d4ebfb08ce8bf7af0a551.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- done: bash tools/gate.sh ends GATE GREEN; replay 3/3 pass
