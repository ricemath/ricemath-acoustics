# @ricemath/acoustics, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb)

Acoustics is the study of sound. This library does the sound math for you. It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.

People who build rooms, measure noise or write audio software use it. So do students. For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.

The library works with plain numbers. It does not read audio files or draw graphs. Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

The package has 63 functions. It is an ES module (a JavaScript file that uses `import`). It has type declarations for TypeScript. It has no dependencies. Every number comes from a WebAssembly file (`acoustics.wasm`) in the package.

## Install

```sh
npm install @ricemath/acoustics
```

- Node 22 or later, or a browser that runs WebAssembly and ES modules.
- The package works on every platform that has Node 22. It has no native code.
- The current release is 0.1.1 (npm, 2026-12-11).

```js
import { load, AcousticsError } from '@ricemath/acoustics';
```

## Quick start

Node. This program gets a result:

```js
import { load } from '@ricemath/acoustics';

const m = await load(); // no argument: loads acoustics.wasm packaged next to acoustics.js
console.log(m.f64.dbFromPowerRatio(10)); // 10
console.log(m.f64.exactCentreFrequency(3, 0)); // 1000
console.log(m.f64.absorptionArea([10, 20], [0.2, 0.5])); // 12
```

Browser. `load()` fetches `acoustics.wasm` from the URL next to `acoustics.js`. It makes no other network request. When a bundler moves the `.wasm` file, give the bytes to `load`. Pass an `ArrayBuffer` or a typed array. Or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/acoustics';

const bytes = await (await fetch('/assets/acoustics.wasm')).arrayBuffer();
const m = await load(bytes);
```

This program shows an error:

```js
import { load, AcousticsError } from '@ricemath/acoustics';

const m = await load();
try {
  m.f64.airDensity(293.15, -1);
} catch (e) {
  if (!(e instanceof AcousticsError)) throw e;
  console.log(e.status, e.code, e.input, e.reason);
  // 513 invalid_input pressure must be finite and greater than 0
}
```

## Functions

`load()` returns an object with `f64` (double precision) and `f32` (single precision). Both have the same functions. The sections below show `f64`. The examples in this section use `const { f64 } = await load();`.

| Function | What it does |
|---|---|
| [`dbFromPowerRatio`](#dbfrompowerratio) | Turns a power ratio into decibels. |
| [`dbFromAmplitudeRatio`](#dbfromamplituderatio) | Turns a pressure ratio or a voltage ratio into decibels. |
| [`powerRatioFromDb`](#powerratiofromdb) | Turns decibels back into a power ratio. |
| [`amplitudeRatioFromDb`](#amplituderatiofromdb) | Turns decibels back into a pressure ratio or a voltage ratio. |
| [`dbSum`](#dbsum) | Tells you the total level of several sounds that play at the same time. |
| [`dbMean`](#dbmean) | Tells you the average level of several sounds of equal length. |
| [`dbDifference`](#dbdifference) | Tells you the level of a sound source when you know the total level and the level of the background noise. |
| [`speedOfSoundAir`](#speedofsoundair) | Tells you how fast sound moves through dry air at a given temperature. |
| [`airDensity`](#airdensity) | Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. |
| [`characteristicImpedanceAir`](#characteristicimpedanceair) | Tells you how much the air resists a sound wave. |
| [`wavelength`](#wavelength) | Tells you how long one sound wave is, when you know the speed of sound and the frequency. |
| [`molarMassHumidAir`](#molarmasshumidair) | Tells you the mass of one mole of humid air. |
| [`heatCapacityRatioHumidAir`](#heatcapacityratiohumidair) | Tells you the heat capacity ratio of humid air. |
| [`speedOfSoundHumidAir`](#speedofsoundhumidair) | Tells you how fast sound moves through humid air at a given temperature and vapour fraction. |
| [`humidAirDensity`](#humidairdensity) | Tells you how heavy a cubic metre of humid air is, when you know the temperature, the pressure and the vapour fraction. |
| [`massLawNormal`](#masslawnormal) | Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. |
| [`massLawDiffuse`](#masslawdiffuse) | Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. |
| [`criticalFrequency`](#criticalfrequency) | Tells you the frequency where a plate, such as glass or a board, lets much more sound through. |
| [`exactCentreFrequency`](#exactcentrefrequency) | Tells you the exact middle frequency of one band, for example one third-octave band. |
| [`bandEdges`](#bandedges) | Tells you the lowest frequency, the middle frequency and the highest frequency of one band. |
| [`bandIndex`](#bandindex) | Tells you which band a frequency is in. |
| [`bandFilter`](#bandfilter) | Designs a filter that lets one band of sound pass. |
| [`aWeighting`](#aweighting) | Tells you the correction that makes a level match how a person hears at one frequency. |
| [`cWeighting`](#cweighting) | Tells you the correction for the C weighting at one frequency. |
| [`frequencyWeighting`](#frequencyweighting) | Gives you the A, C or Z correction, and you choose which one when you call it. |
| [`weightingFilter`](#weightingfilter) | Designs a filter that gives A or C weighting to a signal. |
| [`weightedBandLevels`](#weightedbandlevels) | Adds the A, C or Z weighting to the level of each band. |
| [`weightedTotalLevel`](#weightedtotallevel) | Adds the A, C or Z weighting to the level of each band, and then adds the energy of all bands into one level. |
| [`equivalentLevel`](#equivalentlevel) | Tells you the steady level that has the same energy as a sound that changes. |
| [`exposureLevel`](#exposurelevel) | Tells you the total sound energy of an event. |
| [`exposureLevelFromLeq`](#exposurelevelfromleq) | Turns a known average level and a duration into the exposure level. |
| [`exceedanceLevel`](#exceedancelevel) | Tells you the level that a sound is louder than for a chosen percent of the time. |
| [`exponentialMeanSquares`](#exponentialmeansquares) | Smooths the squared pressure of a signal with a time constant, as a sound level meter does. |
| [`maxTimeWeightedLevel`](#maxtimeweightedlevel) | Tells you the highest level of a signal after time weighting (Lmax). |
| [`peakLevel`](#peaklevel) | Tells you the level of the highest pressure peak (Lpeak). |
| [`dailyExposureLevel`](#dailyexposurelevel) | Tells you the noise level of a whole work day (LEX). |
| [`noiseDose`](#noisedose) | Tells you how much of the allowed noise a person got, as a percent. |
| [`allowedDuration`](#allowedduration) | Tells you how long a person may stay in a noise of a given level before the dose reaches 100 percent. |
| [`doseToTwa`](#dosetotwa) | Turns a noise dose into the time-weighted average level (TWA) over the criterion duration. |
| [`absorptionArea`](#absorptionarea) | Tells you how much sound all the surfaces of a room take in, as one number. |
| [`meanAbsorptionCoefficient`](#meanabsorptioncoefficient) | Tells you the average absorption of a room, when large surfaces count more than small ones. |
| [`sabineAbsorptionArea`](#sabineabsorptionarea) | Tells you how much absorption area a room needs to get a wanted reverberation time. |
| [`eyringMeanCoefficient`](#eyringmeancoefficient) | Tells you the mean absorption coefficient that a room needs to get a wanted reverberation time. |
| [`sabineReverberationTime`](#sabinereverberationtime) | Tells you how long sound rings in a room, when you know the room volume and its absorption area. |
| [`eyringReverberationTime`](#eyringreverberationtime) | Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. |
| [`millingtonReverberationTime`](#millingtonreverberationtime) | Tells you how long sound rings in a room, with the absorption of each surface counted on its own. |
| [`fitzroyReverberationTime`](#fitzroyreverberationtime) | Tells you the reverberation time of a room by the Fitzroy method. |
| [`schroederDecay`](#schroederdecay) | Turns the response of a room into a decay curve. |
| [`decayTime`](#decaytime) | Tells you the reverberation time of a room from its measured impulse response. |
| [`decayTimeBetween`](#decaytimebetween) | Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. |
| [`clarity`](#clarity) | Tells you how clear a room sounds. |
| [`definition`](#definition) | Tells you what part of the sound energy comes early. |
| [`centreTime`](#centretime) | Tells you the average time at which the sound energy arrives. |
| [`roomConstant`](#roomconstant) | Tells you the room constant, a value that shows how much sound the room takes in. |
| [`criticalDistance`](#criticaldistance) | Tells you the distance from a source where the direct sound and the room sound are equally strong. |
| [`directReverberantLevel`](#directreverberantlevel) | Tells you the sound level at a distance from a source in a room, with the direct sound and the room sound added. |
| [`schroederFrequency`](#schroederfrequency) | Tells you the frequency above which a room acts like a diffuse field. |
| [`rectangularModeFrequency`](#rectangularmodefrequency) | Tells you the frequency of one sound mode of a box-shaped room. |
| [`modeCount`](#modecount) | Tells you how many sound modes a room has below a frequency. |
| [`modalDensity`](#modaldensity) | Tells you how many sound modes a room has for each hertz, at a frequency. |
| [`meanFreePath`](#meanfreepath) | Tells you the average distance that a sound ray goes in a room between two hits on a wall. |
| [`sosResponseDb`](#sosresponsedb) | Tells you how much a filter makes a frequency louder or quieter, in dB. |
| [`sosFilter`](#sosfilter) | Runs a signal through a filter. |

### `dbFromPowerRatio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:** `f64.dbFromPowerRatio(ratio)`. Use `f32.dbFromPowerRatio` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ratio` | number | none | Power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value. |
- **Result:** number. The level in dB.
- **Errors:** `AcousticsError` is thrown. The ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).
- **Example:**

```js
console.log(f64.dbFromPowerRatio(100));
```

```text
20
```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

### `dbFromAmplitudeRatio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:** `f64.dbFromAmplitudeRatio(ratio)`. Use `f32.dbFromAmplitudeRatio` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ratio` | number | none | Amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value. |
- **Result:** number. The level in dB.
- **Errors:** `AcousticsError` is thrown. The ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).
- **Example:**

```js
console.log(f64.dbFromAmplitudeRatio(10));
```

```text
20
```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

### `powerRatioFromDb`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:** `f64.powerRatioFromDb(level)`. Use `f32.powerRatioFromDb` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `level` | number | dB | A level in dB. Finite. A negative level is allowed. |
- **Result:** number. The power ratio, no unit.
- **Errors:** `AcousticsError` is thrown. The level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).
- **Example:**

```js
console.log(f64.powerRatioFromDb(30));
```

```text
1000
```

- **Method:** It computes 10 to the power of the level divided by 10.

### `amplitudeRatioFromDb`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:** `f64.amplitudeRatioFromDb(level)`. Use `f32.amplitudeRatioFromDb` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `level` | number | dB | A level in dB. Finite. A negative level is allowed. |
- **Result:** number. The amplitude ratio, no unit.
- **Errors:** `AcousticsError` is thrown. The level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).
- **Example:**

```js
console.log(f64.amplitudeRatioFromDb(20));
```

```text
10
```

- **Method:** It computes 10 to the power of the level divided by 20.

### `dbSum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:** `f64.dbSum(levels)`. Use `f32.dbSum` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `levels` | array of numbers | dB | A list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed. |
- **Result:** number. The total level in dB.
- **Errors:** `AcousticsError` is thrown. The list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.dbSum([60, 60]));
```

```text
63.01029995663981
```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

### `dbMean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:** `f64.dbMean(levels)`. Use `f32.dbMean` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `levels` | array of numbers | dB | A list of levels in dB with the same reference. At least one value. Each value is finite. |
- **Result:** number. The mean level in dB.
- **Errors:** `AcousticsError` is thrown. The list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.dbMean([60, 70]));
```

```text
67.40362689494243
```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `dbDifference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:** `f64.dbDifference(total, background)`. Use `f32.dbDifference` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `total` | number | dB | The level of source and background together, in dB. Finite. |
  | `background` | number | dB | The level of the background alone, in dB. Finite. It must be lower than `total`. |
