# ricemath-acoustics

This crate calculates acoustic quantities in Rust for engineers and scientists.
It calculates sound levels in decibels, Leq, SEL and exceedance levels.
It calculates IEC 61260-1 fractional-octave band frequencies and IEC 61672-1 A, C and Z weightings.
It also calculates Sabine, Eyring and Millington reverberation times, Schroeder room impulse metrics, dry-air properties and the mass law.

- `no_std` when you disable the default feature `std`.
- No allocation: the caller supplies the decay buffers.
- No unsafe code (`#![forbid(unsafe_code)]`).
- Each function accepts `f32` and `f64`.
- All transcendental math uses `libm`.
- Each function returns `Result<_, Error>`.

## Install

```sh
cargo add ricemath-acoustics
```

Or add this line to the `[dependencies]` table of `Cargo.toml`:

```toml
ricemath-acoustics = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.
Rust code imports the crate as `ricemath_acoustics`.

## Example

This example adds two incoherent sources by energy. Then it subtracts the background level.
The example is the body of a test that returns `Result<(), Error>` in [tests/doc_examples.rs](tests/doc_examples.rs).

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

## What you can calculate

- [Combine decibel levels and remove background noise](docs/guide/combine-decibel-levels.md): power and amplitude ratios, energy sum, mean and difference.
- [Compute sound speed, density and wavelength in dry air](docs/guide/sound-speed-in-dry-air.md): ideal-gas air properties in SI units.
- [Find fractional-octave band frequencies](docs/guide/fractional-octave-band-frequencies.md): exact centres, edges and band indices.
- [Compute A, C and Z frequency weightings](docs/guide/a-c-z-frequency-weightings.md): corrections in dB at a frequency.
- [Compute Leq, SEL and exceedance levels](docs/guide/leq-sel-and-exceedance-levels.md): sampled pressures and nearest-rank Ln.
- [Estimate room reverberation from absorption](docs/guide/room-reverberation-from-absorption.md): Sabine, Eyring and Millington formulas with air attenuation.
- [Measure EDT, T20 and T30 from an impulse response](docs/guide/schroeder-decay-and-reverberation-time.md): Schroeder integration and decay-slope fits.
- [Compute C50, C80, D50 and centre time](docs/guide/clarity-definition-and-centre-time.md): early and late impulse-response energy.
- [Estimate partition transmission loss and critical frequency](docs/guide/mass-law-and-critical-frequency.md): normal and diffuse mass law, plate coincidence frequency.

To choose a function, use the [guide index and question map](docs/guide/index.md).
The specifications in the function index give the input rules and the formulas.

## Function index

The crate has 63 public functions: 35 release functions (the validated set) and 28 extensions.
Each function is public in its module.
The crate root re-exports only the functions that its `pub use` lines name.
Use the module path for a function that the root does not re-export.
Every function returns `Result<_, Error>`.
Each function calculates in its own float type.
The module documentation gives the policy of each function, with the D45 single-rounding rule for `f32`.

Units are SI. The wavelength, room and partition formulas also accept other consistent unit systems.
Ratios, coefficients, band fractions and indices have no dimension.
Pressure levels use a reference that you choose, in the same units as the pressures.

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

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
`InvalidInput { name, reason }` identifies the first invalid argument. The check order is the signature order.

- Inputs must be finite.
- Required slices must not be empty. Room area and coefficient slices must have equal lengths.
- These inputs must be positive: temperature, pressure, sound speed, frequency, reference pressure, sample rate, duration, room volume and partition material dimensions.
- Room areas and attenuation must be zero or more. Absorption coefficients lie in [0, 1].
- The band fraction must be at least 1.
- The exceedance percent lies in [0, 100]. The diffuse limit angle lies in (0, π/2]. The Poisson ratio lies in [0, 1).
- Decay fits require end < start ≤ 0 dB. The scratch buffer must be at least as long as the impulse.

`NoValue { reason }` means that the function cannot return the quantity for valid inputs. These are the cases:

- a zero power or amplitude ratio;
- a total level at or below the background;
- pressure or impulse samples that are all zero;
- clarity with zero early or zero late energy;
- mean absorption with zero total area;
- a room time with no absorption;
- a decay curve that does not reach the fit end, has fewer than two fit points, or has a slope of zero or more;
- a result that is not finite.

Band frequencies also reject results below the smallest normal value. Band indices must fit `i32`.
Schroeder output can contain negative infinity for a trailing tail with zero energy.
Eyring and Millington can return zero time at complete absorption.
The linked specifications give the exact rules of each function.

## Number types and `no_std`

The sealed `Float` trait supports `f32` and `f64`.
Select the type with an input suffix such as `90.0_f32`, or with a generic argument such as `band_edges::<f64>`.
The library allocates nothing. The caller supplies the decay buffers.
Impulse responses must start at the direct sound.
The crate has no noise compensation and no truncation correction.
Band and weighting functions return values. They are not digital filters.

For `no_std`, set `default-features = false` on the dependency. All transcendental math uses `libm`.
The tests check this mode on the host. The build for `thumbv7em-none-eabihf` runs when that target is installed.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 35 functions.
It has 1,072 f64 rows (278 error rows) and 1,063 f32 rows (299 error rows).

- Route O checks values against mpmath at 60 digits. An independent route S calculation must agree when the fixtures are generated.
- Route X supplies 566 f64 and 539 f32 comparisons from Python acoustics or numpy.
- Route S replaces the missing package route for decay, clarity and diffuse mass law. Exceedance levels have no X route.
- Route P checks properties in the Rust tests, for example round trips, adjoining bands and scale invariance.

A numeric row passes when |result − oracle| ≤ k × eps × scale.
The fixture header defines the bound and the scale of each row.
The report gives the rounded worst errors in eps × scale units, not in ULPs.
These checks describe the fixtures. They do not guarantee the accuracy for every input.
The report has no comparison against standard tables and no speed measurement.

## Other languages

### Python

The Python package on PyPI is `pyrmathacoustics` (`pip install pyrmathacoustics`); see [docs/python.md](docs/python.md).

The repository of this crate also contains a binding for Python (package `pyrmathacoustics`) over the Rust core, with a fallback over the C library. Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust core, with 63 functions in f64 and f32. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The JavaScript package on npm is `@ricemath/acoustics` (`npm install @ricemath/acoustics`); see [docs/wasm.md](docs/wasm.md).

The repository of this crate also contains a binding for WebAssembly and JavaScript, with an ES module wrapper for Node and browsers. Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `acoustics`, standard library only). Status: complete, not yet published. Install it with `go get ricemath.com/acoustics@latest`. The package page is https://pkg.go.dev/ricemath.com/acoustics. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Acoustics`). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

