# ricemath-acoustics

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

## Install

```sh
cargo add ricemath-acoustics
```

Or add this line to the `[dependencies]` table of `Cargo.toml`:

```toml
ricemath-acoustics = "0.1"
```

- The crate is on [crates.io](https://crates.io/crates/ricemath-acoustics). The latest release is 0.1.1 (2026-12-08).
- The crate needs Rust 1.85 or newer. It uses the 2024 edition.
- It runs on any platform that Rust supports. It has no operating system code. The tests also build it for `thumbv7em-none-eabihf` (a bare-metal ARM target) when that target is installed.
- For `no_std`, set `default-features = false` on the dependency.
- Rust code imports the crate as `ricemath_acoustics`:

```rust
use ricemath_acoustics::{Error, db_sum};
```

- `no_std` when you disable the default feature `std`.
- No allocation: the caller supplies the decay buffers.
- No unsafe code (`#![forbid(unsafe_code)]`).
- Each function accepts `f32` and `f64`.
- All transcendental math uses `libm`.
- Each function returns `Result<_, Error>`.

## Quick start

This program adds two sound levels and prints the result.
The levels are in decibels (dB). The sources are incoherent, so the library adds their energy.

```rust
use ricemath_acoustics::{Error, db_sum};

fn main() -> Result<(), Error> {
    let total = db_sum(&[90.0_f64, 90.0])?;
    println!("Two 90 dB sources give {total:.2} dB.");
    Ok(())
}
```

Output:

```text
Two 90 dB sources give 93.01 dB.
```

This program gives a wrong input to a function. The function returns an error. It does not return a wrong number.
`db_sum` needs at least one level, so an empty list is an error.

```rust
use ricemath_acoustics::db_sum;

fn main() {
    match db_sum::<f64>(&[]) {
        Ok(total) => println!("Total: {total} dB."),
        Err(error) => println!("Error: {error}"),
    }
}
```

Output:

```text
Error: invalid input levels: must not be empty
```

## Words to know

- **Decibel (dB):** a unit for how strong a sound is, on a scale that grows slowly. Ten times more power adds 10 dB.
- **Level:** a sound strength in decibels, compared to a reference value.
- **Reference:** the fixed value that a level is compared to. For sound pressure in air it is 20 micropascals.
- **Pressure:** the small push of the air that your ear senses. Its unit is the pascal (Pa).
- **Frequency:** how many times each second a sound wave repeats. Its unit is the hertz (Hz). A high frequency sounds high.
- **Wavelength:** the distance in metres between two equal points of a sound wave.
- **Octave band:** a group of frequencies from one frequency to double that frequency. A third-octave band is narrower: three of them fill one octave.
- **Band edge:** the lowest or the highest frequency of a band.
- **Centre frequency:** the frequency in the middle of a band.
- **Frequency weighting (A, C, Z):** a correction in dB that makes a meter hear like a person. A follows quiet hearing. C follows loud hearing. Z adds nothing.
- **Leq (equivalent level):** the steady level that has the same sound energy as a changing sound.
- **SEL (sound exposure level):** the total sound energy of an event, shown as the level of a one-second sound.
- **Exceedance level (Ln):** the level that the sound is louder than for n percent of the time.
- **Impulse response:** the list of numbers that a room gives back after a short loud click.
- **Sample rate:** how many numbers each second an audio signal has. Its unit is Hz.
- **Reverberation time:** the time that a sound needs to fall by 60 dB in a room. It is the length of the echo.
- **Decay curve:** a line that shows how fast the sound energy in a room falls.
- **EDT, T20, T30:** three ways to measure reverberation time, from different parts of the decay curve.
- **Absorption coefficient:** a number from 0 to 1 for a surface. 0 means it reflects all sound. 1 means it takes in all sound.
- **Absorption area:** the surface area times its absorption coefficient, added for all surfaces.
- **Sabine, Eyring, Millington:** three methods to find the reverberation time of a room from its absorption.
- **Clarity (C50, C80):** how much early sound there is compared to late sound. It shows how clear speech or music is.
- **Definition (D50):** the part of the sound energy that comes early, as a fraction from 0 to 1.
- **Centre time:** the average arrival time of the sound energy.
- **Transmission loss:** how many dB a wall removes from the sound that goes through it.
- **Mass law:** the rule that a heavier wall stops more sound.
- **Critical frequency:** the frequency where a thin plate lets more sound through than the mass law says.
- **Impedance:** how much the air resists the movement of sound. Its unit is the rayl.

## Functions

The crate has 63 public functions: 35 release functions (the validated set) and 28 extensions.
Each function is public in its module.
The crate root re-exports the 35 functions of the index below. This page describes these 35.
The 28 extension functions have documentation in their modules. Use the module path to call them, for example `ricemath_acoustics::room::critical_distance`.
Every function returns `Result<_, Error>`.
Each function calculates in its own float type.
The module documentation gives the policy of each function, with the D45 single-rounding rule for `f32`.

Units are SI. The wavelength, room and partition formulas also accept other consistent unit systems.
Ratios, coefficients, band fractions and indices have no dimension.
Pressure levels use a reference that you choose, in the same units as the pressures.

Every function takes a generic float type `T`. Use `f32` or `f64`. The signatures below show `T`, and the examples use `f64`.
Each example is the body of a function that returns `Result<(), Error>`, so that `?` works. The text under an example is its real printed result.

| Function | Returns (units) | Main inputs (units) | Note / specification |
|---|---|---|---|
| [`air_density`](#air_density) | Dry-air density (kg/m³) | Temperature (K), pressure (Pa) | [Ideal gas](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml); no humidity. |
| [`characteristic_impedance_air`](#characteristic_impedance_air) | Impedance (rayl = Pa s/m) | Temperature (K), pressure (Pa) | [Dry-air density × sound speed](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml). |
| [`speed_of_sound_air`](#speed_of_sound_air) | Sound speed (m/s) | Temperature (K) | [Dry ideal gas](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml). |
| [`wavelength`](#wavelength) | Wavelength (m) | Speed (m/s), frequency (Hz) | [Speed / frequency](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/air.yaml). |
| [`band_edges`](#band_edges) | `Band<T>`: lower, centre, upper (Hz) | Fraction b, band index | [Exact base-10 1/b-octave band](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/bands.yaml). |
| [`band_index`](#band_index) | Band index (`i32`) | Fraction b, frequency (Hz) | [Lower edge inclusive, upper exclusive](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/bands.yaml). |
| [`exact_centre_frequency`](#exact_centre_frequency) | Band centre (Hz) | Fraction b, band index | [Reference 1000 Hz](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/bands.yaml); no nominal-frequency table. |
| [`centre_time`](#centre_time) | Energy-weighted time (s) | Impulse samples (relative amplitude), sample rate (Hz) | [Time origin at direct sound](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/clarity.yaml). |
| [`clarity`](#clarity) | C50 / C80 (dB) | Impulse samples (relative amplitude), sample rate (Hz), early time (s) | [Early/late energy ratio](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/clarity.yaml). |
| [`definition`](#definition) | D50 (fraction) | Impulse samples (relative amplitude), sample rate (Hz), early time (s) | [Early / total energy](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/clarity.yaml); not percent. |
| [`amplitude_ratio_from_db`](#amplitude_ratio_from_db) | Amplitude ratio | Level (dB) | [Inverse of 20 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml). |
| [`db_difference`](#db_difference) | Source level (dB) | Total, background (dB) | [Energy subtraction](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml); total must exceed background. |
| [`db_from_amplitude_ratio`](#db_from_amplitude_ratio) | Level (dB) | Amplitude ratio | [20 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml); positive ratio. |
| [`db_from_power_ratio`](#db_from_power_ratio) | Level (dB) | Power ratio | [10 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml); positive ratio. |
| [`db_mean`](#db_mean) | Energy mean (dB) | Levels (dB) | [Energy average](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml), not arithmetic mean of dB. |
| [`db_sum`](#db_sum) | Combined level (dB) | Levels (dB) | [Energy sum](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml) of incoherent sources. |
| [`power_ratio_from_db`](#power_ratio_from_db) | Power ratio | Level (dB) | [Inverse of 10 log10](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/db.yaml). |
| [`decay_time`](#decay_time) | Reverberation time (s) | Impulse samples (relative amplitude), sample rate (Hz), `DecayRange`, scratch | [EDT, T20 or T30](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/decay.yaml), extrapolated to 60 dB. |
| [`decay_time_between`](#decay_time_between) | Reverberation time (s) | Impulse samples (relative amplitude), sample rate (Hz), start/end (dB), scratch | [Chosen fit range](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/decay.yaml), extrapolated to 60 dB. |
| [`schroeder_decay`](#schroeder_decay) | `()`; writes decay curve (dB) | Impulse samples (relative amplitude), mutable output | [Backward energy integration](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/decay.yaml); output at least as long as impulse. |
| [`equivalent_level`](#equivalent_level) | Leq (dB re reference) | Pressures, reference (Pa) | [Mean-square pressure level](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml); equally spaced samples. |
| [`exceedance_level`](#exceedance_level) | Ln (dB) | Mutable levels (dB), exceedance (%) | [Nearest rank](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml); sorts largest first in place. |
| [`exposure_level`](#exposure_level) | SEL (dB re reference² × 1 s) | Pressures (Pa), sample rate (Hz), reference (Pa) | [Integrated sound exposure](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml). |
| [`exposure_level_from_leq`](#exposure_level_from_leq) | SEL (dB re reference² × 1 s) | Leq (dB), duration (s) | [Leq + duration correction](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/levels.yaml). |
| [`critical_frequency`](#critical_frequency) | Coincidence frequency (Hz) | Sound speed (m/s), thickness (m), Young modulus (Pa), density (kg/m³), Poisson ratio | [Thin-plate bending wave relation](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/partition.yaml). |
| [`mass_law_diffuse`](#mass_law_diffuse) | Transmission loss (dB) | Surface mass (kg/m²), frequency (Hz), impedance (rayl), limit angle (rad) | [Diffuse field](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/partition.yaml) up to the limit angle. |
| [`mass_law_normal`](#mass_law_normal) | Transmission loss (dB) | Surface mass (kg/m²), frequency (Hz), impedance (rayl) | [Limp wall at normal incidence](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/partition.yaml). |
| [`absorption_area`](#absorption_area) | Equivalent absorption area (m²) | Surface areas (m²), absorption coefficients | [Sum of area × coefficient](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml). |
| [`eyring_reverberation_time`](#eyring_reverberation_time) | Reverberation time (s) | Volume (m³), surface area (m²), mean coefficient, speed (m/s), attenuation (m⁻¹) | [Eyring](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml); logarithmic absorption area. |
| [`mean_absorption_coefficient`](#mean_absorption_coefficient) | Mean coefficient | Surface areas (m²), absorption coefficients | [Area-weighted mean](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml). |
| [`millington_reverberation_time`](#millington_reverberation_time) | Reverberation time (s) | Volume (m³), areas (m²), coefficients, speed (m/s), attenuation (m⁻¹) | [Millington](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml); individual surface logarithms. |
| [`sabine_reverberation_time`](#sabine_reverberation_time) | Reverberation time (s) | Volume (m³), absorption area (m²), speed (m/s), attenuation (m⁻¹) | [Sabine](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/room.yaml); air term is 4 × attenuation × volume. |
| [`a_weighting`](#a_weighting) | A correction (dB) | Frequency (Hz) | [IEC 61672-1 equations](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/weighting.yaml); frequency-domain value. |
| [`c_weighting`](#c_weighting) | C correction (dB) | Frequency (Hz) | [IEC 61672-1 equations](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/weighting.yaml); frequency-domain value. |
| [`frequency_weighting`](#frequency_weighting) | A, C or Z correction (dB) | `Weighting`, frequency (Hz) | [Z returns zero](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/weighting.yaml); frequency still checked. |

### `speed_of_sound_air`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:**

```rust
pub fn speed_of_sound_air<T: Float>(temperature: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `T` | K | air temperature in kelvin (K). | Finite and greater than 0. Add 273.15 to a Celsius value. |

- **Result:** speed of sound in metres per second (m/s).
- **Errors:**
  - `Error::InvalidInput`. Cause: the temperature is not a finite number or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{speed_of_sound_air};
let c = speed_of_sound_air(293.15_f64)?;
println!("{c:.2} m/s");
```

Output:

```text
343.24 m/s
```

- **Method:** It uses the ideal-gas rule for dry air.

### `air_density`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:**

```rust
pub fn air_density<T: Float>(temperature: T, pressure: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `T` | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `T` | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. Do not use gauge pressure. |

- **Result:** density in kilograms per cubic metre (kg/m^3).
- **Errors:**
  - `Error::InvalidInput`. Cause: the temperature or the pressure is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{air_density};
let rho = air_density(293.15_f64, 101_325.0)?;
println!("{rho:.4} kg/m^3");
```

Output:

```text
1.2041 kg/m^3
```

- **Method:** It uses the ideal-gas rule for dry air.

### `characteristic_impedance_air`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:**

```rust
pub fn characteristic_impedance_air<T: Float>(temperature: T, pressure: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `T` | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `T` | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. |

- **Result:** impedance in rayl (Pa s/m).
- **Errors:**
  - `Error::InvalidInput`. Cause: the temperature or the pressure is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{characteristic_impedance_air};
let z = characteristic_impedance_air(293.15_f64, 101_325.0)?;
println!("{z:.2} rayl");
```

Output:

```text
413.29 rayl
```

- **Method:** It multiplies the air density by the speed of sound.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:**

```rust
pub fn wavelength<T: Float>(speed: T, frequency: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `T` | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `frequency` | `T` | Hz | frequency in Hz. | Finite and greater than 0. |

- **Result:** wavelength in metres (m) when the inputs are in m/s and Hz.
- **Errors:**
  - `Error::InvalidInput`. Cause: the speed or the frequency is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{wavelength};
let lambda = wavelength(343.0_f64, 1000.0)?;
println!("{lambda:.3} m");
```

Output:

```text
0.343 m
```

- **Method:** It divides the speed by the frequency.

### `exact_centre_frequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:**

```rust
pub fn exact_centre_frequency<T: Float>(fraction: u32, index: i32) -> Result<T, Error>
//! pub fn band_edges<T: Float>(fraction: u32, index: i32) -> Result<Band<T>, Error>
//! pub fn band_index<T: Float>(fraction: u32, frequency: T) -> Result<i32, Error>
//! ```
//!
//! `fraction` is `b` of a `1/b`-octave band (1 for octaves, 3 for third octaves); `index` is
//! the band number `x`, with band 0 at the reference frequency 1000 (hertz). The octave ratio
//! is `G = 10^(3/10)`. The exact mid-band frequency is `1000 G^(x/b)` for an odd `b` and
//! `1000 G^((2x + 1)/(2b))` for an even `b`; the band edges are the mid-band frequency times
//! `G^(-1/(2b))` and `G^(1/(2b))`. `Band` is `crate::Band` (`src/types.rs`).
//!
//! Inputs, checked first in the order of the arguments: `fraction` at least 1, else
//! `Error::InvalidInput` `"fraction"`; `frequency` finite and greater than 0, else
//! `Error::InvalidInput` `"frequency"` (`crate::error::check_positive`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `bf = T::from_u32(fraction)`, `xf = T::from_i32(index)`:
//!
//! ```text
//! odd b:   p = (3 xf) / (10 bf)
//! even b:  p = (3 (2 xf + 1)) / (20 bf)
//! h = 3 / (20 bf)
//! centre = 1000 exp10(p);   lower = 1000 exp10(p - h);   upper = 1000 exp10(p + h)
//! ```
//!
//! A result that is not finite or is below `T::MIN_POSITIVE` gives `Error::NoValue` (for
//! `band_edges`: any of the three fields). `band_index`: `t = ((10 bf) / 3) log10(frequency /
//! 1000)`; `x0 = floor(t + 1/2)` for an odd `b`, `x0 = floor(t)` for an even `b`, with
//! `Float::floor_to_i32` (`None` gives `Error::NoValue`); then the edges of bands `x0` and
//! `x0 + 1` by the method above: `frequency < lower(x0)` gives `x0 - 1`,
//! `frequency >= lower(x0 + 1)` gives `x0 + 1`, else `x0` (an overflow of the `i32`, or no
//! value for the edges of either band, gives `Error::NoValue`). A band holds its own lower
//! edge; the upper edge is not used, because the rounded upper edge of a band and the rounded
//! lower edge of the next band can overlap or leave a gap.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `u32` | none (part of an octave) | the band size as a part of an octave. | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
| `index` | `i32` | none (band number) | the band number. | Any whole number. Band 0 is at or near 1000 Hz. |

- **Result:** the exact centre frequency in Hz.
- **Errors:**
  - `Error::InvalidInput`. Cause: `fraction` is 0. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the frequency is not finite or is too small for the float type. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{exact_centre_frequency};
let f = exact_centre_frequency::<f64>(3, 1)?;
println!("{f:.2} Hz");
```

Output:

```text
1258.93 Hz
```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

### `band_edges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:**

```rust
pub fn band_edges<T: Float>(fraction: u32, index: i32) -> Result<Band<T>, Error>
//! pub fn band_index<T: Float>(fraction: u32, frequency: T) -> Result<i32, Error>
//! ```
//!
//! `fraction` is `b` of a `1/b`-octave band (1 for octaves, 3 for third octaves); `index` is
//! the band number `x`, with band 0 at the reference frequency 1000 (hertz). The octave ratio
//! is `G = 10^(3/10)`. The exact mid-band frequency is `1000 G^(x/b)` for an odd `b` and
//! `1000 G^((2x + 1)/(2b))` for an even `b`; the band edges are the mid-band frequency times
//! `G^(-1/(2b))` and `G^(1/(2b))`. `Band` is `crate::Band` (`src/types.rs`).
//!
//! Inputs, checked first in the order of the arguments: `fraction` at least 1, else
//! `Error::InvalidInput` `"fraction"`; `frequency` finite and greater than 0, else
//! `Error::InvalidInput` `"frequency"` (`crate::error::check_positive`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `bf = T::from_u32(fraction)`, `xf = T::from_i32(index)`:
//!
//! ```text
//! odd b:   p = (3 xf) / (10 bf)
//! even b:  p = (3 (2 xf + 1)) / (20 bf)
//! h = 3 / (20 bf)
//! centre = 1000 exp10(p);   lower = 1000 exp10(p - h);   upper = 1000 exp10(p + h)
//! ```
//!
//! A result that is not finite or is below `T::MIN_POSITIVE` gives `Error::NoValue` (for
//! `band_edges`: any of the three fields). `band_index`: `t = ((10 bf) / 3) log10(frequency /
//! 1000)`; `x0 = floor(t + 1/2)` for an odd `b`, `x0 = floor(t)` for an even `b`, with
//! `Float::floor_to_i32` (`None` gives `Error::NoValue`); then the edges of bands `x0` and
//! `x0 + 1` by the method above: `frequency < lower(x0)` gives `x0 - 1`,
//! `frequency >= lower(x0 + 1)` gives `x0 + 1`, else `x0` (an overflow of the `i32`, or no
//! value for the edges of either band, gives `Error::NoValue`). A band holds its own lower
//! edge; the upper edge is not used, because the rounded upper edge of a band and the rounded
//! lower edge of the next band can overlap or leave a gap.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `u32` | none (part of an octave) | the band size as a part of an octave. | A whole number of 1 or more. |
| `index` | `i32` | none (band number) | the band number. | Any whole number. |

- **Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**Struct `Band<T>`:** the result. Its public fields are `lower` (the lower band edge, in Hz), `centre` (the exact centre frequency, in Hz) and `upper` (the upper band edge, in Hz). The struct implements `Clone`, `Copy`, `Debug` and `PartialEq`.
- **Errors:**
  - `Error::InvalidInput`. Cause: `fraction` is 0. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: one value is not finite or is too small for the float type. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{band_edges};
let band = band_edges::<f64>(3, 0)?;
println!("{:.2} / {:.2} / {:.2} Hz", band.lower, band.centre, band.upper);
```

Output:

```text
891.25 / 1000.00 / 1122.02 Hz
```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

### `band_index`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:**

```rust
pub fn band_index<T: Float>(fraction: u32, frequency: T) -> Result<i32, Error>
//! ```
//!
//! `fraction` is `b` of a `1/b`-octave band (1 for octaves, 3 for third octaves); `index` is
//! the band number `x`, with band 0 at the reference frequency 1000 (hertz). The octave ratio
//! is `G = 10^(3/10)`. The exact mid-band frequency is `1000 G^(x/b)` for an odd `b` and
//! `1000 G^((2x + 1)/(2b))` for an even `b`; the band edges are the mid-band frequency times
//! `G^(-1/(2b))` and `G^(1/(2b))`. `Band` is `crate::Band` (`src/types.rs`).
//!
//! Inputs, checked first in the order of the arguments: `fraction` at least 1, else
//! `Error::InvalidInput` `"fraction"`; `frequency` finite and greater than 0, else
//! `Error::InvalidInput` `"frequency"` (`crate::error::check_positive`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `bf = T::from_u32(fraction)`, `xf = T::from_i32(index)`:
//!
//! ```text
//! odd b:   p = (3 xf) / (10 bf)
//! even b:  p = (3 (2 xf + 1)) / (20 bf)
//! h = 3 / (20 bf)
//! centre = 1000 exp10(p);   lower = 1000 exp10(p - h);   upper = 1000 exp10(p + h)
//! ```
//!
//! A result that is not finite or is below `T::MIN_POSITIVE` gives `Error::NoValue` (for
//! `band_edges`: any of the three fields). `band_index`: `t = ((10 bf) / 3) log10(frequency /
//! 1000)`; `x0 = floor(t + 1/2)` for an odd `b`, `x0 = floor(t)` for an even `b`, with
//! `Float::floor_to_i32` (`None` gives `Error::NoValue`); then the edges of bands `x0` and
//! `x0 + 1` by the method above: `frequency < lower(x0)` gives `x0 - 1`,
//! `frequency >= lower(x0 + 1)` gives `x0 + 1`, else `x0` (an overflow of the `i32`, or no
//! value for the edges of either band, gives `Error::NoValue`). A band holds its own lower
//! edge; the upper edge is not used, because the rounded upper edge of a band and the rounded
//! lower edge of the next band can overlap or leave a gap.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `u32` | none (part of an octave) | the band size as a part of an octave. | A whole number of 1 or more. |
| `frequency` | `T` | Hz | the frequency in Hz. | Finite and greater than 0. |

- **Result:** the band number, a whole number.
- **Errors:**
  - `Error::InvalidInput`. Cause: `fraction` is 0, or the frequency is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the band number does not fit in a 32-bit whole number or an edge is not usable. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{band_index};
let index = band_index(3, 500.0_f64)?;
println!("band {index}");
```

Output:

```text
band -3
```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### `db_from_power_ratio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:**

```rust
pub fn db_from_power_ratio<T: Float>(ratio: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `T` | none | power divided by the reference power. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** the level in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: the ratio is negative or not finite. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the ratio is 0. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{db_from_power_ratio};
let level = db_from_power_ratio(100.0_f64)?;
println!("{level:.2} dB");
```

Output:

```text
20.00 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

### `db_from_amplitude_ratio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:**

```rust
pub fn db_from_amplitude_ratio<T: Float>(ratio: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `T` | none | amplitude divided by the reference amplitude. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** the level in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: the ratio is negative or not finite. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the ratio is 0. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{db_from_amplitude_ratio};
let level = db_from_amplitude_ratio(2.0_f64)?;
println!("{level:.2} dB");
```

Output:

```text
6.02 dB
```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

### `power_ratio_from_db`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:**

```rust
pub fn power_ratio_from_db<T: Float>(level: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `T` | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** the power ratio, no unit.
- **Errors:**
  - `Error::InvalidInput`. Cause: the level is not finite. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the ratio is too large for the float type. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{power_ratio_from_db};
let ratio = power_ratio_from_db(3.0_f64)?;
println!("{ratio:.3}");
```

Output:

```text
1.995
```

- **Method:** It computes 10 to the power of the level divided by 10.

### `amplitude_ratio_from_db`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:**

```rust
pub fn amplitude_ratio_from_db<T: Float>(level: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `T` | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** the amplitude ratio, no unit.
- **Errors:**
  - `Error::InvalidInput`. Cause: the level is not finite. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the ratio is too large for the float type. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{amplitude_ratio_from_db};
let ratio = amplitude_ratio_from_db(6.0_f64)?;
println!("{ratio:.3}");
```

Output:

```text
1.995
```

- **Method:** It computes 10 to the power of the level divided by 20.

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

- **Result:** the total level in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: the list is empty or has a value that is not finite. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{db_sum};
let total = db_sum(&[90.0_f64, 84.0])?;
println!("{total:.2} dB");
```

Output:

```text
90.97 dB
```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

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

- **Result:** the mean level in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: the list is empty or has a value that is not finite. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{db_mean};
let mean = db_mean(&[90.0_f64, 84.0])?;
println!("{mean:.2} dB");
```

Output:

```text
87.96 dB
```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `db_difference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:**

```rust
pub fn db_difference<T: Float>(total: T, background: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total` | `T` | dB | the level of source and background together, in dB. | Finite. |
| `background` | `T` | dB | the level of the background alone, in dB. | Finite. It must be lower than `total`. |

- **Result:** the level of the source alone, in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: an input is not finite. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: `total` is not greater than `background`. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{db_difference};
let source = db_difference(91.0_f64, 84.0)?;
println!("{source:.2} dB");
```

Output:

```text
90.03 dB
```

- **Method:** It subtracts the energy of the background from the energy of the total.

### `schroeder_decay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:**

```rust
pub fn schroeder_decay<T: Float>(impulse: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn decay_time<T: Float>(impulse: &[T], sample_rate: T, range: DecayRange, scratch: &mut [T]) -> Result<T, Error>
//! pub fn decay_time_between<T: Float>(impulse: &[T], sample_rate: T, start_db: T, end_db: T, scratch: &mut [T]) -> Result<T, Error>
//! ```
//!
//! `DecayRange` is `crate::DecayRange` (`src/types.rs`; `levels_db` gives its start and end
//! level). The impulse response starts at the direct sound: the caller removes the samples
//! before it. The decay curve (energy decay curve) is `EDC_i = 10 log10(sum_
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
| `out` | `&mut [T]` | dB | an empty list for the result. | It must be as long as `impulse` or longer. |

- **Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.
- **Errors:**
  - `Error::InvalidInput`. Cause: `impulse` is empty or has a value that is not finite, or `out` is too short. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{schroeder_decay};
let mut impulse = [0.0_f64; 400];
for (i, sample) in impulse.iter_mut().enumerate() {
    *sample = 0.98_f64.powi(i as i32);
}
let sample_rate = 1000.0; // Hz
let mut curve = [0.0_f64; 400];
schroeder_decay(&impulse, &mut curve)?;
println!("{:.2} dB, {:.2} dB, {:.2} dB", curve[0], curve[100], curve[200]);
```

Output:

```text
0.00 dB, -17.55 dB, -35.10 dB
```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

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
//! pub fn decay_time_between<T: Float>(impulse: &[T], sample_rate: T, start_db: T, end_db: T, scratch: &mut [T]) -> Result<T, Error>
//! ```
//!
//! `DecayRange` is `crate::DecayRange` (`src/types.rs`; `levels_db` gives its start and end
//! level). The impulse response starts at the direct sound: the caller removes the samples
//! before it. The decay curve (energy decay curve) is `EDC_i = 10 log10(sum_
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `T` | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `range` | `DecayRange` | none | `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB). | — |
| `scratch` | `&mut [T]` | same as impulse | a working list. | It must be as long as `impulse` or longer. |

- **Result:** the reverberation time in seconds.

**Enum `DecayRange`:** the part of the decay curve for the fit. The variants are `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) and `T30` (-5 to -35 dB).
- **Errors:**
  - `Error::InvalidInput`. Cause: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{DecayRange, decay_time};
let mut impulse = [0.0_f64; 400];
for (i, sample) in impulse.iter_mut().enumerate() {
    *sample = 0.98_f64.powi(i as i32);
}
let sample_rate = 1000.0; // Hz
let mut scratch = [0.0_f64; 400];
let t20 = decay_time(&impulse, sample_rate, DecayRange::T20, &mut scratch)?;
println!("T20 {t20:.3} s");
```

Output:

```text
T20 0.342 s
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
//! ```
//!
//! `DecayRange` is `crate::DecayRange` (`src/types.rs`; `levels_db` gives its start and end
//! level). The impulse response starts at the direct sound: the caller removes the samples
//! before it. The decay curve (energy decay curve) is `EDC_i = 10 log10(sum_
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. |
| `sample_rate` | `T` | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `start_db` | `T` | dB | the level where the fit starts, in dB. | Finite and 0 or less. |
| `end_db` | `T` | dB | the level where the fit ends, in dB. | Finite and lower than `start_db`. |
| `scratch` | `&mut [T]` | same as impulse | a working list. | It must be as long as `impulse` or longer. |

- **Result:** the reverberation time in seconds.
- **Errors:**
  - `Error::InvalidInput`. Cause: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db`. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{decay_time_between};
let mut impulse = [0.0_f64; 400];
for (i, sample) in impulse.iter_mut().enumerate() {
    *sample = 0.98_f64.powi(i as i32);
}
let sample_rate = 1000.0; // Hz
let mut scratch = [0.0_f64; 400];
let t = decay_time_between(&impulse, sample_rate, -5.0, -20.0, &mut scratch)?;
println!("{t:.3} s");
```

Output:

```text
0.342 s
```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### `equivalent_level`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:**

```rust
pub fn equivalent_level<T: Float>(pressures: &[T], reference: T) -> Result<T, Error>
//! pub fn exposure_level<T: Float>(pressures: &[T], sample_rate: T, reference: T) -> Result<T, Error>
//! pub fn exposure_level_from_leq<T: Float>(leq: T, duration: T) -> Result<T, Error>
//! pub fn exceedance_level<T: Float>(levels: &mut [T], percent: T) -> Result<T, Error>
//! ```
//!
//! Definitions: `Leq = 10 log10((1/n) sum p_i^2 / reference^2)`; `SEL = 10 log10((sum p_i^2 /
//! sample_rate) / (reference^2 T0))` with `T0 = 1` second (the sample rate in hertz);
//! `exposure_level_from_leq = leq + 10 log10(duration / T0)` (duration in seconds); the
//! exceedance level `Ln` (`n = percent`) is the level that `percent` per cent of the levels
//! reach or pass, by the nearest-rank rule below. `exceedance_level` reorders the slice (it
//! sorts it, largest first); it allocates nothing.
//!
//! Inputs, checked first in the order of the arguments: `pressures` and `levels`
//! (`crate::error::check_slice`: not empty, each value finite); `reference`, `sample_rate`
//! and `duration` finite and greater than 0 (`crate::error::check_positive`); `leq` finite
//! (`crate::error::check_finite`); `percent` finite, at least 0 and at most 100, else
//! `Error::InvalidInput` `"percent"`. Pressures that are all 0 give `Error::NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! m = max |p_i|;  s = sum of (p_i / m) (p_i / m), plain sum in slice order;  n = count (sum of 1)
//! Leq = 20 log10(m / reference) + 10 log10(s / n)
//! SEL = 20 log10(m / reference) + 10 log10(s / sample_rate)
//! exposure_level_from_leq = leq + 10 log10(duration)
//! Ln: sort the levels largest first (sort_unstable_by with total_cmp);
//!     r = the smallest integer r >= 1 with 100 r >= percent n (count r up from 1, in T);
//!     the level at rank r (1-based)
//! ```
//!
//! Scaling by `m` keeps every square finite: a pressure of 1e20 in `f32` has a square above
//! the largest `f32`. Each result goes through `crate::error::value`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `&[T]` | Pa | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. A negative sample is allowed. |
| `reference` | `T` | Pa | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** the level (Leq) in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: `pressures` is empty or not finite, or `reference` is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{equivalent_level};
let pressures = [0.02_f64, -0.02, 0.02, -0.02]; // Pa
let leq = equivalent_level(&pressures, 0.000_02)?;
println!("{leq:.2} dB");
```

Output:

```text
60.00 dB
```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exposure_level`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:**

```rust
pub fn exposure_level<T: Float>(
    pressures: &[T],
    sample_rate: T,
    reference: T,
) -> Result<T, Error>
//! pub fn exposure_level_from_leq<T: Float>(leq: T, duration: T) -> Result<T, Error>
//! pub fn exceedance_level<T: Float>(levels: &mut [T], percent: T) -> Result<T, Error>
//! ```
//!
//! Definitions: `Leq = 10 log10((1/n) sum p_i^2 / reference^2)`; `SEL = 10 log10((sum p_i^2 /
//! sample_rate) / (reference^2 T0))` with `T0 = 1` second (the sample rate in hertz);
//! `exposure_level_from_leq = leq + 10 log10(duration / T0)` (duration in seconds); the
//! exceedance level `Ln` (`n = percent`) is the level that `percent` per cent of the levels
//! reach or pass, by the nearest-rank rule below. `exceedance_level` reorders the slice (it
//! sorts it, largest first); it allocates nothing.
//!
//! Inputs, checked first in the order of the arguments: `pressures` and `levels`
//! (`crate::error::check_slice`: not empty, each value finite); `reference`, `sample_rate`
//! and `duration` finite and greater than 0 (`crate::error::check_positive`); `leq` finite
//! (`crate::error::check_finite`); `percent` finite, at least 0 and at most 100, else
//! `Error::InvalidInput` `"percent"`. Pressures that are all 0 give `Error::NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! m = max |p_i|;  s = sum of (p_i / m) (p_i / m), plain sum in slice order;  n = count (sum of 1)
//! Leq = 20 log10(m / reference) + 10 log10(s / n)
//! SEL = 20 log10(m / reference) + 10 log10(s / sample_rate)
//! exposure_level_from_leq = leq + 10 log10(duration)
//! Ln: sort the levels largest first (sort_unstable_by with total_cmp);
//!     r = the smallest integer r >= 1 with 100 r >= percent n (count r up from 1, in T);
//!     the level at rank r (1-based)
//! ```
//!
//! Scaling by `m` keeps every square finite: a pressure of 1e20 in `f32` has a square above
//! the largest `f32`. Each result goes through `crate::error::value`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `&[T]` | Pa | sound pressure samples, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. |
| `sample_rate` | `T` | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `reference` | `T` | Pa | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** the sound exposure level (SEL) in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{exposure_level};
let pressures = [0.02_f64, -0.02, 0.02, -0.02]; // Pa
let sel = exposure_level(&pressures, 4.0, 0.000_02)?;
println!("{sel:.2} dB");
```

Output:

```text
60.00 dB
```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposure_level_from_leq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:**

```rust
pub fn exposure_level_from_leq<T: Float>(leq: T, duration: T) -> Result<T, Error>
//! pub fn exceedance_level<T: Float>(levels: &mut [T], percent: T) -> Result<T, Error>
//! ```
//!
//! Definitions: `Leq = 10 log10((1/n) sum p_i^2 / reference^2)`; `SEL = 10 log10((sum p_i^2 /
//! sample_rate) / (reference^2 T0))` with `T0 = 1` second (the sample rate in hertz);
//! `exposure_level_from_leq = leq + 10 log10(duration / T0)` (duration in seconds); the
//! exceedance level `Ln` (`n = percent`) is the level that `percent` per cent of the levels
//! reach or pass, by the nearest-rank rule below. `exceedance_level` reorders the slice (it
//! sorts it, largest first); it allocates nothing.
//!
//! Inputs, checked first in the order of the arguments: `pressures` and `levels`
//! (`crate::error::check_slice`: not empty, each value finite); `reference`, `sample_rate`
//! and `duration` finite and greater than 0 (`crate::error::check_positive`); `leq` finite
//! (`crate::error::check_finite`); `percent` finite, at least 0 and at most 100, else
//! `Error::InvalidInput` `"percent"`. Pressures that are all 0 give `Error::NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! m = max |p_i|;  s = sum of (p_i / m) (p_i / m), plain sum in slice order;  n = count (sum of 1)
//! Leq = 20 log10(m / reference) + 10 log10(s / n)
//! SEL = 20 log10(m / reference) + 10 log10(s / sample_rate)
//! exposure_level_from_leq = leq + 10 log10(duration)
//! Ln: sort the levels largest first (sort_unstable_by with total_cmp);
//!     r = the smallest integer r >= 1 with 100 r >= percent n (count r up from 1, in T);
//!     the level at rank r (1-based)
//! ```
//!
//! Scaling by `m` keeps every square finite: a pressure of 1e20 in `f32` has a square above
//! the largest `f32`. Each result goes through `crate::error::value`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leq` | `T` | dB | the average level in dB. | Finite. |
| `duration` | `T` | s | the time of the event in seconds. | Finite and greater than 0. |

- **Result:** the sound exposure level in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: `leq` is not finite, or `duration` is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{exposure_level_from_leq};
let sel = exposure_level_from_leq(60.0_f64, 100.0)?;
println!("{sel:.2} dB");
```

Output:

```text
80.00 dB
```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `exceedance_level`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:**

```rust
pub fn exceedance_level<T: Float>(levels: &mut [T], percent: T) -> Result<T, Error>
//! ```
//!
//! Definitions: `Leq = 10 log10((1/n) sum p_i^2 / reference^2)`; `SEL = 10 log10((sum p_i^2 /
//! sample_rate) / (reference^2 T0))` with `T0 = 1` second (the sample rate in hertz);
//! `exposure_level_from_leq = leq + 10 log10(duration / T0)` (duration in seconds); the
//! exceedance level `Ln` (`n = percent`) is the level that `percent` per cent of the levels
//! reach or pass, by the nearest-rank rule below. `exceedance_level` reorders the slice (it
//! sorts it, largest first); it allocates nothing.
//!
//! Inputs, checked first in the order of the arguments: `pressures` and `levels`
//! (`crate::error::check_slice`: not empty, each value finite); `reference`, `sample_rate`
//! and `duration` finite and greater than 0 (`crate::error::check_positive`); `leq` finite
//! (`crate::error::check_finite`); `percent` finite, at least 0 and at most 100, else
//! `Error::InvalidInput` `"percent"`. Pressures that are all 0 give `Error::NoValue`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! m = max |p_i|;  s = sum of (p_i / m) (p_i / m), plain sum in slice order;  n = count (sum of 1)
//! Leq = 20 log10(m / reference) + 10 log10(s / n)
//! SEL = 20 log10(m / reference) + 10 log10(s / sample_rate)
//! exposure_level_from_leq = leq + 10 log10(duration)
//! Ln: sort the levels largest first (sort_unstable_by with total_cmp);
//!     r = the smallest integer r >= 1 with 100 r >= percent n (count r up from 1, in T);
//!     the level at rank r (1-based)
//! ```
//!
//! Scaling by `m` keeps every square finite: a pressure of 1e20 in `f32` has a square above
//! the largest `f32`. Each result goes through `crate::error::value`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `&mut [T]` | dB | a list of measured levels in dB. | At least one value. Each value is finite. The function sorts this list in place, largest first. |
| `percent` | `T` | % | the percent of time, from 0 to 100. | Finite. Give 10 for 10 percent, not 0.1. |

- **Result:** the level in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100. Correct the input that the error names, so that it meets its limit in the table.
- **Example:**

```rust
use ricemath_acoustics::{exceedance_level};
let mut levels = [60.0_f64, 80.0, 70.0, 65.0, 75.0];
let l10 = exceedance_level(&mut levels, 10.0)?;
println!("{l10:.1} dB");
```

Output:

```text
80.0 dB
```

- **Method:** It sorts the levels and picks the one at the nearest rank.

### `mass_law_normal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:**

```rust
pub fn mass_law_normal<T: Float>(
    surface_mass: T,
    frequency: T,
    impedance: T,
) -> Result<T, Error>
//! pub fn mass_law_diffuse<T: Float>(surface_mass: T, frequency: T, impedance: T, limit_angle: T) -> Result<T, Error>
//! pub fn critical_frequency<T: Float>(speed: T, thickness: T, young_modulus: T, density: T, poisson_ratio: T) -> Result<T, Error>
//! ```
//!
//! A limp wall of surface mass `m` (kg/m^2) between two fluids of characteristic impedance
//! `Z` (rayl) at the frequency `f` (Hz): with `a = pi f m / Z`, the transmission coefficient at
//! the angle of incidence `theta` is `1 / (1 + (a cos theta)^2)`. The normal-incidence
//! transmission loss is `TL0 = 10 log10(1 + a^2)` dB. The diffuse-field transmission loss is
//! `-10 log10(tau)` with tau the average over incidence angles from 0 to `limit_angle`
//! (radians, weight `sin theta cos theta`), in closed form
//! `tau = ln((1 + a^2) / (1 + a^2 cos^2 theta_l)) / (a^2 sin^2 theta_l)`. The critical
//! frequency of a plate of thickness `h`, Young's modulus `E`, density `rho` and Poisson's
//! ratio `nu` in a fluid of sound speed `c` is `fc = (c^2 / (2 pi h)) sqrt(12 rho (1 - nu^2) / E)`.
//!
//! Inputs, checked first in the order of the arguments: `surface_mass`, `frequency`,
//! `impedance`, `speed`, `thickness`, `young_modulus`, `density` finite and greater than 0
//! (`crate::error::check_positive`); `limit_angle` finite, greater than 0 and at most
//! `T::PI * T::HALF`, else `Error::InvalidInput` `"limit_angle"`; `poisson_ratio` finite, at
//! least 0 and less than 1, else `Error::InvalidInput` `"poisson_ratio"`. `Error::NoValue`: a
//! value of `a`, `q` (below) or of the result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::TEN / T::LN_10`:
//!
//! ```text
//! a = ((pi f) m) / Z
//! TL0 = k ln_1p(a a)                         when a <= 1
//! TL0 = 20 log10(a) + k ln_1p(y y), y = 1/a,  when a > 1
//! diffuse: x = a sin(theta_l); y = a cos(theta_l); q = x x
//!   q < T::MIN_POSITIVE: 0;   else u = q / (1 + y y); tau = ln_1p(u) / q; TL = -10 log10(tau)
//! fc: w = (12 rho ((1 - nu) (1 + nu))) / E;   fc = ((c c) / ((2 pi) h)) sqrt(w)
//! ```
//!
//! The `ln_1p` forms keep a small transmission loss accurate (the textbook `log10(1 + a^2)`
//! cancels for a small `a`).

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `T` | kg/m² | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | `T` | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | `T` | rayl | impedance of the air in rayl. | Finite and greater than 0. |

- **Result:** transmission loss in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: an input is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: an inner value or the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{mass_law_normal};
let loss = mass_law_normal(10.0_f64, 1000.0, 413.5)?;
println!("{loss:.2} dB");
```

Output:

```text
37.61 dB
```

- **Method:** It uses the mass law for a limp wall at normal incidence.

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
//! pub fn critical_frequency<T: Float>(speed: T, thickness: T, young_modulus: T, density: T, poisson_ratio: T) -> Result<T, Error>
//! ```
//!
//! A limp wall of surface mass `m` (kg/m^2) between two fluids of characteristic impedance
//! `Z` (rayl) at the frequency `f` (Hz): with `a = pi f m / Z`, the transmission coefficient at
//! the angle of incidence `theta` is `1 / (1 + (a cos theta)^2)`. The normal-incidence
//! transmission loss is `TL0 = 10 log10(1 + a^2)` dB. The diffuse-field transmission loss is
//! `-10 log10(tau)` with tau the average over incidence angles from 0 to `limit_angle`
//! (radians, weight `sin theta cos theta`), in closed form
//! `tau = ln((1 + a^2) / (1 + a^2 cos^2 theta_l)) / (a^2 sin^2 theta_l)`. The critical
//! frequency of a plate of thickness `h`, Young's modulus `E`, density `rho` and Poisson's
//! ratio `nu` in a fluid of sound speed `c` is `fc = (c^2 / (2 pi h)) sqrt(12 rho (1 - nu^2) / E)`.
//!
//! Inputs, checked first in the order of the arguments: `surface_mass`, `frequency`,
//! `impedance`, `speed`, `thickness`, `young_modulus`, `density` finite and greater than 0
//! (`crate::error::check_positive`); `limit_angle` finite, greater than 0 and at most
//! `T::PI * T::HALF`, else `Error::InvalidInput` `"limit_angle"`; `poisson_ratio` finite, at
//! least 0 and less than 1, else `Error::InvalidInput` `"poisson_ratio"`. `Error::NoValue`: a
//! value of `a`, `q` (below) or of the result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::TEN / T::LN_10`:
//!
//! ```text
//! a = ((pi f) m) / Z
//! TL0 = k ln_1p(a a)                         when a <= 1
//! TL0 = 20 log10(a) + k ln_1p(y y), y = 1/a,  when a > 1
//! diffuse: x = a sin(theta_l); y = a cos(theta_l); q = x x
//!   q < T::MIN_POSITIVE: 0;   else u = q / (1 + y y); tau = ln_1p(u) / q; TL = -10 log10(tau)
//! fc: w = (12 rho ((1 - nu) (1 + nu))) / E;   fc = ((c c) / ((2 pi) h)) sqrt(w)
//! ```
//!
//! The `ln_1p` forms keep a small transmission loss accurate (the textbook `log10(1 + a^2)`
//! cancels for a small `a`).

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `T` | kg/m² | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | `T` | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | `T` | rayl | impedance of the air in rayl. | Finite and greater than 0. |
| `limit_angle` | `T` | rad | the largest angle of the sound to the wall, in radians (not degrees). | Finite, greater than 0 and at most pi/2. |

- **Result:** transmission loss in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: an input is not finite or is 0 or less, or the angle is above pi/2. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: an inner value or the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{mass_law_diffuse};
let loss = mass_law_diffuse(10.0_f64, 1000.0, 413.5, 1.3614)?;
println!("{loss:.2} dB");
```

Output:

```text
32.46 dB
```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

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
//! ```
//!
//! A limp wall of surface mass `m` (kg/m^2) between two fluids of characteristic impedance
//! `Z` (rayl) at the frequency `f` (Hz): with `a = pi f m / Z`, the transmission coefficient at
//! the angle of incidence `theta` is `1 / (1 + (a cos theta)^2)`. The normal-incidence
//! transmission loss is `TL0 = 10 log10(1 + a^2)` dB. The diffuse-field transmission loss is
//! `-10 log10(tau)` with tau the average over incidence angles from 0 to `limit_angle`
//! (radians, weight `sin theta cos theta`), in closed form
//! `tau = ln((1 + a^2) / (1 + a^2 cos^2 theta_l)) / (a^2 sin^2 theta_l)`. The critical
//! frequency of a plate of thickness `h`, Young's modulus `E`, density `rho` and Poisson's
//! ratio `nu` in a fluid of sound speed `c` is `fc = (c^2 / (2 pi h)) sqrt(12 rho (1 - nu^2) / E)`.
//!
//! Inputs, checked first in the order of the arguments: `surface_mass`, `frequency`,
//! `impedance`, `speed`, `thickness`, `young_modulus`, `density` finite and greater than 0
//! (`crate::error::check_positive`); `limit_angle` finite, greater than 0 and at most
//! `T::PI * T::HALF`, else `Error::InvalidInput` `"limit_angle"`; `poisson_ratio` finite, at
//! least 0 and less than 1, else `Error::InvalidInput` `"poisson_ratio"`. `Error::NoValue`: a
//! value of `a`, `q` (below) or of the result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `k = T::TEN / T::LN_10`:
//!
//! ```text
//! a = ((pi f) m) / Z
//! TL0 = k ln_1p(a a)                         when a <= 1
//! TL0 = 20 log10(a) + k ln_1p(y y), y = 1/a,  when a > 1
//! diffuse: x = a sin(theta_l); y = a cos(theta_l); q = x x
//!   q < T::MIN_POSITIVE: 0;   else u = q / (1 + y y); tau = ln_1p(u) / q; TL = -10 log10(tau)
//! fc: w = (12 rho ((1 - nu) (1 + nu))) / E;   fc = ((c c) / ((2 pi) h)) sqrt(w)
//! ```
//!
//! The `ln_1p` forms keep a small transmission loss accurate (the textbook `log10(1 + a^2)`
//! cancels for a small `a`).

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `T` | m/s | speed of sound in the air, in m/s. | Finite and greater than 0. |
| `thickness` | `T` | m | plate thickness in metres (not millimetres). | Finite and greater than 0. |
| `young_modulus` | `T` | Pa | stiffness of the material in pascal (Pa). | Finite and greater than 0. |
| `density` | `T` | kg/m³ | density of the material in kg/m^3. | Finite and greater than 0. |
| `poisson_ratio` | `T` | none | how much the material gets thinner when you stretch it. | No unit. Finite, from 0 up to but not including 1. |

- **Result:** the critical frequency in Hz.
- **Errors:**
  - `Error::InvalidInput`. Cause: an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{critical_frequency};
let f = critical_frequency(343.0_f64, 0.01, 2.0e11, 7800.0, 0.3)?;
println!("{f:.1} Hz");
```

Output:

```text
1221.9 Hz
```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### `absorption_area`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:**

```rust
pub fn absorption_area<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error>
//! pub fn mean_absorption_coefficient<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error>
//! pub fn sabine_reverberation_time<T: Float>(volume: T, absorption_area: T, speed: T, attenuation: T) -> Result<T, Error>
//! pub fn eyring_reverberation_time<T: Float>(volume: T, surface_area: T, mean_coefficient: T, speed: T, attenuation: T) -> Result<T, Error>
//! pub fn millington_reverberation_time<T: Float>(volume: T, areas: &[T], coefficients: &[T], speed: T, attenuation: T) -> Result<T, Error>
//! ```
//!
//! Units: any consistent set (for example cubic metres, square metres, metres per second and
//! 1/metre give seconds). `attenuation` is the power attenuation coefficient `m` of the air
//! (the air term is `4 m V`; 0 for none). `K = 24 ln 10` (the 60 dB decay of a diffuse field;
//! `K / c = 0.161` s/m at 343 m/s).
//!
//! ```text
//! A = sum S_i alpha_i                      mean coefficient = A / sum S_i
//! Sabine:      T = K V / (c (A + 4 m V))
//! Eyring:      T = K V / (c (-S ln(1 - alpha) + 4 m V))
//! Millington:  T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V))
//! ```
//!
//! Inputs, checked first in the order of the arguments: `areas` (`crate::error::check_slice`,
//! then each value at least 0, else `Error::InvalidInput` `"areas"`); `coefficients`
//! (`check_slice`, then the length of `areas`, then each value in `[0, 1]`, else
//! `Error::InvalidInput` `"coefficients"`); `volume`, `surface_area` and `speed` finite and
//! greater than 0 (`check_positive`); `absorption_area` and `attenuation` finite and at least 0
//! (`check_non_negative`); `mean_coefficient` finite in `[0, 1]`, else `Error::InvalidInput`
//! `"mean_coefficient"`. `Error::NoValue`: a sum of areas of 0 (mean coefficient), a
//! denominator of 0 (no absorption: an infinite time), a result that is not finite. A
//! coefficient of 1 gives an infinite equivalent area and a time of 0 (Eyring, Millington).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `K = T::from_f64(55.262_042_231_857_095)`; sums are plain
//! sums in slice order; the air term is `(4 m) V`; the Eyring and Millington areas use
//! `-S ln_1p(-alpha)` (the textbook `ln(1 - alpha)` loses all digits of a small coefficient);
//! the time is `(K V) / (c (A + air term))`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `&[T]` | m² | the area of each surface, for example in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `&[T]` | none | the absorption coefficient of each surface. | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

- **Result:** the absorption area in the same unit as the areas (for example m^2).
- **Errors:**
  - `Error::InvalidInput`. Cause: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the sum is not finite. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{absorption_area};
let area = absorption_area(&[80.0_f64, 120.0], &[0.1, 0.3])?;
println!("{area:.1} m^2");
```

Output:

```text
44.0 m^2
```

- **Method:** It multiplies each area by its coefficient and adds the results.

### `mean_absorption_coefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:**

```rust
pub fn mean_absorption_coefficient<T: Float>(areas: &[T], coefficients: &[T]) -> Result<T, Error>
//! pub fn sabine_reverberation_time<T: Float>(volume: T, absorption_area: T, speed: T, attenuation: T) -> Result<T, Error>
//! pub fn eyring_reverberation_time<T: Float>(volume: T, surface_area: T, mean_coefficient: T, speed: T, attenuation: T) -> Result<T, Error>
//! pub fn millington_reverberation_time<T: Float>(volume: T, areas: &[T], coefficients: &[T], speed: T, attenuation: T) -> Result<T, Error>
//! ```
//!
//! Units: any consistent set (for example cubic metres, square metres, metres per second and
//! 1/metre give seconds). `attenuation` is the power attenuation coefficient `m` of the air
//! (the air term is `4 m V`; 0 for none). `K = 24 ln 10` (the 60 dB decay of a diffuse field;
//! `K / c = 0.161` s/m at 343 m/s).
//!
//! ```text
//! A = sum S_i alpha_i                      mean coefficient = A / sum S_i
//! Sabine:      T = K V / (c (A + 4 m V))
//! Eyring:      T = K V / (c (-S ln(1 - alpha) + 4 m V))
//! Millington:  T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V))
//! ```
//!
//! Inputs, checked first in the order of the arguments: `areas` (`crate::error::check_slice`,
//! then each value at least 0, else `Error::InvalidInput` `"areas"`); `coefficients`
//! (`check_slice`, then the length of `areas`, then each value in `[0, 1]`, else
//! `Error::InvalidInput` `"coefficients"`); `volume`, `surface_area` and `speed` finite and
//! greater than 0 (`check_positive`); `absorption_area` and `attenuation` finite and at least 0
//! (`check_non_negative`); `mean_coefficient` finite in `[0, 1]`, else `Error::InvalidInput`
//! `"mean_coefficient"`. `Error::NoValue`: a sum of areas of 0 (mean coefficient), a
//! denominator of 0 (no absorption: an infinite time), a result that is not finite. A
//! coefficient of 1 gives an infinite equivalent area and a time of 0 (Eyring, Millington).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `K = T::from_f64(55.262_042_231_857_095)`; sums are plain
//! sums in slice order; the air term is `(4 m) V`; the Eyring and Millington areas use
//! `-S ln_1p(-alpha)` (the textbook `ln(1 - alpha)` loses all digits of a small coefficient);
//! the time is `(K V) / (c (A + air term))`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `&[T]` | m² | the area of each surface, in one unit. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `&[T]` | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** the mean coefficient, from 0 to 1, no unit.
- **Errors:**
  - `Error::InvalidInput`. Cause: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the total area is 0 or the result is not finite. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{mean_absorption_coefficient};
let mean = mean_absorption_coefficient(&[80.0_f64, 120.0], &[0.1, 0.3])?;
println!("{mean:.3}");
```

Output:

```text
0.220
```

- **Method:** It divides the absorption area by the total area.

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
//! pub fn eyring_reverberation_time<T: Float>(volume: T, surface_area: T, mean_coefficient: T, speed: T, attenuation: T) -> Result<T, Error>
//! pub fn millington_reverberation_time<T: Float>(volume: T, areas: &[T], coefficients: &[T], speed: T, attenuation: T) -> Result<T, Error>
//! ```
//!
//! Units: any consistent set (for example cubic metres, square metres, metres per second and
//! 1/metre give seconds). `attenuation` is the power attenuation coefficient `m` of the air
//! (the air term is `4 m V`; 0 for none). `K = 24 ln 10` (the 60 dB decay of a diffuse field;
//! `K / c = 0.161` s/m at 343 m/s).
//!
//! ```text
//! A = sum S_i alpha_i                      mean coefficient = A / sum S_i
//! Sabine:      T = K V / (c (A + 4 m V))
//! Eyring:      T = K V / (c (-S ln(1 - alpha) + 4 m V))
//! Millington:  T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V))
//! ```
//!
//! Inputs, checked first in the order of the arguments: `areas` (`crate::error::check_slice`,
//! then each value at least 0, else `Error::InvalidInput` `"areas"`); `coefficients`
//! (`check_slice`, then the length of `areas`, then each value in `[0, 1]`, else
//! `Error::InvalidInput` `"coefficients"`); `volume`, `surface_area` and `speed` finite and
//! greater than 0 (`check_positive`); `absorption_area` and `attenuation` finite and at least 0
//! (`check_non_negative`); `mean_coefficient` finite in `[0, 1]`, else `Error::InvalidInput`
//! `"mean_coefficient"`. `Error::NoValue`: a sum of areas of 0 (mean coefficient), a
//! denominator of 0 (no absorption: an infinite time), a result that is not finite. A
//! coefficient of 1 gives an infinite equivalent area and a time of 0 (Eyring, Millington).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `K = T::from_f64(55.262_042_231_857_095)`; sums are plain
//! sums in slice order; the air term is `(4 m) V`; the Eyring and Millington areas use
//! `-S ln_1p(-alpha)` (the textbook `ln(1 - alpha)` loses all digits of a small coefficient);
//! the time is `(K V) / (c (A + air term))`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `T` | m³ | room volume in m^3. | Finite and greater than 0. |
| `absorption_area` | `T` | m² | absorption area in m^2. | Finite and 0 or more. |
| `speed` | `T` | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `T` | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** reverberation time in seconds.
- **Errors:**
  - `Error::InvalidInput`. Cause: an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: there is no absorption at all or the result is not finite. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{sabine_reverberation_time};
let t = sabine_reverberation_time(100.0_f64, 32.0, 343.0, 0.0)?;
println!("{t:.3} s");
```

Output:

```text
0.503 s
```

- **Method:** It uses the Sabine formula.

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
//! pub fn millington_reverberation_time<T: Float>(volume: T, areas: &[T], coefficients: &[T], speed: T, attenuation: T) -> Result<T, Error>
//! ```
//!
//! Units: any consistent set (for example cubic metres, square metres, metres per second and
//! 1/metre give seconds). `attenuation` is the power attenuation coefficient `m` of the air
//! (the air term is `4 m V`; 0 for none). `K = 24 ln 10` (the 60 dB decay of a diffuse field;
//! `K / c = 0.161` s/m at 343 m/s).
//!
//! ```text
//! A = sum S_i alpha_i                      mean coefficient = A / sum S_i
//! Sabine:      T = K V / (c (A + 4 m V))
//! Eyring:      T = K V / (c (-S ln(1 - alpha) + 4 m V))
//! Millington:  T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V))
//! ```
//!
//! Inputs, checked first in the order of the arguments: `areas` (`crate::error::check_slice`,
//! then each value at least 0, else `Error::InvalidInput` `"areas"`); `coefficients`
//! (`check_slice`, then the length of `areas`, then each value in `[0, 1]`, else
//! `Error::InvalidInput` `"coefficients"`); `volume`, `surface_area` and `speed` finite and
//! greater than 0 (`check_positive`); `absorption_area` and `attenuation` finite and at least 0
//! (`check_non_negative`); `mean_coefficient` finite in `[0, 1]`, else `Error::InvalidInput`
//! `"mean_coefficient"`. `Error::NoValue`: a sum of areas of 0 (mean coefficient), a
//! denominator of 0 (no absorption: an infinite time), a result that is not finite. A
//! coefficient of 1 gives an infinite equivalent area and a time of 0 (Eyring, Millington).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `K = T::from_f64(55.262_042_231_857_095)`; sums are plain
//! sums in slice order; the air term is `(4 m) V`; the Eyring and Millington areas use
//! `-S ln_1p(-alpha)` (the textbook `ln(1 - alpha)` loses all digits of a small coefficient);
//! the time is `(K V) / (c (A + air term))`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `T` | m³ | room volume in m^3. | Finite and greater than 0. |
| `surface_area` | `T` | m² | total area of all room surfaces in m^2. | Finite and greater than 0. |
| `mean_coefficient` | `T` | none | mean absorption coefficient. | Finite and from 0 to 1. |
| `speed` | `T` | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `T` | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** reverberation time in seconds. A coefficient of 1 gives 0.
- **Errors:**
  - `Error::InvalidInput`. Cause: an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: there is no absorption at all or the result is not finite. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{eyring_reverberation_time};
let t = eyring_reverberation_time(100.0_f64, 200.0, 0.16, 343.0, 0.0)?;
println!("{t:.3} s");
```

Output:

```text
0.462 s
```

- **Method:** It uses the Eyring formula.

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
//! ```
//!
//! Units: any consistent set (for example cubic metres, square metres, metres per second and
//! 1/metre give seconds). `attenuation` is the power attenuation coefficient `m` of the air
//! (the air term is `4 m V`; 0 for none). `K = 24 ln 10` (the 60 dB decay of a diffuse field;
//! `K / c = 0.161` s/m at 343 m/s).
//!
//! ```text
//! A = sum S_i alpha_i                      mean coefficient = A / sum S_i
//! Sabine:      T = K V / (c (A + 4 m V))
//! Eyring:      T = K V / (c (-S ln(1 - alpha) + 4 m V))
//! Millington:  T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V))
//! ```
//!
//! Inputs, checked first in the order of the arguments: `areas` (`crate::error::check_slice`,
//! then each value at least 0, else `Error::InvalidInput` `"areas"`); `coefficients`
//! (`check_slice`, then the length of `areas`, then each value in `[0, 1]`, else
//! `Error::InvalidInput` `"coefficients"`); `volume`, `surface_area` and `speed` finite and
//! greater than 0 (`check_positive`); `absorption_area` and `attenuation` finite and at least 0
//! (`check_non_negative`); `mean_coefficient` finite in `[0, 1]`, else `Error::InvalidInput`
//! `"mean_coefficient"`. `Error::NoValue`: a sum of areas of 0 (mean coefficient), a
//! denominator of 0 (no absorption: an infinite time), a result that is not finite. A
//! coefficient of 1 gives an infinite equivalent area and a time of 0 (Eyring, Millington).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `K = T::from_f64(55.262_042_231_857_095)`; sums are plain
//! sums in slice order; the air term is `(4 m) V`; the Eyring and Millington areas use
//! `-S ln_1p(-alpha)` (the textbook `ln(1 - alpha)` loses all digits of a small coefficient);
//! the time is `(K V) / (c (A + air term))`.

use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `T` | m³ | room volume in m^3. | Finite and greater than 0. |
| `areas` | `&[T]` | m² | the area of each surface in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `&[T]` | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |
| `speed` | `T` | m/s | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `T` | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** reverberation time in seconds.
- **Errors:**
  - `Error::InvalidInput`. Cause: an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{millington_reverberation_time};
let t = millington_reverberation_time(100.0_f64, &[80.0, 120.0], &[0.1, 0.3], 343.0, 0.0)?;
println!("{t:.3} s");
```

Output:

```text
0.314 s
```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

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
| `sample_rate` | `T` | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `T` | s | the end of the early part, in seconds (not milliseconds). | Finite and greater than 0. |

- **Result:** the clarity in dB.
- **Errors:**
  - `Error::InvalidInput`. Cause: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0, or the early or late part has no energy. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{clarity};
let mut impulse = [0.0_f64; 400];
for (i, sample) in impulse.iter_mut().enumerate() {
    *sample = 0.98_f64.powi(i as i32);
}
let sample_rate = 1000.0; // Hz
let c50 = clarity(&impulse, sample_rate, 0.05)?;
println!("C50 {c50:.2} dB");
```

Output:

```text
C50 8.16 dB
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
| `sample_rate` | `T` | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `T` | s | the end of the early part, in seconds. | Finite and greater than 0. |

- **Result:** a fraction from 0 to 1. It is not a percent.
- **Errors:**
  - `Error::InvalidInput`. Cause: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{definition};
let mut impulse = [0.0_f64; 400];
for (i, sample) in impulse.iter_mut().enumerate() {
    *sample = 0.98_f64.powi(i as i32);
}
let sample_rate = 1000.0; // Hz
let d50 = definition(&impulse, sample_rate, 0.05)?;
println!("D50 {d50:.3}");
```

Output:

```text
D50 0.867
```

- **Method:** It divides the early energy by the total energy.

### `centre_time`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:**

```rust
pub fn centre_time<T: Float>(impulse: &[T], sample_rate: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `&[T]` | relative amplitude | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `T` | Hz | samples each second, in Hz. | Finite and greater than 0. |

- **Result:** the centre time in seconds.
- **Errors:**
  - `Error::InvalidInput`. Cause: `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: all samples are 0. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{centre_time};
let mut impulse = [0.0_f64; 400];
for (i, sample) in impulse.iter_mut().enumerate() {
    *sample = 0.98_f64.powi(i as i32);
}
let sample_rate = 1000.0; // Hz
let ts = centre_time(&impulse, sample_rate)?;
println!("{ts:.4} s");
```

Output:

```text
0.0243 s
```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

### `a_weighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:**

```rust
pub fn a_weighting<T: Float>(frequency: T) -> Result<T, Error>
//! pub fn c_weighting<T: Float>(frequency: T) -> Result<T, Error>
//! pub fn frequency_weighting<T: Float>(weighting: Weighting, frequency: T) -> Result<T, Error>
//! ```
//!
//! `Weighting` is `crate::Weighting` (`src/types.rs`); `Weighting::Z` gives 0 at every valid
//! frequency. Input: `frequency` (hertz) finite and greater than 0, else `Error::InvalidInput`
//! `"frequency"` (`crate::error::check_positive`).
//!
//! The pole frequencies follow from `fr = 1000`, `fL = 10^1.5`, `fH = 10^3.9`, `D = sqrt(1/2)`
//! and `fA = 10^2.45`: `b = (fr^2 + fL^2 fH^2 / fr^2 - D (fL^2 + fH^2)) / (1 - D)`,
//! `c = fL^2 fH^2`, `f1 = sqrt((-b - sqrt(b^2 - 4c)) / 2)`, `f4 = sqrt((-b + sqrt(b^2 - 4c)) / 2)`,
//! `f2 = (3 - sqrt 5) fA / 2`, `f3 = (3 + sqrt 5) fA / 2`. Use these `f64` constants (nearest
//! values, checked against mpmath in the seed session): `f1 = 20.598_997_057_568_145`,
//! `f2 = 107.652_648_643_046_28`, `f3 = 737.862_230_736_289_9`, `f4 = 12_194.217_147_998_01`.
//! The normalization constants are `A1000 = -2.000` dB and `C1000 = -0.062` dB (the values
//! that the weighting equations state, rounded to 0.001 dB; so the A weighting at 1000 Hz is
//! `0.000_344` dB, not exactly 0).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Evaluate in `f64` using the published poles, then
//! round the result once to the caller's type (D45). `k = 10 / ln(10)` and the private helper
//! `L(x) = 10 log10(1 + x^2)` without overflow:
//!
//! ```text
//! L(x) = k ln_1p(x x)                    when x <= 1
//! L(x) = 20 log10(x) + k ln_1p(y y),     y = 1 / x,   when x > 1
//! A(f) = (((2 - 2 L(f1 / f)) - L(f2 / f)) - L(f3 / f)) - 2 L(f / f4)
//! C(f) = (0.062 - 2 L(f1 / f)) - 2 L(f / f4)
//! ```
//!
//! The poles and normalization constants remain `f64` throughout evaluation.
//! The textbook form `20 log10` of the ratio
//! of polynomials overflows for a large frequency and loses accuracy near 1000 Hz in `f32`.

use crate::Weighting;
use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `T` | Hz | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:**
  - `Error::InvalidInput`. Cause: the frequency is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{a_weighting};
let a = a_weighting(100.0_f64)?;
println!("{a:.2} dB");
```

Output:

```text
-19.14 dB
```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

### `c_weighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:**

```rust
pub fn c_weighting<T: Float>(frequency: T) -> Result<T, Error>
//! pub fn frequency_weighting<T: Float>(weighting: Weighting, frequency: T) -> Result<T, Error>
//! ```
//!
//! `Weighting` is `crate::Weighting` (`src/types.rs`); `Weighting::Z` gives 0 at every valid
//! frequency. Input: `frequency` (hertz) finite and greater than 0, else `Error::InvalidInput`
//! `"frequency"` (`crate::error::check_positive`).
//!
//! The pole frequencies follow from `fr = 1000`, `fL = 10^1.5`, `fH = 10^3.9`, `D = sqrt(1/2)`
//! and `fA = 10^2.45`: `b = (fr^2 + fL^2 fH^2 / fr^2 - D (fL^2 + fH^2)) / (1 - D)`,
//! `c = fL^2 fH^2`, `f1 = sqrt((-b - sqrt(b^2 - 4c)) / 2)`, `f4 = sqrt((-b + sqrt(b^2 - 4c)) / 2)`,
//! `f2 = (3 - sqrt 5) fA / 2`, `f3 = (3 + sqrt 5) fA / 2`. Use these `f64` constants (nearest
//! values, checked against mpmath in the seed session): `f1 = 20.598_997_057_568_145`,
//! `f2 = 107.652_648_643_046_28`, `f3 = 737.862_230_736_289_9`, `f4 = 12_194.217_147_998_01`.
//! The normalization constants are `A1000 = -2.000` dB and `C1000 = -0.062` dB (the values
//! that the weighting equations state, rounded to 0.001 dB; so the A weighting at 1000 Hz is
//! `0.000_344` dB, not exactly 0).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Evaluate in `f64` using the published poles, then
//! round the result once to the caller's type (D45). `k = 10 / ln(10)` and the private helper
//! `L(x) = 10 log10(1 + x^2)` without overflow:
//!
//! ```text
//! L(x) = k ln_1p(x x)                    when x <= 1
//! L(x) = 20 log10(x) + k ln_1p(y y),     y = 1 / x,   when x > 1
//! A(f) = (((2 - 2 L(f1 / f)) - L(f2 / f)) - L(f3 / f)) - 2 L(f / f4)
//! C(f) = (0.062 - 2 L(f1 / f)) - 2 L(f / f4)
//! ```
//!
//! The poles and normalization constants remain `f64` throughout evaluation.
//! The textbook form `20 log10` of the ratio
//! of polynomials overflows for a large frequency and loses accuracy near 1000 Hz in `f32`.

use crate::Weighting;
use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `T` | Hz | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:**
  - `Error::InvalidInput`. Cause: the frequency is not finite or is 0 or less. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{c_weighting};
let c = c_weighting(100.0_f64)?;
println!("{c:.2} dB");
```

Output:

```text
-0.30 dB
```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequency_weighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:**

```rust
pub fn frequency_weighting<T: Float>(weighting: Weighting, frequency: T) -> Result<T, Error>
//! ```
//!
//! `Weighting` is `crate::Weighting` (`src/types.rs`); `Weighting::Z` gives 0 at every valid
//! frequency. Input: `frequency` (hertz) finite and greater than 0, else `Error::InvalidInput`
//! `"frequency"` (`crate::error::check_positive`).
//!
//! The pole frequencies follow from `fr = 1000`, `fL = 10^1.5`, `fH = 10^3.9`, `D = sqrt(1/2)`
//! and `fA = 10^2.45`: `b = (fr^2 + fL^2 fH^2 / fr^2 - D (fL^2 + fH^2)) / (1 - D)`,
//! `c = fL^2 fH^2`, `f1 = sqrt((-b - sqrt(b^2 - 4c)) / 2)`, `f4 = sqrt((-b + sqrt(b^2 - 4c)) / 2)`,
//! `f2 = (3 - sqrt 5) fA / 2`, `f3 = (3 + sqrt 5) fA / 2`. Use these `f64` constants (nearest
//! values, checked against mpmath in the seed session): `f1 = 20.598_997_057_568_145`,
//! `f2 = 107.652_648_643_046_28`, `f3 = 737.862_230_736_289_9`, `f4 = 12_194.217_147_998_01`.
//! The normalization constants are `A1000 = -2.000` dB and `C1000 = -0.062` dB (the values
//! that the weighting equations state, rounded to 0.001 dB; so the A weighting at 1000 Hz is
//! `0.000_344` dB, not exactly 0).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Evaluate in `f64` using the published poles, then
//! round the result once to the caller's type (D45). `k = 10 / ln(10)` and the private helper
//! `L(x) = 10 log10(1 + x^2)` without overflow:
//!
//! ```text
//! L(x) = k ln_1p(x x)                    when x <= 1
//! L(x) = 20 log10(x) + k ln_1p(y y),     y = 1 / x,   when x > 1
//! A(f) = (((2 - 2 L(f1 / f)) - L(f2 / f)) - L(f3 / f)) - 2 L(f / f4)
//! C(f) = (0.062 - 2 L(f1 / f)) - 2 L(f / f4)
//! ```
//!
//! The poles and normalization constants remain `f64` throughout evaluation.
//! The textbook form `20 log10` of the ratio
//! of polynomials overflows for a large frequency and loses accuracy near 1000 Hz in `f32`.

use crate::Weighting;
use crate::error::
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `Weighting` | none | `A`, `C` or `Z`. | — |
| `frequency` | `T` | Hz | frequency in Hz. | Finite and greater than 0. This is also true for Z. |

- **Result:** the correction in dB. For Z it is exactly 0.

**Enum `Weighting`:** the choice of weighting. It has three variants: `A` (the A weighting), `C` (the C weighting) and `Z` (zero: 0 dB at every frequency). The enum is `#[non_exhaustive]`. It implements `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` and `Hash`.
- **Errors:**
  - `Error::InvalidInput`. Cause: the frequency is not finite or is 0 or less, also for Z. Correct the input that the error names, so that it meets its limit in the table.
  - `Error::NoValue`. Cause: For A and C it also fails when the result is not a finite number. Correct the data: the quantity does not exist for these values.
- **Example:**

```rust
use ricemath_acoustics::{Weighting, frequency_weighting};
let a = frequency_weighting(Weighting::A, 1000.0_f64)?;
let z = frequency_weighting(Weighting::Z, 1000.0_f64)?;
println!("A {a:.2} dB, Z {z:.2} dB");
```

Output:

```text
A 0.00 dB, Z 0.00 dB
```

- **Method:** It calls the A function, the C function or returns 0 for Z.

## Errors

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
The specification of each function gives its exact rules. The index above links to them.

## Number types

The sealed `Float` trait supports `f32` and `f64`.
Select the type with an input suffix such as `90.0_f32`, or with a generic argument such as `band_edges::<f64>`.
The library allocates nothing. The caller supplies the decay buffers.
Impulse responses must start at the direct sound.
The crate has no noise compensation and no truncation correction.
Band and weighting functions return values. They are not digital filters.

For `no_std`, set `default-features = false` on the dependency. All transcendental math uses `libm`.
The tests check this mode on the host. The build for `thumbv7em-none-eabihf` runs when that target is installed.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json) covers 35 functions.
It has 1,072 rows for `f64` (278 of them error cases) and 1,063 rows for `f32` (299 of them error cases).

- Each result was compared with a reference value. The reference comes from a high-precision calculation (mpmath, 60 digits). A second, independent calculation had to agree with it.
- For 566 `f64` rows and 539 `f32` rows, the result was also compared with the Python package acoustics or with numpy.
- For decay, clarity and diffuse mass law, the Python package has no function. A second calculation of the same formula replaces it. Exceedance levels have no Python comparison.
- The Rust tests also check properties, for example round trips, adjoining bands and scale invariance.

A numeric row passes when the error is at most 64 times the machine epsilon of the float type, times a scale that the row defines.
The report gives the largest error in the units of epsilon times scale. The largest error is 14.563 for `f64` and 33.236 for `f32`. Both are inside the limit of 64.
These checks describe the tested values. They do not guarantee the accuracy for every input.
The report has no comparison against standard tables and no speed measurement.

## Sources

- The code is written new from the mathematical formulas. It does not copy code from another library.
- The standards and the paper below give the names of the methods: IEC 61260-1 (band frequencies), IEC 61672-1 (A and C weightings), ISO 3382-1 (decay ranges and room metrics) and the 1965 paper of M. R. Schroeder (backward integration). The authors did not read them, and the text does not claim conformance or certification.
- The Sabine, Eyring and Millington room formulas, the decibel, Leq, SEL and exceedance definitions, the ideal-gas relations, the mass law and the plate bending-wave relation are textbook formulas.
- The reference values come from mpmath, numpy and the Python package acoustics. Nobody read or copied the source code of acoustics.

The [PROVENANCE.md](https://github.com/ricemath/ricemath-acoustics/blob/main/PROVENANCE.md) file has the details: each source, its licence, and whether anyone read it.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md) also lists the other languages.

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

- Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).
- To choose a function, read the [guide index and question map](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/index.md).
- Guides by task: [combine decibel levels](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/combine-decibel-levels.md), [sound speed in dry air](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/sound-speed-in-dry-air.md), [fractional-octave bands](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/fractional-octave-band-frequencies.md), [A, C and Z weightings](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/a-c-z-frequency-weightings.md), [Leq, SEL and exceedance levels](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/leq-sel-and-exceedance-levels.md), [room reverberation from absorption](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/room-reverberation-from-absorption.md), [Schroeder decay and reverberation time](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/schroeder-decay-and-reverberation-time.md), [clarity, definition and centre time](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/clarity-definition-and-centre-time.md), [mass law and critical frequency](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/mass-law-and-critical-frequency.md).
- Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-acoustics/blob/main/Cargo.toml).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