- **Result:** number. The level of the source alone, in dB.
- **Errors:** `AcousticsError` is thrown. An input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).
- **Example:**

```js
console.log(f64.dbDifference(70, 60));
```

```text
69.54242509439325
```

- **Method:** It subtracts the energy of the background from the energy of the total.

### `speedOfSoundAir`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:** `f64.speedOfSoundAir(temperature)`. Use `f32.speedOfSoundAir` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `temperature` | number | K | Air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value. |
- **Result:** number. Speed of sound in metres per second (m/s).
- **Errors:** `AcousticsError` is thrown. The temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.speedOfSoundAir(293.15));
```

```text
343.23616559880764
```

- **Method:** It uses the ideal-gas rule for dry air.

### `airDensity`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:** `f64.airDensity(temperature, pressure)`. Use `f32.airDensity` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `temperature` | number | K | Air temperature in kelvin (K). Finite and greater than 0. |
  | `pressure` | number | Pa | Absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure. |
- **Result:** number. Density in kilograms per cubic metre (kg/m^3).
- **Errors:** `AcousticsError` is thrown. The temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.airDensity(293.15, 101325));
```

```text
1.2040889329750157
```

- **Method:** It uses the ideal-gas rule for dry air.

### `characteristicImpedanceAir`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:** `f64.characteristicImpedanceAir(temperature, pressure)`. Use `f32.characteristicImpedanceAir` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `temperature` | number | K | Air temperature in kelvin (K). Finite and greater than 0. |
  | `pressure` | number | Pa | Absolute air pressure in pascal (Pa). Finite and greater than 0. |
