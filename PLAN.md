# PLAN: ricemath-acoustics

Status 2026-12-01: 0.1.0 ready for the owner's publish. All release rows below are done.
Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/wave-acoustics-optics.md row WAVE-1; 08-owner-decisions.md; 14-citations-and-validation.md;
29-lint-standard-and-refactory.md). Row keys use their tail; the service adds `ACOUSTICS-`.

## Scope of release 0.1

Basic acoustics for `f32` and `f64`:

- Decibel arithmetic: levels from power and amplitude ratios and back; the energy sum, the energy mean and
  the energy difference of levels (seed).
- Air as an ideal gas: the speed of sound, the density, the characteristic impedance; the wavelength (seed).
- Fractional-octave bands (base-10 octave ratio `G = 10^(3/10)`, reference 1000 Hz): exact mid-band
  frequencies, band edges, and the band that holds a frequency, for any `1/b` octave.
- The A, C and Z frequency weightings in decibels.
- Levels of sampled pressures: the equivalent continuous level (Leq), the sound exposure level (SEL), SEL
  from Leq and a duration, and the exceedance level Ln of a set of levels.
- Room formulas: the absorption area, the mean absorption coefficient, the reverberation time by Sabine,
  Eyring and Millington, each with an air attenuation term.
- Room impulse responses: the Schroeder decay curve, EDT, T20, T30 and a decay time over any range; the
  clarity (C50, C80), the definition (D50) and the centre time.
- A single partition: the mass law at normal incidence and in a diffuse field with a limit angle, and the
  critical frequency of a plate.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency; lint standard v1 from the first commit.

Adjustments to the plan row WAVE-1 (2026-12-01):

1. The release set of 0.1 gives the band frequencies that a band-pass filter needs. The extension
   `bands::band_filter` (spec `spec/band_filters.yaml`) now gives Butterworth band-pass sections; the
   class limits of IEC 61260 (a standard that was not read) are still outside the crate.
2. Simple STC (and Rw) estimates are not in 0.1: the reference contour of ASTM E413 (and of ISO 717-1) is a
   table of a standard that was not read in the seed session, and the crate types no table from memory.
   The mass law and the critical frequency are in 0.1 (derived from the transmission coefficient and the
   bending wave speed).
3. Nominal (preferred) band frequencies (31.5, 63, 125, ...) are not in 0.1: they are a table of the
   standard. The exact mid-band frequencies are in 0.1.
4. The frequency weightings use the normalization constants `A1000 = -2.000` dB and `C1000 = -0.062` dB
   as the weighting equations state them (rounded to 0.001 dB), not the exact values that give 0 dB at
   1000 Hz: the A weighting at 1000 Hz is 0.000344 dB. The poles f1 to f4 are derived from the design
   values (decision for the owner: exact normalization instead).
5. The release set of 0.1 has no running state over a signal. The extension functions
   `levels::exponential_mean_squares`, `levels::max_time_weighted_level` and `levels::peak_level` (spec
   `spec/time_weighting.yaml`) now give the Fast and Slow exponential averaging, the maximum
   time-weighted level and the peak level over a caller slice.
6. Impulse responses start at the direct sound: the caller removes the samples before it (ISO 3382 finds
   the start by a threshold; that search is a later row). No noise compensation (Lundeby) and no
   truncation correction of the Schroeder integral in 0.1.
7. The air model is dry air as an ideal gas with `gamma = 1.4` and `M = 0.0289645 kg/mol`: no humidity, no
   dispersion. Atmospheric absorption (ISO 9613-1) is the crate `ricemath-outdoor-sound` (plan row WAVE-2).
   The extension functions of `spec/humid_air.yaml` in the module `air` now add an ideal-gas mixture of
   dry air and water vapour; the release functions of `air` keep the dry-air model.
8. No independent package route for the decay and clarity functions (the package acoustics reads impulse
   responses from files) and for the diffuse mass law: route S (an independent mpmath calculation) takes
   that place.

Later, not in 0.1: nominal band frequencies; STC and Rw contours (standards not read); the start
detection and noise compensation of impulse responses; double walls and orthotropic plates; unit types;
the Python package (its own repository), calculator pages, other languages, the platform matrix of the
owner decision of 2026-11-28 (a row of its own after 0.1).

## Extensions after the release set

The crate has 63 public functions: the 35 release functions of 0.1, which the crate root re-exports, and
28 extension functions, which the caller reaches by module path (for example
`ricemath_acoustics::room::room_constant`). Each extension has its own spec:

