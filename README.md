# ricemath-acoustics

Compute sound levels in decibels, IEC 61260-1 fractional-octave frequencies, IEC 61672-1 A/C/Z weightings, Sabine/Eyring/Millington reverberation times, and Schroeder room impulse metrics in Rust for engineers and scientists.

A pure Go port of every function is in `go/` (package `acoustics`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Perl binding uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).

## What you can compute

- [Combine decibel levels and remove background noise](docs/guide/combine-decibel-levels.md): power and amplitude ratios, energy sum, mean and difference.
- [Compute sound speed, density and wavelength in dry air](docs/guide/sound-speed-in-dry-air.md): ideal-gas air properties in SI units.
- [Find fractional-octave band frequencies](docs/guide/fractional-octave-band-frequencies.md): exact centres, edges and band indices.
- [Compute A, C and Z frequency weightings](docs/guide/a-c-z-frequency-weightings.md): corrections in dB at a frequency.
- [Compute Leq, SEL and exceedance levels](docs/guide/leq-sel-and-exceedance-levels.md): sampled pressures and nearest-rank Ln.
- [Estimate room reverberation from absorption](docs/guide/room-reverberation-from-absorption.md): Sabine, Eyring and Millington formulas with air attenuation.
- [Measure EDT, T20 and T30 from an impulse response](docs/guide/schroeder-decay-and-reverberation-time.md): Schroeder integration and decay-slope fits.
- [Compute C50, C80, D50 and centre time](docs/guide/clarity-definition-and-centre-time.md): early and late impulse-response energy.
- [Estimate partition transmission loss and critical frequency](docs/guide/mass-law-and-critical-frequency.md): normal and diffuse mass law, plate coincidence frequency.

Use the [guide index and question map](docs/guide/index.md) to choose a function.
The specifications linked in the function index give the input rules and formulas.

## Install and combine sound levels

The package is `ricemath-acoustics`; Rust imports use `ricemath_acoustics`.
Version 0.1.0 is ready for the owner's publish, but is not published yet (`publish = false`).
After publication, add this dependency to `Cargo.toml`:

```toml
[dependencies]
ricemath-acoustics = "0.1.0"
```

Combine incoherent sources by energy, then subtract the background level.
This ten-line example is the body of a test returning `Result<(), Error>` in
[tests/doc_examples.rs](tests/doc_examples.rs):

```rust
use ricemath_acoustics::{Error, db_difference, db_mean, db_sum};
let levels = [90.0_f64, 90.0];
let total = db_sum(&levels)?;
let mean = db_mean(&levels)?;
assert!((mean - levels[0]).abs() < 1e-11);
assert!(total > mean);
let source = db_difference(total, levels[0])?;
assert!((source - levels[1]).abs() < 1e-11);
assert!(db_sum::<f64>(&[]).is_err());
Ok::<(), Error>(())
```

## Function index

The crate has 63 public functions: 35 release functions (the validated set) and 28 extensions. Each is public in its module; the root re-exports only the functions that its `pub use` lines name, so a function that the root does not re-export is reached by its module path. Every function returns `Result<_, Error>`.
Citations: where a spec records locator `missing` and read `none`, no source text was read and no locator is claimed. Each function evaluates in its own float type; the per-function policy (including the D45 single-rounding rule for `f32`) is in its module documentation.
Units below use SI. Wavelength, room and partition formulas also accept consistent unit systems.
Ratios, coefficients, band fractions and indices are dimensionless. Pressure levels use a caller-chosen reference in the same units as the pressures.