- **Result:** number. Impedance in rayl (Pa s/m).
- **Errors:** `AcousticsError` is thrown. The temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.characteristicImpedanceAir(293.15, 101325));
```

```text
413.2868683943041
```

- **Method:** It multiplies the air density by the speed of sound.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:** `f64.wavelength(speed, frequency)`. Use `f32.wavelength` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `speed` | number | m/s | Speed of sound in m/s. Finite and greater than 0. |
  | `frequency` | number | Hz | Frequency in Hz. Finite and greater than 0. |
- **Result:** number. Wavelength in metres (m) when the inputs are in m/s and Hz.
- **Errors:** `AcousticsError` is thrown. The speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.wavelength(343, 1000));
```

```text
0.343
```

- **Method:** It divides the speed by the frequency.

### `molarMassHumidAir`

- **In plain words:** Tells you the mass of one mole of humid air. You need it to find the speed of sound or the density of humid air.
- **Call:** `f64.molarMassHumidAir(vapour_fraction)`. Use `f32.molarMassHumidAir` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. Finite, from 0 to 1. |
- **Result:** number. Molar mass in kilograms per mole (kg/mol).
- **Errors:** `AcousticsError` is thrown. The fraction is not finite or is outside 0 to 1 (`invalid_input`). Give a fraction from 0 to 1.
- **Example:**

```js
console.log(f64.molarMassHumidAir(0.01));
```

```text
0.028855007800000002
```

- **Method:** It mixes the molar masses of dry air and of water vapour by the vapour fraction.

### `heatCapacityRatioHumidAir`

- **In plain words:** Tells you the heat capacity ratio of humid air. You need it to find the speed of sound in humid air.
- **Call:** `f64.heatCapacityRatioHumidAir(vapour_fraction)`. Use `f32.heatCapacityRatioHumidAir` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. Finite, from 0 to 1. |
- **Result:** number. Heat capacity ratio, a number with no unit.
- **Errors:** `AcousticsError` is thrown. The fraction is not finite or is outside 0 to 1 (`invalid_input`). Give a fraction from 0 to 1.
- **Example:**

```js
console.log(f64.heatCapacityRatioHumidAir(0.01));
```

```text
1.3992015968063871
```

- **Method:** It uses the ideal-gas mixture rule: gamma = 1 + 2 / (5 + h), with h the vapour fraction.

### `speedOfSoundHumidAir`

- **In plain words:** Tells you how fast sound moves through humid air at a given temperature and vapour fraction.
- **Call:** `f64.speedOfSoundHumidAir(temperature, vapour_fraction)`. Use `f32.speedOfSoundHumidAir` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `temperature` | number | K | Air temperature. Finite and greater than 0. |
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. Finite, from 0 to 1. |
- **Result:** number. Speed of sound in metres per second (m/s).
- **Errors:** `AcousticsError` is thrown. The temperature is 0 or less, or the fraction is outside 0 to 1 (`invalid_input`). The result is not finite (`no_value`). Correct the named input.
- **Example:**

```js
console.log(f64.speedOfSoundHumidAir(293.15, 0.01));
```

```text
343.78869372115355
```

- **Method:** It uses the ideal-gas mixture of dry air and water vapour.

### `humidAirDensity`

- **In plain words:** Tells you how heavy a cubic metre of humid air is, when you know the temperature, the pressure and the vapour fraction.
- **Call:** `f64.humidAirDensity(temperature, pressure, vapour_fraction)`. Use `f32.humidAirDensity` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `temperature` | number | K | Air temperature. Finite and greater than 0. |
  | `pressure` | number | Pa | Absolute air pressure. Finite and greater than 0. |
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. Finite, from 0 to 1. |
- **Result:** number. Density in kilograms per cubic metre (kg/m^3).
- **Errors:** `AcousticsError` is thrown. The temperature or the pressure is 0 or less, or the fraction is outside 0 to 1 (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.humidAirDensity(293.15, 101325, 0.01));
```

```text
1.199537211168422
```

- **Method:** It uses the ideal-gas mixture of dry air and water vapour.

### `massLawNormal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:** `f64.massLawNormal(surface_mass, frequency, impedance)`. Use `f32.massLawNormal` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `surface_mass` | number | kg/m^2 | Mass of the wall for each square metre, in kg/m^2. Finite and greater than 0. |
  | `frequency` | number | Hz | Frequency in Hz. Finite and greater than 0. |
  | `impedance` | number | rayl | Impedance of the air in rayl. Finite and greater than 0. |
- **Result:** number. Transmission loss in dB.
- **Errors:** `AcousticsError` is thrown. An input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.massLawNormal(10, 1000, 413));
```

```text
37.62474691461549
```

- **Method:** It uses the mass law for a limp wall at normal incidence.

### `massLawDiffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:** `f64.massLawDiffuse(surface_mass, frequency, impedance, limit_angle)`. Use `f32.massLawDiffuse` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `surface_mass` | number | kg/m^2 | Mass of the wall for each square metre, in kg/m^2. Finite and greater than 0. |
  | `frequency` | number | Hz | Frequency in Hz. Finite and greater than 0. |
  | `impedance` | number | rayl | Impedance of the air in rayl. Finite and greater than 0. |
  | `limit_angle` | number | rad | The largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2. |
- **Result:** number. Transmission loss in dB.
- **Errors:** `AcousticsError` is thrown. An input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.massLawDiffuse(10, 1000, 413, 1.3));
```

```text
33.09368207408352
```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `criticalFrequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:** `f64.criticalFrequency(speed, thickness, young_modulus, density, poisson_ratio)`. Use `f32.criticalFrequency` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `speed` | number | m/s | Speed of sound in the air, in m/s. Finite and greater than 0. |
  | `thickness` | number | m | Plate thickness in metres (not millimetres). Finite and greater than 0. |
  | `young_modulus` | number | Pa | Stiffness of the material in pascal (Pa). Finite and greater than 0. |
  | `density` | number | kg/m^3 | Density of the material in kg/m^3. Finite and greater than 0. |
  | `poisson_ratio` | number | none | How much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1. |
- **Result:** number. The critical frequency in Hz.
- **Errors:** `AcousticsError` is thrown. An input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.criticalFrequency(343, 0.01, 7e10, 2700, 0.33));
```

```text
1202.5276712157893
```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### `exactCentreFrequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:** `f64.exactCentreFrequency(fraction, index)`. Use `f32.exactCentreFrequency` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `fraction` | number | none | The band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
  | `index` | number | none | The band number. Any whole number. Band 0 is at or near 1000 Hz. |
- **Result:** number. The exact centre frequency in Hz.
- **Errors:** `AcousticsError` is thrown. `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).
- **Example:**

```js
console.log(f64.exactCentreFrequency(3, 0));
```

```text
1000
```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

### `bandEdges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:** `f64.bandEdges(fraction, index)`. Use `f32.bandEdges` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `fraction` | number | none | The band size as a part of an octave. A whole number of 1 or more. |
  | `index` | number | none | The band number. Any whole number. |
