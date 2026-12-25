# Band levels of a recording (Rust)

Row: ACOUSTICS-BAND-LEVELS-OF-A-RECORDING-RS. Module: `ricemath_acoustics::recording` (`src/recording.rs`,
spec `spec/recording.yaml`). Later tasks for other languages read the signatures below. No present
function changed; `capi/` and the other language folders are not changed.

## Signatures (all `T: Float`, `Result<_, Error>`)

```text
pub struct Setup<T> { pub sample_rate: T, pub calibration: T, pub reference: T }   // Clone, Copy, Debug, PartialEq
pub fn highest_band_index<T: Float>(fraction: u32, sample_rate: T) -> Result<i32, Error>
pub fn calibration_factor<T: Float>(samples: &[T], known_rms: T) -> Result<T, Error>
pub fn calibration_level_u<T: Float>(calibration: T, calibration_u: T) -> Result<T, Error>
pub fn band_bank_design<T: Float>(fraction: u32, first_index: i32, order: u32, sample_rate: T, sos: &mut [[T; 6]]) -> Result<usize, Error>
pub fn band_bank_accumulate<T: Float>(order: u32, sos: &[[T; 6]], state: &mut [[T; 2]], samples: &[T], calibration: T, energy: &mut [T]) -> Result<(), Error>
pub fn band_bank_levels<T: Float>(energy: &[T], count: usize, reference: T, out: &mut [T]) -> Result<(), Error>
pub fn recording_band_levels<T: Float>(fraction: u32, first_index: i32, order: u32, samples: &[T], setup: Setup<T>, sos: &mut [[T; 6]], state: &mut [[T; 2]], out: &mut [T]) -> Result<(), Error>
pub fn weighted_energy_accumulate<T: Float>(sos: &[[T; 6]], state: &mut [[T; 2]], samples: &[T], calibration: T, energy: &mut T) -> Result<(), Error>
pub fn recording_total_level<T: Float>(weighting: Weighting, samples: &[T], setup: Setup<T>, sos: &mut [[T; 6]], state: &mut [[T; 2]]) -> Result<T, Error>
pub fn recording_level_series<T: Float>(weighting: Weighting, samples: &[T], setup: Setup<T>, time_constant: T, sos: &mut [[T; 6]], state: &mut [[T; 2]], out: &mut [T]) -> Result<(), Error>
```

Plain call first: `recording_band_levels` (octave or 1/b-octave bands), `recording_total_level` (A, C, Z) and
`recording_level_series` (Fast or Slow, A, C, Z). The caller gives the work memory (`sos`, `state`, `out`); nothing
is allocated. Stream form: `band_bank_design`, then `band_bank_accumulate` for each part, then `band_bank_levels`
(bands), or `weighted_energy_accumulate` for each part (totals). Energies add in sample order, so any split gives
the same bits as one call (test `parts_of_a_recording_in_any_split_give_the_same_bits`).
The bands that a rate cannot give: `highest_band_index` names the last one; a band above it gives
`InvalidInput` with name `sample_rate`. `calibration_factor` gives the factor from samples to pascal.

## Method

Derived from the definitions: level `10 log10(mean((c y)^2) / pref^2)`, `y` the samples through the Butterworth
band-pass of `bands::band_filter` or the filter of `weighting::weighting_filter`; time weighting
`m_n = m_(n-1) + g ((c y_n)^2 - m_(n-1))`, `g = 1 - exp(-1 / (fs tau))`. Citation: `read: none`, `locator: missing`.
No constant was written from memory.

## Measured accuracy

- Against mpmath at 50 digits (the same Butterworth design and the sections run in mpmath), `f64`: within 1e-9
  relative in every row of `tests/data/recording.tsv` (coefficients: 1e-12). Against scipy `butter` and `sosfilt`: 1e-6.
- Unit sine at 1000 Hz, octave band 0, order 4, 48 kHz, 1 s: -3.0161 dB against the exact -3.0103 dB (0.006 dB, the
  filter's own gain at the centre and the start-up). The next octave bands show -29.0 and -29.0 dB, 26 dB lower.
- Equal-power white noise: each octave band is 3.01 dB above the one below within 0.5 dB (1 s at 48 kHz).

## Uncertainty forms

- `calibration_level_u` is the first-order rule `20 / ln 10 * u_c / c` for the calibration factor.
- No `_u` for `recording_band_levels`, `recording_total_level`, `recording_level_series` and the stream functions:
  the uncertainty of a level of a measured signal depends on the signal (its statistics and the filter
  start-up), and there is no first-order rule that is true for every recording. A useful form needs a model
  of the signal, which this task does not have.
- No `_u` for `highest_band_index`, `band_bank_design`, `band_bank_levels` (no measured input that matters or no
  first-order rule beyond the calibration term), and `calibration_factor` (the rule is the same relation as above).

## Left out, with the reason

- `f32` is not in the oracle rows (only `f64`); the functions are generic and compile for `f32`.
  An `f32` tolerance needs the measured bound of a filter bank in `f32`.
- No re-export at the crate root and no C, Java or other language form: the next tasks do that.
- PLAN.md: the "Later" list does not name this item, so no entry was removed there; the table has a new row.
- `tools/gate.sh` was not run in full here (it needs wine, qemu, Go, Java and other tools). `cargo fmt`, `clippy
  --all-targets`, `tests/recording.rs`, the doc tests, `check_specs.py` and `check_pages.py` pass.

## Languages that have the functions now

Rust, Go and Ada have all the functions of this note. WebAssembly (JavaScript) and Excel have `recording_band_levels`, `recording_total_level` and `recording_level_series`. They do not have the stream forms and the helpers: the one-call functions give the same results, and the caller gives the whole recording.

C (`capi/`), C# (`csharp/`), Java (`java/`) and Python (`ctypes` layer and pyo3 module) also have them. Perl, MATLAB and Octave, R, Fortran and COBOL do not have them yet.