| Function | Returns (units) | Main inputs (units) | Note / specification |
|---|---|---|---|
| `air_density` | Dry-air density (kg/m³) | Temperature (K), pressure (Pa) | [Ideal gas](spec/air.yaml); no humidity. |
| `characteristic_impedance_air` | Impedance (rayl = Pa s/m) | Temperature (K), pressure (Pa) | [Dry-air density × sound speed](spec/air.yaml). |
| `speed_of_sound_air` | Sound speed (m/s) | Temperature (K) | [Dry ideal gas](spec/air.yaml). |
| `wavelength` | Wavelength (m) | Speed (m/s), frequency (Hz) | [Speed / frequency](spec/air.yaml). |
| `band_edges` | `Band<T>`: lower, centre, upper (Hz) | Fraction b, band index | [Exact base-10 1/b-octave band](spec/bands.yaml). |
| `band_index` | Band index (`i32`) | Fraction b, frequency (Hz) | [Lower edge inclusive, upper exclusive](spec/bands.yaml). |
| `exact_centre_frequency` | Band centre (Hz) | Fraction b, band index | [Reference 1000 Hz](spec/bands.yaml); no nominal-frequency table. |
| `centre_time` | Energy-weighted time (s) | Impulse samples (relative amplitude), sample rate (Hz) | [Time origin at direct sound](spec/clarity.yaml). |
| `clarity` | C50 / C80 (dB) | Impulse samples (relative amplitude), sample rate (Hz), early time (s) | [Early/late energy ratio](spec/clarity.yaml). |
| `definition` | D50 (fraction) | Impulse samples (relative amplitude), sample rate (Hz), early time (s) | [Early / total energy](spec/clarity.yaml); not percent. |
| `amplitude_ratio_from_db` | Amplitude ratio | Level (dB) | [Inverse of 20 log10](spec/db.yaml). |
| `db_difference` | Source level (dB) | Total, background (dB) | [Energy subtraction](spec/db.yaml); total must exceed background. |
| `db_from_amplitude_ratio` | Level (dB) | Amplitude ratio | [20 log10](spec/db.yaml); positive ratio. |
| `db_from_power_ratio` | Level (dB) | Power ratio | [10 log10](spec/db.yaml); positive ratio. |
| `db_mean` | Energy mean (dB) | Levels (dB) | [Energy average](spec/db.yaml), not arithmetic mean of dB. |
| `db_sum` | Combined level (dB) | Levels (dB) | [Energy sum](spec/db.yaml) of incoherent sources. |
| `power_ratio_from_db` | Power ratio | Level (dB) | [Inverse of 10 log10](spec/db.yaml). |
| `decay_time` | Reverberation time (s) | Impulse samples (relative amplitude), sample rate (Hz), `DecayRange`, scratch | [EDT, T20 or T30](spec/decay.yaml), extrapolated to 60 dB. |
| `decay_time_between` | Reverberation time (s) | Impulse samples (relative amplitude), sample rate (Hz), start/end (dB), scratch | [Chosen fit range](spec/decay.yaml), extrapolated to 60 dB. |
| `schroeder_decay` | `()`; writes decay curve (dB) | Impulse samples (relative amplitude), mutable output | [Backward energy integration](spec/decay.yaml); output at least as long as impulse. |
| `equivalent_level` | Leq (dB re reference) | Pressures, reference (Pa) | [Mean-square pressure level](spec/levels.yaml); equally spaced samples. |
| `exceedance_level` | Ln (dB) | Mutable levels (dB), exceedance (%) | [Nearest rank](spec/levels.yaml); sorts largest first in place. |
| `exposure_level` | SEL (dB re reference² × 1 s) | Pressures (Pa), sample rate (Hz), reference (Pa) | [Integrated sound exposure](spec/levels.yaml). |
| `exposure_level_from_leq` | SEL (dB re reference² × 1 s) | Leq (dB), duration (s) | [Leq + duration correction](spec/levels.yaml). |
| `critical_frequency` | Coincidence frequency (Hz) | Sound speed (m/s), thickness (m), Young modulus (Pa), density (kg/m³), Poisson ratio | [Thin-plate bending wave relation](spec/partition.yaml). |
| `mass_law_diffuse` | Transmission loss (dB) | Surface mass (kg/m²), frequency (Hz), impedance (rayl), limit angle (rad) | [Diffuse field](spec/partition.yaml) up to the limit angle. |
| `mass_law_normal` | Transmission loss (dB) | Surface mass (kg/m²), frequency (Hz), impedance (rayl) | [Limp wall at normal incidence](spec/partition.yaml). |
| `absorption_area` | Equivalent absorption area (m²) | Surface areas (m²), absorption coefficients | [Sum of area × coefficient](spec/room.yaml). |
| `eyring_reverberation_time` | Reverberation time (s) | Volume (m³), surface area (m²), mean coefficient, speed (m/s), attenuation (m⁻¹) | [Eyring](spec/room.yaml); logarithmic absorption area. |
| `mean_absorption_coefficient` | Mean coefficient | Surface areas (m²), absorption coefficients | [Area-weighted mean](spec/room.yaml). |
| `millington_reverberation_time` | Reverberation time (s) | Volume (m³), areas (m²), coefficients, speed (m/s), attenuation (m⁻¹) | [Millington](spec/room.yaml); individual surface logarithms. |
| `sabine_reverberation_time` | Reverberation time (s) | Volume (m³), absorption area (m²), speed (m/s), attenuation (m⁻¹) | [Sabine](spec/room.yaml); air term is 4 × attenuation × volume. |
| `a_weighting` | A correction (dB) | Frequency (Hz) | [IEC 61672-1 equations](spec/weighting.yaml); frequency-domain value. |
| `c_weighting` | C correction (dB) | Frequency (Hz) | [IEC 61672-1 equations](spec/weighting.yaml); frequency-domain value. |
| `frequency_weighting` | A, C or Z correction (dB) | `Weighting`, frequency (Hz) | [Z returns zero](spec/weighting.yaml); frequency still checked. |