- **Result:** object `Band` with the fields `lower`, `centre` and `upper`. A band with three values in Hz: `lower`, `centre` and `upper`.
- **Errors:** `AcousticsError` is thrown. `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).
- **Example:**

```js
console.log(f64.bandEdges(3, 0));
```

```text
{ lower: 891.2509381337455, centre: 1000, upper: 1122.0184543019634 }
```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

### `bandIndex`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:** `f64.bandIndex(fraction, frequency)`. Use `f32.bandIndex` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `fraction` | number | none | The band size as a part of an octave. A whole number of 1 or more. |
  | `frequency` | number | Hz | The frequency in Hz. Finite and greater than 0. |
- **Result:** number. The band number, a whole number.
- **Errors:** `AcousticsError` is thrown. `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).
- **Example:**

```js
console.log(f64.bandIndex(3, 1000));
```

```text
0
```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### `bandFilter`

- **In plain words:** Designs a filter that lets one band of sound pass. The filter has second-order sections (a chain of small filters).
- **Call:** `f64.bandFilter(fraction, index, order, sample_rate)`. Use `f32.bandFilter` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `fraction` | number | none | Band size as a part of an octave. A whole number of 1 or more. |
  | `index` | number | none | Band number. A whole number. |
  | `order` | number | none | Filter order, 1 to 4. Each order gives one section. |
  | `sample_rate` | number | Hz | Sample rate. Finite and more than twice the upper band edge. |
- **Result:** array of numbers. Array of numbers: six coefficients for each section, in a flat list (`order` sections).
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`). Correct the named input.
- **Example:**

```js
console.log(f64.bandFilter(3, 0, 1, 48000));
```

```text
[
  0.014880085790482278,
  0,
  -0.014880085790482278,
  1,
  -1.9533828720942614,
  0.9702398284190354
]
```

- **Method:** It makes a Butterworth band-pass filter with the bilinear transform, with 0 dB at the centre of the band.

### `aWeighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:** `f64.aWeighting(frequency)`. Use `f32.aWeighting` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `frequency` | number | Hz | Frequency in Hz (not radians for each second). Finite and greater than 0. |
- **Result:** number. The A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** `AcousticsError` is thrown. The frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.aWeighting(1000));
```

```text
0.00034446433275821947
```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

### `cWeighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:** `f64.cWeighting(frequency)`. Use `f32.cWeighting` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `frequency` | number | Hz | Frequency in Hz (not radians for each second). Finite and greater than 0. |
- **Result:** number. The C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** `AcousticsError` is thrown. The frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.cWeighting(1000));
```

```text
0.00009814327569414305
```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequencyWeighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:** `f64.frequencyWeighting(weighting, frequency)`. Use `f32.frequencyWeighting` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `weighting` | number | none | Weighting code: 0 for A, 1 for C, 2 for Z. |
  | `frequency` | number | Hz | Frequency in Hz. Finite and greater than 0. This is also true for Z. |
- **Result:** number. The correction in dB. For Z it is exactly 0.
- **Errors:** `AcousticsError` is thrown. The frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.frequencyWeighting(0, 100));
```

```text
-19.142432431038603
```

- **Method:** It calls the A function, the C function or returns 0 for Z.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `weightingFilter`

- **In plain words:** Designs a filter that gives A or C weighting to a signal. Z gives a filter that changes nothing.
- **Call:** `f64.weightingFilter(weighting, sample_rate)`. Use `f32.weightingFilter` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `weighting` | number | none | Weighting code: 0 for A, 1 for C, 2 for Z. |
  | `sample_rate` | number | Hz | Sample rate. Finite and above 2000 for A and C. |
- **Result:** array of numbers. Array of numbers: six coefficients for each section, in a flat list.
- **Errors:** `AcousticsError` is thrown. The weighting code is unknown or the sample rate is outside its limit (`invalid_input`).
- **Example:**

```js
console.log(f64.weightingFilter(2, 48000));
```

```text
[]
```

- **Method:** It uses the bilinear transform of the analog weighting, with 0 dB gain at 1000 Hz.

### `weightedBandLevels`

- **In plain words:** Adds the A, C or Z weighting to the level of each band.
- **Call:** `f64.weightedBandLevels(weighting, fraction, first_index, band_levels)`. Use `f32.weightedBandLevels` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `weighting` | number | none | Weighting code: 0 for A, 1 for C, 2 for Z. |
  | `fraction` | number | none | Band size as a part of an octave. A whole number of 1 or more. |
  | `first_index` | number | none | Band number of the first level. A whole number. |
  | `band_levels` | array of numbers | dB | Levels of the bands, one after the other. At least one value. |
- **Result:** array of numbers. Array of numbers in dB, as long as `band_levels`.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit or `band_levels` is empty (`invalid_input`).
- **Example:**

```js
console.log(f64.weightedBandLevels(0, 1, 0, [60, 60]));
```

```text
[ 60.000344464332755, 61.20028629446243 ]
```

- **Method:** It adds the weighting at the centre frequency of each band.

### `weightedTotalLevel`

- **In plain words:** Adds the A, C or Z weighting to the level of each band, and then adds the energy of all bands into one level.
- **Call:** `f64.weightedTotalLevel(weighting, fraction, first_index, band_levels)`. Use `f32.weightedTotalLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `weighting` | number | none | Weighting code: 0 for A, 1 for C, 2 for Z. |
  | `fraction` | number | none | Band size as a part of an octave. A whole number of 1 or more. |
  | `first_index` | number | none | Band number of the first level. A whole number. |
  | `band_levels` | array of numbers | dB | Levels of the bands, one after the other. At least one value. |
- **Result:** number. Level in dB.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit or `band_levels` is empty (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.weightedTotalLevel(0, 1, 0, [60, 60]));
```

```text
63.6519266949874
```

- **Method:** It weights each band and sums the energy.

### `equivalentLevel`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:** `f64.equivalentLevel(reference, pressures)`. Use `f32.equivalentLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `reference` | number | none | The reference pressure, in the same unit. Finite and greater than 0. |
  | `pressures` | array of numbers | none | Sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed. |
- **Result:** number. The level (Leq) in dB.
- **Errors:** `AcousticsError` is thrown. `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```js
console.log(f64.equivalentLevel(0.00002, [0.02, -0.02, 0.02, -0.02]));
```

```text
60
```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exposureLevel`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:** `f64.exposureLevel(sample_rate, reference, pressures)`. Use `f32.exposureLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second, in Hz. Finite and greater than 0. |
  | `reference` | number | none | The reference pressure, in the same unit. Finite and greater than 0. |
  | `pressures` | array of numbers | none | Sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. |
- **Result:** number. The sound exposure level (SEL) in dB.
- **Errors:** `AcousticsError` is thrown. `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```js
console.log(f64.exposureLevel(48000, 0.00002, new Array(48000).fill(0.02)));
```

```text
60
```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposureLevelFromLeq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:** `f64.exposureLevelFromLeq(leq, duration)`. Use `f32.exposureLevelFromLeq` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `leq` | number | dB | The average level in dB. Finite. |
  | `duration` | number | s | The time of the event in seconds. Finite and greater than 0. |
