# Worker notes: ACOUSTICS-SVERIF-FIX-R3-1-BANDS-FRESH-BOUND-MISSES

Plan: read AGENTS.md, src/bands.rs, tests/sverif.rs (f6 test, fresh_finding). Make
exact_centre_frequency (fraction 1, |index|>120) and band_index (1 ulp from a rounded edge)
meet the route O bound without changing spec formulas or fixtures. Un-ignore the f6 test,
drop the pins from fresh_finding, run gate.

- src/bands.rs: centre and lower-edge comparison now in double length from the exact rational exponent; f6 + bands + sverif pass.
- tests/bands.rs: joined-edges test asserted rounded lower edge is in band x; changed to exact-edge semantics (either neighbour band, fixed 64 eps away).
- fresh_finding removed from tests/sverif.rs; F6 test un-ignored; report note added.
- gate: validation-report.json differed (exact_centre_frequency worst error now smaller); updated the two lines; rerunning gate.
- Last: tools/gate.sh ends GATE GREEN. Done.

- 2026-12-07T09:48:47Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-1a013b9a2d7447bca05c0c80faf69a4a.md.
- 2026-12-07T09:52:48Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-1a013b9a2d7447bca05c0c80faf69a4a.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- 2026-12-07T09:53:49Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-1a013b9a2d7447bca05c0c80faf69a4a.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
- 2026-12-07T09:54:49Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/sverif/report.md, docs/validation-report.json, docs/worker-notes/demand-1a013b9a2d7447bca05c0c80faf69a4a.md, src/bands.rs, tests/bands.rs, tests/sverif.rs.
