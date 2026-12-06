# Expansion scope after release 0.1 (SVERIF 3)

This document scopes functions to add after release 0.1 of `ricemath-acoustics` (shelf row WAVE-1). It writes
no code. Inputs read: PLAN.md ("Scope of release 0.1" and its list of items not in 0.1), spec/, PROVENANCE.md,
the `pub use` lines of src/lib.rs and docs/sverif/dod.md.

## Input limits

- SKIPPED: the list of public functions of the upstream package `acoustics` 0.2.6. No download was tried and
  PROVENANCE.md allows documentation, not source. Sibling candidates come from the PLAN.md list, not from
  the upstream function list. The next row lists the upstream names with `dir()` of the installed package
  (called, not read) before it starts any sibling.
- SKIPPED: the text of ISO 3382-1, ISO 16283-1, ISO 9613-1, ISO 532, ISO 717-1, ASTM E413 and IEC 61260-1.
  Each candidate that needs one says so; no reference value was typed.
- Licence of upstream: `acoustics` 0.2.6 is BSD-3-Clause (archived); mpmath and numpy are BSD-3-Clause.
  No GPL, LGPL, Numerical Recipes or Boost source was read.
- Route letters as in spec/: O = fresh mpmath oracle, X = independent package or float64 textbook form,
  P = properties. Size counts rows of size m. A Rust function with spec, oracle and fixtures is 1 to 2 rows;
  each done-bar binding (C, wasm, Go, ctypes, pyo3) adds work, about 1 row for all of them per function group.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|------|----------------------|------------------------------|--------------------|-------|------|-------|
| 1 | Convenience | `pressure_level(rms: T, reference: T) -> Result<T, Error>` and `pressure_from_level` | Users hold pressures, not ratios (frequent use; today they call `db_from_amplitude_ratio` by hand) | Textbook definition; no licence issue | O, X, P | 1 row, +1 for bindings | none |
| 2 | Convenience | `reverberation_time_from_decay_rate(d: T) -> Result<T, Error>` | A fit gives dB per second; users want T60 (ISO 3382 topic) | ISO 3382-1, standard not read | O, X, P | 1 row | read of the clause |
| 3 | Convenience | `octave_from_third_octave(levels: &[T], out: &mut [T]) -> Result<(), Error>` | Analysers give 1/3-octave levels; reports want octaves (frequent use) | Energy sum of spec/db.yaml; IEC 61260-1 for grouping | O, X, P | 1 row | decision on band alignment |
| 4 | Convenience | `sabine_rt_to_absorption_area(rt: T, volume: T, c: T)` (inverse form) | Users measure T60 and want the absorption area; part may exist as `sabine_absorption_area` in spec/room_inverse.yaml | Textbook | O, X, P | 0 to 1 row | check spec/room_inverse.yaml first; drop if it covers this |
| 5 | Convenience | `level_at_distance(level, r_ref, r, source: Spreading) -> Result<T, Error>` | Point and line spreading is the first outdoor question (textbook topic) | Textbook | O, X, P | 1 row | new enum `Spreading` (owner decision) |
| 6 | Convenience | `transmission_loss_from_levels(l1, l2, s, a) -> Result<T, Error>` | Field measurements give level differences, not R (ISO 16283-1 topic) | ISO 16283-1, not read | O, X, P | 1 row | read of the clause |
| 7 | Sibling | `nominal_band_frequency(b: u32, index: i32) -> Result<T, Error>` | Reports show 31.5, 63, 125 Hz, not exact mid-bands. PLAN.md reason: a table of the standard, not read. Still holds | IEC 61260-1 table; the crate types no table from memory | O (table from a generator that reads the standard) | 1 row | owner read of the standard; a rule for the generator |
| 8 | Sibling | `stc_rating` / `rw_rating(r: &[T]) -> Result<T, Error>` | Single-number ratings of a partition. PLAN.md reason: contour tables of ASTM E413 and ISO 717-1 not read. Still holds | ASTM E413, ISO 717-1; table data may carry its own terms | O | 2 rows | owner check of data terms; read of both standards |
| 9 | Sibling | `impulse_start_index(h: &[T], threshold_db: T) -> Result<usize, Error>` | ISO 3382 impulses start at the direct sound; users now cut by hand. PLAN.md reason: later row. Still holds | ISO 3382-1, not read | O, P | 1 row | read of the clause |
| 10 | Sibling | `lundeby_decay_end(h: &[T], fs: T, scratch: &mut [T])` (noise compensation) | Noisy rooms make T30 wrong. PLAN.md reason: not in 0.1. Still holds | Lundeby et al. 1995 paper; algorithm from the paper only | O, P | 2 rows | research of the paper; no allocation, so scratch design |
| 11 | Sibling | `schroeder_truncation_correction(...)` | Reduces the bias of the decay curve at the end. PLAN.md reason: not in 0.1. Still holds | ISO 3382-1 and the paper above | O, P | 1 row | after row 10 |
| 12 | Adjacent | `helmholtz_resonator_frequency(c, s, l, v) -> Result<T, Error>`; owner crate: this one | Small resonator design (textbook topic) | Textbook | O, X, P | 1 row | decision on the end correction |
| 13 | Adjacent | Atmospheric absorption of sound by ISO 9613-1; owner crate: `ricemath-outdoor-sound` (WAVE-2) | Outdoor level prediction needs it; PLAN.md already assigns it there | ISO 9613-1, not read | O | 2 rows | another crate; not this one |
| 14 | Adjacent | Loudness (sone, phon) by ISO 532; owner crate: a psychoacoustics crate, not in the catalog yet | Users compare noise with human hearing | ISO 532, data tables with their own terms | O | 3 rows or more | new crate; owner check of data terms |