- **Result:** number. The sound exposure level in dB.
- **Errors:** `AcousticsError` is thrown. `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```js
console.log(f64.exposureLevelFromLeq(70, 3600));
```

```text
105.56302500767288
```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `exceedanceLevel`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:** `f64.exceedanceLevel(percent, levels)`. Use `f32.exceedanceLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `percent` | number | none | The percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1. |
  | `levels` | array of numbers | dB | A list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first. |
- **Result:** number. The level in dB.
- **Errors:** `AcousticsError` is thrown. `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.
- **Example:**

```js
console.log(f64.exceedanceLevel(10, [50, 55, 60, 65, 70]));
```

```text
70
```

- **Method:** It sorts the levels and picks the one at the nearest rank.

### `exponentialMeanSquares`

- **In plain words:** Smooths the squared pressure of a signal with a time constant, as a sound level meter does. You need it for Fast and Slow time weighting.
- **Call:** `f64.exponentialMeanSquares(sample_rate, time_constant, pressures)`. Use `f32.exponentialMeanSquares` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Sample rate. Finite and greater than 0. |
  | `time_constant` | number | s | Time constant. 0.125 is Fast and 1 is Slow. Finite and greater than 0. |
  | `pressures` | array of numbers | Pa | Pressure samples. At least one value. Each value is finite. |
- **Result:** array of numbers. Array of numbers in Pa^2, as long as `pressures`.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit or `pressures` is empty (`invalid_input`). A result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.exponentialMeanSquares(1000, 0.125, [0, 1, 1, 1]));
```

```text
[ 0, 0.00796808516293937, 0.015872679944714883, 0.023714290242090687 ]
```

- **Method:** It applies a one-pole exponential filter to the squared samples.

### `maxTimeWeightedLevel`

- **In plain words:** Tells you the highest level of a signal after time weighting (Lmax). You need it to report the loudest moment of a noise.
- **Call:** `f64.maxTimeWeightedLevel(sample_rate, time_constant, reference, pressures)`. Use `f32.maxTimeWeightedLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Sample rate. Finite and greater than 0. |
  | `time_constant` | number | s | Time constant. 0.125 is Fast and 1 is Slow. Finite and greater than 0. |
  | `reference` | number | Pa | Reference pressure. Finite and greater than 0. Use 0.00002 for air. |
  | `pressures` | array of numbers | Pa | Pressure samples. At least one value. Each value is finite. |
- **Result:** number. Level in dB.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit or `pressures` is empty (`invalid_input`). All samples are 0, or the result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.maxTimeWeightedLevel(1000, 0.125, 0.00002, [0, 1, 1, 1]));
```

```text
77.7295013961834
```

- **Method:** It finds the largest exponentially smoothed mean square and turns it into a level.

### `peakLevel`

- **In plain words:** Tells you the level of the highest pressure peak (Lpeak). You need it to check short loud sounds.
- **Call:** `f64.peakLevel(reference, pressures)`. Use `f32.peakLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `reference` | number | Pa | Reference pressure. Finite and greater than 0. Use 0.00002 for air. |
  | `pressures` | array of numbers | Pa | Pressure samples. At least one value. Each value is finite. |
- **Result:** number. Level in dB.
- **Errors:** `AcousticsError` is thrown. The reference is 0 or less, or `pressures` is empty or has a value that is not finite (`invalid_input`). All samples are 0 (`no_value`).
- **Example:**

```js
console.log(f64.peakLevel(0.00002, [0.02, -0.04]));
```

```text
66.02059991327963
```

- **Method:** It uses 20 log10(largest absolute pressure / reference).

### `dailyExposureLevel`

- **In plain words:** Tells you the noise level of a whole work day (LEX). You give the levels and the time of each part of the day.
- **Call:** `f64.dailyExposureLevel(reference_duration, levels, durations)`. Use `f32.dailyExposureLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `reference_duration` | number | s | Reference duration, for example 28800 for 8 hours. Finite and greater than 0. |
  | `levels` | array of numbers | dB | Levels of the parts of the day. At least one value. |
  | `durations` | array of numbers | s | Duration of each part. As many values as `levels`. Each is 0 or more. |
- **Result:** number. Level in dB.
- **Errors:** `AcousticsError` is thrown. The lists differ in length or are empty, or a value is outside its limit (`invalid_input`). All durations are 0 (`no_value`).
- **Example:**

```js
console.log(f64.dailyExposureLevel(28800, [85, 95], [14400, 3600]));
```

```text
87.43038048686294
```

- **Method:** It adds the energy of each part, weighted by its duration, and divides by the reference duration.

### `noiseDose`

- **In plain words:** Tells you how much of the allowed noise a person got, as a percent. 100 percent is the limit.
- **Call:** `f64.noiseDose(criterion_level, criterion_duration, exchange_rate, threshold, levels, durations)`. Use `f32.noiseDose` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `criterion_level` | number | dB | Criterion level, for example 90. Finite. |
  | `criterion_duration` | number | s | Criterion duration, for example 28800 for 8 hours. Finite and greater than 0. |
  | `exchange_rate` | number | dB | Exchange rate: the level step that halves the allowed time, for example 5. Finite and greater than 0. |
  | `threshold` | number | dB | Threshold: parts below this level do not count. Finite. |
  | `levels` | array of numbers | dB | Levels of the parts of the day. At least one value. |
  | `durations` | array of numbers | s | Duration of each part. As many values as `levels`. Each is 0 or more. |
- **Result:** number. Dose in percent.
- **Errors:** `AcousticsError` is thrown. The lists differ in length or are empty, or a value is outside its limit (`invalid_input`). All durations are 0 or no part is above the threshold (`no_value`).
- **Example:**

```js
console.log(f64.noiseDose(90, 28800, 5, 80, [85, 95], [14400, 3600]).toFixed(3));
```

```text
50.000
```

- **Method:** It adds duration / allowed duration for each part above the threshold, and multiplies by 100.

### `allowedDuration`

- **In plain words:** Tells you how long a person may stay in a noise of a given level before the dose reaches 100 percent.
- **Call:** `f64.allowedDuration(level, criterion_level, criterion_duration, exchange_rate)`. Use `f32.allowedDuration` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `level` | number | dB | Noise level. Finite. |
  | `criterion_level` | number | dB | Criterion level, for example 90. Finite. |
  | `criterion_duration` | number | s | Criterion duration, for example 28800. Finite and greater than 0. |
  | `exchange_rate` | number | dB | Exchange rate, for example 5. Finite and greater than 0. |
- **Result:** number. Allowed duration in seconds.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite or is too small to store (`no_value`).
- **Example:**

```js
console.log(f64.allowedDuration(95, 90, 28800, 5).toFixed(3));
```

```text
14400.000
```

- **Method:** It uses T = Tc * 2^(-(L - Lc) / q).

### `doseToTwa`