## Errors and input rules

`Error` is a non-exhaustive enum implementing `Display` and `core::error::Error`.
`InvalidInput { name, reason }` identifies the first invalid argument, checked in signature order.
Inputs must be finite. Required slices must be nonempty; room area/coefficient slices must have equal lengths.
Temperature, pressure, sound speed, frequency, reference pressure, sample rate, duration, room volume and partition material dimensions must be positive.
Room areas and attenuation are nonnegative; absorption coefficients lie in [0, 1]. Band fraction must be at least 1.
Exceedance percent lies in [0, 100]; the diffuse limit angle lies in (0, π/2]; Poisson ratio lies in [0, 1).
Decay fits require end < start ≤ 0 dB and scratch at least as long as the impulse.

`NoValue { reason }` means the quantity cannot be returned for valid inputs:
zero power/amplitude ratio; total level at or below background; all-zero pressure or impulse samples;
clarity with zero early or late energy; mean absorption with zero total area; room time with no absorption;
a decay curve that does not reach the fit end, has fewer than two fit points, or has a nonnegative slope;
or a nonfinite result. Band frequencies also reject results below the smallest normal value, and band indices must fit `i32`.
Schroeder output may contain negative infinity for a trailing zero-energy tail.
Eyring and Millington can return zero time at complete absorption. The linked specs give each function's exact rules.

The sealed `Float` trait supports `f32` and `f64`. Select the type with an input suffix such as
`90.0_f32` or a generic argument such as `band_edges::<f64>`.
The library allocates nothing; callers supply decay buffers. Impulse responses must start at the direct sound.
Noise compensation and truncation correction are absent. Band and weighting functions return values, not digital filters.

For `no_std`, set `default-features = false` on the dependency. All transcendental math uses `libm`.
The gate tests this mode on the host and builds for `thumbv7em-none-eabihf` when the target is installed.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 35 functions: 1,072 f64 rows (278 error rows) and 1,063 f32 rows (299 error rows).
Route O checks values against mpmath at 60 digits; an independent route S calculation must agree when fixtures are generated.
Route X supplies 566 f64 and 539 f32 comparisons from Python acoustics or numpy; S replaces the missing package route for decay, clarity and diffuse mass law. Exceedance levels have no X route.
Route P checks properties such as round trips, adjoining bands and scale invariance in the Rust tests.
Numeric rows pass when |result − oracle| ≤ k × eps × scale, with per-row bounds and scale defined in the fixture header; the report's rounded worst errors are in eps × scale units, not ULPs.
These checks describe the fixtures, not an accuracy guarantee over every input; no comparison against standard tables or speed measurement is reported.

## C library

The C library exposes 63 functions in f64 and f32, with the bits of the Rust result;
the functions return stateless codes and optional error details.
`unsafe` is used only at the C boundary; the library is not published;
see [docs/c-api.md](docs/c-api.md) for builds, linking and an example.

## Python

The Python package on PyPI is `pyrmathacoustics` (`pip install pyrmathacoustics`); see [docs/python.md](docs/python.md).

## JavaScript and WebAssembly

The WebAssembly module exposes the acoustics functions through an ES module wrapper
for Node and browsers, with f64 and f32 calls and structured errors.
The package is private and is not published; see [docs/wasm.md](docs/wasm.md)
for the build steps and a Node example checked by the gate.

## Citations

The specifications, including [decibel arithmetic](spec/db.yaml), record these citations as `read: none`, with locator `missing` unless stated otherwise:

- IEC 61260-1, *Electroacoustics — Octave-band and fractional-octave-band filters — Part 1: Specifications*: exact band-frequency equations.
- IEC 61672-1, *Electroacoustics — Sound level meters — Part 1: Specifications*: A/C/Z weighting equations.
- ISO 3382-1, *Acoustics — Measurement of room acoustic parameters — Part 1: Performance spaces*: decay ranges and energy metrics.
- M. R. Schroeder, *New method of measuring reverberation time* (1965): backward integration.
- Sabine, Eyring and Millington room formulas; decibel, Leq, SEL and exceedance definitions; ideal-gas relations and the SI molar gas constant; mass-law and plate bending-wave relations. No source text was read.
- mpmath 1.4.1 (BSD-3-Clause): each spec records `read: none`, locator “routes O and S of the generator; documentation only”.

[PROVENANCE.md](PROVENANCE.md) records numpy 2.5.5 and Python acoustics 0.2.6 (BSD-3-Clause) as value sources, and scipy 1.18.1 (BSD-3-Clause) as an acoustics dependency. Acoustics source code was not read or copied.
The standards and Schroeder paper were not read; these citations do not claim conformance or certification.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