## Citations and licence

The specifications, for example [decibel arithmetic](spec/db.yaml), record these citations as `read: none`.
Their locator is `missing` when no other locator is given.

- IEC 61260-1, *Electroacoustics — Octave-band and fractional-octave-band filters — Part 1: Specifications*: exact band-frequency equations.
- IEC 61672-1, *Electroacoustics — Sound level meters — Part 1: Specifications*: A/C/Z weighting equations.
- ISO 3382-1, *Acoustics — Measurement of room acoustic parameters — Part 1: Performance spaces*: decay ranges and energy metrics.
- M. R. Schroeder, *New method of measuring reverberation time* (1965): backward integration.
- Sabine, Eyring and Millington room formulas; decibel, Leq, SEL and exceedance definitions; ideal-gas relations and the SI molar gas constant; mass-law and plate bending-wave relations. No source text was read.
- mpmath 1.4.1 (BSD-3-Clause): each spec records `read: none`, locator “routes O and S of the generator; documentation only”.

[PROVENANCE.md](PROVENANCE.md) records numpy 2.5.5 and Python acoustics 0.2.6 (BSD-3-Clause) as value sources.
It records scipy 1.18.1 (BSD-3-Clause) as a dependency of acoustics.
Nobody read or copied the source code of acoustics.
Nobody read the standards or the Schroeder paper. These citations do not claim conformance or certification.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