- **In plain words:** Turns a noise dose into the time-weighted average level (TWA) over the criterion duration.
- **Call:** `f64.doseToTwa(dose, criterion_level, exchange_rate)`. Use `f32.doseToTwa` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `dose` | number | percent | Dose. Finite and greater than 0. |
  | `criterion_level` | number | dB | Criterion level, for example 90. Finite. |
  | `exchange_rate` | number | dB | Exchange rate, for example 5. Finite and greater than 0. |
- **Result:** number. Level in dB.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The dose is 0 or the result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.doseToTwa(100, 90, 5));
```

```text
90
```

- **Method:** It uses TWA = Lc + q log2(D / 100).

### `absorptionArea`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:** `f64.absorptionArea(areas, coefficients)`. Use `f32.absorptionArea` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `areas` | array of numbers | m^2 | The area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more. |
  | `coefficients` | array of numbers | none | The absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |
- **Result:** number. The absorption area in the same unit as the areas (for example m^2).
- **Errors:** `AcousticsError` is thrown. A list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).
- **Example:**

```js
console.log(f64.absorptionArea([10, 20], [0.2, 0.5]));
```

```text
12
```

- **Method:** It multiplies each area by its coefficient and adds the results.

### `meanAbsorptionCoefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:** `f64.meanAbsorptionCoefficient(areas, coefficients)`. Use `f32.meanAbsorptionCoefficient` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `areas` | array of numbers | none | The area of each surface, in one unit. At least one value. Each value is finite and 0 or more. |
  | `coefficients` | array of numbers | none | The absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1. |
- **Result:** number. The mean coefficient, from 0 to 1, no unit.
- **Errors:** `AcousticsError` is thrown. A list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).
- **Example:**

```js
console.log(f64.meanAbsorptionCoefficient([10, 20], [0.2, 0.5]));
```

```text
0.4
```

- **Method:** It divides the absorption area by the total area.

### `sabineAbsorptionArea`

- **In plain words:** Tells you how much absorption area a room needs to get a wanted reverberation time.
- **Call:** `f64.sabineAbsorptionArea(volume, reverberation_time, speed, attenuation)`. Use `f32.sabineAbsorptionArea` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume. Finite and greater than 0. |
  | `reverberation_time` | number | s | Wanted reverberation time. Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. Finite and greater than 0. |
  | `attenuation` | number | 1/m | Air attenuation. Finite and 0 or more. Use 0 to ignore air. |
- **Result:** number. Absorption area in m^2.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The wanted time is so short that the area is below 0 (`no_value`).
- **Example:**

```js
console.log(f64.sabineAbsorptionArea(200, 0.5, 343, 0));
```

```text
64.4455302995418
```

- **Method:** It inverts the Sabine formula, with an air attenuation term.

### `eyringMeanCoefficient`

- **In plain words:** Tells you the mean absorption coefficient that a room needs to get a wanted reverberation time.
- **Call:** `f64.eyringMeanCoefficient(volume, surface_area, reverberation_time, speed, attenuation)`. Use `f32.eyringMeanCoefficient` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume. Finite and greater than 0. |
  | `surface_area` | number | m^2 | Total surface area. Finite and greater than 0. |
  | `reverberation_time` | number | s | Wanted reverberation time. Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. Finite and greater than 0. |
  | `attenuation` | number | 1/m | Air attenuation. Finite and 0 or more. |
- **Result:** number. Mean absorption coefficient, from 0 to 1, no unit.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The wanted time is too short for the room (`no_value`).
- **Example:**

```js
console.log(f64.eyringMeanCoefficient(200, 220, 0.5, 343, 0));
```

```text
0.2539287907940945
```

- **Method:** It inverts the Eyring formula.

### `sabineReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:** `f64.sabineReverberationTime(volume, absorption_area, speed, attenuation)`. Use `f32.sabineReverberationTime` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume in m^3. Finite and greater than 0. |
  | `absorption_area` | number | m^2 | Absorption area in m^2. Finite and 0 or more. |
  | `speed` | number | m/s | Speed of sound in m/s. Finite and greater than 0. |
  | `attenuation` | number | none | How much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air. |
- **Result:** number. Reverberation time in seconds.
- **Errors:** `AcousticsError` is thrown. An input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).
- **Example:**

```js
console.log(f64.sabineReverberationTime(200, 12, 343, 0));
```

```text
2.685230429147575
```

- **Method:** It uses the Sabine formula.

### `eyringReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:** `f64.eyringReverberationTime(volume, surface_area, mean_coefficient, speed, attenuation)`. Use `f32.eyringReverberationTime` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume in m^3. Finite and greater than 0. |
  | `surface_area` | number | m^2 | Total area of all room surfaces in m^2. Finite and greater than 0. |
  | `mean_coefficient` | number | none | Mean absorption coefficient. Finite and from 0 to 1. |
  | `speed` | number | m/s | Speed of sound in m/s. Finite and greater than 0. |
  | `attenuation` | number | none | How much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air. |
- **Result:** number. Reverberation time in seconds. A coefficient of 1 gives 0.
- **Errors:** `AcousticsError` is thrown. An input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).
- **Example:**

```js
console.log(f64.eyringReverberationTime(200, 150, 0.2, 343, 0));
```

```text
0.9626916532726455
```

- **Method:** It uses the Eyring formula.

### `millingtonReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:** `f64.millingtonReverberationTime(volume, speed, attenuation, areas, coefficients)`. Use `f32.millingtonReverberationTime` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume in m^3. Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound in m/s. Finite and greater than 0. |
  | `attenuation` | number | none | How much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air. |
  | `areas` | array of numbers | m^2 | The area of each surface in m^2. At least one value. Each value is finite and 0 or more. |
  | `coefficients` | array of numbers | none | The absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1. |
- **Result:** number. Reverberation time in seconds.
- **Errors:** `AcousticsError` is thrown. An input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).
- **Example:**

```js
console.log(f64.millingtonReverberationTime(200, 343, 0, [10, 20], [0.2, 0.5]));
```

```text
2.0021129675662643
```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### `fitzroyReverberationTime`

- **In plain words:** Tells you the reverberation time of a room by the Fitzroy method. Use it when the walls have very different absorption.
- **Call:** `f64.fitzroyReverberationTime(volume, speed, areas, coefficients)`. Use `f32.fitzroyReverberationTime` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume. Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. Finite and greater than 0. |
  | `areas` | array of numbers | m^2 | Areas of the surfaces. Each 0 or more. |
  | `coefficients` | array of numbers | none | Absorption coefficient of each surface. As many values as `areas`. Each above 0 and at most 1. |