Notes: candidate 4 may duplicate spec/room_inverse.yaml; the next row reads that spec and drops it if so.
Items that PLAN.md lists as later and that the spec folder already holds (band filters, time weighting) are not
repeated here.

## Draft specs

Drafts are in docs/sverif/proposed/ with `status: proposed`. They are outside spec/ and not checked by
tools/check_specs.py:

- pressure_level.yaml (candidate 1)
- reverberation_time_from_decay_rate.yaml (candidate 2)
- octave_from_third_octave.yaml (candidate 3)
- level_at_distance.yaml (candidate 5)
- transmission_loss_from_levels.yaml (candidate 6)

## Ranked list (best ratio of use to size first)

1. pressure_level (1): decide the name and whether the reference defaults to 20 micropascal (a plain argument is the proposal).
2. reverberation_time_from_decay_rate (2): decide whether it takes a positive or a negative slope (negative is the proposal); read the ISO 3382-1 clause.
3. octave_from_third_octave (3): decide how the caller aligns the first band and whether a nominal-band input form is needed.
4. level_at_distance (5): decide the `Spreading` enum names and whether it joins `types.rs`; air absorption stays in `ricemath-outdoor-sound`.
5. transmission_loss_from_levels (6): read ISO 16283-1; decide the name against the existing partition functions.
6. helmholtz_resonator_frequency (12): decide the end correction; no draft yet.
7. impulse_start_index (9): read ISO 3382-1; decide the threshold form.
8. nominal_band_frequency (7): the owner reads IEC 61260-1 and allows the generator to read it.
9. sabine_rt_to_absorption_area (4): check spec/room_inverse.yaml; drop if it is covered.
10. lundeby_decay_end (10): research of the paper and the scratch design.
11. schroeder_truncation_correction (11): wait for 10.
12. stc_rating / rw_rating (8): the owner checks data terms and reads both standards.
13. atmospheric absorption (13): not this crate; hand to `ricemath-outdoor-sound`.
14. loudness (14): not this crate; the owner decides whether a psychoacoustics crate exists.
