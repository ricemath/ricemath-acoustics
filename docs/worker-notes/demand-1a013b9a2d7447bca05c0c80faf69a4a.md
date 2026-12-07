# Worker notes: ACOUSTICS-SVERIF-FIX-R3-1-BANDS-FRESH-BOUND-MISSES

Plan: read AGENTS.md, src/bands.rs, tests/sverif.rs (f6 test, fresh_finding). Make
exact_centre_frequency (fraction 1, |index|>120) and band_index (1 ulp from a rounded edge)
meet the route O bound without changing spec formulas or fixtures. Un-ignore the f6 test,
drop the pins from fresh_finding, run gate.