- **Result:** number. Reverberation time in seconds.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit or the lists differ in length (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.fitzroyReverberationTime(200, 343, [50, 50, 60], [0.2, 0.5, 0.3]));
```

```text
0.5845740179403879
```

- **Method:** It uses the Fitzroy formula: it sums the area of each surface divided by -ln(1 - coefficient).

### `schroederDecay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:** `f64.schroederDecay(impulse)`. Use `f32.schroederDecay` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `impulse` | array of numbers | none | The impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
- **Result:** array of numbers. Array of numbers: the decay curve in dB, as long as `impulse`. It starts at 0 dB and does not rise.
- **Errors:** `AcousticsError` is thrown. `impulse` is empty or has a value that is not finite (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```js
console.log(f64.schroederDecay([1, 0.5, 0.25, 0.125]));
```

```text
[ 0, -6.071996309803734, -12.30448921378274, -19.294189257142925 ]
```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `decayTime`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:** `f64.decayTime(sample_rate, range, impulse)`. Use `f32.decayTime` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second, in Hz. Finite and greater than 0. |
  | `range` | number | none | Range code: 0 for EarlyDecay (0 to -10 dB), 1 for T20 (-5 to -25 dB), 2 for T30 (-5 to -35 dB). |
  | `impulse` | array of numbers | none | The impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. |
- **Result:** number. The reverberation time in seconds.
- **Errors:** `AcousticsError` is thrown. `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).
- **Example:**

```js
const impulse = Array.from({ length: 2000 }, (_, i) => 0.99 ** i);
console.log(f64.decayTime(1000, 1, impulse).toFixed(3));
```

```text
0.687
```

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `decayTimeBetween`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:** `f64.decayTimeBetween(sample_rate, start_db, end_db, impulse)`. Use `f32.decayTimeBetween` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second, in Hz. Finite and greater than 0. |
  | `start_db` | number | dB | The level where the fit starts, in dB. Finite and 0 or less. |
  | `end_db` | number | dB | The level where the fit ends, in dB. Finite and lower than `start_db`. |
  | `impulse` | array of numbers | none | The impulse response, a list of samples. At least one value. Each value is finite. |
- **Result:** number. The reverberation time in seconds.
- **Errors:** `AcousticsError` is thrown. `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value).
- **Example:**

```js
const impulse = Array.from({ length: 2000 }, (_, i) => 0.99 ** i);
console.log(f64.decayTimeBetween(1000, -5, -25, impulse).toFixed(3));
```

```text
0.687
```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:** `f64.clarity(sample_rate, early_time, impulse)`. Use `f32.clarity` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second, in Hz. Finite and greater than 0. |
  | `early_time` | number | s | The end of the early part, in seconds (not milliseconds). Finite and greater than 0. |
  | `impulse` | array of numbers | none | The impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. |
- **Result:** number. The clarity in dB.
- **Errors:** `AcousticsError` is thrown. `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).
- **Example:**

```js
const impulse = Array.from({ length: 2000 }, (_, i) => 0.99 ** i);
console.log(f64.clarity(1000, 0.08, impulse).toFixed(3));
```

```text
6.013
```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:** `f64.definition(sample_rate, early_time, impulse)`. Use `f32.definition` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second, in Hz. Finite and greater than 0. |
  | `early_time` | number | s | The end of the early part, in seconds. Finite and greater than 0. |
  | `impulse` | array of numbers | none | The impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. |
- **Result:** number. A fraction from 0 to 1. It is not a percent.
- **Errors:** `AcousticsError` is thrown. `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```js
const impulse = Array.from({ length: 2000 }, (_, i) => 0.99 ** i);
console.log(f64.definition(1000, 0.05, impulse).toFixed(3));
```

```text
0.634
```

- **Method:** It divides the early energy by the total energy.

### `centreTime`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:** `f64.centreTime(sample_rate, impulse)`. Use `f32.centreTime` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second, in Hz. Finite and greater than 0. |
  | `impulse` | array of numbers | none | The impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. |
- **Result:** number. The centre time in seconds.
- **Errors:** `AcousticsError` is thrown. `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```js
const impulse = Array.from({ length: 2000 }, (_, i) => 0.99 ** i);
console.log(f64.centreTime(1000, impulse).toFixed(4));
```

```text
0.0493
```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

### `roomConstant`

- **In plain words:** Tells you the room constant, a value that shows how much sound the room takes in.
- **Call:** `f64.roomConstant(absorption_area, mean_coefficient)`. Use `f32.roomConstant` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `absorption_area` | number | m^2 | Absorption area. Finite and greater than 0. |
  | `mean_coefficient` | number | none | Mean absorption coefficient. Finite, 0 or more and less than 1. |
- **Result:** number. Room constant in m^2.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.roomConstant(20, 0.2));
```

```text
25
```

- **Method:** It uses R = A / (1 - mean coefficient).

### `criticalDistance`

- **In plain words:** Tells you the distance from a source where the direct sound and the room sound are equally strong.
- **Call:** `f64.criticalDistance(directivity, room_constant)`. Use `f32.criticalDistance` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `directivity` | number | none | Directivity factor of the source. 1 for a source that sends sound in all directions. Finite and greater than 0. |
  | `room_constant` | number | m^2 | Room constant. Finite and greater than 0. |
- **Result:** number. Distance in metres (m).
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.criticalDistance(1, 25));
```

```text
0.7052369794346953
```

- **Method:** It uses sqrt(Q R / (16 pi)).

### `directReverberantLevel`

- **In plain words:** Tells you the sound level at a distance from a source in a room, with the direct sound and the room sound added.
- **Call:** `f64.directReverberantLevel(power_level, directivity, distance, room_constant)`. Use `f32.directReverberantLevel` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `power_level` | number | dB | Sound power level of the source. Finite. |
  | `directivity` | number | none | Directivity factor. Finite and greater than 0. |
  | `distance` | number | m | Distance from the source. Finite and greater than 0. |
  | `room_constant` | number | m^2 | Room constant. Finite and greater than 0. |
- **Result:** number. Level in dB.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.directReverberantLevel(90, 1, 3, 25));
```

```text
82.27480336870177
```

- **Method:** It adds the energy of the direct field and the reverberant field: Lw + 10 log10(Q / (4 pi r^2) + 4 / R).

### `schroederFrequency`

- **In plain words:** Tells you the frequency above which a room acts like a diffuse field. Below it, single room modes rule.
- **Call:** `f64.schroederFrequency(reverberation_time, volume, speed)`. Use `f32.schroederFrequency` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `reverberation_time` | number | s | Reverberation time. Finite and greater than 0. |
  | `volume` | number | m^3 | Room volume. Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. Finite and greater than 0. |
- **Result:** number. Frequency in Hz.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.schroederFrequency(0.5, 200, 343));
```

```text
104.65822006952095
```

- **Method:** It uses sqrt(c^3 T / (4 ln(10) V)).

### `rectangularModeFrequency`

- **In plain words:** Tells you the frequency of one sound mode of a box-shaped room. A mode is a standing wave.
- **Call:** `f64.rectangularModeFrequency(speed, lengths, orders)`. Use `f32.rectangularModeFrequency` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `speed` | number | m/s | Speed of sound. Finite and greater than 0. |
  | `lengths` | array of numbers | m | The room lengths. Each finite and greater than 0. |
  | `orders` | array of numbers | none | The mode order for each length. Whole numbers, 0 or more, as many as `lengths`. Not all 0. |
- **Result:** number. Frequency in Hz.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit or the lists differ in length (`invalid_input`). All orders are 0 or the result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.rectangularModeFrequency(343, [5, 4, 3], [1, 0, 0]));
```

