# Excel sound calculations with ricemath-acoustics

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.


A decibel (dB) is a sound level unit. A pressure level compares a pressure with a reference.
The usual reference for sound in air is 0.00002 pascal (Pa).
Frequency is the number of wave cycles per second, in hertz (Hz).
An impulse response is a list of samples after a short sound starts.
Reverberation time is the time for room sound to fall by 60 dB.
An absorption coefficient is the fraction of sound energy a surface takes in.

## Install

This page covers the Office.js add-in, version 0.1.0.
Use Excel on Windows, Mac or the web with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1.
The manifest requires both features. A specific minimum Excel build is not listed here.
The add-in uses a web page and WebAssembly, a program format that runs in the browser engine.
The separate [XLL add-in](excel-xll.md) is a native library for Windows desktop Excel.
Use its own install steps and function names.

There is no AppSource listing or npm package for this add-in.
To build a local copy, use a repository checkout with Node.js, TypeScript and the built WebAssembly module.
For a source build, the existing Node tool install command is:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

Build the WebAssembly module first if it is absent:

```sh
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-acoustics-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm target/wasm/acoustics.wasm
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS at `localhost:3000` with a certificate your browser trusts.
The supplied manifest uses this local address.
In Excel, select Insert > Add-ins > Upload My Add-in. Select `target/excel/dist/manifest.xml`.
The menu name can differ with the Excel version and account policy.
Your administrator must permit custom add-ins.
No import line is needed in a worksheet. The function prefix is `=ACOUSTICS.`.

## Quick start

Type this complete calculation in an empty cell. It finds sound speed at 20 degrees Celsius.
Temperature inputs use kelvin: add 273.15 to degrees Celsius.
Set the cell number format to `0.000000` to see this result:

```excel
=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)
```

```text
343.236166
```

Use `IFERROR` to catch a cell error and show a useful message:

```excel
=IFERROR(ACOUSTICS.SPEED_OF_SOUND_AIR(-5),"Check temperature")
```

```text
Check temperature
```

## Functions

Each call below is a complete worksheet formula. It uses English function names and comma argument separators.
Array constants use commas between columns and semicolons between rows.
Excel can require different separators in your locale.
Replace an array constant with a numeric range, such as `A1:A4`, to use your measurements.
Ranges are read row by row. Keep paired ranges in the same order.
Array results fill adjacent cells. Leave these cells empty.
Format all example result cells as `0.000000`. Tab-separated values below are columns; new lines are rows.
Examples use room dimensions, noise periods, pressure samples and material properties in SI units.
The short impulse examples represent a small, fast-decaying response at 1000 samples per second.
They illustrate the calculation; use the full measured response for a room.

| Function | Purpose |
| --- | --- |
| [SPEED_OF_SOUND_AIR](#speed_of_sound_air) | Speed of sound in dry air at a temperature. |
| [AIR_DENSITY](#air_density) | Density of dry air at a temperature and a pressure. |
| [MOLAR_MASS_HUMID_AIR](#molar_mass_humid_air) | Molar mass of humid air for a water vapour mole fraction. |
| [HEAT_CAPACITY_RATIO_HUMID_AIR](#heat_capacity_ratio_humid_air) | Heat capacity ratio of the ideal humid air mixture. |
| [SPEED_OF_SOUND_HUMID_AIR](#speed_of_sound_humid_air) | Speed of sound in ideal humid air. |
| [HUMID_AIR_DENSITY](#humid_air_density) | Density of ideal humid air. |
| [CHARACTERISTIC_IMPEDANCE_AIR](#characteristic_impedance_air) | Characteristic impedance of dry air. |
| [WAVELENGTH](#wavelength) | Wavelength from speed and frequency. |
| [EXACT_CENTRE_FREQUENCY](#exact_centre_frequency) | Exact fractional octave centre frequency. |
| [BAND_EDGES](#band_edges) | Exact fractional octave band edges. |
| [BAND_INDEX](#band_index) | Index of the band containing a frequency. |
| [BAND_FILTER](#band_filter) | Butterworth band-pass second order sections. |
| [CLARITY](#clarity) | Early to late impulse energy ratio. |
| [DEFINITION](#definition) | Early fraction of impulse energy. |
| [CENTRE_TIME](#centre_time) | Energy centre time of an impulse response. |
| [DB_FROM_POWER_RATIO](#db_from_power_ratio) | Decibel level of a power ratio. |
| [DB_FROM_AMPLITUDE_RATIO](#db_from_amplitude_ratio) | Decibel level of an amplitude ratio. |
| [POWER_RATIO_FROM_DB](#power_ratio_from_db) | Power ratio from a decibel level. |
| [AMPLITUDE_RATIO_FROM_DB](#amplitude_ratio_from_db) | Amplitude ratio from a decibel level. |
| [DB_SUM](#db_sum) | Energy sum of levels. |
| [DB_MEAN](#db_mean) | Energy mean of levels. |
| [DB_DIFFERENCE](#db_difference) | Remove background energy from a total level. |
| [SCHROEDER_DECAY](#schroeder_decay) | Backward integrated impulse energy decay. |
| [DECAY_TIME](#decay_time) | Reverberation time over a standard decay range. |
| [DECAY_TIME_BETWEEN](#decay_time_between) | Reverberation time between two decay levels. |
| [EQUIVALENT_LEVEL](#equivalent_level) | Equivalent continuous pressure level. |
| [EXPOSURE_LEVEL](#exposure_level) | Sound exposure level relative to one second. |
| [EXPOSURE_LEVEL_FROM_LEQ](#exposure_level_from_leq) | Sound exposure level from Leq and duration. |
| [EXCEEDANCE_LEVEL](#exceedance_level) | Nearest rank exceedance level. |
| [EXPONENTIAL_MEAN_SQUARES](#exponential_mean_squares) | Exponential pressure mean square from zero initial state. |
| [MAX_TIME_WEIGHTED_LEVEL](#max_time_weighted_level) | Maximum exponentially time weighted pressure level. |
| [PEAK_LEVEL](#peak_level) | Peak instantaneous pressure level. |
| [DAILY_EXPOSURE_LEVEL](#daily_exposure_level) | Exposure normalized to a reference duration. |
| [NOISE_DOSE](#noise_dose) | Noise dose above a threshold. |
| [ALLOWED_DURATION](#allowed_duration) | Allowed duration for a noise criterion. |
| [DOSE_TO_TWA](#dose_to_twa) | Time weighted average from noise dose. |
| [MASS_LAW_NORMAL](#mass_law_normal) | Normal incidence mass law transmission loss. |
| [MASS_LAW_DIFFUSE](#mass_law_diffuse) | Diffuse field mass law transmission loss. |
| [CRITICAL_FREQUENCY](#critical_frequency) | Plate coincidence frequency. |
| [ABSORPTION_AREA](#absorption_area) | Sum of surface absorption areas. |
| [MEAN_ABSORPTION_COEFFICIENT](#mean_absorption_coefficient) | Area weighted mean absorption coefficient; total area must be positive. |
| [SABINE_REVERBERATION_TIME](#sabine_reverberation_time) | Sabine reverberation time. |
| [EYRING_REVERBERATION_TIME](#eyring_reverberation_time) | Eyring reverberation time. |
| [SABINE_ABSORPTION_AREA](#sabine_absorption_area) | Absorption area for a target Sabine time. |
| [EYRING_MEAN_COEFFICIENT](#eyring_mean_coefficient) | Mean coefficient for a target Eyring time. |
| [MILLINGTON_REVERBERATION_TIME](#millington_reverberation_time) | Millington reverberation time. |
| [ROOM_CONSTANT](#room_constant) | Room constant from absorption. |
| [CRITICAL_DISTANCE](#critical_distance) | Distance of equal direct and reverberant energy. |
| [DIRECT_REVERBERANT_LEVEL](#direct_reverberant_level) | Direct plus reverberant sound level. |
| [SCHROEDER_FREQUENCY](#schroeder_frequency) | Schroeder transition frequency. |
| [RECTANGULAR_MODE_FREQUENCY](#rectangular_mode_frequency) | Rectangular room mode frequency. |
| [MODE_COUNT](#mode_count) | Weyl room mode count. |
| [MODAL_DENSITY](#modal_density) | Weyl room modal density. |
| [MEAN_FREE_PATH](#mean_free_path) | Mean free path between wall reflections. |
| [FITZROY_REVERBERATION_TIME](#fitzroy_reverberation_time) | Fitzroy reverberation time. |
| [A_WEIGHTING](#a_weighting) | A frequency weighting correction. |
| [C_WEIGHTING](#c_weighting) | C frequency weighting correction. |
| [FREQUENCY_WEIGHTING](#frequency_weighting) | Selected frequency weighting correction. |
| [WEIGHTING_FILTER](#weighting_filter) | Bilinear frequency weighting filter. |
| [SOS_RESPONSE_DB](#sos_response_db) | Magnitude response of a normalized SOS cascade. |
| [SOS_FILTER](#sos_filter) | Filter a sample block with a normalized SOS cascade. |
| [WEIGHTED_BAND_LEVELS](#weighted_band_levels) | Frequency weighted fractional octave band levels. |
| [WEIGHTED_TOTAL_LEVEL](#weighted_total_level) | Energy total of frequency weighted bands. |

### `SPEED_OF_SOUND_AIR`

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**Call:** `=ACOUSTICS.SPEED_OF_SOUND_AIR(temperature)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in kelvin | finite and above zero |

