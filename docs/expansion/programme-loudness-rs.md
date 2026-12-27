# Programme loudness (Rust)

Row: ACOUSTICS-PROGRAMME-LOUDNESS-RS. Module: `ricemath_acoustics::loudness` (`src/loudness.rs`, spec
`spec/loudness.yaml`). Later tasks for other languages read the signatures below. No present function changed;
`capi/` and the other language folders are not changed. The module is not re-exported at the crate root.

Source: Recommendation ITU-R BS.1770-5 (11/2023), Annex 1, tables 1 to 3 and equations 2 to 7, `read: direct`.
The text is not stored or copied; the facts are in our words. The library is not certified for any standard.

## Signatures (all `T: Float`)

```text
pub enum Layout { Mono, Stereo, Surround51 }   // Clone, Copy, Debug, PartialEq, Eq; fn channels(self) -> usize
pub fn channel_weights<T: Float>(layout: Layout, weights: &mut [T]) -> Result<usize, Error>
pub fn k_weighting_design<T: Float>(sample_rate: T) -> Result<[[T; 6]; 2], Error>
pub fn segment_length<T: Float>(sample_rate: T) -> Result<usize, Error>
pub fn segment_powers<T: Float>(channels: &[&[T]], weights: &[T], sample_rate: T, state: &mut [[[T; 2]; 2]], out: &mut [T]) -> Result<usize, Error>
pub fn loudness_from_power<T: Float>(power: T) -> Result<T, Error>
pub fn loudness_from_power_u<T: Float>(power: T, power_u: T) -> Result<T, Error>
pub fn windowed_loudness<T: Float>(segments: &[T], window: usize, out: &mut [T]) -> Result<usize, Error>
pub fn momentary_loudness_series<T: Float>(segments: &[T], out: &mut [T]) -> Result<usize, Error>
pub fn short_term_loudness_series<T: Float>(segments: &[T], out: &mut [T]) -> Result<usize, Error>
pub fn integrated_loudness<T: Float>(segments: &[T]) -> Result<T, Error>
pub fn programme_loudness<T: Float>(channels: &[&[T]], layout: Layout, sample_rate: T, segments: &mut [T]) -> Result<T, Error>
pub struct LoudnessMeter<T>   // Clone, Debug; fixed memory, no allocation
  pub fn new(layout: Layout, sample_rate: T) -> Result<Self, Error>
  pub fn process(&mut self, channels: &[&[T]]) -> Result<(), Error>
  pub fn momentary(&self) -> Result<T, Error>
  pub fn short_term(&self) -> Result<T, Error>
  pub fn integrated(&self) -> Result<T, Error>
```

Plain call first: `programme_loudness` (the caller gives `segments`, one value for each 100 ms). Steps and options:
`segment_powers` then `integrated_loudness`, `momentary_loudness_series`, `short_term_loudness_series` or
`windowed_loudness`. Stream form: `LoudnessMeter::process` for each piece (any split gives the same bits), then the
three read methods. Channel order of `Surround51`: L, R, C, LFE, Ls, Rs.

## Method and our choices

- Loudness `-0.691 + 10 log10(sum G_c mean(y_c^2))`; G = 1 (L, R, C), 1.41 (Ls, Rs), 0 (LFE).
- A 100 ms segment holds the weighted mean power; a gating block is 4 segments (400 ms, 75 percent overlap, hop
  100 ms); an incomplete block or segment at the end is not used. Gate at -70 LKFS, then at the loudness of the
  kept blocks minus 10 LU; powers are averaged. The short-term window is 30 segments. These window choices
  (segment grid, sliding by one segment) are ours.
- Segment length is `round(0.1 fs)`; for a rate where this is not an integer the blocks are not exactly 400 ms.
- Filter at 48 kHz: the table values. At another rate the response is the same as at 48 kHz: the poles are
  exact and the numerator is a three-point fit. The largest error is 0.025 dB at 8000 Hz and 0.24 dB at
  4000 Hz. Below 4000 Hz the filter is less exact; below about 100 Hz it is not usable, because the
  high-pass is near half the rate. This is our choice.
- `LoudnessMeter::integrated` keeps a histogram of 0.1 LU bins from -70 to +40 LKFS (exact power sums per bin);
  the relative gate uses the bin centre.
- A silent window gives negative infinity for the momentary and short-term loudness.
- Silence around a programme: blocks of only zeros are dropped by the absolute gate. A block that mixes silence
  and the first or last part of the programme can pass the gates and change the result, as in the standard method;
  the test `silence_before_and_after_does_not_change_the_gated_loudness` uses a programme with quiet ends.

## Measured accuracy

- Against mpmath at 50 digits (the whole chain, no shared code), `f64`: within 1e-9 relative (test
  `oracle_rows_agree_within_the_documented_bound`), at 48000, 44100, 96000 and 8000 Hz.
- 997 Hz gain of the two stages at 48 kHz: 0.691 dB within 1e-3 dB; full-scale 997 Hz sine in one front channel:
  -3.01 LKFS within 5e-3.
- `LoudnessMeter::integrated` against `integrated_loudness` on 60 s of modulated noise: 2e-15 LU (the test bound
  is 0.02 LU; the largest error from the bin rule is at a block that is near the relative gate).
- Tests run in about 1 s together.

## Left out, with the reason

- True-peak level and loudness range: not in this task (later rows).
- `_u` forms: only `loudness_from_power_u` (Rust only; the scope table marks the plain function "out" until the other languages have it) (first order `u_L = 10/ln 10 u_P/P`). The other functions have no useful
  first-order rule: the gating is a set of steps (a jump), and the filter and the windows have no uncertain input.
- `f32`: the functions are generic and work; the oracle rows are for `f64` only (`types: [f64]`); a smoke test
  checks `f32` within 1e-3 LU.
- The C header, the Java and other languages: the next tasks.

## Languages that have the functions now

Rust, Go and Ada have all the functions of this note. WebAssembly (JavaScript) and Excel have `programme_loudness`. They do not have the other functions or the meter: the caller gives the whole programme.

C (`capi/`), C# (`csharp/`), Java (`java/`) and Python (`ctypes` layer and pyo3 module) also have them. Perl, MATLAB and Octave, R, Fortran and COBOL do not have them yet.