```text
34.3
```

- **Method:** It uses f = (c / 2) sqrt(sum (n / L)^2).

### `modeCount`

- **In plain words:** Tells you how many sound modes a room has below a frequency.
- **Call:** `f64.modeCount(volume, area, edge_length, frequency, speed)`. Use `f32.modeCount` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume. Finite and greater than 0. |
  | `area` | number | m^2 | Total surface area. Finite and greater than 0. |
  | `edge_length` | number | m | Total edge length. Finite and greater than 0. |
  | `frequency` | number | Hz | Frequency. Finite and 0 or more. |
  | `speed` | number | m/s | Speed of sound. Finite and greater than 0. |
- **Result:** number. Number of modes, as a number.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.modeCount(200, 220, 20, 500, 343));
```

```text
2965.865051968034
```

- **Method:** It uses the Weyl formula with a volume term, a surface term and an edge term.

### `modalDensity`

- **In plain words:** Tells you how many sound modes a room has for each hertz, at a frequency.
- **Call:** `f64.modalDensity(volume, area, edge_length, frequency, speed)`. Use `f32.modalDensity` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume. Finite and greater than 0. |
  | `area` | number | m^2 | Total surface area. Finite and greater than 0. |
  | `edge_length` | number | m | Total edge length. Finite and greater than 0. |
  | `frequency` | number | Hz | Frequency. Finite and 0 or more. |
  | `speed` | number | m/s | Speed of sound. Finite and greater than 0. |
- **Result:** number. Modes for each hertz (1/Hz).
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.modalDensity(200, 220, 20, 500, 343));
```

```text
17.046277886086614
```

- **Method:** It is the derivative of the Weyl mode count with respect to the frequency.

### `meanFreePath`

- **In plain words:** Tells you the average distance that a sound ray goes in a room between two hits on a wall.
- **Call:** `f64.meanFreePath(volume, area)`. Use `f32.meanFreePath` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `volume` | number | m^3 | Room volume. Finite and greater than 0. |
  | `area` | number | m^2 | Total surface area. Finite and greater than 0. |
- **Result:** number. Distance in metres (m).
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.meanFreePath(200, 220));
```

```text
3.6363636363636362
```

- **Method:** It uses 4 V / S.

### `sosResponseDb`

- **In plain words:** Tells you how much a filter makes a frequency louder or quieter, in dB.
- **Call:** `f64.sosResponseDb(frequency, sample_rate, sos)`. Use `f32.sosResponseDb` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `frequency` | number | Hz | Frequency. Greater than 0 and less than half the sample rate. |
  | `sample_rate` | number | Hz | Sample rate. Finite and greater than 0. |
  | `sos` | array of numbers | none | The filter as a flat list of rows of six numbers (b0, b1, b2, a0, a1, a2). |
- **Result:** number. Gain in dB.
- **Errors:** `AcousticsError` is thrown. An input is outside its limit (`invalid_input`). The response is 0 or not finite (`no_value`).
- **Example:**

```js
const sos = f64.weightingFilter(0, 48000);
console.log(f64.sosResponseDb(1000, 48000, sos));
```

```text
0.0003444643327839003
```

- **Method:** It multiplies the transfer function of each section at the given frequency.

### `sosFilter`

- **In plain words:** Runs a signal through a filter. The state lets you filter a long signal in parts.
- **Call:** `f64.sosFilter(sos, state, input)`. Use `f32.sosFilter` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sos` | array of numbers | none | The filter as a flat list of rows of six numbers. |
  | `state` | array of numbers | none | The state: two numbers for each row. Use zeros to start. |
  | `input` | array of numbers | none | The input samples. |
- **Result:** array of numbers. Array of numbers: the filtered samples first, then the new state (two numbers for each row). Give the new state back for the next part.
- **Errors:** `AcousticsError` is thrown. The filter or the state has the wrong length, or a value is not finite (`invalid_input`). The result is not finite (`no_value`).
- **Example:**

```js
console.log(f64.sosFilter([1, 0, 0, 1, 0, 0], [0, 0], [1, 2, 3]));
```

```text
[ 1, 2, 3, 0, 0 ]
```

- **Method:** It uses the transposed direct form II.

## Errors

A core input error or a no-value error throws `AcousticsError`. It extends `Error`. It has these fields:

- `status`: the full C error code, for example `513`.
- `code`: the kind name. It is `invalid_input` (an input is outside its limit), `no_value` (the result does not exist or is not finite) or `bad_call` (an unknown function name or a malformed call, status 100).
- `input`: the name of the input that failed.
- `reason`: the explanation from the core.

An unknown function name or a malformed call throws `bad_call` with status 100. A panic traps as a `WebAssembly.RuntimeError`. To correct an error, read `input` and `reason`, and give a value inside the limits of the function section.

## Number types

All arguments and results are JavaScript numbers. Lists are arrays of numbers, or typed arrays. Integer arguments (for example `fraction` and `index`) must be whole numbers. Weighting codes are A=0, C=1, Z=2.

The `f64` functions use double precision. The `f32` functions round inputs to single precision and widen the results exactly, so a result has about 7 digits. Arrays are copied. The caller keeps the arrays.

## Accuracy

Each function was compared with a separate high-precision calculation (60 digits) on recorded test cases. The `f64` results agree with it to within a few units of the last digit (about 1e-15 relative error for most functions). The `f32` results agree to within a few units of the last digit of single precision (about 1e-7). The repository tests also run each case under Node and check that the result has the same bits as the native Rust build. This describes the test cases. It does not guarantee the accuracy for every input.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-11)

First release on npm as `@ricemath/acoustics`.

- All 35 documented core functions, and the other functions of this page, for `f64` and `f32` numbers, in a WebAssembly module with a JavaScript wrapper.
- Errors come back as structured values with the name of the bad input.

## Help

Questions and faults: [the issues page](https://github.com/ricemath/ricemath-acoustics/issues).

## Technical notes

- Every number comes from the packaged `.wasm` file. The JavaScript wrapper computes nothing. It only copies arrays into the module memory and reads the results back.
- `load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` and `f32` objects have the same functions. Use one instance for each thread, and call it one call at a time.
- `call(name, args)` calls a function by its name with an array of numbers and returns an array of numbers. An unknown name makes no module call.
- Arrays are copied. The caller keeps the arrays. SOS arrays are flat rows of six numbers. `sosFilter` returns the samples, then the updated state.
- The `f32` functions round inputs to single precision, call the single-precision function of the module and widen the result exactly.
- A panic in the module traps as a `WebAssembly.RuntimeError`.
- The repository tests run each recorded case under Node and compare the result bits with the native Rust build. They also run the examples of this page and compare the printed output with the text blocks.
- The file `acoustics.d.ts` has the type of each function. The full build and ABI description is in [docs/wasm.md](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