| Spec | Module | Functions |
|---|---|---|
| `spec/humid_air.yaml` | `air` | `molar_mass_humid_air`, `heat_capacity_ratio_humid_air`, `speed_of_sound_humid_air`, `humid_air_density` |
| `spec/band_filters.yaml` | `bands` | `band_filter` |
| `spec/weighting_filters.yaml` | `weighting` | `weighting_filter`, `sos_response_db`, `sos_filter` |
| `spec/weighted_bands.yaml` | `weighting` | `weighted_band_levels`, `weighted_total_level` |
| `spec/time_weighting.yaml` | `levels` | `exponential_mean_squares`, `max_time_weighted_level`, `peak_level` |
| `spec/recording.yaml` | `recording` | `highest_band_index`, `calibration_factor`, `calibration_level_u`, `band_bank_design`, `band_bank_accumulate`, `band_bank_levels`, `recording_band_levels`, `weighted_energy_accumulate`, `recording_total_level`, `recording_level_series` |
| `spec/loudness.yaml` | `loudness` | `channel_weights`, `k_weighting_design`, `segment_length`, `segment_powers`, `loudness_from_power`, `loudness_from_power_u`, `windowed_loudness`, `momentary_loudness_series`, `short_term_loudness_series`, `integrated_loudness`, `programme_loudness` |
| `spec/noise_dose.yaml` | `levels` | `daily_exposure_level`, `noise_dose`, `allowed_duration`, `dose_to_twa` |
| `spec/room_field.yaml` | `room` | `room_constant`, `critical_distance`, `direct_reverberant_level`, `schroeder_frequency` |
| `spec/room_inverse.yaml` | `room` | `sabine_absorption_area`, `eyring_mean_coefficient` |
| `spec/room_modes.yaml` | `room` | `rectangular_mode_frequency`, `mode_count`, `modal_density`, `mean_free_path`, `fitzroy_reverberation_time` |

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `TEN`, `PI`, `LN_10`, `NAN`, `INFINITY`, `NEG_INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations the functions need (`abs`, `min`, `max`, `floor`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `log10`, `exp10`, `powf`, `sin`, `cos`, the conversions `from_f64`, `from_i32`, `from_u32`, `to_f64`, and `floor_to_i32` (exact, no cast)). All of them except `abs`, `min`, `max` and the conversions go through `libm`. |
| C2 | Units: levels in decibels; the decibel functions take ratios to a reference that the caller chooses. `air` uses SI units (K, Pa, kg/m^3, m/s, rayl). The band functions use hertz with the reference 1000 Hz. The other functions accept any consistent set of units (the room formulas: volume, area, speed and attenuation in one length unit give seconds; the impulse functions: the sample rate in hertz gives seconds). |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments; the name is the name of the argument. `NoValue`: valid inputs with no finite value (a ratio of 0, a total not above its background, no absorption, a decay curve that does not reach the end of its range, a result above the largest value of the type). Helpers: `crate::error::{invalid, check_finite, check_non_negative, check_positive, check_slice, value}`. |
| C4 | The functions are free functions with names that are unique in the crate, so the crate root can re-export all of them. |
| C5 | Shared types in `src/types.rs`: `Band<T> { lower, centre, upper }`, `Weighting { A, C, Z }` and `DecayRange { EarlyDecay, T20, T30 }` (with `levels_db`); the two enums are `#[non_exhaustive]`. |
| C6 | No allocation: functions take slices; `exceedance_level` sorts the caller's slice in place; the decay functions write to a caller slice (`out`, `scratch`). |
| C7 | Stable forms. Each stub doc states the method to write, step by step. Where the textbook form overflows or cancels, the method does not: the largest level out first (sum, mean), `exp_m1` and `ln_1p` (mean, difference), `10 log10(1 + x^2)` with `ln_1p` and a branch at `x = 1` (weightings, mass law), `ln_1p(-alpha)` (Eyring, Millington), scaling by the largest sample (levels, decay, clarity), Kahan sums (decay, clarity). |
| C8 | Integers: the band fraction is `u32`, the band index `i32`; `band_index` finds the band by the exponent and one step of correction against the band edges of the stated method, so `band_index(b, f)` agrees with `band_edges(b, x)` of the crate (a band holds its lower edge). |
| C9 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o| + sum of |a do/da|` over the numeric arguments (the rounding of an input) for most functions; `|o|` for the band frequencies, the decay times, the definition and the centre time; `|o| + 20 / ln 10` for the decay curve and the clarity; that plus `10 / ln 10` for the diffuse mass law; 0 (exact) for `band_index` and `exceedance_level`. `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function (and per variant for `band_edges`, `frequency_weighting`, `decay_time`). The textbook forms fail the bounds in the hard cases (`tests/replay_guard.rs` holds the textbook energy sum and energy mean). |
| C10 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 35 functions, columns `function variant args error o o_dec scale k x`; `args` holds the numeric arguments in the order of the signature (`;` between them, a slice spread out); the decay and clarity rows start with the four parameters `ma;mb;w;n` of a test impulse response `h_i = sqrt(10^(-6 i / ma) + w 10^(-6 i / mb))` that `tests/common/` builds. |
| C11 | One public module per row (`bands`, `weighting`, `levels`, `room`, `decay`, `clarity`, `partition`), declared in the seed. A stub holds only its doc (row, signatures, spec name, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` has one test that names every helper, so no helper is dead code. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the relations of acoustics (`PROVENANCE.md`). Each spec cites the standard or the source that the plan
row names with `read: none` and no locator. No code of another acoustics library was read or copied.

| Route | What | Where |
|---|---|---|
| O | The closed form of each relation in mpmath at 60 digits (the geometric series of the test impulse responses, the exact least-squares fit over the exact decay curve) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: another algebraic route (natural logarithms, the exponential, the decay rate of the diffuse field, the bending wave speed by a root), the pairwise energy sum, the ratio of polynomials of the weightings, a search over the band edges, the direct backward sum of the samples, the raw normal equations of the fit, the quadrature of the angle average of the mass law. The generator stops when O and S differ by more than 1e-35 relative (largest difference: about 2e-37) | the generator only |
| X | The package acoustics 0.2.6 (decibel, iec_61260_1_2014, iec_61672_1_2013, room with attenuation 0) or numpy float64 of the textbook form: a coarse check (an `x` farther than 1e-6 scale from `o` is dropped; 2e-3 for the weightings, whose package constants differ in the 4th decimal) | the `x` column |
| P | Properties: round trips, order of a sum, band edges that join, weightings near 0 dB at 1000 Hz, Eyring and Millington near Sabine for small coefficients, a decay curve that does not rise, `C = 10 log10(D / (1 - D))`, the mass-law slope of 6 dB per doubling | `tests/common/`, the test files |

Hard cases in the fixtures: levels of 380 dB in `f32` and 3500 dB in `f64` (the power ratios overflow);
levels near 0 dB in the energy mean (the textbook form loses all digits); a total 1e-6 dB above its
background; the weightings from 1e-30 Hz to 1e30 Hz and at 1000 Hz; band indices near the limits of `i32`
and results below the smallest normal value; pressures of 1e20 and 1e-25 in `f32`; an absorption
coefficient of 1e-9 (Eyring, Millington) and of 1 (a time of 0); a two-slope impulse response (EDT
differs from T30) and a response too short for T30; a mass-law parameter of 1e-11.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method, not from the code of the row. If a row cannot
meet a tolerance with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (variant, arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `db`, `air`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| FRACTIONAL-OCTAVE-BANDS | `bands`: 3 functions | - | done |
| FREQUENCY-WEIGHTING | `weighting`: 3 functions | - | done |
| EQUIVALENT-AND-EXCEEDANCE-LEVELS | `levels`: 4 functions | - | done |
| ROOM-REVERBERATION-FORMULAS | `room`: 5 functions | - | done |
| SCHROEDER-DECAY-AND-REVERBERATION-TIMES | `decay`: 3 functions | - | done |
| CLARITY-DEFINITION-CENTRE-TIME | `clarity`: 3 functions | - | done |
| MASS-LAW-AND-CRITICAL-FREQUENCY | `partition`: 3 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: 35 functions in f64 and f32, stateless codes, error details, generated header, `no_std` static library, smoke, replay and thread tests, `docs/c-api.md` | RELEASE-0-1-DRY-RUN | done |
| WASM-1 to -5 | WebAssembly module, JavaScript wrapper, type checks, native-bit fixture replay and gate-checked Node example, `docs/wasm.md` (private, not published) | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host for `log10`, `log1p`, `expm1`, `sqrt` and the power function, the crate
  uses `libm`; the factor 4 covers the difference.
- No comparison with tables of IEC 61260-1, IEC 61672-1 or ISO 3382-1 (not read, nothing downloaded);
  route X of the weightings agrees with the package acoustics within 2e-3 dB only (its constants).
- Route X is dropped for 33 rows of each file (overflow of the textbook form, or another rule of the
  package, for example its band index rule).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features` runs the
  no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
