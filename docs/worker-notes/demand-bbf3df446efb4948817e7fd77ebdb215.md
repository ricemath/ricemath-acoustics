# Worker notes: ACOUSTICS-MUTANTS-6-BANDS-FLOAT-ROOM

Plan: read AGENTS.md, then the 13 missed mutant sites in src/bands.rs, src/float.rs, src/room.rs.
Write killing tests in tests/mutants_6_bands_float.rs (public API) or #[cfg(test)] modules (private fns).
Record equivalent mutants and the 10 TIMEOUT loop analyses in docs/mutants/6-bands-float.md.
Then run tests and tools/gate.sh. No src/ change outside #[cfg(test)].

- start: reading code.