**Result:** Number. Speed of sound in m/s.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)
```

```text
343.236166
```

**Method:** It uses the ideal-gas rule for dry air.

### `AIR_DENSITY`

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**Call:** `=ACOUSTICS.AIR_DENSITY(temperature, pressure)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in kelvin | finite and above zero |
| `pressure` | Number or numeric cell | Pa | Absolute pressure in pascal | finite and above zero |

**Result:** Number. Density in kg/m^3.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.AIR_DENSITY(293.15,101325)
```

```text
1.204089
```

**Method:** It uses the ideal-gas rule for dry air.

### `MOLAR_MASS_HUMID_AIR`

**In plain words:** Tells you the mass of one mole of moist air. Use the water vapour share by molecule count.

**Call:** `=ACOUSTICS.MOLAR_MASS_HUMID_AIR(vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapourFraction` | Number or numeric cell | 1 | Water vapour mole fraction in [0, 1] | Finite, from 0 to 1 |

**Result:** Number. Molar mass in kg/mol.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MOLAR_MASS_HUMID_AIR(0.01)
```

```text
0.028855
```

**Method:** It takes the mole-weighted mean of the dry-air and water molar masses.

### `HEAT_CAPACITY_RATIO_HUMID_AIR`

**In plain words:** Tells you how the heat capacity ratio changes with water vapour. Use it for the ideal-gas sound speed.

**Call:** `=ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR(vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapourFraction` | Number or numeric cell | 1 | Water vapour mole fraction in [0, 1] | Finite, from 0 to 1 |

**Result:** Number. Heat capacity ratio, dimensionless.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR(0.01)
```

```text
1.399202
```

**Method:** It computes 1 + 2 / (5 + vapour fraction).

### `SPEED_OF_SOUND_HUMID_AIR`

**In plain words:** Tells you how fast sound moves through moist air. Give the temperature and the water vapour share.

**Call:** `=ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR(temperature, vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in K | finite and positive |
| `vapourFraction` | Number or numeric cell | 1 | Vapour mole fraction | finite in [0, 1] |

**Result:** Number. Speed in m/s.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR(293.15,0.01)
```

```text
343.788694
```

**Method:** It uses the ideal-gas sound speed with the mixture molar mass and heat capacity ratio.

### `HUMID_AIR_DENSITY`

**In plain words:** Tells you the mass of a cubic metre of moist air. Give the temperature, pressure and water vapour share.

**Call:** `=ACOUSTICS.HUMID_AIR_DENSITY(temperature, pressure, vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in K | finite and positive |
| `pressure` | Number or numeric cell | Pa | Absolute pressure in Pa | finite and positive |
| `vapourFraction` | Number or numeric cell | 1 | Vapour mole fraction | finite in [0, 1] |

**Result:** Number. Density in kg/m^3.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.HUMID_AIR_DENSITY(293.15,101325,0.01)
```

```text
1.199537
```

**Method:** It uses the ideal-gas density with the mixture molar mass.

### `CHARACTERISTIC_IMPEDANCE_AIR`

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**Call:** `=ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR(temperature, pressure)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in K | finite and positive |
| `pressure` | Number or numeric cell | Pa | Absolute pressure in Pa | finite and positive |

**Result:** Number. Impedance in rayl.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR(293.15,101325)
```

```text
413.286868
```

**Method:** It multiplies the air density by the speed of sound.

### `WAVELENGTH`

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**Call:** `=ACOUSTICS.WAVELENGTH(speed, frequency)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |

**Result:** Number. Wavelength in m.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.WAVELENGTH(343,1000)
```

```text
0.343000
```

**Method:** It divides the speed by the frequency.

### `EXACT_CENTRE_FREQUENCY`

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**Call:** `=ACOUSTICS.EXACT_CENTRE_FREQUENCY(fraction, index)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | Number or numeric cell | 1 | Octave denominator | integer in [1, 4294967295] |
| `index` | Number or numeric cell | 1 | Band index | integer in [-2147483648, 2147483647] |

**Result:** Number. Centre frequency in Hz.

**Errors:** `#NUM!` if a required band frequency is below the smallest normal number or is too large. Use less extreme band indices or fractions. `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EXACT_CENTRE_FREQUENCY(3,0)
```

```text
1000.000000
```

**Method:** It uses the base-10 octave ratio from 1000 Hz.

### `BAND_EDGES`

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**Call:** `=ACOUSTICS.BAND_EDGES(fraction, index)`.
The result is one row with lower edge, centre and upper edge, in that order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | Number or numeric cell | 1 | Octave denominator | integer in [1, 4294967295] |
| `index` | Number or numeric cell | 1 | Band index | integer in [-2147483648, 2147483647] |

**Result:** Numeric array. One row: lower, centre, upper in Hz.

**Errors:** `#NUM!` if a required band frequency is below the smallest normal number or is too large. Use less extreme band indices or fractions. `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.BAND_EDGES(3,0)
```

```text
891.250938	1000.000000	1122.018454
```

**Method:** It puts the edges half a band below and above the exact centre frequency.

### `BAND_INDEX`

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**Call:** `=ACOUSTICS.BAND_INDEX(fraction, frequency)`.
The lower edge belongs to the band. The upper edge belongs to the next band.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | Number or numeric cell | 1 | Octave denominator | integer in [1, 4294967295] |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |

**Result:** Number. Dimensionless integer band index.

**Errors:** `#NUM!` if a required band frequency is below the smallest normal number or is too large. Use less extreme band indices or fractions. `#NUM!` if an input violates a limit above. The band index must fit a signed 32-bit integer. Change the frequency or band fraction. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.BAND_INDEX(3,1000)
```

```text
0.000000
```

**Method:** It estimates the band with a logarithm and checks the estimate against the band edges.

### `BAND_FILTER`

**In plain words:** Gives you filter numbers that keep sound in one frequency band. Use them with SOS_FILTER to process samples.

**Call:** `=ACOUSTICS.BAND_FILTER(fraction, index, order, sampleRate)`.
Each group of six output cells is one filter section. Pass the full column to SOS_FILTER.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | Number or numeric cell | 1 | Octave denominator | integer in [1, 4294967295] |
| `index` | Number or numeric cell | 1 | Band index | integer in [-2147483648, 2147483647] |
| `order` | Number or numeric cell | 1 | Filter order | integer in [1, 4] |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and above twice the upper band edge |

**Result:** Numeric array. Dimensionless coefficients as a column; b0,b1,b2,a0,a1,a2 per section.

**Errors:** `#NUM!` if a required band frequency is below the smallest normal number or is too large. Use less extreme band indices or fractions. `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.BAND_FILTER(3,0,1,48000)
```

```text
0.014880
0.000000
-0.014880
1.000000
-1.953383
0.970240
```

**Method:** It uses a Butterworth band-pass design and a bilinear transform.

### `CLARITY`

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**Call:** `=ACOUSTICS.CLARITY(impulse, sampleRate, earlyTime)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | Numeric range | relative amplitude | Impulse range from direct sound | nonempty, finite samples |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |
| `earlyTime` | Number or numeric cell | s | Early interval in s | finite and positive |

**Result:** Number. Clarity in dB.

**Errors:** `#NUM!` if an input violates a limit above. Early and late energy must both be positive. Change the split time or supply a longer response. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CLARITY({1;0.5;0.25;0.125;0.0625;0.03125;0.015625;0.0078125},1000,0.002)
```

```text
11.761973
```

**Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `DEFINITION`

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**Call:** `=ACOUSTICS.DEFINITION(impulse, sampleRate, earlyTime)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | Numeric range | relative amplitude | Impulse range from direct sound | nonempty, finite samples |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |
| `earlyTime` | Number or numeric cell | s | Early interval in s | finite and positive |

**Result:** Number. Dimensionless fraction in [0, 1].

**Errors:** `#NUM!` if an input violates a limit above. Total response energy must be positive. Supply a response with sound energy. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DEFINITION({1;0.5;0.25;0.125;0.0625;0.03125;0.015625;0.0078125},1000,0.002)
```

```text
0.937514
```

**Method:** It divides the early energy by the total energy.

### `CENTRE_TIME`

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**Call:** `=ACOUSTICS.CENTRE_TIME(impulse, sampleRate)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | Numeric range | relative amplitude | Impulse range from direct sound | nonempty, finite samples |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |

**Result:** Number. Centre time in s.

**Errors:** `#NUM!` if an input violates a limit above. Total response energy must be positive. Supply a response with sound energy. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CENTRE_TIME({1;0.5;0.25;0.125;0.0625;0.03125;0.015625;0.0078125},1000)
```

```text
0.000333
```

**Method:** It weights each sample time by the sample energy and divides by the total energy.

### `DB_FROM_POWER_RATIO`

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**Call:** `=ACOUSTICS.DB_FROM_POWER_RATIO(ratio)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | Number or numeric cell | 1 | Dimensionless ratio | finite and nonnegative |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. A zero ratio has no finite level. Use a positive ratio. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DB_FROM_POWER_RATIO(100)
```

```text
20.000000
```

**Method:** It computes 10 times the base-10 logarithm of the ratio.

### `DB_FROM_AMPLITUDE_RATIO`

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**Call:** `=ACOUSTICS.DB_FROM_AMPLITUDE_RATIO(ratio)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | Number or numeric cell | 1 | Dimensionless ratio | finite and nonnegative |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. A zero ratio has no finite level. Use a positive ratio. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DB_FROM_AMPLITUDE_RATIO(10)
```

```text
20.000000
```

**Method:** It computes 20 times the base-10 logarithm of the ratio.

### `POWER_RATIO_FROM_DB`

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**Call:** `=ACOUSTICS.POWER_RATIO_FROM_DB(level)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | Number or numeric cell | dB | Level in dB | finite |

**Result:** Number. Dimensionless power ratio.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.POWER_RATIO_FROM_DB(20)
```

```text
100.000000
```

**Method:** It computes 10 to the power of the level divided by 10.

### `AMPLITUDE_RATIO_FROM_DB`

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**Call:** `=ACOUSTICS.AMPLITUDE_RATIO_FROM_DB(level)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | Number or numeric cell | dB | Level in dB | finite |

**Result:** Number. Dimensionless amplitude ratio.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.AMPLITUDE_RATIO_FROM_DB(20)
```

```text
10.000000
```

**Method:** It computes 10 to the power of the level divided by 20.

### `DB_SUM`

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**Call:** `=ACOUSTICS.DB_SUM(levels)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | Numeric range | dB | Level range in dB | nonempty and finite |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DB_SUM({60;63;58})
```

```text
65.594541
```

**Method:** It adds the energies of the levels and turns the sum back into dB.

### `DB_MEAN`

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**Call:** `=ACOUSTICS.DB_MEAN(levels)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | Numeric range | dB | Level range in dB | nonempty and finite |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DB_MEAN({60;63;58})
```

```text
60.823329
```

**Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `DB_DIFFERENCE`

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**Call:** `=ACOUSTICS.DB_DIFFERENCE(total, background)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `total` | Number or numeric cell | dB | Total level in dB | finite and above background |
| `background` | Number or numeric cell | dB | Background level in dB | finite |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. The total must exceed the background. Check the two levels. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DB_DIFFERENCE(65,55)
```

```text
64.542425
```

**Method:** It subtracts the energy of the background from the energy of the total.

### `SCHROEDER_DECAY`

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**Call:** `=ACOUSTICS.SCHROEDER_DECAY(impulse)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | Numeric range | relative amplitude | Impulse range from direct sound | nonempty, finite samples |

**Result:** Numeric array. Decay in dB as a column; zero tails give negative infinity.

**Errors:** `#NUM!` if an input violates a limit above. An all-zero response has no decay curve. Supply a response with sound energy. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SCHROEDER_DECAY({1;0.5;0.25;0.125;0.0625;0.03125;0.015625;0.0078125})
```

```text
0.000000
-6.020799
-12.042194
-18.065977
-24.099331
-30.171328
-36.403820
-43.393520
```

**Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `DECAY_TIME`

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

**Call:** `=ACOUSTICS.DECAY_TIME(impulse, sampleRate, range)`.
Use numeric cells or array constants for each range.
Choose 0 for EDT (0 to -10 dB), 1 for T20 (-5 to -25 dB) or 2 for T30 (-5 to -35 dB). Each result is scaled to a 60 dB fall.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | Numeric range | relative amplitude | Impulse range from direct sound | nonempty, finite samples |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |
| `range` | Number or numeric cell | 1 | Decay enum: 0 EarlyDecay, 1 T20, 2 T30 | Integer: 0 EDT, 1 T20, 2 T30 |

**Result:** Number. Reverberation time in s.

**Errors:** `#NUM!` if an input violates a limit above. The response must contain the chosen decay interval and at least two fit points with a falling slope. Use a longer response or another interval. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DECAY_TIME({1;0.5;0.25;0.125;0.0625;0.03125;0.015625;0.0078125},1000,2)
```

```text
0.009941
```

**Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `DECAY_TIME_BETWEEN`

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**Call:** `=ACOUSTICS.DECAY_TIME_BETWEEN(impulse, sampleRate, startDb, endDb)`.
Use numeric cells or array constants for each range.
Both limits refer to the decay curve relative to its start. The result is scaled to a 60 dB fall.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | Numeric range | relative amplitude | Impulse range from direct sound | nonempty, finite samples |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |
| `startDb` | Number or numeric cell | dB | Start level in dB | finite and at most zero |
| `endDb` | Number or numeric cell | dB | End level in dB | finite and below startDb |

**Result:** Number. Reverberation time in s.

**Errors:** `#NUM!` if an input violates a limit above. The response must contain the chosen interval and at least two fit points with a falling slope. Use a longer response or a narrower interval. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DECAY_TIME_BETWEEN({1;0.5;0.25;0.125;0.0625;0.03125;0.015625;0.0078125},1000,-5,-25)
```

```text
0.009957
```

**Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### `EQUIVALENT_LEVEL`

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**Call:** `=ACOUSTICS.EQUIVALENT_LEVEL(pressures, reference)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | Numeric range | Pa | Pressure range in Pa | nonempty and finite |
| `reference` | Number or numeric cell | Pa | Reference pressure in Pa | finite and positive |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. All-zero pressures have no finite level. Supply samples with sound energy. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EQUIVALENT_LEVEL({0.02;-0.02;0.01;-0.01},0.00002)
```

```text
57.958800
```

**Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `EXPOSURE_LEVEL`

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**Call:** `=ACOUSTICS.EXPOSURE_LEVEL(pressures, sampleRate, reference)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | Numeric range | Pa | Pressure range in Pa | nonempty and finite |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |
| `reference` | Number or numeric cell | Pa | Reference pressure in Pa | finite and positive |

**Result:** Number. Exposure level in dB.

**Errors:** `#NUM!` if an input violates a limit above. All-zero pressures have no finite level. Supply samples with sound energy. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EXPOSURE_LEVEL({0.02;-0.02;0.01;-0.01},48000,0.00002)
```

```text
17.166988
```

**Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `EXPOSURE_LEVEL_FROM_LEQ`

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**Call:** `=ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ(leq, duration)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `leq` | Number or numeric cell | dB | Equivalent level in dB | finite |
| `duration` | Number or numeric cell | s | Duration in s | finite and positive |

**Result:** Number. Exposure level in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ(65,60)
```

```text
82.781513
```

**Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `EXCEEDANCE_LEVEL`

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**Call:** `=ACOUSTICS.EXCEEDANCE_LEVEL(levels, percent)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | Numeric range | dB | Level range in dB | nonempty and finite |
| `percent` | Number or numeric cell | % | Exceedance percentage | finite in [0, 100] |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EXCEEDANCE_LEVEL({58;60;62;65;68},10)
```

```text
68.000000
```

**Method:** It sorts the levels and picks the one at the nearest rank.

### `EXPONENTIAL_MEAN_SQUARES`

**In plain words:** Tells you how the average squared pressure changes with time. Old samples lose their effect gradually.

**Call:** `=ACOUSTICS.EXPONENTIAL_MEAN_SQUARES(pressures, sampleRate, timeConstant)`.
Use numeric cells or array constants for each range.
Use 0.125 s for Fast averaging or 1 s for Slow averaging. Each call starts from zero.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | Numeric range | Pa | Pressure range in Pa | nonempty and finite |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |
| `timeConstant` | Number or numeric cell | s | Averaging time in s | finite and positive |

**Result:** Numeric array. Mean squares in Pa^2 as a column.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EXPONENTIAL_MEAN_SQUARES({0.02;-0.02;0.01;-0.01},48000,0.125)
```

```text
0.000000
0.000000
0.000000
0.000000
```

**Method:** It uses exponential averaging from a zero initial mean square.

### `MAX_TIME_WEIGHTED_LEVEL`

**In plain words:** Tells you the highest level after gradual time averaging. Use 0.125 s for Fast or 1 s for Slow.

**Call:** `=ACOUSTICS.MAX_TIME_WEIGHTED_LEVEL(pressures, sampleRate, timeConstant, reference)`.
Use numeric cells or array constants for each range.
Use 0.125 s for Fast averaging or 1 s for Slow averaging. Each call starts from zero.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | Numeric range | Pa | Pressure range in Pa | nonempty and finite |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |
| `timeConstant` | Number or numeric cell | s | Averaging time in s | finite and positive |
| `reference` | Number or numeric cell | Pa | Reference pressure in Pa | finite and positive |

**Result:** Number. Maximum level in dB.

**Errors:** `#NUM!` if an input violates a limit above. All-zero pressures have no finite level. Supply samples with sound energy. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MAX_TIME_WEIGHTED_LEVEL({0.02;-0.02;0.01;-0.01},48000,0.125,0.00002)
```

```text
26.196006
```

**Method:** It takes the largest exponential mean square and converts it to a pressure level.

### `PEAK_LEVEL`

**In plain words:** Tells you the level of the largest pressure sample. Use it to report a short pressure peak.

**Call:** `=ACOUSTICS.PEAK_LEVEL(pressures, reference)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | Numeric range | Pa | Pressure range in Pa | nonempty and finite |
| `reference` | Number or numeric cell | Pa | Reference pressure in Pa | finite and positive |

**Result:** Number. Peak level in dB.

**Errors:** `#NUM!` if an input violates a limit above. All-zero pressures have no finite peak level. Supply a nonzero pressure. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.PEAK_LEVEL({0.02;-0.02;0.01;-0.01},0.00002)
```

```text
60.000000
```

**Method:** It converts the largest absolute pressure to a level relative to the reference pressure.

### `DAILY_EXPOSURE_LEVEL`

**In plain words:** Combines noise periods into one level for a reference duration. Use 28800 s for an eight-hour reference.

**Call:** `=ACOUSTICS.DAILY_EXPOSURE_LEVEL(levels, durations, referenceDuration)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | Numeric range | dB | Level range in dB | nonempty and finite |
| `durations` | Numeric range | s | Duration range in s | finite, nonnegative, same count as levels |
| `referenceDuration` | Number or numeric cell | s | Reference duration in s | finite and positive |

**Result:** Number. Exposure level in dB.

**Errors:** `#NUM!` if the level and duration counts differ. Use one duration for each level. `#NUM!` if an input violates a limit above. At least one duration must be positive. Supply a nonzero exposure period. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DAILY_EXPOSURE_LEVEL({85;88},{14400;14400},28800)
```

```text
86.754049
```

**Method:** It sums duration-weighted energies and divides by the reference duration.

### `NOISE_DOSE`

**In plain words:** Tells you the percent of a noise allowance used by several periods. You choose the allowance and threshold.

**Call:** `=ACOUSTICS.NOISE_DOSE(levels, durations, criterionLevel, criterionDuration, exchangeRate, threshold)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | Numeric range | dB | Level range in dB | nonempty and finite |
| `durations` | Numeric range | s | Duration range in s | finite, nonnegative, same count as levels |
| `criterionLevel` | Number or numeric cell | dB | Criterion level in dB | finite |
| `criterionDuration` | Number or numeric cell | s (or chosen time unit for ALLOWED_DURATION) | Criterion duration in s | finite and positive |
| `exchangeRate` | Number or numeric cell | dB | Exchange rate in dB | finite and positive |
| `threshold` | Number or numeric cell | dB | Threshold level in dB | finite |

**Result:** Number. Dose in percent.

**Errors:** `#NUM!` if the level and duration counts differ. Use one duration for each level. `#NUM!` if an input violates a limit above. No positive exposure at or above the threshold has no dose result. Check the periods and threshold. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.NOISE_DOSE({85;88},{14400;14400},85,28800,3,80)
```

```text
150.000000
```

**Method:** It sums each included duration divided by its allowed duration and multiplies by 100.

### `ALLOWED_DURATION`

**In plain words:** Tells you how long a sound can last under the noise rule you supply. Each exchange-rate increase halves that time.

**Call:** `=ACOUSTICS.ALLOWED_DURATION(level, criterionLevel, criterionDuration, exchangeRate)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | Number or numeric cell | dB | Level in dB | finite |
| `criterionLevel` | Number or numeric cell | dB | Criterion level in dB | finite |
| `criterionDuration` | Number or numeric cell | s (or chosen time unit for ALLOWED_DURATION) | Criterion duration in the desired time unit | finite and positive |
| `exchangeRate` | Number or numeric cell | dB | Exchange rate in dB | finite and positive |

**Result:** Number. Duration in the criterion duration unit.

**Errors:** `#NUM!` if the duration rounds to zero. Use a less extreme level difference. `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.ALLOWED_DURATION(88,85,28800,3)
```

```text
14400.000000
```

**Method:** It multiplies the criterion duration by 2 raised to the negative level difference divided by the exchange rate.

### `DOSE_TO_TWA`

**In plain words:** Turns a noise dose into the average level for your noise rule. A dose of 100 percent gives the criterion level.

**Call:** `=ACOUSTICS.DOSE_TO_TWA(dose, criterionLevel, exchangeRate)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dose` | Number or numeric cell | % | Dose in percent | finite and nonnegative |
| `criterionLevel` | Number or numeric cell | dB | Criterion level in dB | finite |
| `exchangeRate` | Number or numeric cell | dB | Exchange rate in dB | finite and positive |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. A zero dose has no finite level. Supply a positive dose. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DOSE_TO_TWA(150,85,3)
```

```text
86.754888
```

**Method:** It adds the exchange rate times log2(dose / 100) to the criterion level.

### `MASS_LAW_NORMAL`

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**Call:** `=ACOUSTICS.MASS_LAW_NORMAL(surfaceMass, frequency, impedance)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surfaceMass` | Number or numeric cell | kg/m² | Surface mass in kg/m^2 | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `impedance` | Number or numeric cell | rayl | Fluid impedance in rayl | finite and positive |

**Result:** Number. Loss in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MASS_LAW_NORMAL(10,1000,413.3)
```

```text
37.618441
```

**Method:** It uses the mass law for a limp wall at normal incidence.

### `MASS_LAW_DIFFUSE`

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**Call:** `=ACOUSTICS.MASS_LAW_DIFFUSE(surfaceMass, frequency, impedance, limitAngle)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surfaceMass` | Number or numeric cell | kg/m² | Surface mass in kg/m^2 | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `impedance` | Number or numeric cell | rayl | Fluid impedance in rayl | finite and positive |
| `limitAngle` | Number or numeric cell | rad | Limit angle in radians | finite in (0, pi/2] |

**Result:** Number. Loss in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MASS_LAW_DIFFUSE(10,1000,413.3,1.4)
```

```text
32.002187
```

**Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `CRITICAL_FREQUENCY`

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

**Call:** `=ACOUSTICS.CRITICAL_FREQUENCY(speed, thickness, youngModulus, density, poissonRatio)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `thickness` | Number or numeric cell | m | Plate thickness in m | finite and positive |
| `youngModulus` | Number or numeric cell | Pa | Young modulus in Pa | finite and positive |
| `density` | Number or numeric cell | kg/m³ | Density in kg/m^3 | finite and positive |
| `poissonRatio` | Number or numeric cell | 1 | Poisson ratio, dimensionless | finite in [0, 1) |

**Result:** Number. Frequency in Hz.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CRITICAL_FREQUENCY(343,0.006,70000000000,2500,0.23)
```

```text
1988.230112
```

**Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### `ABSORPTION_AREA`

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**Call:** `=ACOUSTICS.ABSORPTION_AREA(areas, coefficients)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `areas` | Numeric range | m² | Area range in m^2 | nonempty, finite and nonnegative |
| `coefficients` | Numeric range | 1 | Coefficient range, dimensionless | finite in [0, 1], matching areas |

**Result:** Number. Absorption area in m^2.

**Errors:** `#NUM!` if the area and coefficient counts differ. Use one coefficient for each area. `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.ABSORPTION_AREA({80;60;50},{0.1;0.2;0.4})
```

```text
40.000000
```

**Method:** It multiplies each area by its coefficient and adds the results.

### `MEAN_ABSORPTION_COEFFICIENT`

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**Call:** `=ACOUSTICS.MEAN_ABSORPTION_COEFFICIENT(areas, coefficients)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `areas` | Numeric range | m² | Area range in m^2 | nonempty, finite and nonnegative |
| `coefficients` | Numeric range | 1 | Coefficient range, dimensionless | finite in [0, 1], matching areas |

**Result:** Number. Dimensionless mean coefficient.

**Errors:** `#NUM!` if the area and coefficient counts differ. Use one coefficient for each area. `#NUM!` if an input violates a limit above. The total area must be positive. Supply at least one positive area. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MEAN_ABSORPTION_COEFFICIENT({80;60;50},{0.1;0.2;0.4})
```

```text
0.210526
```

**Method:** It divides the absorption area by the total area.

### `SABINE_REVERBERATION_TIME`

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**Call:** `=ACOUSTICS.SABINE_REVERBERATION_TIME(volume, absorptionArea, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `absorptionArea` | Number or numeric cell | m² | Absorption area in m^2 | finite and nonnegative |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |

**Result:** Number. Time in s.

**Errors:** `#NUM!` if an input violates a limit above. Zero surface and air absorption gives no finite time. Supply positive absorption. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SABINE_REVERBERATION_TIME(200,40,343,0)
```

```text
0.805569
```

**Method:** It uses the Sabine formula.

### `EYRING_REVERBERATION_TIME`

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**Call:** `=ACOUSTICS.EYRING_REVERBERATION_TIME(volume, surfaceArea, meanCoefficient, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `surfaceArea` | Number or numeric cell | m² | Surface area in m^2 | finite and positive |
| `meanCoefficient` | Number or numeric cell | 1 | Mean coefficient, dimensionless | finite in [0, 1] |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |

**Result:** Number. Time in s.

**Errors:** `#NUM!` if an input violates a limit above. Zero surface and air absorption gives no finite time. Supply positive absorption. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EYRING_REVERBERATION_TIME(200,190,0.2,343,0)
```

```text
0.760020
```

**Method:** It uses the Eyring formula.

### `SABINE_ABSORPTION_AREA`

**In plain words:** Tells you the absorption area needed for a chosen room echo time. Use it to plan sound treatment.

**Call:** `=ACOUSTICS.SABINE_ABSORPTION_AREA(volume, reverberationTime, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `reverberationTime` | Number or numeric cell | s | Reverberation time in s | finite and positive |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |

**Result:** Number. Absorption area in m^2.

**Errors:** `#NUM!` if an input violates a limit above. A target that needs negative surface absorption is not possible. Reduce the target time or check air attenuation. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SABINE_ABSORPTION_AREA(200,0.8,343,0)
```

```text
40.278456
```

**Method:** It solves the Sabine time formula for absorption area and removes air absorption.

### `EYRING_MEAN_COEFFICIENT`

**In plain words:** Tells you the mean surface absorption needed for a chosen room echo time. Use it to select room finishes.

**Call:** `=ACOUSTICS.EYRING_MEAN_COEFFICIENT(volume, surfaceArea, reverberationTime, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `surfaceArea` | Number or numeric cell | m² | Surface area in m^2 | finite and positive |
| `reverberationTime` | Number or numeric cell | s | Reverberation time in s | finite and positive |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |

**Result:** Number. Dimensionless mean coefficient.

**Errors:** `#NUM!` if an input violates a limit above. A target that needs negative surface absorption is not possible. Reduce the target time or check air attenuation. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.EYRING_MEAN_COEFFICIENT(200,190,0.8,343,0)
```

```text
0.191029
```

**Method:** It solves the Eyring time formula for the mean absorption coefficient.

### `MILLINGTON_REVERBERATION_TIME`

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**Call:** `=ACOUSTICS.MILLINGTON_REVERBERATION_TIME(volume, areas, coefficients, speed, attenuation)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `areas` | Numeric range | m² | Area range in m^2 | nonempty, finite and nonnegative |
| `coefficients` | Numeric range | 1 | Coefficient range, dimensionless | finite in [0, 1], matching areas |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |

**Result:** Number. Time in s.

**Errors:** `#NUM!` if the area and coefficient counts differ. Use one coefficient for each area. `#NUM!` if an input violates a limit above. Zero surface and air absorption gives no finite time. Supply positive absorption. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MILLINGTON_REVERBERATION_TIME(200,{80;60;50},{0.1;0.2;0.4},343,0)
```

```text
0.680397
```

**Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### `ROOM_CONSTANT`

**In plain words:** Combines room absorption into a number for sound field calculations. Use it to find the effect of reflected sound.

**Call:** `=ACOUSTICS.ROOM_CONSTANT(absorptionArea, meanCoefficient)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `absorptionArea` | Number or numeric cell | m² | Absorption area in m^2 | finite and positive |
| `meanCoefficient` | Number or numeric cell | 1 | Mean coefficient, dimensionless | finite in [0, 1) |

**Result:** Number. Room constant in m^2.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.ROOM_CONSTANT(40,0.2)
```

```text
50.000000
```

**Method:** It divides absorption area by one minus the mean absorption coefficient.

### `CRITICAL_DISTANCE`

**In plain words:** Tells you where direct and reflected sound have equal energy. Use it to choose a microphone distance.

**Call:** `=ACOUSTICS.CRITICAL_DISTANCE(directivity, roomConstant)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `directivity` | Number or numeric cell | 1 | Directivity factor, dimensionless | finite and positive |
| `roomConstant` | Number or numeric cell | m² | Room constant in m^2 | finite and positive |

**Result:** Number. Distance in m.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CRITICAL_DISTANCE(2,50)
```

```text
1.410474
```

**Method:** It takes the square root of directivity times room constant divided by 16 pi.

### `DIRECT_REVERBERANT_LEVEL`

**In plain words:** Tells you the combined direct and reflected sound level at a distance. Use it for a source in a room.

**Call:** `=ACOUSTICS.DIRECT_REVERBERANT_LEVEL(powerLevel, directivity, distance, roomConstant)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `powerLevel` | Number or numeric cell | dB | Power level in dB | finite and positive |
| `directivity` | Number or numeric cell | 1 | Directivity factor, dimensionless | finite and positive |
| `distance` | Number or numeric cell | m | Distance in m | finite and positive |
| `roomConstant` | Number or numeric cell | m² | Room constant in m^2 | finite and positive |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.DIRECT_REVERBERANT_LEVEL(90,2,3,50)
```

```text
79.898229
```

**Method:** It adds the direct and diffuse-field energy terms and converts the sum to a level.

### `SCHROEDER_FREQUENCY`

**In plain words:** Estimates where separate room resonances start to overlap. Use it to choose a room sound model.

**Call:** `=ACOUSTICS.SCHROEDER_FREQUENCY(reverberationTime, volume, speed)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `reverberationTime` | Number or numeric cell | s | Reverberation time in s | finite and positive |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |

**Result:** Number. Frequency in Hz.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SCHROEDER_FREQUENCY(0.8,200,343)
```

```text
132.383341
```

**Method:** It computes the square root of speed cubed times reverberation time divided by 4 ln(10) times volume.

### `RECTANGULAR_MODE_FREQUENCY`

**In plain words:** Tells you a resonance frequency of a rectangular room. Choose one whole-number order for each direction.

**Call:** `=ACOUSTICS.RECTANGULAR_MODE_FREQUENCY(lengths, orders, speed)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lengths` | Numeric range | m | Three lengths in m | finite and positive |
| `orders` | Numeric range | 1 | Three mode orders | integers in [0, 4294967295], not all zero |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |

**Result:** Number. Frequency in Hz.

**Errors:** `#NUM!` if an input violates a limit above. The three orders cannot all be zero. Set at least one order above zero. If the result exceeds the number range, use less extreme values. `#VALUE!` if a three-value range has a different cell count. Use exactly three values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.RECTANGULAR_MODE_FREQUENCY({5,4,3},{1,0,0},343)
```

```text
34.300000
```

**Method:** It uses half the sound speed times the length of the vector of order-to-length ratios.

### `MODE_COUNT`

**In plain words:** Estimates how many room resonances fall below a frequency. The estimate can have a fractional part.

**Call:** `=ACOUSTICS.MODE_COUNT(volume, area, edgeLength, frequency, speed)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `area` | Number or numeric cell | m² | Total surface area in m^2 | finite and positive |
| `edgeLength` | Number or numeric cell | m | Total edge length in m | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and nonnegative |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |

**Result:** Number. Dimensionless mode count.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MODE_COUNT(60,94,48,500,343)
```

```text
944.142996
```

**Method:** It uses the Weyl volume, surface and edge terms.

### `MODAL_DENSITY`

**In plain words:** Estimates how many room resonances occur per hertz near a frequency. Use it to judge resonance overlap.

**Call:** `=ACOUSTICS.MODAL_DENSITY(volume, area, edgeLength, frequency, speed)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `area` | Number or numeric cell | m² | Total surface area in m^2 | finite and positive |
| `edgeLength` | Number or numeric cell | m | Total edge length in m | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and nonnegative |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |

**Result:** Number. Modes per Hz.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MODAL_DENSITY(60,94,48,500,343)
```

```text
5.316111
```

**Method:** It differentiates the Weyl mode count with respect to frequency.

### `MEAN_FREE_PATH`

**In plain words:** Tells you the average distance between wall reflections. Use it for a diffuse room sound model.

**Call:** `=ACOUSTICS.MEAN_FREE_PATH(volume, area)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `area` | Number or numeric cell | m² | Total surface area in m^2 | finite and positive |

**Result:** Number. Path in m.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MEAN_FREE_PATH(60,94)
```

```text
2.553191
```

**Method:** It divides four times the room volume by the total surface area.

### `FITZROY_REVERBERATION_TIME`

**In plain words:** Estimates echo time when the three wall directions absorb different amounts. Give the combined area for each pair of opposite walls.

**Call:** `=ACOUSTICS.FITZROY_REVERBERATION_TIME(volume, areas, coefficients, speed)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `areas` | Numeric range | m² | Three wall-pair areas in m^2 | finite and positive; exactly three values |
| `coefficients` | Numeric range | 1 | Three wall-pair coefficients, dimensionless | finite in (0, 1]; exactly three values |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |

**Result:** Number. Time in s.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. `#VALUE!` if a three-value range has a different cell count. Use exactly three values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.FITZROY_REVERBERATION_TIME(60,{24;30;40},{0.1;0.2;0.3},343)
```

```text
0.518984
```

**Method:** It uses the Fitzroy formula with a separate logarithmic absorption term for each wall pair.

### `A_WEIGHTING`

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**Call:** `=ACOUSTICS.A_WEIGHTING(frequency)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |

**Result:** Number. Correction in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.A_WEIGHTING(1000)
```

```text
0.000344
```

**Method:** It uses the standard A curve with four fixed pole frequencies.

### `C_WEIGHTING`

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**Call:** `=ACOUSTICS.C_WEIGHTING(frequency)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |

**Result:** Number. Correction in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.C_WEIGHTING(1000)
```

```text
0.000098
```

**Method:** It uses the standard C curve with two fixed pole frequencies.

### `FREQUENCY_WEIGHTING`

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

**Call:** `=ACOUSTICS.FREQUENCY_WEIGHTING(weighting, frequency)`.
Choose 0 for A, 1 for C or 2 for Z weighting.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | Number or numeric cell | 1 | Weighting enum: 0 A, 1 C, 2 Z | Integer: 0 A, 1 C, 2 Z |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |

**Result:** Number. Correction in dB.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.FREQUENCY_WEIGHTING(0,1000)
```

```text
0.000344
```

**Method:** It calls the A function, the C function or returns 0 for Z.

### `WEIGHTING_FILTER`

**In plain words:** Gives you filter numbers for A, C or Z frequency weighting. Use them with SOS_FILTER to process pressure samples.

**Call:** `=ACOUSTICS.WEIGHTING_FILTER(weighting, sampleRate)`.
Choose 0 for A, 1 for C or 2 for Z weighting.
The output is a column of six coefficients per active section. A uses three sections; C uses two; Z returns an empty column for an identity filter.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | Number or numeric cell | 1 | Weighting enum: 0 A, 1 C, 2 Z | Integer: 0 A, 1 C, 2 Z |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive, above 2000 for A/C |

**Result:** Numeric array. Dimensionless column: b0,b1,b2,a0,a1,a2 per active section.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.WEIGHTING_FILTER(1,48000)
```

```text
0.197893
-0.395786
0.197893
1.000000
-1.994614
0.994622
1.000000
2.000000
1.000000
1.000000
-0.224558
0.012607
```

**Method:** It applies a bilinear transform to the weighting poles and normalizes at 1000 Hz.

### `SOS_RESPONSE_DB`

**In plain words:** Tells you how much a filter changes a sound at one frequency. Give the filter numbers and sample rate.

**Call:** `=ACOUSTICS.SOS_RESPONSE_DB(sos, frequency, sampleRate)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | Numeric range | 1 | Finite normalized SOS range | b0,b1,b2,1,a1,a2 per section |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite, positive and below half the sample rate |
| `sampleRate` | Number or numeric cell | Hz | Sample rate in Hz | finite and positive |

**Result:** Number. Response in dB.

**Errors:** `#NUM!` if an input violates a limit above. A zero filter response has no finite level. Choose another frequency or filter. If the result exceeds the number range, use less extreme values. Keep each group in b0, b1, b2, 1, a1, a2 order. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SOS_RESPONSE_DB({0.5;0.5;0;1;0;0},1000,48000)
```

```text
-0.018617
```

**Method:** It evaluates the normalized second-order sections on the unit circle and adds their gains in dB.

### `SOS_FILTER`

**In plain words:** Applies a filter to a block of samples. It also gives the state needed to continue with the next block.

**Call:** `=ACOUSTICS.SOS_FILTER(sos, state, input)`.
Use numeric cells or array constants for each range.
The first output cells are the filtered samples. The final two cells per section are the new state. Use that state for the next block.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | Numeric range | 1 | Finite normalized SOS range | b0,b1,b2,1,a1,a2 per section |
| `state` | Numeric range | signal unit | Finite initial state range | two values per SOS section |
| `input` | Numeric range | signal unit | Finite input sample range in the signal unit | Finite input sample range in the signal unit |

**Result:** Numeric array. Column of filtered samples followed by updated state, in the signal unit.

**Errors:** `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. `#VALUE!` if the coefficient count is not a multiple of six or the state count is not twice the section count. Correct the range lengths. Keep each group in b0, b1, b2, 1, a1, a2 order. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SOS_FILTER({0.5;0.5;0;1;0;0},{0;0},{0.02;-0.02;0.01;-0.01})
```

```text
0.010000
0.000000
-0.005000
0.000000
-0.005000
0.000000
```

**Method:** It uses transposed direct form II for each second-order section.

### `WEIGHTED_BAND_LEVELS`

**In plain words:** Adds an A, C or Z correction to each band level. Give bands in order from low to high frequency.

**Call:** `=ACOUSTICS.WEIGHTED_BAND_LEVELS(weighting, fraction, firstIndex, bandLevels)`.
Use numeric cells or array constants for each range.
Choose 0 for A, 1 for C or 2 for Z weighting.
firstIndex labels the first input band. Each next value advances the band index by one.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | Number or numeric cell | 1 | Weighting enum: 0 A, 1 C, 2 Z | Integer: 0 A, 1 C, 2 Z |
| `fraction` | Number or numeric cell | 1 | Octave denominator | integer in [1, 4294967295] |
| `firstIndex` | Number or numeric cell | 1 | First band index | integer in [-2147483648, 2147483647] |
| `bandLevels` | Numeric range | dB | Nonempty finite level range in dB, ascending band indices | Nonempty finite level range in dB, ascending band indices |

**Result:** Numeric array. Levels in dB as a column.

**Errors:** `#NUM!` if the final band index exceeds 2147483647. Reduce firstIndex or the number of levels. `#NUM!` if a required band frequency is below the smallest normal number or is too large. Use less extreme band indices or fractions. `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.WEIGHTED_BAND_LEVELS(0,3,-1,{60;63;58})
```

```text
59.176488
63.000344
58.591508
```

**Method:** It adds the selected weighting at each exact band centre.

### `WEIGHTED_TOTAL_LEVEL`

**In plain words:** Combines band levels after A, C or Z correction. Use it for a total level from a spectrum.

**Call:** `=ACOUSTICS.WEIGHTED_TOTAL_LEVEL(weighting, fraction, firstIndex, bandLevels)`.
Use numeric cells or array constants for each range.
Choose 0 for A, 1 for C or 2 for Z weighting.
firstIndex labels the first input band. Each next value advances the band index by one.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | Number or numeric cell | 1 | Weighting enum: 0 A, 1 C, 2 Z | Integer: 0 A, 1 C, 2 Z |
| `fraction` | Number or numeric cell | 1 | Octave denominator | integer in [1, 4294967295] |
| `firstIndex` | Number or numeric cell | 1 | First band index | integer in [-2147483648, 2147483647] |
| `bandLevels` | Numeric range | dB | Nonempty finite level range in dB, ascending band indices | Nonempty finite level range in dB, ascending band indices |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if the final band index exceeds 2147483647. Reduce firstIndex or the number of levels. `#NUM!` if a required band frequency is below the smallest normal number or is too large. Use less extreme band indices or fractions. `#NUM!` if an input violates a limit above. If the result exceeds the number range, use less extreme values. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.WEIGHTED_TOTAL_LEVEL(0,3,-1,{60;63;58})
```

```text
65.497037
```

**Method:** It sums the energies after weighting at the exact band centres.

## Errors

`#NUM!` means an input is outside its limits or the calculation has no finite result.
The error message names the input when available. Correct that input and calculate again.
`#VALUE!` can mean that a range has the wrong shape or contains nonnumeric cells.
Use the input table to check cell counts and types.
`#N/A` is reserved by the add-in error type. These functions do not currently return it for missing values.
Excel can return `#SPILL!` when an array result has no free cells. Clear the cells in its output area.
Use `IFERROR` as shown in Quick start to show a message instead of a cell error.

## Number types

All worksheet inputs and results use double precision, the 64-bit floating-point number type.
There is no single-precision mode in this add-in.
Integers, such as band indices and mode orders, must be whole numbers within the stated bounds.
A numeric range is a rectangular block of cells. Its values are read from left to right, then top to bottom.
For a filter, SOS means second-order sections: groups of six coefficients.
Each group is b0, b1, b2, a0, a1, a2, where a0 is 1.
A filter state has two values per section. Start them at zero for a new signal.
SOS_FILTER returns the filtered samples first, then the updated state.
Pass that state to the next call to continue the same signal.

## Accuracy

The calculation uses the same Rust mathematics as the other library interfaces.
Floating-point results can have small rounding errors.
The examples show six decimal places. Extra internal digits are kept during calculations.
A result depends on the accuracy of your inputs and on the model assumptions.
Dry-air functions use an ideal gas. Humid-air functions use an ideal mixture; vapour fraction is not relative humidity.
Room time formulas assume a diffuse sound field: sound energy is spread through the room.
Start impulse responses at the direct sound. Remove samples before that point.
The decay calculation does not remove background noise or correct a cut-off tail.
Noise dose inputs define your chosen rule. The function does not select a legal limit.
Band and weighting functions do not certify a meter or filter against a standard.

## Release notes

Version 0.1.0 provides 63 Office.js worksheet functions in the ACOUSTICS namespace.
It includes dry and humid air, decibels, bands, filters, noise levels, room sound and wall estimates.

## Help

See the [function guide](pages/functions.md) for sound terms and the shared function descriptions.
Report a problem through the [repository issues](https://github.com/ricemath/ricemath-acoustics/issues).
Include the formula, input cells, Excel version and complete cell error message.

## Technical notes

Office.js loads one shared web page for the add-in. That page loads the WebAssembly calculation module.
The worksheet adapters pass your numbers to the module and convert errors to Excel cell errors.
The manifest and function metadata are part of the local build.
Use the [XLL guide](excel-xll.md) for the separate native Windows add-in.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
