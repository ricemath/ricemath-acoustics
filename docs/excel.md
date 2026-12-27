# Excel sound calculations with ricemath-acoustics

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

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
| [WEIGHTING_FILTER](#weighting_filter) | Matched-pole frequency weighting filter. |
| [SOS_RESPONSE_DB](#sos_response_db) | Magnitude response of a normalized SOS cascade. |
| [SOS_FILTER](#sos_filter) | Filter a sample block with a normalized SOS cascade. |
| [WEIGHTED_BAND_LEVELS](#weighted_band_levels) | Frequency weighted fractional octave band levels. |
| [WEIGHTED_TOTAL_LEVEL](#weighted_total_level) | Energy total of frequency weighted bands. |
| [RECORDING_BAND_LEVELS](#recording_band_levels) | Level of each fractional octave band of a recording. |
| [RECORDING_TOTAL_LEVEL](#recording_total_level) | A, C or Z level of a whole recording. |
| [RECORDING_LEVEL_SERIES](#recording_level_series) | Weighted level of a recording at each sample, with Fast or Slow time weighting. |
| [PROGRAMME_LOUDNESS](#programme_loudness) | Integrated loudness of a programme in LUFS. |
| [HIGHEST_BAND_INDEX](#highest_band_index) | Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give. |
| [CALIBRATION_FACTOR](#calibration_factor) | Tells you the factor that turns your samples into pascal, from a recording of a calibrator. |
| [CALIBRATION_LEVEL_U](#calibration_level_u) | Tells you how many decibels of uncertainty a calibration factor adds to every level. |
| [BAND_BANK_DESIGN](#band_bank_design) | Designs the band filters of consecutive bands for a sample rate. |
| [BAND_BANK_ACCUMULATE](#band_bank_accumulate) | Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts. |
| [BAND_BANK_LEVELS](#band_bank_levels) | Turns the band energies of a recording into levels in decibels. |
| [WEIGHTED_ENERGY_ACCUMULATE](#weighted_energy_accumulate) | Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level. |
| [CHANNEL_WEIGHTS](#channel_weights) | Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel. |
| [K_WEIGHTING_DESIGN](#k_weighting_design) | Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate. |
| [SEGMENT_LENGTH](#segment_length) | Tells you how many samples are in a segment of 100 ms. |
| [SEGMENT_POWERS](#segment_powers) | Tells you the weighted mean power of each 100 ms segment of the filtered channels. |
| [LOUDNESS_FROM_POWER](#loudness_from_power) | Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`. |
| [LOUDNESS_FROM_POWER_U](#loudness_from_power_u) | Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power. |
| [WINDOWED_LOUDNESS](#windowed_loudness) | Tells you the loudness of each window of successive segments. |
| [MOMENTARY_LOUDNESS_SERIES](#momentary_loudness_series) | Tells you the momentary loudness (the last 400 ms) at each segment. |
| [SHORT_TERM_LOUDNESS_SERIES](#short_term_loudness_series) | Tells you the short-term loudness (the last 3 s) at each segment. |
| [INTEGRATED_LOUDNESS](#integrated_loudness) | Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out. |
| [LEVEL_SUM_AND_DISTANCE](#level_sum_and_distance) | Tells you how loud several machines are together, at a place farther away or closer than where you measured them. One call gives the whole answer. |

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
1.006775
-2.013549
1.006775
1.000000
-1.994614
0.994622
0.497609
0.152753
-0.016325
1.000000
-0.405323
0.041072
```

**Method:** The poles are p_i = exp(-2 pi F_i / fs). The low sections use numerator
[1, -2, 1] (two for A, one for C). The last numerator is fitted at 0 Hz,
0.32 m and 0.45 m, with m = min(fs, 48000). Gain matches the curve at 1000 Hz.
Z gives no filtering.

From 10 Hz to the smaller of 20 kHz and 0.45 fs, the sampled maximum absolute
error against the A or C curve is shown below, rounded to 0.001 dB. These are
`f64` measurements from `tests/weighting_documentation.rs::measured_curve_error_table`
using 20001 logarithmically spaced frequencies per rate and curve.

| Sample rate (Hz) | A error (dB) | C error (dB) |
| --- | --- | --- |
| 8000 | 0.069 | 0.081 |
| 16000 | 0.130 | 0.131 |
| 22050 | 0.156 | 0.156 |
| 32000 | 0.181 | 0.181 |
| 44100 | 0.196 | 0.196 |
| 48000 | 0.199 | 0.199 |
| 96000 | <0.001 | <0.001 |
| 192000 | <0.001 | <0.001 |

Tests bound the error by 0.21 dB at the listed rates through 48000 Hz and by
0.001 dB at 96000 and 192000 Hz. Between 0.45 fs and Nyquist, a separate sweep
of 1000 frequencies below Nyquist stays within 0.75 dB at the listed rates
of 32000 Hz and less. The filter is not claimed to meet a class of IEC 61672-1.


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
### `RECORDING_BAND_LEVELS`

**In plain words:** Tells you the level of each octave or fractional-octave band of a recording, in one call.

**Call:** `=ACOUSTICS.RECORDING_BAND_LEVELS(fraction, firstIndex, order, sampleRate, calibration, reference, bands, samples)`.
Use numeric cells or array constants for the samples. Band 0 is centred on 1000 Hz. The result is a column with one cell for each band.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | Number or numeric cell | 1 | Bands in each octave (1 for octave, 3 for third-octave) | Integer in [1, 4294967295] |
| `firstIndex` | Number or numeric cell | 1 | Index of the first band | Integer in [-2147483648, 2147483647] |
| `order` | Number or numeric cell | 1 | Order of the band filters. 3 or 4 is usual | Integer in [1, 4] |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |
| `calibration` | Number or numeric cell | Pa per sample unit | Factor from sample values to pascal. Use 1 when the samples are in pascal | Finite and positive |
| `reference` | Number or numeric cell | Pa | Reference pressure. 0.00002 is usual for air | Finite and positive |
| `bands` | Number or numeric cell | 1 | Number of bands to give, from the first index | Integer, at least 1 |
| `samples` | Numeric range | sample unit | Pressure samples in time order | Nonempty finite range |

**Result:** Column of numbers. Levels in dB.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. A band above half of the sample rate gives `#NUM!` naming `sampleRate`. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.RECORDING_BAND_LEVELS(1,0,4,8000,1,1,1,{1;0;-1;0;1;0;-1;0})
```

```text
-21.967764
```

**Method:** It filters the samples with a Butterworth band-pass filter for each band, then gives 10 log10 of the mean square over the square of the reference.

### `RECORDING_TOTAL_LEVEL`

**In plain words:** Tells you the total A, C or Z level of a recording, in one call.

**Call:** `=ACOUSTICS.RECORDING_TOTAL_LEVEL(weighting, sampleRate, calibration, reference, samples)`.
Choose 0 for A, 1 for C or 2 for Z weighting.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | Number or numeric cell | 1 | Weighting enum: 0 A, 1 C, 2 Z | Integer: 0 A, 1 C, 2 Z |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |
| `calibration` | Number or numeric cell | Pa per sample unit | Factor from sample values to pascal. Use 1 when the samples are in pascal | Finite and positive |
| `reference` | Number or numeric cell | Pa | Reference pressure. 0.00002 is usual for air | Finite and positive |
| `samples` | Numeric range | sample unit | Pressure samples in time order | Nonempty finite range |

**Result:** Number. Level in dB.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.RECORDING_TOTAL_LEVEL(2,8000,1,1,{1;0;-1;0;1;0;-1;0})
```

```text
-3.010300
```

**Method:** It weights the samples with the weighting filter (none for Z), then gives 10 log10 of the mean square over the square of the reference.

### `RECORDING_LEVEL_SERIES`

**In plain words:** Tells you the level against time of a recording, with A, C or Z weighting and Fast or Slow time weighting.

**Call:** `=ACOUSTICS.RECORDING_LEVEL_SERIES(weighting, sampleRate, calibration, reference, timeConstant, samples)`.
Choose 0 for A, 1 for C or 2 for Z weighting. The result is a column with one cell for each sample.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | Number or numeric cell | 1 | Weighting enum: 0 A, 1 C, 2 Z | Integer: 0 A, 1 C, 2 Z |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |
| `calibration` | Number or numeric cell | Pa per sample unit | Factor from sample values to pascal. Use 1 when the samples are in pascal | Finite and positive |
| `reference` | Number or numeric cell | Pa | Reference pressure. 0.00002 is usual for air | Finite and positive |
| `timeConstant` | Number or numeric cell | s | Time constant: 0.125 is Fast, 1 is Slow | Finite and positive |
| `samples` | Numeric range | sample unit | Pressure samples in time order | Nonempty finite range |

**Result:** Column of numbers. Levels in dB.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.RECORDING_LEVEL_SERIES(2,8000,1,1,0.125,{1;0;-1;0})
```

```text
-30.002171
-30.006514
-26.996212
-27.000555
```

**Method:** It weights the samples, then takes the exponentially weighted mean square, which starts at 0 before the first sample.

### `PROGRAMME_LOUDNESS`

**In plain words:** Tells you the gated integrated loudness of a programme in LKFS, from its channels and the sample rate.

**Call:** `=ACOUSTICS.PROGRAMME_LOUDNESS(layout, sampleRate, samples)`.
Put one channel in each column and one frame in each row. For 5.1 the columns are left, right, centre, low frequency, left surround and right surround.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `layout` | Number or numeric cell | 1 | Layout enum: 0 mono, 1 stereo, 2 5.1 | Integer: 0, 1 or 2 |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |
| `samples` | Numeric range | full scale 1 | One column for each channel of the layout, one row for each frame | Finite; at least one segment of 100 ms |

**Result:** Number. Loudness in LUFS.

**Errors:** `#NUM!` if an input violates a limit above, or if the programme is shorter than one segment of 100 ms, or if no block is loud enough to count. `#VALUE!` if the number of columns differs from the channels of the layout. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.PROGRAMME_LOUDNESS(0,100,{1;0;-1;0;1;0;-1;0;1;0;-1;0;1;0;-1;0;1;0;-1;0;1;0;-1;0;1;0;-1;0;1;0;-1;0;1;0;-1;0;1;0;-1;0})
```

```text
-12.763827
```

**Method:** It applies the K-weighting filter to each channel, cuts the signal into 100 ms segments, then averages the blocks above the absolute gate (-70) and the relative gate (10 below the mean).

### `HIGHEST_BAND_INDEX`

**In plain words:** Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give.

**Call:** `=ACOUSTICS.HIGHEST_BAND_INDEX(fraction, sampleRate)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | Number or numeric cell | 1 | Bands in each octave | Integer in [1, 4294967295] |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |

**Result:** Band index, a whole number.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.HIGHEST_BAND_INDEX(1,8000)
```

```text
1.000000
```

**Method:** It finds the last band whose upper edge is below half of the sample rate.

### `CALIBRATION_FACTOR`

**In plain words:** Tells you the factor that turns your samples into pascal, from a recording of a calibrator.

**Call:** `=ACOUSTICS.CALIBRATION_FACTOR(knownRms, samples)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `knownRms` | Number or numeric cell | Pa | Known RMS pressure of the calibrator | Finite and positive |
| `samples` | Numeric range | sample unit | Recording of the calibrator | Nonempty finite range, not all zero |

**Result:** Pascal per sample unit.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CALIBRATION_FACTOR(1,{1;-1;1;-1})
```

```text
1.000000
```

**Method:** It divides the known RMS by the RMS of the samples.

### `CALIBRATION_LEVEL_U`

**In plain words:** Tells you how many decibels of uncertainty a calibration factor adds to every level.

**Call:** `=ACOUSTICS.CALIBRATION_LEVEL_U(calibration, calibrationU)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `calibration` | Number or numeric cell | Pa per sample unit | Calibration factor | Finite and positive |
| `calibrationU` | Number or numeric cell | Pa per sample unit | Standard uncertainty of the factor | Finite, not negative |

**Result:** Uncertainty in dB.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CALIBRATION_LEVEL_U(1,0.01)
```

```text
0.086859
```

**Method:** First order: 20 log10(e) times the uncertainty over the factor. This is the C function `calibration_level_u`. It returns one number, not a row: the `_U` functions of the 33 measured functions return a row of value, std_dev and note.

### `BAND_BANK_DESIGN`

**In plain words:** Designs the band filters of consecutive bands for a sample rate.

**Call:** `=ACOUSTICS.BAND_BANK_DESIGN(fraction, firstIndex, order, sampleRate, bands)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | Number or numeric cell | 1 | Bands in each octave | Integer in [1, 4294967295] |
| `firstIndex` | Number or numeric cell | 1 | Index of the first band | Integer in [-2147483648, 2147483647] |
| `order` | Number or numeric cell | 1 | Order of the band filters | Integer in [1, 4] |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |
| `bands` | Number or numeric cell | 1 | Number of bands | Integer, at least 1 |

**Result:** Column of numbers: b0,b1,b2,a0,a1,a2 for each section, `order` sections for each band.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.BAND_BANK_DESIGN(1,0,1,48000,1)
```

```text
0.044112
0.000000
-0.044112
1.000000
-1.895408
0.911775
```

**Method:** It designs a Butterworth band-pass filter for each band.

### `BAND_BANK_ACCUMULATE`

**In plain words:** Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts.

**Call:** `=ACOUSTICS.BAND_BANK_ACCUMULATE(order, sos, state, calibration, energy, samples)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `order` | Number or numeric cell | 1 | Order of the band filters | Integer in [1, 4] |
| `sos` | Numeric range | 1 | Sections from BAND_BANK_DESIGN | Six values for each section; a multiple of the order |
| `state` | Numeric range | signal unit | Filter state; zeros for the first part | Two values for each section |
| `calibration` | Number or numeric cell | Pa per sample unit | Factor from sample values to pascal | Finite and positive |
| `energy` | Numeric range | Pa squared | Energy of each band so far; zeros for the first part | One finite value for each band |
| `samples` | Numeric range | sample unit | The part of the recording | Finite range |

**Result:** Column of numbers: the new state, then the new energy of each band.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.BAND_BANK_ACCUMULATE(1,{1;0;0;1;0;0},{0;0},1,{0},{1;2;2})
```

```text
0.000000
0.000000
9.000000
```

**Method:** It runs each band filter over the samples and adds the squares. Any split into parts gives the same result as one call.

### `BAND_BANK_LEVELS`

**In plain words:** Turns the band energies of a recording into levels in decibels.

**Call:** `=ACOUSTICS.BAND_BANK_LEVELS(count, reference, energy)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `count` | Number or numeric cell | 1 | Count of samples that made the energies | Integer, at least 1 |
| `reference` | Number or numeric cell | Pa | Reference pressure | Finite and positive |
| `energy` | Numeric range | Pa squared | Summed energy of each band | Finite range, not negative |

**Result:** Column of numbers. Levels in dB.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.BAND_BANK_LEVELS(4,1,{4;8})
```

```text
0.000000
3.010300
```

**Method:** For each band it gives 10 log10 of the mean square (energy over count) over the square of the reference.

### `WEIGHTED_ENERGY_ACCUMULATE`

**In plain words:** Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level.

**Call:** `=ACOUSTICS.WEIGHTED_ENERGY_ACCUMULATE(sos, state, calibration, energy, samples)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | Numeric range | 1 | Sections of the weighting filter | Six values for each section |
| `state` | Numeric range | signal unit | Filter state; zeros for the first part | Two values for each section |
| `calibration` | Number or numeric cell | Pa per sample unit | Factor from sample values to pascal | Finite and positive |
| `energy` | Number or numeric cell | Pa squared | Energy so far; 0 for the first part | Finite |
| `samples` | Numeric range | sample unit | The part of the recording | Finite range |

**Result:** Column of numbers: the new state, then the new energy as the last cell.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.WEIGHTED_ENERGY_ACCUMULATE({1;0;0;1;0;0},{0;0},1,0,{1;2})
```

```text
0.000000
0.000000
5.000000
```

**Method:** It filters each sample, calibrates it and adds the square.

### `CHANNEL_WEIGHTS`

**In plain words:** Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel.

**Call:** `=ACOUSTICS.CHANNEL_WEIGHTS(layout)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `layout` | Number or numeric cell | 1 | Layout enum: 0 mono, 1 stereo, 2 5.1 | One of 0, 1, 2 |

**Result:** Column of numbers: one weight for each channel.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.CHANNEL_WEIGHTS(2)
```

```text
1.000000
1.000000
1.000000
0.000000
1.410000
1.410000
```

**Method:** The weights are 1 for the front channels, about 1.41 for the surround channels and 0 for the low frequency channel.

### `K_WEIGHTING_DESIGN`

**In plain words:** Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate.

**Call:** `=ACOUSTICS.K_WEIGHTING_DESIGN(sampleRate)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |

**Result:** Column of 12 numbers: two sections of b0,b1,b2,a0,a1,a2.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.K_WEIGHTING_DESIGN(48000)
```

```text
1.535125
-2.691696
1.198393
1.000000
-1.690659
0.732481
1.000000
-2.000000
1.000000
1.000000
-1.990047
0.990072
```

**Method:** It scales the filter of the Recommendation to the sample rate.

### `SEGMENT_LENGTH`

**In plain words:** Tells you how many samples are in a segment of 100 ms.

**Call:** `=ACOUSTICS.SEGMENT_LENGTH(sampleRate)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |

**Result:** Count of samples.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SEGMENT_LENGTH(48000)
```

```text
4800.000000
```

**Method:** It rounds the sample rate over 10.

### `SEGMENT_POWERS`

**In plain words:** Tells you the weighted mean power of each 100 ms segment of the filtered channels.

**Call:** `=ACOUSTICS.SEGMENT_POWERS(sampleRate, weights, state, samples)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sampleRate` | Number or numeric cell | Hz | Sample rate | Finite and positive |
| `weights` | Numeric range | 1 | Weight of each channel from CHANNEL_WEIGHTS | One finite value for each channel |
| `state` | Numeric range | signal unit | Filter state; zeros for the first part | Four values for each channel |
| `samples` | Numeric range | full scale 1 | One row for each frame and one column for each channel | Finite range |

**Result:** Column of numbers: the power of each segment, then the new state (four cells for each channel).

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SEGMENT_POWERS(100,{1},{0;0;0;0},{1;1;1;1;1;1;1;1;1;1;1;1;1;1;1;1;1;1;1;1})
```

```text
0.005319
0.000000
0.000000
0.000000
-0.177165
0.177165
```

**Method:** It applies the K-weighting filter to each channel, then gives the weighted mean square of each segment.

### `LOUDNESS_FROM_POWER`

**In plain words:** Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`.

**Call:** `=ACOUSTICS.LOUDNESS_FROM_POWER(power)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | Number or numeric cell | 1 | Weighted mean square | Finite and positive |

**Result:** Loudness in LUFS.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.LOUDNESS_FROM_POWER(0.5)
```

```text
-3.701300
```

**Method:** It gives -0.691 plus 10 log10 of the power.

### `LOUDNESS_FROM_POWER_U`

**In plain words:** Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power.

**Call:** `=ACOUSTICS.LOUDNESS_FROM_POWER_U(power, powerU)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | Number or numeric cell | 1 | Weighted mean square | Finite and positive |
| `powerU` | Number or numeric cell | 1 | Standard uncertainty of the power | Finite, not negative |

**Result:** Uncertainty in LU.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.LOUDNESS_FROM_POWER_U(1,0.1)
```

```text
0.434294
```

**Method:** First order: 10 log10(e) times the uncertainty over the power. This is the C function `loudness_from_power_u`. It returns one number, not a row: the `_U` functions of the 33 measured functions return a row of value, std_dev and note.

### `WINDOWED_LOUDNESS`

**In plain words:** Tells you the loudness of each window of successive segments.

**Call:** `=ACOUSTICS.WINDOWED_LOUDNESS(window, segments)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `window` | Number or numeric cell | 1 | Segments in each window | Integer, at least 1 |
| `segments` | Numeric range | 1 | Segment powers from SEGMENT_POWERS | Finite range, not negative, at least `window` values |

**Result:** Column of numbers. Loudness in LUFS for each window.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.WINDOWED_LOUDNESS(2,{0.02;0.03;0.04})
```

```text
-16.711600
-15.250320
```

**Method:** It averages the powers of each window, then gives the loudness.

### `MOMENTARY_LOUDNESS_SERIES`

**In plain words:** Tells you the momentary loudness (the last 400 ms) at each segment.

**Call:** `=ACOUSTICS.MOMENTARY_LOUDNESS_SERIES(segments)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `segments` | Numeric range | 1 | Segment powers from SEGMENT_POWERS | Finite range, not negative, at least 4 values |

**Result:** Column of numbers. Loudness in LUFS.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.MOMENTARY_LOUDNESS_SERIES({0.02;0.03;0.04;0.03;0.02})
```

```text
-15.919787
-15.919787
```

**Method:** It is WINDOWED_LOUDNESS with a window of 4 segments.

### `SHORT_TERM_LOUDNESS_SERIES`

**In plain words:** Tells you the short-term loudness (the last 3 s) at each segment.

**Call:** `=ACOUSTICS.SHORT_TERM_LOUDNESS_SERIES(segments)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `segments` | Numeric range | 1 | Segment powers from SEGMENT_POWERS | Finite range, not negative, at least 30 values |

**Result:** Column of numbers. Loudness in LUFS.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.SHORT_TERM_LOUDNESS_SERIES({0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02})
```

```text
-17.680700
-17.680700
```

**Method:** It is WINDOWED_LOUDNESS with a window of 30 segments.

### `INTEGRATED_LOUDNESS`

**In plain words:** Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out.

**Call:** `=ACOUSTICS.INTEGRATED_LOUDNESS(segments)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `segments` | Numeric range | 1 | Segment powers from SEGMENT_POWERS | Finite range, not negative, at least 4 values |

**Result:** Loudness in LUFS.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.INTEGRATED_LOUDNESS({0.02;0.02;0.02;0.02;0.02;0.02;0.02;0.02})
```

```text
-17.680700
```

**Method:** It applies the absolute gate (-70) and the relative gate (10 below the mean) to blocks of 400 ms. A programme with no block above the gate gives `#NUM!`.

### `LEVEL_SUM_AND_DISTANCE`

**In plain words:** Tells you how loud several machines are together, at a place farther away or closer than where you measured them. One call gives the whole answer in one record.

**Call:** `=ACOUSTICS.LEVEL_SUM_AND_DISTANCE(levels, referenceDistance, distance)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | Numeric range | dB | Source levels, each one measured alone at the reference distance | Finite range, at least one value |
| `referenceDistance` | Number | m | Distance of the measurement | Finite and above zero |
| `distance` | Number | m | Distance where you want the level | Finite and above zero |

**Result:** One column of five numbers: the level sum in dB, the attenuation in dB, the level in dB at the distance, the index of the loudest source from 0, and the level sum above the loudest source in dB.

**Errors:** `#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell.

```excel
=ACOUSTICS.LEVEL_SUM_AND_DISTANCE({85;88;80},1,10)
```

```text
90.200235
20.000000
70.200235
1.000000
2.200235
```

**Method:** It adds the energies, then removes the spreading loss of a point source.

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

## Uncertainty

Everything above works without this section. Read on when your inputs are measured numbers with a standard deviation.

The same name cannot return a value and a standard deviation, because a cell holds one number. Each function that has an uncertain form therefore has a second function with `_U` at the end. Existing formulas do not change.

Plain and uncertain call side by side:

```excel
=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)
=ACOUSTICS.SPEED_OF_SOUND_AIR_U(293.15,0.5)
```

Give the inputs in the same order as the plain function, then one standard deviation for each input in the same order. The standard deviation has the unit of its input; for a temperature it is a difference. An empty standard deviation cell counts as 0, which means an exact input. The result is a row: value, std_dev, note. A call that is refused shows the error of the plain function. All 33 functions of the uncertainty scope that Excel has today have a `_U` form. A function that Excel does not have today is not in scope: none of the 33 is missing. Functions that take ranges of samples have no `_U` form.

| Function | Purpose |
| --- | --- |
| [SPEED_OF_SOUND_AIR_U](#speed_of_sound_air_u) | Tells you how fast sound moves through dry air at a given temperature, with standard deviations. |
| [AIR_DENSITY_U](#air_density_u) | Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure, with standard deviations. |
| [CHARACTERISTIC_IMPEDANCE_AIR_U](#characteristic_impedance_air_u) | Tells you how much the air resists a sound wave, with standard deviations. |
| [WAVELENGTH_U](#wavelength_u) | Tells you how long one sound wave is, when you know the speed of sound and the frequency, with standard deviations. |
| [MOLAR_MASS_HUMID_AIR_U](#molar_mass_humid_air_u) | Tells you the mass of one mole of moist air, with standard deviations. |
| [HEAT_CAPACITY_RATIO_HUMID_AIR_U](#heat_capacity_ratio_humid_air_u) | Tells you how the heat capacity ratio changes with water vapour, with standard deviations. |
| [SPEED_OF_SOUND_HUMID_AIR_U](#speed_of_sound_humid_air_u) | Tells you how fast sound moves through moist air, with standard deviations. |
| [HUMID_AIR_DENSITY_U](#humid_air_density_u) | Tells you the mass of a cubic metre of moist air, with standard deviations. |
| [DB_FROM_POWER_RATIO_U](#db_from_power_ratio_u) | Turns a power ratio into decibels, with standard deviations. |
| [DB_FROM_AMPLITUDE_RATIO_U](#db_from_amplitude_ratio_u) | Turns a pressure ratio or a voltage ratio into decibels, with standard deviations. |
| [POWER_RATIO_FROM_DB_U](#power_ratio_from_db_u) | Turns decibels back into a power ratio, with standard deviations. |
| [AMPLITUDE_RATIO_FROM_DB_U](#amplitude_ratio_from_db_u) | Turns decibels back into a pressure ratio or a voltage ratio, with standard deviations. |
| [DB_DIFFERENCE_U](#db_difference_u) | Tells you the level of a sound source when you know the total level and the level of the background noise, with standard deviations. |
| [EXPOSURE_LEVEL_FROM_LEQ_U](#exposure_level_from_leq_u) | Turns a known average level and a duration into the exposure level, with standard deviations. |
| [ALLOWED_DURATION_U](#allowed_duration_u) | Tells you how long a sound can last under the noise rule you supply, with standard deviations. |
| [DOSE_TO_TWA_U](#dose_to_twa_u) | Turns a noise dose into the average level for your noise rule, with standard deviations. |
| [MASS_LAW_NORMAL_U](#mass_law_normal_u) | Tells you how much sound a heavy, thin wall stops when the sound hits it straight on, with standard deviations. |
| [MASS_LAW_DIFFUSE_U](#mass_law_diffuse_u) | Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room, with standard deviations. |
| [CRITICAL_FREQUENCY_U](#critical_frequency_u) | Tells you the frequency where a plate, such as glass or a board, lets much more sound through, with standard deviations. |
| [SABINE_REVERBERATION_TIME_U](#sabine_reverberation_time_u) | Tells you how long sound rings in a room, when you know the room volume and its absorption area, with standard deviations. |
| [EYRING_REVERBERATION_TIME_U](#eyring_reverberation_time_u) | Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption, with standard deviations. |
| [SABINE_ABSORPTION_AREA_U](#sabine_absorption_area_u) | Tells you the absorption area needed for a chosen room echo time, with standard deviations. |
| [EYRING_MEAN_COEFFICIENT_U](#eyring_mean_coefficient_u) | Tells you the mean surface absorption needed for a chosen room echo time, with standard deviations. |
| [ROOM_CONSTANT_U](#room_constant_u) | Combines room absorption into a number for sound field calculations, with standard deviations. |
| [CRITICAL_DISTANCE_U](#critical_distance_u) | Tells you where direct and reflected sound have equal energy, with standard deviations. |
| [DIRECT_REVERBERANT_LEVEL_U](#direct_reverberant_level_u) | Tells you the combined direct and reflected sound level at a distance, with standard deviations. |
| [SCHROEDER_FREQUENCY_U](#schroeder_frequency_u) | Estimates where separate room resonances start to overlap, with standard deviations. |
| [MODE_COUNT_U](#mode_count_u) | Estimates how many room resonances fall below a frequency, with standard deviations. |
| [MODAL_DENSITY_U](#modal_density_u) | Estimates how many room resonances occur per hertz near a frequency, with standard deviations. |
| [MEAN_FREE_PATH_U](#mean_free_path_u) | Tells you the average distance between wall reflections, with standard deviations. |
| [A_WEIGHTING_U](#a_weighting_u) | Tells you the correction that makes a level match how a person hears at one frequency, with standard deviations. |
| [C_WEIGHTING_U](#c_weighting_u) | Tells you the correction for the C weighting at one frequency, with standard deviations. |
| [FREQUENCY_WEIGHTING_U](#frequency_weighting_u) | Gives you the A, C or Z correction, and you choose which one when you call it, with standard deviations. |

### `SPEED_OF_SOUND_AIR_U`

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.SPEED_OF_SOUND_AIR_U(temperature, temperatureStdDev)`. The plain call is `=ACOUSTICS.SPEED_OF_SOUND_AIR(temperature)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in kelvin | finite and above zero |
| `temperatureStdDev` | Number or numeric cell | K | Standard deviation of `temperature` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.SPEED_OF_SOUND_AIR_U(293.15,0.29)
```

```text
343.236166	0.169774	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `AIR_DENSITY_U`

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.AIR_DENSITY_U(temperature, pressure, temperatureStdDev, pressureStdDev)`. The plain call is `=ACOUSTICS.AIR_DENSITY(temperature, pressure)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in kelvin | finite and above zero |
| `pressure` | Number or numeric cell | Pa | Absolute pressure in pascal | finite and above zero |
| `temperatureStdDev` | Number or numeric cell | K | Standard deviation of `temperature` | finite, not negative; empty or 0 is exact |
| `pressureStdDev` | Number or numeric cell | Pa | Standard deviation of `pressure` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.AIR_DENSITY_U(293.15,101325,0.29,100)
```

```text
1.204089	0.001683	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `CHARACTERISTIC_IMPEDANCE_AIR_U`

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR_U(temperature, pressure, temperatureStdDev, pressureStdDev)`. The plain call is `=ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR(temperature, pressure)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in K | finite and positive |
| `pressure` | Number or numeric cell | Pa | Absolute pressure in Pa | finite and positive |
| `temperatureStdDev` | Number or numeric cell | K | Standard deviation of `temperature` | finite, not negative; empty or 0 is exact |
| `pressureStdDev` | Number or numeric cell | Pa | Standard deviation of `pressure` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR_U(293.15,101325,0.29,100)
```

```text
413.286868	0.456242	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `WAVELENGTH_U`

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.WAVELENGTH_U(speed, frequency, speedStdDev, frequencyStdDev)`. The plain call is `=ACOUSTICS.WAVELENGTH(speed, frequency)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.WAVELENGTH_U(343,1000,0.34,1)
```

```text
0.343000	0.000483	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `MOLAR_MASS_HUMID_AIR_U`

**In plain words:** Tells you the mass of one mole of moist air. Use the water vapour share by molecule count. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.MOLAR_MASS_HUMID_AIR_U(vapourFraction, vapourFractionStdDev)`. The plain call is `=ACOUSTICS.MOLAR_MASS_HUMID_AIR(vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapourFraction` | Number or numeric cell | 1 | Water vapour mole fraction in [0, 1] | Finite, from 0 to 1 |
| `vapourFractionStdDev` | Number or numeric cell | 1 | Standard deviation of `vapourFraction` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.MOLAR_MASS_HUMID_AIR_U(0.01,0.00001)
```

```text
0.028855	0.000000	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `HEAT_CAPACITY_RATIO_HUMID_AIR_U`

**In plain words:** Tells you how the heat capacity ratio changes with water vapour. Use it for the ideal-gas sound speed. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR_U(vapourFraction, vapourFractionStdDev)`. The plain call is `=ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR(vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapourFraction` | Number or numeric cell | 1 | Water vapour mole fraction in [0, 1] | Finite, from 0 to 1 |
| `vapourFractionStdDev` | Number or numeric cell | 1 | Standard deviation of `vapourFraction` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR_U(0.01,0.00001)
```

```text
1.399202	0.000001	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `SPEED_OF_SOUND_HUMID_AIR_U`

**In plain words:** Tells you how fast sound moves through moist air. Give the temperature and the water vapour share. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR_U(temperature, vapourFraction, temperatureStdDev, vapourFractionStdDev)`. The plain call is `=ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR(temperature, vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in K | finite and positive |
| `vapourFraction` | Number or numeric cell | 1 | Vapour mole fraction | finite in [0, 1] |
| `temperatureStdDev` | Number or numeric cell | K | Standard deviation of `temperature` | finite, not negative; empty or 0 is exact |
| `vapourFractionStdDev` | Number or numeric cell | 1 | Standard deviation of `vapourFraction` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR_U(293.15,0.01,0.29,0.00001)
```

```text
343.788694	0.170048	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `HUMID_AIR_DENSITY_U`

**In plain words:** Tells you the mass of a cubic metre of moist air. Give the temperature, pressure and water vapour share. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.HUMID_AIR_DENSITY_U(temperature, pressure, vapourFraction, temperatureStdDev, pressureStdDev, vapourFractionStdDev)`. The plain call is `=ACOUSTICS.HUMID_AIR_DENSITY(temperature, pressure, vapourFraction)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | Number or numeric cell | K | Temperature in K | finite and positive |
| `pressure` | Number or numeric cell | Pa | Absolute pressure in Pa | finite and positive |
| `vapourFraction` | Number or numeric cell | 1 | Vapour mole fraction | finite in [0, 1] |
| `temperatureStdDev` | Number or numeric cell | K | Standard deviation of `temperature` | finite, not negative; empty or 0 is exact |
| `pressureStdDev` | Number or numeric cell | Pa | Standard deviation of `pressure` | finite, not negative; empty or 0 is exact |
| `vapourFractionStdDev` | Number or numeric cell | 1 | Standard deviation of `vapourFraction` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.HUMID_AIR_DENSITY_U(293.15,101325,0.01,0.29,100,0.00001)
```

```text
1.199537	0.001676	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `DB_FROM_POWER_RATIO_U`

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.DB_FROM_POWER_RATIO_U(ratio, ratioStdDev)`. The plain call is `=ACOUSTICS.DB_FROM_POWER_RATIO(ratio)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | Number or numeric cell | 1 | Dimensionless ratio | finite and nonnegative |
| `ratioStdDev` | Number or numeric cell | 1 | Standard deviation of `ratio` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.DB_FROM_POWER_RATIO_U(100,0.1)
```

```text
20.000000	0.004343	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `DB_FROM_AMPLITUDE_RATIO_U`

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.DB_FROM_AMPLITUDE_RATIO_U(ratio, ratioStdDev)`. The plain call is `=ACOUSTICS.DB_FROM_AMPLITUDE_RATIO(ratio)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | Number or numeric cell | 1 | Dimensionless ratio | finite and nonnegative |
| `ratioStdDev` | Number or numeric cell | 1 | Standard deviation of `ratio` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.DB_FROM_AMPLITUDE_RATIO_U(10,0.01)
```

```text
20.000000	0.008686	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `POWER_RATIO_FROM_DB_U`

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.POWER_RATIO_FROM_DB_U(level, levelStdDev)`. The plain call is `=ACOUSTICS.POWER_RATIO_FROM_DB(level)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | Number or numeric cell | dB | Level in dB | finite |
| `levelStdDev` | Number or numeric cell | dB | Standard deviation of `level` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.POWER_RATIO_FROM_DB_U(20,0.02)
```

```text
100.000000	0.460517	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `AMPLITUDE_RATIO_FROM_DB_U`

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.AMPLITUDE_RATIO_FROM_DB_U(level, levelStdDev)`. The plain call is `=ACOUSTICS.AMPLITUDE_RATIO_FROM_DB(level)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | Number or numeric cell | dB | Level in dB | finite |
| `levelStdDev` | Number or numeric cell | dB | Standard deviation of `level` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.AMPLITUDE_RATIO_FROM_DB_U(20,0.02)
```

```text
10.000000	0.023026	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `DB_DIFFERENCE_U`

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.DB_DIFFERENCE_U(total, background, totalStdDev, backgroundStdDev)`. The plain call is `=ACOUSTICS.DB_DIFFERENCE(total, background)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `total` | Number or numeric cell | dB | Total level in dB | finite and above background |
| `background` | Number or numeric cell | dB | Background level in dB | finite |
| `totalStdDev` | Number or numeric cell | dB | Standard deviation of `total` | finite, not negative; empty or 0 is exact |
| `backgroundStdDev` | Number or numeric cell | dB | Standard deviation of `background` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.DB_DIFFERENCE_U(65,55,0.065,0.055)
```

```text
64.542425	0.072480	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `EXPOSURE_LEVEL_FROM_LEQ_U`

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ_U(leq, duration, leqStdDev, durationStdDev)`. The plain call is `=ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ(leq, duration)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `leq` | Number or numeric cell | dB | Equivalent level in dB | finite |
| `duration` | Number or numeric cell | s | Duration in s | finite and positive |
| `leqStdDev` | Number or numeric cell | dB | Standard deviation of `leq` | finite, not negative; empty or 0 is exact |
| `durationStdDev` | Number or numeric cell | s | Standard deviation of `duration` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ_U(65,60,0.065,0.06)
```

```text
82.781513	0.065145	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `ALLOWED_DURATION_U`

**In plain words:** Tells you how long a sound can last under the noise rule you supply. Each exchange-rate increase halves that time. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.ALLOWED_DURATION_U(level, criterionLevel, criterionDuration, exchangeRate, levelStdDev, criterionLevelStdDev, criterionDurationStdDev, exchangeRateStdDev)`. The plain call is `=ACOUSTICS.ALLOWED_DURATION(level, criterionLevel, criterionDuration, exchangeRate)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | Number or numeric cell | dB | Level in dB | finite |
| `criterionLevel` | Number or numeric cell | dB | Criterion level in dB | finite |
| `criterionDuration` | Number or numeric cell | s (or chosen time unit for ALLOWED_DURATION) | Criterion duration in the desired time unit | finite and positive |
| `exchangeRate` | Number or numeric cell | dB | Exchange rate in dB | finite and positive |
| `levelStdDev` | Number or numeric cell | dB | Standard deviation of `level` | finite, not negative; empty or 0 is exact |
| `criterionLevelStdDev` | Number or numeric cell | dB | Standard deviation of `criterionLevel` | finite, not negative; empty or 0 is exact |
| `criterionDurationStdDev` | Number or numeric cell | s (or chosen time unit for ALLOWED_DURATION) | Standard deviation of `criterionDuration` | finite, not negative; empty or 0 is exact |
| `exchangeRateStdDev` | Number or numeric cell | dB | Standard deviation of `exchangeRate` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.ALLOWED_DURATION_U(88,85,28800,3,0.088,0.085,29,0.003)
```

```text
14400.000000	407.444818	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `DOSE_TO_TWA_U`

**In plain words:** Turns a noise dose into the average level for your noise rule. A dose of 100 percent gives the criterion level. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.DOSE_TO_TWA_U(dose, criterionLevel, exchangeRate, doseStdDev, criterionLevelStdDev, exchangeRateStdDev)`. The plain call is `=ACOUSTICS.DOSE_TO_TWA(dose, criterionLevel, exchangeRate)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dose` | Number or numeric cell | % | Dose in percent | finite and nonnegative |
| `criterionLevel` | Number or numeric cell | dB | Criterion level in dB | finite |
| `exchangeRate` | Number or numeric cell | dB | Exchange rate in dB | finite and positive |
| `doseStdDev` | Number or numeric cell | % | Standard deviation of `dose` | finite, not negative; empty or 0 is exact |
| `criterionLevelStdDev` | Number or numeric cell | dB | Standard deviation of `criterionLevel` | finite, not negative; empty or 0 is exact |
| `exchangeRateStdDev` | Number or numeric cell | dB | Standard deviation of `exchangeRate` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.DOSE_TO_TWA_U(150,85,3,0.15,0.085,0.003)
```

```text
86.754888	0.085128	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `MASS_LAW_NORMAL_U`

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.MASS_LAW_NORMAL_U(surfaceMass, frequency, impedance, surfaceMassStdDev, frequencyStdDev, impedanceStdDev)`. The plain call is `=ACOUSTICS.MASS_LAW_NORMAL(surfaceMass, frequency, impedance)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surfaceMass` | Number or numeric cell | kg/m² | Surface mass in kg/m^2 | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `impedance` | Number or numeric cell | rayl | Fluid impedance in rayl | finite and positive |
| `surfaceMassStdDev` | Number or numeric cell | kg/m² | Standard deviation of `surfaceMass` | finite, not negative; empty or 0 is exact |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |
| `impedanceStdDev` | Number or numeric cell | rayl | Standard deviation of `impedance` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.MASS_LAW_NORMAL_U(10,1000,413.3,0.01,1,0.41)
```

```text
37.618441	0.015002	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `MASS_LAW_DIFFUSE_U`

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.MASS_LAW_DIFFUSE_U(surfaceMass, frequency, impedance, limitAngle, surfaceMassStdDev, frequencyStdDev, impedanceStdDev, limitAngleStdDev)`. The plain call is `=ACOUSTICS.MASS_LAW_DIFFUSE(surfaceMass, frequency, impedance, limitAngle)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surfaceMass` | Number or numeric cell | kg/m² | Surface mass in kg/m^2 | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `impedance` | Number or numeric cell | rayl | Fluid impedance in rayl | finite and positive |
| `limitAngle` | Number or numeric cell | rad | Limit angle in radians | finite in (0, pi/2] |
| `surfaceMassStdDev` | Number or numeric cell | kg/m² | Standard deviation of `surfaceMass` | finite, not negative; empty or 0 is exact |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |
| `impedanceStdDev` | Number or numeric cell | rayl | Standard deviation of `impedance` | finite, not negative; empty or 0 is exact |
| `limitAngleStdDev` | Number or numeric cell | rad | Standard deviation of `limitAngle` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.MASS_LAW_DIFFUSE_U(10,1000,413.3,1.4,0.01,1,0.41,0.0014)
```

```text
32.002187	0.023195	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `CRITICAL_FREQUENCY_U`

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.CRITICAL_FREQUENCY_U(speed, thickness, youngModulus, density, poissonRatio, speedStdDev, thicknessStdDev, youngModulusStdDev, densityStdDev, poissonRatioStdDev)`. The plain call is `=ACOUSTICS.CRITICAL_FREQUENCY(speed, thickness, youngModulus, density, poissonRatio)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `thickness` | Number or numeric cell | m | Plate thickness in m | finite and positive |
| `youngModulus` | Number or numeric cell | Pa | Young modulus in Pa | finite and positive |
| `density` | Number or numeric cell | kg/m³ | Density in kg/m^3 | finite and positive |
| `poissonRatio` | Number or numeric cell | 1 | Poisson ratio, dimensionless | finite in [0, 1) |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |
| `thicknessStdDev` | Number or numeric cell | m | Standard deviation of `thickness` | finite, not negative; empty or 0 is exact |
| `youngModulusStdDev` | Number or numeric cell | Pa | Standard deviation of `youngModulus` | finite, not negative; empty or 0 is exact |
| `densityStdDev` | Number or numeric cell | kg/m³ | Standard deviation of `density` | finite, not negative; empty or 0 is exact |
| `poissonRatioStdDev` | Number or numeric cell | 1 | Standard deviation of `poissonRatio` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.CRITICAL_FREQUENCY_U(343,0.006,70000000000,2500,0.23,0.34,0.000006,70000000,2.5,0.00023)
```

```text
1988.230112	4.634519	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `SABINE_REVERBERATION_TIME_U`

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.SABINE_REVERBERATION_TIME_U(volume, absorptionArea, speed, attenuation, volumeStdDev, absorptionAreaStdDev, speedStdDev, attenuationStdDev)`. The plain call is `=ACOUSTICS.SABINE_REVERBERATION_TIME(volume, absorptionArea, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `absorptionArea` | Number or numeric cell | m² | Absorption area in m^2 | finite and nonnegative |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `absorptionAreaStdDev` | Number or numeric cell | m² | Standard deviation of `absorptionArea` | finite, not negative; empty or 0 is exact |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |
| `attenuationStdDev` | Number or numeric cell | 1/m | Standard deviation of `attenuation` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.SABINE_REVERBERATION_TIME_U(200,40,343,0,0.2,0.04,0.34,0.001)
```

```text
0.805569	0.016171	near_limit: attenuation
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `EYRING_REVERBERATION_TIME_U`

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.EYRING_REVERBERATION_TIME_U(volume, surfaceArea, meanCoefficient, speed, attenuation, volumeStdDev, surfaceAreaStdDev, meanCoefficientStdDev, speedStdDev, attenuationStdDev)`. The plain call is `=ACOUSTICS.EYRING_REVERBERATION_TIME(volume, surfaceArea, meanCoefficient, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `surfaceArea` | Number or numeric cell | m² | Surface area in m^2 | finite and positive |
| `meanCoefficient` | Number or numeric cell | 1 | Mean coefficient, dimensionless | finite in [0, 1] |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `surfaceAreaStdDev` | Number or numeric cell | m² | Standard deviation of `surfaceArea` | finite, not negative; empty or 0 is exact |
| `meanCoefficientStdDev` | Number or numeric cell | 1 | Standard deviation of `meanCoefficient` | finite, not negative; empty or 0 is exact |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |
| `attenuationStdDev` | Number or numeric cell | 1/m | Standard deviation of `attenuation` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.EYRING_REVERBERATION_TIME_U(200,190,0.2,343,0,0.2,0.19,0.0002,0.34,0.001)
```

```text
0.760020	0.014426	near_limit: attenuation
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `SABINE_ABSORPTION_AREA_U`

**In plain words:** Tells you the absorption area needed for a chosen room echo time. Use it to plan sound treatment. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.SABINE_ABSORPTION_AREA_U(volume, reverberationTime, speed, attenuation, volumeStdDev, reverberationTimeStdDev, speedStdDev, attenuationStdDev)`. The plain call is `=ACOUSTICS.SABINE_ABSORPTION_AREA(volume, reverberationTime, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `reverberationTime` | Number or numeric cell | s | Reverberation time in s | finite and positive |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `reverberationTimeStdDev` | Number or numeric cell | s | Standard deviation of `reverberationTime` | finite, not negative; empty or 0 is exact |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |
| `attenuationStdDev` | Number or numeric cell | 1/m | Standard deviation of `attenuation` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.SABINE_ABSORPTION_AREA_U(200,0.8,343,0,0.2,0.0008,0.34,0.001)
```

```text
40.278456	0.803019	near_limit: attenuation
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `EYRING_MEAN_COEFFICIENT_U`

**In plain words:** Tells you the mean surface absorption needed for a chosen room echo time. Use it to select room finishes. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.EYRING_MEAN_COEFFICIENT_U(volume, surfaceArea, reverberationTime, speed, attenuation, volumeStdDev, surfaceAreaStdDev, reverberationTimeStdDev, speedStdDev, attenuationStdDev)`. The plain call is `=ACOUSTICS.EYRING_MEAN_COEFFICIENT(volume, surfaceArea, reverberationTime, speed, attenuation)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `surfaceArea` | Number or numeric cell | m² | Surface area in m^2 | finite and positive |
| `reverberationTime` | Number or numeric cell | s | Reverberation time in s | finite and positive |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `attenuation` | Number or numeric cell | 1/m | Air power attenuation in 1/m | finite and nonnegative |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `surfaceAreaStdDev` | Number or numeric cell | m² | Standard deviation of `surfaceArea` | finite, not negative; empty or 0 is exact |
| `reverberationTimeStdDev` | Number or numeric cell | s | Standard deviation of `reverberationTime` | finite, not negative; empty or 0 is exact |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |
| `attenuationStdDev` | Number or numeric cell | 1/m | Standard deviation of `attenuation` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.EYRING_MEAN_COEFFICIENT_U(200,190,0.8,343,0,0.2,0.19,0.0008,0.34,0.001)
```

```text
0.191029	0.003423	near_limit: attenuation
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `ROOM_CONSTANT_U`

**In plain words:** Combines room absorption into a number for sound field calculations. Use it to find the effect of reflected sound. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.ROOM_CONSTANT_U(absorptionArea, meanCoefficient, absorptionAreaStdDev, meanCoefficientStdDev)`. The plain call is `=ACOUSTICS.ROOM_CONSTANT(absorptionArea, meanCoefficient)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `absorptionArea` | Number or numeric cell | m² | Absorption area in m^2 | finite and positive |
| `meanCoefficient` | Number or numeric cell | 1 | Mean coefficient, dimensionless | finite in [0, 1) |
| `absorptionAreaStdDev` | Number or numeric cell | m² | Standard deviation of `absorptionArea` | finite, not negative; empty or 0 is exact |
| `meanCoefficientStdDev` | Number or numeric cell | 1 | Standard deviation of `meanCoefficient` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.ROOM_CONSTANT_U(40,0.2,0.04,0.0002)
```

```text
50.000000	0.051539	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `CRITICAL_DISTANCE_U`

**In plain words:** Tells you where direct and reflected sound have equal energy. Use it to choose a microphone distance. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.CRITICAL_DISTANCE_U(directivity, roomConstant, directivityStdDev, roomConstantStdDev)`. The plain call is `=ACOUSTICS.CRITICAL_DISTANCE(directivity, roomConstant)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `directivity` | Number or numeric cell | 1 | Directivity factor, dimensionless | finite and positive |
| `roomConstant` | Number or numeric cell | m² | Room constant in m^2 | finite and positive |
| `directivityStdDev` | Number or numeric cell | 1 | Standard deviation of `directivity` | finite, not negative; empty or 0 is exact |
| `roomConstantStdDev` | Number or numeric cell | m² | Standard deviation of `roomConstant` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.CRITICAL_DISTANCE_U(2,50,0.002,0.05)
```

```text
1.410474	0.000997	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `DIRECT_REVERBERANT_LEVEL_U`

**In plain words:** Tells you the combined direct and reflected sound level at a distance. Use it for a source in a room. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.DIRECT_REVERBERANT_LEVEL_U(powerLevel, directivity, distance, roomConstant, powerLevelStdDev, directivityStdDev, distanceStdDev, roomConstantStdDev)`. The plain call is `=ACOUSTICS.DIRECT_REVERBERANT_LEVEL(powerLevel, directivity, distance, roomConstant)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `powerLevel` | Number or numeric cell | dB | Power level in dB | finite and positive |
| `directivity` | Number or numeric cell | 1 | Directivity factor, dimensionless | finite and positive |
| `distance` | Number or numeric cell | m | Distance in m | finite and positive |
| `roomConstant` | Number or numeric cell | m² | Room constant in m^2 | finite and positive |
| `powerLevelStdDev` | Number or numeric cell | dB | Standard deviation of `powerLevel` | finite, not negative; empty or 0 is exact |
| `directivityStdDev` | Number or numeric cell | 1 | Standard deviation of `directivity` | finite, not negative; empty or 0 is exact |
| `distanceStdDev` | Number or numeric cell | m | Standard deviation of `distance` | finite, not negative; empty or 0 is exact |
| `roomConstantStdDev` | Number or numeric cell | m² | Standard deviation of `roomConstant` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.DIRECT_REVERBERANT_LEVEL_U(90,2,3,50,0.09,0.002,0.003,0.05)
```

```text
79.898229	0.090087	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `SCHROEDER_FREQUENCY_U`

**In plain words:** Estimates where separate room resonances start to overlap. Use it to choose a room sound model. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.SCHROEDER_FREQUENCY_U(reverberationTime, volume, speed, reverberationTimeStdDev, volumeStdDev, speedStdDev)`. The plain call is `=ACOUSTICS.SCHROEDER_FREQUENCY(reverberationTime, volume, speed)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `reverberationTime` | Number or numeric cell | s | Reverberation time in s | finite and positive |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `reverberationTimeStdDev` | Number or numeric cell | s | Standard deviation of `reverberationTime` | finite, not negative; empty or 0 is exact |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.SCHROEDER_FREQUENCY_U(0.8,200,343,0.0008,0.2,0.34)
```

```text
132.383341	0.217963	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `MODE_COUNT_U`

**In plain words:** Estimates how many room resonances fall below a frequency. The estimate can have a fractional part. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.MODE_COUNT_U(volume, area, edgeLength, frequency, speed, volumeStdDev, areaStdDev, edgeLengthStdDev, frequencyStdDev, speedStdDev)`. The plain call is `=ACOUSTICS.MODE_COUNT(volume, area, edgeLength, frequency, speed)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `area` | Number or numeric cell | m² | Total surface area in m^2 | finite and positive |
| `edgeLength` | Number or numeric cell | m | Total edge length in m | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and nonnegative |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `areaStdDev` | Number or numeric cell | m² | Standard deviation of `area` | finite, not negative; empty or 0 is exact |
| `edgeLengthStdDev` | Number or numeric cell | m | Standard deviation of `edgeLength` | finite, not negative; empty or 0 is exact |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.MODE_COUNT_U(60,94,48,500,343,0.06,0.094,0.048,0.5,0.34)
```

```text
944.142996	3.825996	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `MODAL_DENSITY_U`

**In plain words:** Estimates how many room resonances occur per hertz near a frequency. Use it to judge resonance overlap. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.MODAL_DENSITY_U(volume, area, edgeLength, frequency, speed, volumeStdDev, areaStdDev, edgeLengthStdDev, frequencyStdDev, speedStdDev)`. The plain call is `=ACOUSTICS.MODAL_DENSITY(volume, area, edgeLength, frequency, speed)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `area` | Number or numeric cell | m² | Total surface area in m^2 | finite and positive |
| `edgeLength` | Number or numeric cell | m | Total edge length in m | finite and positive |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and nonnegative |
| `speed` | Number or numeric cell | m/s | Sound speed in m/s | finite and positive |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `areaStdDev` | Number or numeric cell | m² | Standard deviation of `area` | finite, not negative; empty or 0 is exact |
| `edgeLengthStdDev` | Number or numeric cell | m | Standard deviation of `edgeLength` | finite, not negative; empty or 0 is exact |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |
| `speedStdDev` | Number or numeric cell | m/s | Standard deviation of `speed` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.MODAL_DENSITY_U(60,94,48,500,343,0.06,0.094,0.048,0.5,0.34)
```

```text
5.316111	0.018740	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `MEAN_FREE_PATH_U`

**In plain words:** Tells you the average distance between wall reflections. Use it for a diffuse room sound model. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.MEAN_FREE_PATH_U(volume, area, volumeStdDev, areaStdDev)`. The plain call is `=ACOUSTICS.MEAN_FREE_PATH(volume, area)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | Number or numeric cell | m³ | Volume in m^3 | finite and positive |
| `area` | Number or numeric cell | m² | Total surface area in m^2 | finite and positive |
| `volumeStdDev` | Number or numeric cell | m³ | Standard deviation of `volume` | finite, not negative; empty or 0 is exact |
| `areaStdDev` | Number or numeric cell | m² | Standard deviation of `area` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.MEAN_FREE_PATH_U(60,94,0.06,0.094)
```

```text
2.553191	0.003611	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `A_WEIGHTING_U`

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.A_WEIGHTING_U(frequency, frequencyStdDev)`. The plain call is `=ACOUSTICS.A_WEIGHTING(frequency)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.A_WEIGHTING_U(1000,1)
```

```text
0.000344	0.003053	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `C_WEIGHTING_U`

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.C_WEIGHTING_U(frequency, frequencyStdDev)`. The plain call is `=ACOUSTICS.C_WEIGHTING(frequency)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.C_WEIGHTING_U(1000,1)
```

```text
0.000098	0.000109	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

### `FREQUENCY_WEIGHTING_U`

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings. This form also takes the standard deviation of each measured input.

**Call:** `=ACOUSTICS.FREQUENCY_WEIGHTING_U(weighting, frequency, frequencyStdDev)`. The plain call is `=ACOUSTICS.FREQUENCY_WEIGHTING(weighting, frequency)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | Number or numeric cell | 1 | Weighting enum: 0 A, 1 C, 2 Z | Integer: 0 A, 1 C, 2 Z |
| `frequency` | Number or numeric cell | Hz | Frequency in Hz | finite and positive |
| `frequencyStdDev` | Number or numeric cell | Hz | Standard deviation of `frequency` | finite, not negative; empty or 0 is exact |

**Result:** One row of three cells: value, std_dev, note. The value is the same number as the plain call. The note cell is empty, or holds the text `near_limit: <input>` when the input plus or minus two standard deviations leaves its range.

**Errors:** `#NUM!` if an input violates a limit above, or a standard deviation is negative or not a number. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells.

**Example:** Enter this formula in an empty cell. It fills three cells; `(empty)` marks an empty note cell.

```excel
=ACOUSTICS.FREQUENCY_WEIGHTING_U(0,1000,1)
```

```text
0.000344	0.003053	(empty)
```

**Method:** It propagates the standard deviations through the partial derivatives of the plain function, with independent inputs.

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
