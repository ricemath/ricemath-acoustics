# ricemath-acoustics

Sources: 92 of 137 public functions have a read source or a full derivation; see the [bibliography](docs/pages/bibliography.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)
=======
Sources: 92 of 137 public functions have a read source or a full derivation; see the [bibliography](docs/pages/bibliography.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

>>>>>>> cec15a34b58c74daa98e903dcc886f2c72dcd01c

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

This crate is the Rust version of the library.
It calculates sound levels in decibels, Leq, SEL and exceedance levels.
It calculates fractional-octave band frequencies and A, C and Z weightings.
It also calculates Sabine, Eyring and Millington reverberation times, Schroeder room impulse metrics, dry-air properties and the mass law.

- `no_std` when you disable the default feature `std`.
- No allocation: the caller supplies the decay buffers.
- No unsafe code (`#![forbid(unsafe_code)]`).
- Each function accepts `f32` and `f64`.
- All transcendental math (logarithms and powers) uses `libm`.
- Each function returns `Result<_, Error>`.

## Install

Run this command in your project:

```sh
cargo add ricemath-acoustics
```

Or add this line to the `[dependencies]` table of `Cargo.toml`:

```toml
ricemath-acoustics = "0.1"
```

- Supported Rust: 1.85 or newer (edition 2024).
- Platforms: the crate is plain Rust with no system calls. It builds on each platform that Rust 1.85 supports.
- Releases on crates.io: 0.1.0 (2026-12-07), 0.1.1 (2026-12-08) and 0.1.2 (2026-12-14).
- For `no_std`, set `default-features = false` on the dependency.
- The only dependency is `libm`.
- Perl users: run `cpanm Math::RiceMath::Acoustics`. See [docs/perl.md](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md).
- MATLAB and Octave functions: [docs/matlab.md](docs/matlab.md).

Rust code imports the crate as `ricemath_acoustics`. For example:

```rust
use ricemath_acoustics::db_sum;
```

## Quick start

The first program gets a result. It adds two 90 dB sources by energy.

```rust
use ricemath_acoustics::{Error, db_sum};

fn main() -> Result<(), Error> {
    let total = db_sum(&[90.0_f64, 90.0])?;
    println!("{total:.2} dB");
    Ok(())
}
```

```text
93.01 dB
```

The second program shows an error. An empty list of levels is not valid, so `db_sum` gives `Error::InvalidInput`.

```rust
use ricemath_acoustics::{Error, db_sum};

fn main() {
    match db_sum::<f64>(&[]) {
        Ok(total) => println!("{total} dB"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}");
        }
        Err(other) => println!("{other}"),
    }
}
```

```text
bad input levels: must not be empty
```

## Functions

The crate has 63 public functions: 35 release functions (the validated set, re-exported at the crate root) and 28 extensions.
This page has a section for each of the 35 release functions.
The module documentation on docs.rs describes the 28 extensions.
Every function returns `Result<_, Error>`.
Each function calculates in its own float type (`f32` or `f64`). The module documentation gives the rounding rule for `f32`.

Units are SI. The wavelength, room and partition formulas also accept other consistent unit systems.
Ratios, coefficients, band fractions and indices have no unit.
Pressure levels use a reference that you choose, in the same units as the pressures.

Guides with worked examples:

- [Combine decibel levels and remove background noise](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/combine-decibel-levels.md): power and amplitude ratios, energy sum, mean and difference.
- [Compute sound speed, density and wavelength in dry air](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/sound-speed-in-dry-air.md): ideal-gas air properties in SI units.
- [Find fractional-octave band frequencies](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/fractional-octave-band-frequencies.md): exact centres, edges and band indices.
- [Compute A, C and Z frequency weightings](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/a-c-z-frequency-weightings.md): corrections in dB at a frequency.
- [Compute Leq, SEL and exceedance levels](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/leq-sel-and-exceedance-levels.md): sampled pressures and nearest-rank Ln.
- [Estimate room reverberation from absorption](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/room-reverberation-from-absorption.md): Sabine, Eyring and Millington formulas with air attenuation.
- [Measure EDT, T20 and T30 from an impulse response](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/schroeder-decay-and-reverberation-time.md): Schroeder integration and decay-slope fits.
- [Compute C50, C80, D50 and centre time](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/clarity-definition-and-centre-time.md): early and late impulse-response energy.
- [Estimate partition transmission loss and critical frequency](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/mass-law-and-critical-frequency.md): normal and diffuse mass law, plate coincidence frequency.

To choose a function, use the [guide index and question map](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/index.md).

- [Excel add-in](docs/excel.md)

The index below lists every public function. Use the module path for a function that the crate root does not re-export.

- [`air_density`](#air_density): returns dry-air density (kg/m³); inputs temperature (K), pressure (Pa). [Ideal gas](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml); no humidity.
- [`characteristic_impedance_air`](#characteristic_impedance_air): returns impedance (rayl = Pa s/m); inputs temperature (K), pressure (Pa). [Dry-air density × sound speed](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml).
- [`speed_of_sound_air`](#speed_of_sound_air): returns sound speed (m/s); inputs temperature (K). [Dry ideal gas](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml).
- [`wavelength`](#wavelength): returns wavelength (m); inputs speed (m/s), frequency (Hz). [Speed / frequency](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml).
- [`band_edges`](#band_edges): returns `Band<T>`: lower, centre, upper (Hz); inputs fraction b, band index. [Exact base-10 1/b-octave band](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/bands.yaml).
- [`band_index`](#band_index): returns band index (`i32`); inputs fraction b, frequency (Hz). [Lower edge inclusive, upper exclusive](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/bands.yaml).
- [`exact_centre_frequency`](#exact_centre_frequency): returns band centre (Hz); inputs fraction b, band index. [Reference 1000 Hz](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/bands.yaml); no nominal-frequency table.
- [`centre_time`](#centre_time): returns energy-weighted time (s); inputs impulse samples (relative amplitude), sample rate (Hz). [Time origin at direct sound](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/clarity.yaml).
- [`clarity`](#clarity): returns C50 / C80 (dB); inputs impulse samples (relative amplitude), sample rate (Hz), early time (s). [Early/late energy ratio](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/clarity.yaml).
- [`definition`](#definition): returns D50 (fraction); inputs impulse samples (relative amplitude), sample rate (Hz), early time (s). [Early / total energy](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/clarity.yaml); not percent.
- [`amplitude_ratio_from_db`](#amplitude_ratio_from_db): returns amplitude ratio; inputs level (dB). [Inverse of 20 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml).
- [`db_difference`](#db_difference): returns source level (dB); inputs total, background (dB). [Energy subtraction](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml); total must exceed background.
- [`db_from_amplitude_ratio`](#db_from_amplitude_ratio): returns level (dB); inputs amplitude ratio. [20 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml); positive ratio.
- [`db_from_power_ratio`](#db_from_power_ratio): returns level (dB); inputs power ratio. [10 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml); positive ratio.
- [`db_mean`](#db_mean): returns energy mean (dB); inputs levels (dB). [Energy average](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml), not arithmetic mean of dB.
- [`db_sum`](#db_sum): returns combined level (dB); inputs levels (dB). [Energy sum](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml) of incoherent sources.
- [`power_ratio_from_db`](#power_ratio_from_db): returns power ratio; inputs level (dB). [Inverse of 10 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml).
- [`decay_time`](#decay_time): returns reverberation time (s); inputs impulse samples (relative amplitude), sample rate (Hz), `DecayRange`, scratch. [EDT, T20 or T30](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/decay.yaml), extrapolated to 60 dB.
- [`decay_time_between`](#decay_time_between): returns reverberation time (s); inputs impulse samples (relative amplitude), sample rate (Hz), start/end (dB), scratch. [Chosen fit range](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/decay.yaml), extrapolated to 60 dB.
- [`schroeder_decay`](#schroeder_decay): returns `()`; writes decay curve (dB); inputs impulse samples (relative amplitude), mutable output. [Backward energy integration](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/decay.yaml); output at least as long as impulse.
- [`equivalent_level`](#equivalent_level): returns Leq (dB re reference); inputs pressures, reference (Pa). [Mean-square pressure level](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml); equally spaced samples.
- [`exceedance_level`](#exceedance_level): returns Ln (dB); inputs mutable levels (dB), exceedance (%). [Nearest rank](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml); sorts largest first in place.
- [`exposure_level`](#exposure_level): returns SEL (dB re reference² × 1 s); inputs pressures (Pa), sample rate (Hz), reference (Pa). [Integrated sound exposure](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml).
- [`exposure_level_from_leq`](#exposure_level_from_leq): returns SEL (dB re reference² × 1 s); inputs Leq (dB), duration (s). [Leq + duration correction](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml).
- [`critical_frequency`](#critical_frequency): returns coincidence frequency (Hz); inputs sound speed (m/s), thickness (m), Young modulus (Pa), density (kg/m³), Poisson ratio. [Thin-plate bending wave relation](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/partition.yaml).
- [`mass_law_diffuse`](#mass_law_diffuse): returns transmission loss (dB); inputs surface mass (kg/m²), frequency (Hz), impedance (rayl), limit angle (rad). [Diffuse field](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/partition.yaml) up to the limit angle.
- [`mass_law_normal`](#mass_law_normal): returns transmission loss (dB); inputs surface mass (kg/m²), frequency (Hz), impedance (rayl). [Limp wall at normal incidence](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/partition.yaml).
- [`absorption_area`](#absorption_area): returns equivalent absorption area (m²); inputs surface areas (m²), absorption coefficients. [Sum of area × coefficient](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml).
- [`eyring_reverberation_time`](#eyring_reverberation_time): returns reverberation time (s); inputs volume (m³), surface area (m²), mean coefficient, speed (m/s), attenuation (m⁻¹). [Eyring](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml); logarithmic absorption area.
- [`mean_absorption_coefficient`](#mean_absorption_coefficient): returns mean coefficient; inputs surface areas (m²), absorption coefficients. [Area-weighted mean](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml).
- [`millington_reverberation_time`](#millington_reverberation_time): returns reverberation time (s); inputs volume (m³), areas (m²), coefficients, speed (m/s), attenuation (m⁻¹). [Millington](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml); individual surface logarithms.
- [`sabine_reverberation_time`](#sabine_reverberation_time): returns reverberation time (s); inputs volume (m³), absorption area (m²), speed (m/s), attenuation (m⁻¹). [Sabine](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml); air term is 4 × attenuation × volume.
- [`a_weighting`](#a_weighting): returns A correction (dB); inputs frequency (Hz). [IEC 61672-1 equations](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/weighting.yaml); frequency-domain value.
- [`c_weighting`](#c_weighting): returns C correction (dB); inputs frequency (Hz). [IEC 61672-1 equations](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/weighting.yaml); frequency-domain value.
- [`frequency_weighting`](#frequency_weighting): returns A, C or Z correction (dB); inputs `Weighting`, frequency (Hz). [Z returns zero](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/weighting.yaml); frequency still checked.

Each example below is the body of a function that returns `Result<(), Error>`. The text block after each example is its printed result.

- [Excel XLL](docs/excel-xll.md)

### `air_density`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:**

```rust
pub fn air_density<T: Float>(
    temperature: T,
    pressure: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `T` (`f32` or `f64`) | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `T` (`f32` or `f64`) | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. Do not use gauge pressure. |

- **Result:** `T` (`f32` or `f64`). Density in kilograms per cubic metre (kg/m³).
- **Errors:**

- `Error::InvalidInput`: The temperature or the pressure is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::air_density;
let rho = air_density(293.15_f64, 101_325.0)?;
println!("{rho:.4} kg/m3");
```

```text
1.2041 kg/m3
```

- **Method:** It uses the ideal-gas rule for dry air.

### `characteristic_impedance_air`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:**

```rust
pub fn characteristic_impedance_air<T: Float>(
    temperature: T,
    pressure: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `T` (`f32` or `f64`) | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `T` (`f32` or `f64`) | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). Impedance in rayl (Pa s/m).
- **Errors:**

- `Error::InvalidInput`: The temperature or the pressure is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::characteristic_impedance_air;
let z = characteristic_impedance_air(293.15_f64, 101_325.0)?;
println!("{z:.2} rayl");
```

```text
413.29 rayl
```

- **Method:** It multiplies the air density by the speed of sound.

### `speed_of_sound_air`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:**

```rust
pub fn speed_of_sound_air<T: Float>(temperature: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `T` (`f32` or `f64`) | K | air temperature in kelvin (K). | Finite and greater than 0. Add 273.15 to a Celsius value. |

- **Result:** `T` (`f32` or `f64`). Speed of sound in metres per second (m/s).
- **Errors:**

- `Error::InvalidInput`: The temperature is not a finite number or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::speed_of_sound_air;
let c = speed_of_sound_air(293.15_f64)?;
println!("{c:.2} m/s");
```

```text
343.24 m/s
```

- **Method:** It uses the ideal-gas rule for dry air.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:**

```rust
pub fn wavelength<T: Float>(speed: T, frequency: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `T` (`f32` or `f64`) | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `frequency` | `T` (`f32` or `f64`) | Hz | frequency in Hz. | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). Wavelength in metres (m) when the inputs are in m/s and Hz.
- **Errors:**

- `Error::InvalidInput`: The speed or the frequency is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::wavelength;
let lambda = wavelength(343.0_f64, 1000.0)?;
println!("{lambda:.3} m");
```

```text
0.343 m
```

- **Method:** It divides the speed by the frequency.

### `band_edges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:**

```rust
pub fn band_edges<T: Float>(
    fraction: u32,
    index: i32,
) -> Result<Band<T>, Error>
```

`Band<T>` is a public struct with three public fields: `lower`, `centre` and `upper`. Each field is a frequency in Hz of type `T`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `u32` | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `index` | `i32` | none | the band number. | Any whole number. |

- **Result:** `Band<T>`. A band with three values in Hz: `lower`, `centre` and `upper`. Fields: `lower` (Hz), `centre` (Hz) and `upper` (Hz), each of type `T`.
- **Errors:**

- `Error::InvalidInput`: `fraction` is 0. Correct the input that the error names.
- `Error::NoValue`: the function also fails when one value is not finite or is too small for the float type. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::band_edges;
let band = band_edges::<f64>(3, 0)?;
println!("{:.2} {:.2} {:.2}", band.lower, band.centre, band.upper);
```

```text
891.25 1000.00 1122.02
```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

### `band_index`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:**

```rust
pub fn band_index<T: Float>(
    fraction: u32,
    frequency: T,
) -> Result<i32, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `u32` | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `frequency` | `T` (`f32` or `f64`) | Hz | the frequency in Hz. | Finite and greater than 0. |

- **Result:** `i32`. The band number, a whole number.
- **Errors:**

- `Error::InvalidInput`: `fraction` is 0, or the frequency is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the band number does not fit in a 32-bit whole number or an edge is not usable. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::band_index;
let index = band_index::<f64>(3, 1000.0)?;
println!("{index}");
```

```text
0
```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### `exact_centre_frequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:**

```rust
pub fn exact_centre_frequency<T: Float>(
    fraction: u32,
    index: i32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `u32` | none | the band size as a part of an octave. | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
| `index` | `i32` | none | the band number. | Any whole number. Band 0 is at or near 1000 Hz. |

- **Result:** `T` (`f32` or `f64`). The exact centre frequency in Hz.
- **Errors:**

- `Error::InvalidInput`: `fraction` is 0. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the frequency is not finite or is too small for the float type. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::exact_centre_frequency;
let centre = exact_centre_frequency::<f64>(3, 1)?;
println!("{centre:.2} Hz");
```

```text
1258.93 Hz
```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

### `centre_time`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:**

```rust
pub fn centre_time<T: Float>(
    impulse: &[T],
    sample_rate: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `T` (`f32` or `f64`) | Hz | samples each second, in Hz. | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). The centre time in seconds.
- **Errors:**

- `Error::InvalidInput`: `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::centre_time;
let rate = 1000.0_f64;
let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
let mut impulse = [0.0_f64; 1000];
let mut time = 0.0_f64;
for sample in &mut impulse {
    *sample = (-rate_of_fall * time).exp();
    time += 1.0 / rate;
}
let ts = centre_time(&impulse, rate)?;
println!("{ts:.4} s");
```

```text
0.0357 s
```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:**

```rust
pub fn clarity<T: Float>(
    impulse: &[T],
    sample_rate: T,
    early_time: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `T` (`f32` or `f64`) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `T` (`f32` or `f64`) | s | the end of the early part, in seconds (not milliseconds). | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). The clarity in dB.
- **Errors:**

- `Error::InvalidInput`: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0, or the early or late part has no energy. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::clarity;
let rate = 1000.0_f64;
let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
let mut impulse = [0.0_f64; 1000];
let mut time = 0.0_f64;
for sample in &mut impulse {
    *sample = (-rate_of_fall * time).exp();
    time += 1.0 / rate;
}
let c50 = clarity(&impulse, rate, 0.05)?;
println!("{c50:.2} dB");
```

```text
4.74 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:**

```rust
pub fn definition<T: Float>(
    impulse: &[T],
    sample_rate: T,
    early_time: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `T` (`f32` or `f64`) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `T` (`f32` or `f64`) | s | the end of the early part, in seconds. | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). A fraction from 0 to 1. It is not a percent.
- **Errors:**

- `Error::InvalidInput`: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::definition;
let rate = 1000.0_f64;
let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
let mut impulse = [0.0_f64; 1000];
let mut time = 0.0_f64;
for sample in &mut impulse {
    *sample = (-rate_of_fall * time).exp();
    time += 1.0 / rate;
}
let d50 = definition(&impulse, rate, 0.05)?;
println!("{d50:.4}");
```

```text
0.7488
```

- **Method:** It divides the early energy by the total energy.

### `amplitude_ratio_from_db`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:**

```rust
pub fn amplitude_ratio_from_db<T: Float>(level: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `T` (`f32` or `f64`) | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** `T` (`f32` or `f64`). The amplitude ratio, no unit.
- **Errors:**

- `Error::InvalidInput`: The level is not finite. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the ratio is too large for the float type. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::amplitude_ratio_from_db;
let ratio = amplitude_ratio_from_db(6.0_f64)?;
println!("{ratio:.3}");
```

```text
1.995
```

- **Method:** It computes 10 to the power of the level divided by 20.

### `db_difference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:**

```rust
pub fn db_difference<T: Float>(
    total: T,
    background: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total` | `T` (`f32` or `f64`) | dB | the level of source and background together, in dB. | Finite. |
| `background` | `T` (`f32` or `f64`) | dB | the level of the background alone, in dB. | Finite. It must be lower than `total`. |

- **Result:** `T` (`f32` or `f64`). The level of the source alone, in dB.
- **Errors:**

- `Error::InvalidInput`: An input is not finite. Correct the input that the error names.
- `Error::NoValue`: the function also fails when `total` is not greater than `background`. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::db_difference;
let source = db_difference(93.0_f64, 85.0)?;
println!("{source:.2} dB");
```

```text
92.25 dB
```

- **Method:** It subtracts the energy of the background from the energy of the total.

### `db_from_amplitude_ratio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:**

```rust
pub fn db_from_amplitude_ratio<T: Float>(ratio: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `T` (`f32` or `f64`) | none | amplitude divided by the reference amplitude. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** `T` (`f32` or `f64`). The level in dB.
- **Errors:**

- `Error::InvalidInput`: The ratio is negative or not finite. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the ratio is 0. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::db_from_amplitude_ratio;
let level = db_from_amplitude_ratio(2.0_f64)?;
println!("{level:.3} dB");
```

```text
6.021 dB
```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

### `db_from_power_ratio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:**

```rust
pub fn db_from_power_ratio<T: Float>(ratio: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `T` (`f32` or `f64`) | none | power divided by the reference power. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** `T` (`f32` or `f64`). The level in dB.
- **Errors:**

- `Error::InvalidInput`: The ratio is negative or not finite. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the ratio is 0. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::db_from_power_ratio;
let level = db_from_power_ratio(2.0_f64)?;
println!("{level:.3} dB");
```

```text
3.010 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

### `db_mean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:**

```rust
pub fn db_mean<T: Float>(levels: &[T]) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `&[T]` | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. |

- **Result:** `T` (`f32` or `f64`). The mean level in dB.
- **Errors:**

- `Error::InvalidInput`: The list is empty or has a value that is not finite. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::db_mean;
let mean = db_mean(&[80.0_f64, 90.0])?;
println!("{mean:.2} dB");
```

```text
87.40 dB
```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `db_sum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:**

```rust
pub fn db_sum<T: Float>(levels: &[T]) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `&[T]` | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. A negative level is allowed. |

- **Result:** `T` (`f32` or `f64`). The total level in dB.
- **Errors:**

- `Error::InvalidInput`: The list is empty or has a value that is not finite. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::db_sum;
let total = db_sum(&[90.0_f64, 90.0])?;
println!("{total:.2} dB");
```

```text
93.01 dB
```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

### `power_ratio_from_db`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:**

```rust
pub fn power_ratio_from_db<T: Float>(level: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `T` (`f32` or `f64`) | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** `T` (`f32` or `f64`). The power ratio, no unit.
- **Errors:**

- `Error::InvalidInput`: The level is not finite. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the ratio is too large for the float type. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::power_ratio_from_db;
let ratio = power_ratio_from_db(3.0_f64)?;
println!("{ratio:.3}");
```

```text
1.995
```

- **Method:** It computes 10 to the power of the level divided by 10.

### `decay_time`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:**

```rust
pub fn decay_time<T: Float>(
    impulse: &[T],
    sample_rate: T,
    range: DecayRange,
    scratch: &mut [T],
) -> Result<T, Error>
```

`DecayRange` is a public enum. Its values are `EarlyDecay` (fit from 0 to -10 dB), `T20` (-5 to -25 dB) and `T30` (-5 to -35 dB). The enum can get more values in a later release. The method `levels_db()` gives the start and end levels in dB.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `T` (`f32` or `f64`) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `range` | `DecayRange` | none | `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB). | none |
| `scratch` | `&mut [T]` | same as impulse | a working list. | It must be as long as `impulse` or longer. |

- **Result:** `T` (`f32` or `f64`). The reverberation time in seconds.
- **Errors:**

- `Error::InvalidInput`: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::{DecayRange, decay_time};
let rate = 1000.0_f64;
let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
let mut impulse = [0.0_f64; 1000];
let mut time = 0.0_f64;
for sample in &mut impulse {
    *sample = (-rate_of_fall * time).exp();
    time += 1.0 / rate;
}
let mut scratch = [0.0_f64; 1000];
// `decay_time` is withdrawn: it returns an error; use `decay_time_between`.
let result = decay_time(&impulse, rate, DecayRange::T30, &mut scratch);
assert!(result.is_err());
println!("withdrawn");
```

```text
withdrawn
```

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `decay_time_between`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:**

```rust
pub fn decay_time_between<T: Float>(
    impulse: &[T],
    sample_rate: T,
    start_db: T,
    end_db: T,
    scratch: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. |
| `sample_rate` | `T` (`f32` or `f64`) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `start_db` | `T` (`f32` or `f64`) | dB | the level where the fit starts, in dB. | Finite and 0 or less. |
| `end_db` | `T` (`f32` or `f64`) | dB | the level where the fit ends, in dB. | Finite and lower than `start_db`. |
| `scratch` | `&mut [T]` | same as impulse | a working list. | It must be as long as `impulse` or longer. |

- **Result:** `T` (`f32` or `f64`). The reverberation time in seconds.
- **Errors:**

- `Error::InvalidInput`: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db`. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::decay_time_between;
let rate = 1000.0_f64;
let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
let mut impulse = [0.0_f64; 1000];
let mut time = 0.0_f64;
for sample in &mut impulse {
    *sample = (-rate_of_fall * time).exp();
    time += 1.0 / rate;
}
let mut scratch = [0.0_f64; 1000];
let t = decay_time_between(&impulse, rate, -5.0, -25.0, &mut scratch)?;
println!("{t:.3} s");
```

```text
0.500 s
```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### `schroeder_decay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:**

```rust
pub fn schroeder_decay<T: Float>(
    impulse: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
| `out` | `&mut [T]` | dB | an empty list for the result. | It must be as long as `impulse` or longer. |

- **Result:** `()`. Nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.
- **Errors:**

- `Error::InvalidInput`: `impulse` is empty or has a value that is not finite, or `out` is too short. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::schroeder_decay;
let impulse = [1.0_f64, 0.5, 0.25, 0.125];
let mut curve = [0.0_f64; 4];
schroeder_decay(&impulse, &mut curve)?;
println!(
    "{:.2} {:.2} {:.2} {:.2}",
    curve[0], curve[1], curve[2], curve[3]
);
```

```text
0.00 -6.07 -12.30 -19.29
```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `equivalent_level`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:**

```rust
pub fn equivalent_level<T: Float>(
    pressures: &[T],
    reference: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `&[T]` | same as reference (for example Pa) | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. A negative sample is allowed. |
| `reference` | `T` (`f32` or `f64`) | same as pressures (for example Pa) | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). The level (Leq) in dB.
- **Errors:**

- `Error::InvalidInput`: `pressures` is empty or not finite, or `reference` is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::equivalent_level;
let pressures = [0.02_f64, -0.02, 0.02, -0.02];
let leq = equivalent_level(&pressures, 0.00002)?;
println!("{leq:.2} dB");
```

```text
60.00 dB
```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exceedance_level`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:**

```rust
pub fn exceedance_level<T: Float>(
    levels: &mut [T],
    percent: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `&mut [T]` | dB | a list of measured levels in dB. | At least one value. Each value is finite. The function sorts this list in place, largest first. |
| `percent` | `T` (`f32` or `f64`) | % | the percent of time, from 0 to 100. | Finite. Give 10 for 10 percent, not 0.1. |

- **Result:** `T` (`f32` or `f64`). The level in dB.
- **Errors:**

- `Error::InvalidInput`: `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100. Correct the input that the error names.
- The list does not change when the function gives an error.

- **Example:**

```rust
use ricemath_acoustics::exceedance_level;
let mut levels = [
    60.0_f64, 72.0, 65.0, 80.0, 55.0, 70.0, 62.0, 68.0, 75.0, 58.0,
];
let l10 = exceedance_level(&mut levels, 10.0)?;
println!("{l10:.1} dB");
```

```text
80.0 dB
```

- **Method:** It sorts the levels and picks the one at the nearest rank.

### `exposure_level`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:**

```rust
pub fn exposure_level<T: Float>(
    pressures: &[T],
    sample_rate: T,
    reference: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `&[T]` | same as reference (for example Pa) | sound pressure samples, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. |
| `sample_rate` | `T` (`f32` or `f64`) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `reference` | `T` (`f32` or `f64`) | same as pressures (for example Pa) | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). The sound exposure level (SEL) in dB.
- **Errors:**

- `Error::InvalidInput`: `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when all samples are 0. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::exposure_level;
let pressures = [0.02_f64, -0.02, 0.02, -0.02];
let sel = exposure_level(&pressures, 4.0, 0.00002)?;
println!("{sel:.2} dB");
```

```text
60.00 dB
```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposure_level_from_leq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:**

```rust
pub fn exposure_level_from_leq<T: Float>(
    leq: T,
    duration: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leq` | `T` (`f32` or `f64`) | dB | the average level in dB. | Finite. |
| `duration` | `T` (`f32` or `f64`) | s | the time of the event in seconds. | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). The sound exposure level in dB.
- **Errors:**

- `Error::InvalidInput`: `leq` is not finite, or `duration` is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::exposure_level_from_leq;
let sel = exposure_level_from_leq(70.0_f64, 60.0)?;
println!("{sel:.2} dB");
```

```text
87.78 dB
```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `critical_frequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:**

```rust
pub fn critical_frequency<T: Float>(
    speed: T,
    thickness: T,
    young_modulus: T,
    density: T,
    poisson_ratio: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `T` (`f32` or `f64`) | m/s | speed of sound in the air, in m/s. | Finite and greater than 0. |
| `thickness` | `T` (`f32` or `f64`) | m | plate thickness in metres (not millimetres). | Finite and greater than 0. |
| `young_modulus` | `T` (`f32` or `f64`) | Pa | stiffness of the material in pascal (Pa). | Finite and greater than 0. |
| `density` | `T` (`f32` or `f64`) | kg/m³ | density of the material in kg/m³. | Finite and greater than 0. |
| `poisson_ratio` | `T` (`f32` or `f64`) | none | how much the material gets thinner when you stretch it. | No unit. Finite, from 0 up to but not including 1. |

- **Result:** `T` (`f32` or `f64`). The critical frequency in Hz.
- **Errors:**

- `Error::InvalidInput`: An input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::critical_frequency;
let fc = critical_frequency(343.0_f64, 0.012, 3.0e9, 800.0, 0.3)?;
println!("{fc:.1} Hz");
```

```text
2662.7 Hz
```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### `mass_law_diffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:**

```rust
pub fn mass_law_diffuse<T: Float>(
    surface_mass: T,
    frequency: T,
    impedance: T,
    limit_angle: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `T` (`f32` or `f64`) | kg/m² | mass of the wall for each square metre, in kg/m². | Finite and greater than 0. |
| `frequency` | `T` (`f32` or `f64`) | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | `T` (`f32` or `f64`) | rayl | impedance of the air in rayl. | Finite and greater than 0. |
| `limit_angle` | `T` (`f32` or `f64`) | rad | the largest angle of the sound to the wall, in radians (not degrees). | Finite, greater than 0 and at most pi/2. |

- **Result:** `T` (`f32` or `f64`). Transmission loss in dB.
- **Errors:**

- `Error::InvalidInput`: An input is not finite or is 0 or less, or the angle is above pi/2. Correct the input that the error names.
- `Error::NoValue`: the function also fails when an inner value or the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::mass_law_diffuse;
let tl = mass_law_diffuse(10.0_f64, 500.0, 413.0, 1.2)?;
println!("{tl:.2} dB");
```

```text
27.93 dB
```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `mass_law_normal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:**

```rust
pub fn mass_law_normal<T: Float>(
    surface_mass: T,
    frequency: T,
    impedance: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `T` (`f32` or `f64`) | kg/m² | mass of the wall for each square metre, in kg/m². | Finite and greater than 0. |
| `frequency` | `T` (`f32` or `f64`) | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | `T` (`f32` or `f64`) | rayl | impedance of the air in rayl. | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). Transmission loss in dB.
- **Errors:**

- `Error::InvalidInput`: An input is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when an inner value or the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::mass_law_normal;
let tl = mass_law_normal(10.0_f64, 500.0, 413.0)?;
println!("{tl:.2} dB");
```

```text
31.61 dB
```

- **Method:** It uses the mass law for a limp wall at normal incidence.

### `absorption_area`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:**

```rust
pub fn absorption_area<T: Float>(
    areas: &[T],
    coefficients: &[T],
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `&[T]` | m² (one unit) | the area of each surface, for example in m². | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `&[T]` | none | the absorption coefficient of each surface. | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

- **Result:** `T` (`f32` or `f64`). The absorption area in the same unit as the areas (for example m²).
- **Errors:**

- `Error::InvalidInput`: A list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the sum is not finite. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::absorption_area;
let area = absorption_area(&[40.0_f64, 30.0, 30.0], &[0.1, 0.3, 0.05])?;
println!("{area:.2} m2");
```

```text
14.50 m2
```

- **Method:** It multiplies each area by its coefficient and adds the results.

### `eyring_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:**

```rust
pub fn eyring_reverberation_time<T: Float>(
    volume: T,
    surface_area: T,
    mean_coefficient: T,
    speed: T,
    attenuation: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `T` (`f32` or `f64`) | m³ | room volume in m³. | Finite and greater than 0. |
| `surface_area` | `T` (`f32` or `f64`) | m² | total area of all room surfaces in m². | Finite and greater than 0. |
| `mean_coefficient` | `T` (`f32` or `f64`) | none | mean absorption coefficient. | Finite and from 0 to 1. |
| `speed` | `T` (`f32` or `f64`) | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `T` (`f32` or `f64`) | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `T` (`f32` or `f64`). Reverberation time in seconds. A coefficient of 1 gives 0.
- **Errors:**

- `Error::InvalidInput`: An input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative. Correct the input that the error names.
- `Error::NoValue`: the function also fails when there is no absorption at all or the result is not finite. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::eyring_reverberation_time;
let t = eyring_reverberation_time(200.0_f64, 100.0, 0.145, 343.0, 0.0)?;
println!("{t:.3} s");
```

```text
2.057 s
```

- **Method:** It uses the Eyring formula.

### `mean_absorption_coefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:**

```rust
pub fn mean_absorption_coefficient<T: Float>(
    areas: &[T],
    coefficients: &[T],
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `&[T]` | m² (one unit) | the area of each surface, in one unit. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `&[T]` | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** `T` (`f32` or `f64`). The mean coefficient, from 0 to 1, no unit.
- **Errors:**

- `Error::InvalidInput`: A list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the total area is 0 or the result is not finite. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::mean_absorption_coefficient;
let mean = mean_absorption_coefficient(
    &[40.0_f64, 30.0, 30.0],
    &[0.1, 0.3, 0.05],
)?;
println!("{mean:.4}");
```

```text
0.1450
```

- **Method:** It divides the absorption area by the total area.

### `millington_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:**

```rust
pub fn millington_reverberation_time<T: Float>(
    volume: T,
    areas: &[T],
    coefficients: &[T],
    speed: T,
    attenuation: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `T` (`f32` or `f64`) | m³ | room volume in m³. | Finite and greater than 0. |
| `areas` | `&[T]` | m² | the area of each surface in m². | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `&[T]` | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |
| `speed` | `T` (`f32` or `f64`) | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `T` (`f32` or `f64`) | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `T` (`f32` or `f64`). Reverberation time in seconds.
- **Errors:**

- `Error::InvalidInput`: An input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input that the error names.
- `Error::NoValue`: the function also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::millington_reverberation_time;
let t = millington_reverberation_time(
    200.0_f64,
    &[40.0, 30.0, 30.0],
    &[0.1, 0.3, 0.05],
    343.0,
    0.0,
)?;
println!("{t:.3} s");
```

```text
1.958 s
```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### `sabine_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:**

```rust
pub fn sabine_reverberation_time<T: Float>(
    volume: T,
    absorption_area: T,
    speed: T,
    attenuation: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `T` (`f32` or `f64`) | m³ | room volume in m³. | Finite and greater than 0. |
| `absorption_area` | `T` (`f32` or `f64`) | m² | absorption area in m². | Finite and 0 or more. |
| `speed` | `T` (`f32` or `f64`) | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `T` (`f32` or `f64`) | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `T` (`f32` or `f64`). Reverberation time in seconds.
- **Errors:**

- `Error::InvalidInput`: An input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative. Correct the input that the error names.
- `Error::NoValue`: the function also fails when there is no absorption at all or the result is not finite. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::sabine_reverberation_time;
let t = sabine_reverberation_time(200.0_f64, 14.5, 343.0, 0.0)?;
println!("{t:.3} s");
```

```text
2.222 s
```

- **Method:** It uses the Sabine formula.

### `a_weighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:**

```rust
pub fn a_weighting<T: Float>(frequency: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `T` (`f32` or `f64`) | Hz | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). The A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:**

- `Error::InvalidInput`: The frequency is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::a_weighting;
let a = a_weighting(100.0_f64)?;
println!("{a:.2} dB");
```

```text
-19.14 dB
```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

### `c_weighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:**

```rust
pub fn c_weighting<T: Float>(frequency: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `T` (`f32` or `f64`) | Hz | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** `T` (`f32` or `f64`). The C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:**

- `Error::InvalidInput`: The frequency is not finite or is 0 or less. Correct the input that the error names.
- `Error::NoValue`: the function also fails when the result is not a finite number. Check that the inputs can give a result.

- **Example:**

```rust
use ricemath_acoustics::c_weighting;
let c = c_weighting(100.0_f64)?;
println!("{c:.2} dB");
```

```text
-0.30 dB
```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequency_weighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:**

```rust
pub fn frequency_weighting<T: Float>(
    weighting: Weighting,
    frequency: T,
) -> Result<T, Error>
```

`Weighting` is a public enum with the values `A`, `C` and `Z`. The enum can get more values in a later release.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `Weighting` | none | `A`, `C` or `Z`. | none |
| `frequency` | `T` (`f32` or `f64`) | Hz | frequency in Hz. | Finite and greater than 0. This is also true for Z. |

- **Result:** `T` (`f32` or `f64`). The correction in dB. For Z it is exactly 0.
- **Errors:**

- `Error::InvalidInput`: The frequency is not finite or is 0 or less, also for Z. Correct the input that the error names.
- `Error::NoValue`: for A and C, the function also fails when the result is not a finite number.

- **Example:**

```rust
use ricemath_acoustics::{Weighting, frequency_weighting};
let z = frequency_weighting(Weighting::Z, 100.0_f64)?;
let a = frequency_weighting(Weighting::A, 100.0_f64)?;
println!("{z:.1} {a:.2}");
```

```text
0.0 -19.14
```

- **Method:** It calls the A function, the C function or returns 0 for Z.

## Errors

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
It has two variants:

- `InvalidInput { name, reason }`: an argument is not valid. `name` is the first invalid argument. The check order is the signature order.
- `NoValue { reason }`: the inputs are valid, but the function cannot return the quantity.

`InvalidInput` happens in these cases:

- Inputs must be finite.
- Required slices must not be empty. Room area and coefficient slices must have equal lengths.
- These inputs must be positive: temperature, pressure, sound speed, frequency, reference pressure, sample rate, duration, room volume and partition material dimensions.
- Room areas and attenuation must be zero or more. Absorption coefficients lie in [0, 1].
- The band fraction must be at least 1.
- The exceedance percent lies in [0, 100]. The diffuse limit angle lies in (0, π/2]. The Poisson ratio lies in [0, 1).
- Decay fits require end < start ≤ 0 dB. The scratch buffer must be at least as long as the impulse.

`NoValue` happens in these cases:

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
The [specifications](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/) give the exact rules of each function.

## Number types

The sealed `Float` trait supports `f32` and `f64`.
Select the type with an input suffix such as `90.0_f32`, or with a generic argument such as `band_edges::<f64>`.
The library allocates nothing. The caller supplies the decay buffers.
Impulse responses must start at the direct sound.
The crate has no noise compensation and no truncation correction.
Band and weighting functions return values. They are not digital filters.

For `no_std`, set `default-features = false` on the dependency. All transcendental math uses `libm`.
The tests check this mode on the host. The build for `thumbv7em-none-eabihf` runs when that target is installed.

## Feature `simd`

The feature `simd` is off by default. Turn it on in `Cargo.toml`:
```toml
ricemath-acoustics = { version = "0.1", features = ["simd"] }
```
It adds AVX2 on x86-64 with `std`, and NEON on ARM64, to `ricemath_acoustics::batch`. Each element has the same bits as the scalar function. Only the vector code uses `unsafe`. Without `simd`, the crate forbids `unsafe`. Speed varies; see [the measurements](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/benchmarks.md).

## Numbers with an uncertainty

If an input is a measurement with a spread, give it as a value and a standard deviation. The call has the same name with the suffix `_u`:

```rust
use ricemath_acoustics::speed_of_sound_air;
use ricemath_acoustics::air::speed_of_sound_air_u;
use ricemath_acoustics::uncertain::Measured;
let plain = speed_of_sound_air(293.15_f64).unwrap(); // 343.236
let t = Measured::new(293.15_f64, 0.5).unwrap();
let u = speed_of_sound_air_u(t).unwrap(); // 343.236 m/s +/- 0.293 m/s
```

The value is the same as in the plain call. See the [guide](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json) covers the functions that have reference rows. Each entry gives the row count and the largest error.
The 35 release functions have `f64` and `f32` rows. The loudness and recording functions have `f64` rows only.
A row is one call with one expected result.

- The first check compares each result with a high-precision calculation (60 decimal digits) in Python. A second high-precision calculation, written in a different way, must agree with the first.
- The second check compares 566 `f64` results and 539 `f32` results with the Python package `acoustics` or with numpy.
- Decay, clarity and diffuse mass law have no package to compare with. The high-precision calculation covers them. Exceedance levels have no package comparison either.
- Rust tests check properties, for example round trips, neighbouring bands that share an edge, and scale changes.

A number passes when the difference from the expected value is at most k × eps × scale. Here eps is the smallest step of the float type. The scale and k belong to each row. The largest k is 64 for `f64` and 256 for `f32`.
The largest error in the report is 14.563 for `f64` (function `band_edges`) and 33.236 for `f32` (function `band_edges`). These numbers are in units of eps × scale. They are not in units of the last place.
These checks describe the test data. They do not guarantee the accuracy for every input.
The report has no comparison against standard tables and no speed measurement.

## Sources

Note: only `decay_time` is withdrawn (it returns an error; use `decay_time_between`). Seventeen functions returned on 2026-12-26 with free sources. See [docs/WITHDRAWN.md](docs/WITHDRAWN.md).

The methods are standard physics and maths: the logarithm rules of the decibel, the ideal gas law for dry air, the energy rules for Leq and SEL, Schroeder backward integration for the decay curve, and the Sabine, Eyring and Millington room formulas.
The band rule is published in Martin and others 2021 (JASA Express Letters 1, 081201). The A and C curves are published in Owusu-Ansah 1976, Hedegaard 1997, NBS Technical Note 931 and NASA CR-3406. The same rules are also in IEC 61260-1 and IEC 61672-1, which were not read. The decay and clarity functions use the ideas of ISO 3382-1.
The author did not read ISO 3382-1 or the Schroeder paper. These pages do not claim conformance or certification.
The author wrote the code new from the mathematics. The author did not read or copy the code of any other acoustics library.
The test values come from the Python libraries mpmath, numpy and `acoustics` (all BSD-3-Clause). The test data generator calls them. It does not copy their code.
[PROVENANCE.md](https://github.com/ricemath/ricemath-acoustics/blob/main/PROVENANCE.md) lists each source with its licence, and the citation table with its Read column.

Licence of this crate: MIT OR Apache-2.0, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-acoustics/blob/main/Cargo.toml).

## Release notes

Newest first. This list shows what a Rust user can see. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md) has the notes for all languages.

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch` with `speed_of_sound_air_batch`, `air_density_batch`, `characteristic_impedance_air_batch` and `wavelength_batch`. Each one runs its function for many inputs in one call. Each result has the same bits as one call of the function. `batch_kernel` tells you which kernel runs.
- No change to the other functions or their results.

### Rust 0.1.1 (2026-12-08)

- The same 35 functions as 0.1.0.

### Rust 0.1.0 (2026-12-07)

First release on crates.io as `ricemath-acoustics`.

- Decibel arithmetic: `db_from_power_ratio`, `db_from_amplitude_ratio`, `power_ratio_from_db`, `amplitude_ratio_from_db`, `db_sum`, `db_mean`, `db_difference`.
- Dry air: `speed_of_sound_air`, `air_density`, `characteristic_impedance_air`, `wavelength`.
- Frequency bands: `exact_centre_frequency`, `band_edges`, `band_index`.
- Frequency weighting: `a_weighting`, `c_weighting`, `frequency_weighting` (A, C and Z).
- Sound levels: `equivalent_level`, `exposure_level`, `exposure_level_from_leq`, `exceedance_level`.
- Room reverberation: `absorption_area`, `mean_absorption_coefficient`, `sabine_reverberation_time`, `eyring_reverberation_time`, `millington_reverberation_time`, with air absorption.
- Decay from an impulse response: `schroeder_decay`, `decay_time`, `decay_time_between` (EDT, T20, T30 and your own range).
- Clarity: `clarity`, `definition`, `centre_time`.
- Walls: `mass_law_normal`, `mass_law_diffuse`, `critical_frequency`.
- Every function works with `f32` and `f64` and returns a `Result`.
- The library does not allocate memory and has no unsafe code. It works without the standard library (`no_std`). Its only dependency is `libm`.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
