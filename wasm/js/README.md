# @ricemath/acoustics, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

This package calculates acoustics values. Acoustics is the study of sound. The package turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the package the room volume and the surface areas with their absorption values. The package tells you the reverberation time in seconds.
The package works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It throws an error when an input is wrong. It never gives a wrong number without a warning.
Every number comes from a packaged WebAssembly (`.wasm`) file. The JavaScript wrapper computes nothing. TypeScript types come with the package.

## Install

```sh
npm install @ricemath/acoustics
```

- Registry: npm, package `@ricemath/acoustics`. The first release is 0.1.1, from 2026-12-11.
- Node 22 or later, on any system that runs Node.
- A browser that runs WebAssembly.
- The package is an ES module only. It has no dependencies.
- The import line:

```js
import { load, AcousticsError } from '@ricemath/acoustics';
```

## Quick start

In Node, `load()` reads `acoustics.wasm` from the package folder. It returns the module object `m`. Use `m.f64` for double precision numbers and `m.f32` for single precision numbers.

This program gets a result:

```js
import { load } from '@ricemath/acoustics';

const m = await load();
console.log(m.f64.dbFromPowerRatio(10));
console.log(m.f64.exactCentreFrequency(3, 0));
console.log(m.f64.absorptionArea([10, 20], [0.2, 0.5]));
```

Printed result:

```text
10
1000
12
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
}
```

Printed result:

```text
513 invalid_input pressure must be finite and greater than 0
```

In a browser, `load()` fetches `acoustics.wasm` from the address next to `acoustics.js`. It makes no other network request. When a bundler moves the `.wasm` file, give the bytes to `load`. Pass an `ArrayBuffer`, a typed array or a `DataView`. Or pass a compiled `WebAssembly.Module`.

```html
<script type="module">
  import { load } from '@ricemath/acoustics';

  const bytes = await (await fetch('/assets/acoustics.wasm')).arrayBuffer();
  const m = await load(bytes);
  console.log(m.f64.dbFromPowerRatio(10));
</script>
```

## Functions

`load()` returns an object with `version` (text), `exports` (the raw module exports), `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same functions. Use one instance for each thread. Call it one call at a time.

Each section below shows `m.f64.<name>`. In the examples, `m` is the object from `const m = await load();`. The units are SI units: kelvin (K), pascal (Pa), hertz (Hz), metre (m), second (s) and decibel (dB). Arrays are arrays of numbers. A list of hours or seconds uses the unit of its table row.

| Function | What it does |
|---|---|
| [`call`](#call) | Calls a function by its snake_case name with raw numbers. |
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
| [`massLawNormal`](#masslawnormal) | Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. |
| [`massLawDiffuse`](#masslawdiffuse) | Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. |
| [`criticalFrequency`](#criticalfrequency) | Tells you the frequency where a plate, such as glass or a board, lets much more sound through. |
| [`exactCentreFrequency`](#exactcentrefrequency) | Tells you the exact middle frequency of one band, for example one third-octave band. |
| [`bandEdges`](#bandedges) | Tells you the lowest frequency, the middle frequency and the highest frequency of one band. |
| [`bandIndex`](#bandindex) | Tells you which band a frequency is in. |
| [`aWeighting`](#aweighting) | Tells you the correction that makes a level match how a person hears at one frequency. |
| [`cWeighting`](#cweighting) | Tells you the correction for the C weighting at one frequency. |
| [`frequencyWeighting`](#frequencyweighting) | Gives you the A, C or Z correction, and you choose which one when you call it. |
| [`equivalentLevel`](#equivalentlevel) | Tells you the steady level that has the same energy as a sound that changes. |
| [`exposureLevel`](#exposurelevel) | Tells you the total sound energy of an event. |
| [`exposureLevelFromLeq`](#exposurelevelfromleq) | Turns a known average level and a duration into the exposure level. |
| [`exceedanceLevel`](#exceedancelevel) | Tells you the level that a sound is louder than for a chosen percent of the time. |
| [`absorptionArea`](#absorptionarea) | Tells you how much sound all the surfaces of a room take in, as one number. |
| [`meanAbsorptionCoefficient`](#meanabsorptioncoefficient) | Tells you the average absorption of a room, when large surfaces count more than small ones. |
| [`sabineReverberationTime`](#sabinereverberationtime) | Tells you how long sound rings in a room, when you know the room volume and its absorption area. |
| [`eyringReverberationTime`](#eyringreverberationtime) | Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. |
| [`millingtonReverberationTime`](#millingtonreverberationtime) | Tells you how long sound rings in a room, with the absorption of each surface counted on its own. |
| [`schroederDecay`](#schroederdecay) | Turns the response of a room into a decay curve. |
| [`decayTime`](#decaytime) | Tells you the reverberation time of a room from its measured impulse response. |
| [`decayTimeBetween`](#decaytimebetween) | Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. |
| [`clarity`](#clarity) | Tells you how clear a room sounds. |
| [`definition`](#definition) | Tells you what part of the sound energy comes early. |
| [`centreTime`](#centretime) | Tells you the average time at which the sound energy arrives. |
| [`molarMassHumidAir`](#molarmasshumidair) | Tells you the molar mass of humid air. |
| [`heatCapacityRatioHumidAir`](#heatcapacityratiohumidair) | Tells you the heat capacity ratio of humid air. |
| [`speedOfSoundHumidAir`](#speedofsoundhumidair) | Tells you how fast sound moves through humid air. |
| [`humidAirDensity`](#humidairdensity) | Tells you how heavy a cubic metre of humid air is. |
| [`bandFilter`](#bandfilter) | Gives you the filter that picks one octave or third-octave band from a signal. |
| [`exponentialMeanSquares`](#exponentialmeansquares) | Gives you the running mean square of a signal with an exponential time weight. |
| [`maxTimeWeightedLevel`](#maxtimeweightedlevel) | Gives the highest level that a time-weighted meter would show. |
| [`peakLevel`](#peaklevel) | Gives the peak level of a signal from its largest absolute sample. |
| [`dailyExposureLevel`](#dailyexposurelevel) | Gives one level for a whole day from several periods of noise. |
| [`noiseDose`](#noisedose) | Gives the noise dose of a day from periods of noise. |
| [`allowedDuration`](#allowedduration) | Tells you how long a person may stay at a level under a noise rule. |
| [`doseToTwa`](#dosetotwa) | Turns a noise dose into the equal steady level for the whole day. |
| [`sabineAbsorptionArea`](#sabineabsorptionarea) | Tells you the absorption area of a room from a measured reverberation time. |
| [`eyringMeanCoefficient`](#eyringmeancoefficient) | Tells you the mean absorption of a room from a measured reverberation time. |
| [`roomConstant`](#roomconstant) | Tells you the room constant, a number that shows how much a room absorbs. |
| [`criticalDistance`](#criticaldistance) | Tells you the distance at which direct sound and echo sound are equally strong. |
| [`directReverberantLevel`](#directreverberantlevel) | Tells you the level at a distance from a source in a room. |
| [`schroederFrequency`](#schroederfrequency) | Tells you the frequency above which a room acts as a diffuse field. |
| [`rectangularModeFrequency`](#rectangularmodefrequency) | Tells you the frequency of one mode of a box-shaped room. |
| [`modeCount`](#modecount) | Tells you how many room modes there are below a frequency. |
| [`modalDensity`](#modaldensity) | Tells you how many room modes there are for each hertz near a frequency. |
| [`meanFreePath`](#meanfreepath) | Tells you the average distance that a sound ray goes between two hits on a wall. |
| [`fitzroyReverberationTime`](#fitzroyreverberationtime) | Tells you the reverberation time of a room whose walls absorb differently in each direction. |
| [`weightingFilter`](#weightingfilter) | Gives the filter that applies A or C weighting to a signal. |
| [`sosResponseDb`](#sosresponsedb) | Tells you the gain in dB of a second-order-section filter at one frequency. |
| [`sosFilter`](#sosfilter) | Runs a signal through a filter that is a chain of second-order sections. |
| [`weightedBandLevels`](#weightedbandlevels) | Applies A, C or Z weighting to a list of band levels. |
| [`weightedTotalLevel`](#weightedtotallevel) | Gives one total level from band levels with a weighting. |
| [`recordingBandLevels`](#recordingbandlevels) | Gives the level of each octave band of a recording. |
| [`recordingTotalLevel`](#recordingtotallevel) | Gives the A, C or Z level of a whole recording. |
| [`recordingLevelSeries`](#recordinglevelseries) | Gives the Fast or Slow level of a recording at each sample. |
| [`programmeLoudness`](#programmeloudness) | Gives the loudness of a programme in LUFS. |
| [`highestBandIndex`](#highestbandindex) | Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give. |
| [`calibrationFactor`](#calibrationfactor) | Tells you the factor that turns your samples into pascal, from a recording of a calibrator. |
| [`calibrationLevelU`](#calibrationlevelu) | Tells you how many decibels of uncertainty a calibration factor adds to every level. |
| [`bandBankDesign`](#bandbankdesign) | Designs the band filters of consecutive bands for a sample rate. |
| [`bandBankAccumulate`](#bandbankaccumulate) | Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts. |
| [`bandBankLevels`](#bandbanklevels) | Turns the band energies of a recording into levels in decibels. |
| [`weightedEnergyAccumulate`](#weightedenergyaccumulate) | Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level. |
| [`channelWeights`](#channelweights) | Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel. |
| [`kWeightingDesign`](#kweightingdesign) | Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate. |
| [`segmentLength`](#segmentlength) | Tells you how many samples are in a segment of 100 ms. |
| [`segmentPowers`](#segmentpowers) | Tells you the weighted mean power of each 100 ms segment of the filtered channels. |
| [`loudnessFromPower`](#loudnessfrompower) | Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`. |
| [`loudnessFromPowerU`](#loudnessfrompoweru) | Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power. |
| [`windowedLoudness`](#windowedloudness) | Tells you the loudness of each window of successive segments. |
| [`momentaryLoudnessSeries`](#momentaryloudnessseries) | Tells you the momentary loudness (the last 400 ms) at each segment. |
| [`shortTermLoudnessSeries`](#shorttermloudnessseries) | Tells you the short-term loudness (the last 3 s) at each segment. |
| [`integratedLoudness`](#integratedloudness) | Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out. |
| [`levelSumAndDistance`](#levelsumanddistance) | Tells you the level of several sources together and the level of all of them at another distance, in one record. |

### `call`

- **In plain words:** Calls a function by its snake_case name with raw numbers. Use it when you build the call at run time.
- **Call:** `m.f64.call(name, args)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `name` | string | none | The snake_case function name, for example `db_from_power_ratio`. | A known name. |
  | `args` | array of numbers | none | The raw argument slots. | Slots as in the table of `docs/wasm.md`. |

- **Result:** Array of numbers, the raw result slots.
- **Errors:** An unknown name or a malformed call throws `AcousticsError` with code `bad_call` and status 100. An error of the called function comes back as for that function. Correct the name or the arguments.
- **Example:**

  ```js
  console.log(m.f64.call('db_from_power_ratio', [10]));
  ```

  Printed result:

  ```text
  [ 10 ]
  ```

- **Method:** It sends the numbers to the module as they are.

### `dbFromPowerRatio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:** `m.f64.dbFromPowerRatio(ratio)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | number | none | power divided by the reference power. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** Number. The level in dB.
- **Errors:** The call throws `AcousticsError`. It fails when the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.dbFromPowerRatio(10));
  ```

  Printed result:

  ```text
  10
  ```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

### `dbFromAmplitudeRatio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:** `m.f64.dbFromAmplitudeRatio(ratio)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | number | none | amplitude divided by the reference amplitude. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** Number. The level in dB.
- **Errors:** The call throws `AcousticsError`. It fails when the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.dbFromAmplitudeRatio(10));
  ```

  Printed result:

  ```text
  20
  ```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

### `powerRatioFromDb`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:** `m.f64.powerRatioFromDb(level)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | number | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** Number. The power ratio, no unit.
- **Errors:** The call throws `AcousticsError`. It fails when the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.powerRatioFromDb(10));
  ```

  Printed result:

  ```text
  10
  ```

- **Method:** It computes 10 to the power of the level divided by 10.

### `amplitudeRatioFromDb`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:** `m.f64.amplitudeRatioFromDb(level)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | number | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** Number. The amplitude ratio, no unit.
- **Errors:** The call throws `AcousticsError`. It fails when the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.amplitudeRatioFromDb(20));
  ```

  Printed result:

  ```text
  10
  ```

- **Method:** It computes 10 to the power of the level divided by 20.

### `dbSum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:** `m.f64.dbSum(levels)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | array of numbers | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. A negative level is allowed. |

- **Result:** Number. The total level in dB.
- **Errors:** The call throws `AcousticsError`. It fails when the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.dbSum([60, 60]));
  ```

  Printed result:

  ```text
  63.01029995663981
  ```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

### `dbMean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:** `m.f64.dbMean(levels)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | array of numbers | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. |

- **Result:** Number. The mean level in dB.
- **Errors:** The call throws `AcousticsError`. It fails when the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.dbMean([60, 70]));
  ```

  Printed result:

  ```text
  67.40362689494243
  ```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `dbDifference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:** `m.f64.dbDifference(total, background)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total` | number | dB | the level of source and background together, in dB. | Finite. |
  | `background` | number | dB | the level of the background alone, in dB. | Finite. It must be lower than `total`. |

- **Result:** Number. The level of the source alone, in dB.
- **Errors:** The call throws `AcousticsError`. It fails when an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.dbDifference(70, 60));
  ```

  Printed result:

  ```text
  69.54242509439325
  ```

- **Method:** It subtracts the energy of the background from the energy of the total.

### `speedOfSoundAir`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:** `m.f64.speedOfSoundAir(temperature)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temperature` | number | K | air temperature in kelvin (K). | Finite and greater than 0. Add 273.15 to a Celsius value. |

- **Result:** Number. Speed of sound in metres per second (m/s).
- **Errors:** The call throws `AcousticsError`. It fails when the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.speedOfSoundAir(293.15));
  ```

  Printed result:

  ```text
  343.23616559880764
  ```

- **Method:** It uses the ideal-gas rule for dry air.

### `airDensity`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:** `m.f64.airDensity(temperature, pressure)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temperature` | number | K | air temperature in kelvin (K). | Finite and greater than 0. |
  | `pressure` | number | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. Do not use gauge pressure. |

- **Result:** Number. Density in kilograms per cubic metre (kg/m^3).
- **Errors:** The call throws `AcousticsError`. It fails when the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.airDensity(293.15, 101325));
  ```

  Printed result:

  ```text
  1.2040889329750157
  ```

- **Method:** It uses the ideal-gas rule for dry air.

### `characteristicImpedanceAir`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:** `m.f64.characteristicImpedanceAir(temperature, pressure)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temperature` | number | K | air temperature in kelvin (K). | Finite and greater than 0. |
  | `pressure` | number | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. |

- **Result:** Number. Impedance in rayl (Pa s/m).
- **Errors:** The call throws `AcousticsError`. It fails when the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.characteristicImpedanceAir(293.15, 101325));
  ```

  Printed result:

  ```text
  413.2868683943041
  ```

- **Method:** It multiplies the air density by the speed of sound.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:** `m.f64.wavelength(speed, frequency)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed` | number | m/s | speed of sound in m/s. | Finite and greater than 0. |
  | `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. |

- **Result:** Number. Wavelength in metres (m) when the inputs are in m/s and Hz.
- **Errors:** The call throws `AcousticsError`. It fails when the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.wavelength(343, 1000));
  ```

  Printed result:

  ```text
  0.343
  ```

- **Method:** It divides the speed by the frequency.

### `massLawNormal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:** `m.f64.massLawNormal(surface_mass, frequency, impedance)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_mass` | number | none | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
  | `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. |
  | `impedance` | number | none | impedance of the air in rayl. | Finite and greater than 0. |

- **Result:** Number. Transmission loss in dB.
- **Errors:** The call throws `AcousticsError`. It fails when an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.massLawNormal(10, 1000, 413));
  ```

  Printed result:

  ```text
  37.62474691461549
  ```

- **Method:** It uses the mass law for a limp wall at normal incidence.

### `massLawDiffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:** `m.f64.massLawDiffuse(surface_mass, frequency, impedance, limit_angle)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_mass` | number | none | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
  | `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. |
  | `impedance` | number | none | impedance of the air in rayl. | Finite and greater than 0. |
  | `limit_angle` | number | none | the largest angle of the sound to the wall, in radians (not degrees). | Finite, greater than 0 and at most pi/2. |

- **Result:** Number. Transmission loss in dB.
- **Errors:** The call throws `AcousticsError`. It fails when an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.massLawDiffuse(10, 1000, 413, 1.3));
  ```

  Printed result:

  ```text
  33.09368207408352
  ```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `criticalFrequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:** `m.f64.criticalFrequency(speed, thickness, young_modulus, density, poisson_ratio)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed` | number | m/s | speed of sound in the air, in m/s. | Finite and greater than 0. |
  | `thickness` | number | m | plate thickness in metres (not millimetres). | Finite and greater than 0. |
  | `young_modulus` | number | Pa | stiffness of the material in pascal (Pa). | Finite and greater than 0. |
  | `density` | number | none | density of the material in kg/m^3. | Finite and greater than 0. |
  | `poisson_ratio` | number | none | how much the material gets thinner when you stretch it. | No unit. Finite, from 0 up to but not including 1. |

- **Result:** Number. The critical frequency in Hz.
- **Errors:** The call throws `AcousticsError`. It fails when an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.criticalFrequency(343, 0.01, 7e10, 2700, 0.33));
  ```

  Printed result:

  ```text
  1202.5276712157893
  ```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### `exactCentreFrequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:** `m.f64.exactCentreFrequency(fraction, index)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | number | none | the band size as a part of an octave. | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
  | `index` | number | none | the band number. | Any whole number. Band 0 is at or near 1000 Hz. |

- **Result:** Number. The exact centre frequency in Hz.
- **Errors:** The call throws `AcousticsError`. It fails when `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.exactCentreFrequency(3, 0));
  ```

  Printed result:

  ```text
  1000
  ```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

### `bandEdges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:** `m.f64.bandEdges(fraction, index)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | number | none | the band size as a part of an octave. | A whole number of 1 or more. |
  | `index` | number | none | the band number. | Any whole number. |

- **Result:** `Band` object (frozen) with three fields: `lower` (Hz, the lowest frequency of the band), `centre` (Hz, the centre frequency) and `upper` (Hz, the highest frequency). a band with three values in Hz: `lower`, `centre` and `upper`.
- **Errors:** The call throws `AcousticsError`. It fails when `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.bandEdges(3, 0));
  ```

  Printed result:

  ```text
  { lower: 891.2509381337455, centre: 1000, upper: 1122.0184543019634 }
  ```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

### `bandIndex`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:** `m.f64.bandIndex(fraction, frequency)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | number | none | the band size as a part of an octave. | A whole number of 1 or more. |
  | `frequency` | number | Hz | the frequency in Hz. | Finite and greater than 0. |

- **Result:** Number. The band number, a whole number.
- **Errors:** The call throws `AcousticsError`. It fails when `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.bandIndex(3, 1000));
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### `aWeighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:** `m.f64.aWeighting(frequency)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frequency` | number | Hz | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** Number. The A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** The call throws `AcousticsError`. It fails when the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.aWeighting(1000));
  ```

  Printed result:

  ```text
  0.00034446433275821947
  ```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

### `cWeighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:** `m.f64.cWeighting(frequency)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frequency` | number | Hz | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** Number. The C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** The call throws `AcousticsError`. It fails when the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.cWeighting(1000));
  ```

  Printed result:

  ```text
  0.00009814327569414305
  ```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequencyWeighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:** `m.f64.frequencyWeighting(weighting, frequency)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weighting` | number | none | `A`, `C` or `Z`. | - |
  | `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. This is also true for Z. |

- **Result:** Number. The correction in dB. For Z it is exactly 0.
- **Errors:** The call throws `AcousticsError`. It fails when the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.frequencyWeighting(0, 100));
  ```

  Printed result:

  ```text
  -19.142432431038603
  ```

- **Method:** It calls the A function, the C function or returns 0 for Z.

### `equivalentLevel`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:** `m.f64.equivalentLevel(reference, pressures)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reference` | number | Pa | the reference pressure, in the same unit. | Finite and greater than 0. |
  | `pressures` | array of numbers | Pa | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. A negative sample is allowed. |

- **Result:** Number. The level (Leq) in dB.
- **Errors:** The call throws `AcousticsError`. It fails when `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.equivalentLevel(0.00002, [0.1, -0.1, 0.1, -0.1]));
  ```

  Printed result:

  ```text
  73.97940008672037
  ```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exposureLevel`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:** `m.f64.exposureLevel(sample_rate, reference, pressures)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
  | `reference` | number | Pa | the reference pressure, in the same unit. | Finite and greater than 0. |
  | `pressures` | array of numbers | Pa | sound pressure samples, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. |

- **Result:** Number. The sound exposure level (SEL) in dB.
- **Errors:** The call throws `AcousticsError`. It fails when `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.exposureLevel(1000, 0.00002, [0.1, -0.1, 0.1, -0.1]));
  ```

  Printed result:

  ```text
  50
  ```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposureLevelFromLeq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:** `m.f64.exposureLevelFromLeq(leq, duration)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leq` | number | dB | the average level in dB. | Finite. |
  | `duration` | number | s | the time of the event in seconds. | Finite and greater than 0. |

- **Result:** Number. The sound exposure level in dB.
- **Errors:** The call throws `AcousticsError`. It fails when `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.exposureLevelFromLeq(60, 10));
  ```

  Printed result:

  ```text
  70
  ```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `exceedanceLevel`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:** `m.f64.exceedanceLevel(percent, levels)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `percent` | number | none | the percent of time, from 0 to 100. | Finite. Give 10 for 10 percent, not 0.1. |
  | `levels` | array of numbers | dB | a list of measured levels in dB. | At least one value. Each value is finite. The function sorts this list in place, largest first. |

- **Result:** Number. The level in dB.
- **Errors:** The call throws `AcousticsError`. It fails when `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case. Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.exceedanceLevel(10, [50, 60, 70, 80]));
  ```

  Printed result:

  ```text
  80
  ```

- **Method:** It sorts the levels and picks the one at the nearest rank.

### `absorptionArea`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:** `m.f64.absorptionArea(areas, coefficients)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `areas` | array of numbers | m^2 | the area of each surface, for example in m^2. | At least one value. Each value is finite and 0 or more. |
  | `coefficients` | array of numbers | none | the absorption coefficient of each surface. | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

- **Result:** Number. The absorption area in the same unit as the areas (for example m^2).
- **Errors:** The call throws `AcousticsError`. It fails when a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.absorptionArea([10, 20], [0.2, 0.5]));
  ```

  Printed result:

  ```text
  12
  ```

- **Method:** It multiplies each area by its coefficient and adds the results.

### `meanAbsorptionCoefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:** `m.f64.meanAbsorptionCoefficient(areas, coefficients)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `areas` | array of numbers | m^2 | the area of each surface, in one unit. | At least one value. Each value is finite and 0 or more. |
  | `coefficients` | array of numbers | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** Number. The mean coefficient, from 0 to 1, no unit.
- **Errors:** The call throws `AcousticsError`. It fails when a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.meanAbsorptionCoefficient([10, 20], [0.2, 0.5]));
  ```

  Printed result:

  ```text
  0.4
  ```

- **Method:** It divides the absorption area by the total area.

### `sabineReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:** `m.f64.sabineReverberationTime(volume, absorption_area, speed, attenuation)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | room volume in m^3. | Finite and greater than 0. |
  | `absorption_area` | number | m^2 | absorption area in m^2. | Finite and 0 or more. |
  | `speed` | number | m/s | speed of sound in m/s. | Finite and greater than 0. |
  | `attenuation` | number | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** Number. Reverberation time in seconds.
- **Errors:** The call throws `AcousticsError`. It fails when an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.sabineReverberationTime(200, 30, 343, 0));
  ```

  Printed result:

  ```text
  1.07409217165903
  ```

- **Method:** It uses the Sabine formula.

### `eyringReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:** `m.f64.eyringReverberationTime(volume, surface_area, mean_coefficient, speed, attenuation)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | room volume in m^3. | Finite and greater than 0. |
  | `surface_area` | number | m^2 | total area of all room surfaces in m^2. | Finite and greater than 0. |
  | `mean_coefficient` | number | none | mean absorption coefficient. | Finite and from 0 to 1. |
  | `speed` | number | m/s | speed of sound in m/s. | Finite and greater than 0. |
  | `attenuation` | number | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** Number. Reverberation time in seconds. A coefficient of 1 gives 0.
- **Errors:** The call throws `AcousticsError`. It fails when an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.eyringReverberationTime(200, 210, 0.15, 343, 0));
  ```

  Printed result:

  ```text
  0.9441468712759008
  ```

- **Method:** It uses the Eyring formula.

### `millingtonReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:** `m.f64.millingtonReverberationTime(volume, speed, attenuation, areas, coefficients)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | room volume in m^3. | Finite and greater than 0. |
  | `speed` | number | m/s | speed of sound in m/s. | Finite and greater than 0. |
  | `attenuation` | number | 1/m | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |
  | `areas` | array of numbers | m^2 | the area of each surface in m^2. | At least one value. Each value is finite and 0 or more. |
  | `coefficients` | array of numbers | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** Number. Reverberation time in seconds.
- **Errors:** The call throws `AcousticsError`. It fails when an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.millingtonReverberationTime(200, 343, 0, [10, 20], [0.2, 0.5]));
  ```

  Printed result:

  ```text
  2.0021129675662643
  ```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### `schroederDecay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:** `m.f64.schroederDecay(impulse)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `impulse` | array of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |

- **Result:** Array of numbers. Nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.
- **Errors:** The call throws `AcousticsError`. It fails when `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.schroederDecay([1, 0.5, 0.25]));
  ```

  Printed result:

  ```text
  [ 0, -6.232492903979004, -13.222192947339193 ]
  ```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `decayTime`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:** `m.f64.decayTime(sample_rate, range, impulse)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
  | `range` | number | dB | `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB). | - |
  | `impulse` | array of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |

- **Result:** Number. The reverberation time in seconds.
- **Errors:** The call throws `AcousticsError`. It fails when `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.decayTime(1000, 1, [1, 0.8, 0.64, 0.51, 0.41, 0.33, 0.26, 0.21, 0.17, 0.13, 0.11, 0.09, 0.07, 0.05, 0.04, 0.03, 0.02, 0.02]));
  ```

  Printed result:

  ```text
  0.02987563120167548
  ```

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `decayTimeBetween`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:** `m.f64.decayTimeBetween(sample_rate, start_db, end_db, impulse)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
  | `start_db` | number | dB | the level where the fit starts, in dB. | Finite and 0 or less. |
  | `end_db` | number | dB | the level where the fit ends, in dB. | Finite and lower than `start_db`. |
  | `impulse` | array of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. |

- **Result:** Number. The reverberation time in seconds.
- **Errors:** The call throws `AcousticsError`. It fails when `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.decayTimeBetween(1000, -5, -25, [1, 0.8, 0.64, 0.51, 0.41, 0.33, 0.26, 0.21, 0.17, 0.13, 0.11, 0.09, 0.07, 0.05, 0.04, 0.03, 0.02, 0.02]));
  ```

  Printed result:

  ```text
  0.02987563120167548
  ```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:** `m.f64.clarity(sample_rate, early_time, impulse)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
  | `early_time` | number | s | the end of the early part, in seconds (not milliseconds). | Finite and greater than 0. |
  | `impulse` | array of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |

- **Result:** Number. The clarity in dB.
- **Errors:** The call throws `AcousticsError`. It fails when `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.clarity(1000, 0.002, [1, 0.5, 0.25, 0.1]));
  ```

  Printed result:

  ```text
  12.365720064370628
  ```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:** `m.f64.definition(sample_rate, early_time, impulse)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
  | `early_time` | number | s | the end of the early part, in seconds. | Finite and greater than 0. |
  | `impulse` | array of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |

- **Result:** Number. A fraction from 0 to 1. It is not a percent.
- **Errors:** The call throws `AcousticsError`. It fails when `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.definition(1000, 0.002, [1, 0.5, 0.25, 0.1]));
  ```

  Printed result:

  ```text
  0.945179584120983
  ```

- **Method:** It divides the early energy by the total energy.

### `centreTime`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:** `m.f64.centreTime(sample_rate, impulse)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
  | `impulse` | array of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |

- **Result:** Number. The centre time in seconds.
- **Errors:** The call throws `AcousticsError`. It fails when `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Code `invalid_input` means a wrong input: correct the input that `e.input` names. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.centreTime(1000, [1, 0.5, 0.25, 0.1]));
  ```

  Printed result:

  ```text
  0.0003062381852551985
  ```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

### `molarMassHumidAir`

- **In plain words:** Tells you the molar mass of humid air.
- **Call:** `m.f64.molarMassHumidAir(vapour_fraction)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. | From 0 to 1. |

- **Result:** Number, kg/mol.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.molarMassHumidAir(0.01));
  ```

  Printed result:

  ```text
  0.028855007800000002
  ```

- **Method:** It mixes the molar masses of dry air and water by their mole fractions.

### `heatCapacityRatioHumidAir`

- **In plain words:** Tells you the heat capacity ratio of humid air.
- **Call:** `m.f64.heatCapacityRatioHumidAir(vapour_fraction)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. | From 0 to 1. |

- **Result:** Number, no unit.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.heatCapacityRatioHumidAir(0.01));
  ```

  Printed result:

  ```text
  1.3992015968063871
  ```

- **Method:** It mixes the ratios of dry air and water vapour by their mole fractions.

### `speedOfSoundHumidAir`

- **In plain words:** Tells you how fast sound moves through humid air.
- **Call:** `m.f64.speedOfSoundHumidAir(temperature, vapour_fraction)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temperature` | number | K | Air temperature. | Finite and greater than 0. |
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. | From 0 to 1. |

- **Result:** Number, m/s.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.speedOfSoundHumidAir(293.15, 0.01));
  ```

  Printed result:

  ```text
  343.78869372115355
  ```

- **Method:** It uses the ideal-gas rule with the heat capacity ratio and molar mass of humid air.

### `humidAirDensity`

- **In plain words:** Tells you how heavy a cubic metre of humid air is.
- **Call:** `m.f64.humidAirDensity(temperature, pressure, vapour_fraction)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `temperature` | number | K | Air temperature. | Finite and greater than 0. |
  | `pressure` | number | Pa | Absolute air pressure. | Finite and greater than 0. |
  | `vapour_fraction` | number | none | Mole fraction of water vapour in the air. | From 0 to 1. |

- **Result:** Number, kg/m^3.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.humidAirDensity(293.15, 101325, 0.01));
  ```

  Printed result:

  ```text
  1.199537211168422
  ```

- **Method:** It uses the ideal-gas rule with the molar mass of humid air.

### `bandFilter`

- **In plain words:** Gives you the filter that picks one octave or third-octave band from a signal.
- **Call:** `m.f64.bandFilter(fraction, index, order, sample_rate)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | number | none | Bands in each octave (1 for octave, 3 for third-octave). | A whole number, 1 or more. |
  | `index` | number | none | Band index. 0 is the band at 1000 Hz. | A whole number. |
  | `order` | number | none | Filter order. | A whole number, 1 or more. |
  | `sample_rate` | number | Hz | Samples each second. | Finite and greater than 0. |

- **Result:** Array of numbers, flat: 6 numbers for each section, in the order b0, b1, b2, a0, a1, a2.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.bandFilter(1, 0, 2, 48000));
  ```

  Printed result:

  ```text
  [
    0.0019951891680164693,
    0,
    -0.0019951891680164693,
    1,
    -1.8945546498350776,
    0.9218660277183812,
    1,
    0,
    -1,
    1,
    -1.9420495317932986,
    0.9521063822896654
  ]
  ```

- **Method:** It builds a band-pass filter as a cascade of second-order sections.

### `exponentialMeanSquares`

- **In plain words:** Gives you the running mean square of a signal with an exponential time weight.
- **Call:** `m.f64.exponentialMeanSquares(sample_rate, time_constant, pressures)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second. | Finite and greater than 0. |
  | `time_constant` | number | s | The time constant of the meter. | Finite and greater than 0. |
  | `pressures` | array of numbers | Pa | The list of sound pressure samples. | At least one value. Each value is finite. |

- **Result:** Array of numbers, Pa^2, one for each input sample.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.exponentialMeanSquares(1000, 0.125, [1, 0, 0, 0]));
  ```

  Printed result:

  ```text
  [
    0.00796808516293937,
    0.007904594781775515,
    0.007841610297375802,
    0.007779127678711729
  ]
  ```

- **Method:** It filters the squared samples with a one-pole exponential average.

### `maxTimeWeightedLevel`

- **In plain words:** Gives the highest level that a time-weighted meter would show.
- **Call:** `m.f64.maxTimeWeightedLevel(sample_rate, time_constant, reference, pressures)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | Samples each second. | Finite and greater than 0. |
  | `time_constant` | number | s | The time constant of the meter. | Finite and greater than 0. |
  | `reference` | number | Pa | The reference pressure for the level. | Finite and greater than 0. |
  | `pressures` | array of numbers | Pa | The list of sound pressure samples. | At least one value. Each value is finite. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.maxTimeWeightedLevel(1000, 0.125, 0.00002, [0.5, 0.2, 0.1]));
  ```

  Printed result:

  ```text
  67.70164549623243
  ```

- **Method:** It finds the largest value of the exponential mean square and converts it to a level.

### `peakLevel`

- **In plain words:** Gives the peak level of a signal from its largest absolute sample.
- **Call:** `m.f64.peakLevel(reference, pressures)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reference` | number | Pa | The reference pressure for the level. | Finite and greater than 0. |
  | `pressures` | array of numbers | Pa | The list of sound pressure samples. | At least one value. Each value is finite. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.peakLevel(0.00002, [0.5, -2, 1]));
  ```

  Printed result:

  ```text
  100
  ```

- **Method:** It converts the largest absolute pressure to a level.

### `dailyExposureLevel`

- **In plain words:** Gives one level for a whole day from several periods of noise.
- **Call:** `m.f64.dailyExposureLevel(reference_duration, levels, durations)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reference_duration` | number | h | The reference duration of the day. | Finite and greater than 0. |
  | `levels` | array of numbers | dB | The list of levels. | At least one value. Each value is finite. |
  | `durations` | array of numbers | h | How long each level lasts. | Same length as the levels. Each value is finite and not negative. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.dailyExposureLevel(8, [85, 90], [4, 2]));
  ```

  Printed result:

  ```text
  86.10781368631139
  ```

- **Method:** It adds the energy of each period for its share of the reference duration.

### `noiseDose`

- **In plain words:** Gives the noise dose of a day from periods of noise.
- **Call:** `m.f64.noiseDose(criterion_level, criterion_duration, exchange_rate, threshold, levels, durations)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `criterion_level` | number | dB | The criterion level of the rule. | Finite. |
  | `criterion_duration` | number | h | The duration at the criterion level. | Finite and greater than 0. |
  | `exchange_rate` | number | dB | Level change that halves or doubles the time. | Finite and greater than 0. |
  | `threshold` | number | dB | Levels below this value are not counted. | Finite. |
  | `levels` | array of numbers | dB | The list of levels. | At least one value. Each value is finite. |
  | `durations` | array of numbers | h | How long each level lasts. | Same length as the levels. Each value is finite and not negative. |

- **Result:** Number, fraction (1 is 100 percent).
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.noiseDose(85, 8, 3, 80, [85, 90], [4, 2]));
  ```

  Printed result:

  ```text
  129.3700525984099
  ```

- **Method:** It adds the time at each level divided by the allowed time at that level.

### `allowedDuration`

- **In plain words:** Tells you how long a person may stay at a level under a noise rule.
- **Call:** `m.f64.allowedDuration(level, criterion_level, criterion_duration, exchange_rate)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | number | dB | A level in decibels. | Finite. |
  | `criterion_level` | number | dB | The criterion level of the rule. | Finite. |
  | `criterion_duration` | number | h | The duration at the criterion level. | Finite and greater than 0. |
  | `exchange_rate` | number | dB | Level change that halves or doubles the time. | Finite and greater than 0. |

- **Result:** Number, hours.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.allowedDuration(95, 85, 8, 3));
  ```

  Printed result:

  ```text
  0.7937005259840996
  ```

- **Method:** It uses the exchange rate: each step of the rate halves the time.

### `doseToTwa`

- **In plain words:** Turns a noise dose into the equal steady level for the whole day.
- **Call:** `m.f64.doseToTwa(dose, criterion_level, exchange_rate)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dose` | number | none | The noise dose as a fraction. 1 is 100 percent. | Finite and not negative. |
  | `criterion_level` | number | dB | The criterion level of the rule. | Finite. |
  | `exchange_rate` | number | dB | Level change that halves or doubles the time. | Finite and greater than 0. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.doseToTwa(1.5, 85, 3));
  ```

  Printed result:

  ```text
  66.8233189328393
  ```

- **Method:** It uses the exchange rate in a logarithm of the dose.

### `sabineAbsorptionArea`

- **In plain words:** Tells you the absorption area of a room from a measured reverberation time.
- **Call:** `m.f64.sabineAbsorptionArea(volume, reverberation_time, speed, attenuation)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | Room volume. | Finite and greater than 0. |
  | `reverberation_time` | number | s | Reverberation time. | Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. | Finite and greater than 0. |
  | `attenuation` | number | 1/m | Air attenuation of sound energy. | Finite and not negative. |

- **Result:** Number, m^2.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.sabineAbsorptionArea(200, 1.2, 343, 0));
  ```

  Printed result:

  ```text
  26.852304291475754
  ```

- **Method:** It solves the Sabine equation for the absorption area.

### `eyringMeanCoefficient`

- **In plain words:** Tells you the mean absorption of a room from a measured reverberation time.
- **Call:** `m.f64.eyringMeanCoefficient(volume, surface_area, reverberation_time, speed, attenuation)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | Room volume. | Finite and greater than 0. |
  | `surface_area` | number | m^2 | Total surface area of the room. | Finite and greater than 0. |
  | `reverberation_time` | number | s | Reverberation time. | Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. | Finite and greater than 0. |
  | `attenuation` | number | 1/m | Air attenuation of sound energy. | Finite and not negative. |

- **Result:** Number, from 0 to 1.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.eyringMeanCoefficient(200, 210, 0.5, 343, 0));
  ```

  Printed result:

  ```text
  0.2642636743372454
  ```

- **Method:** It solves the Eyring equation for the mean coefficient.

### `roomConstant`

- **In plain words:** Tells you the room constant, a number that shows how much a room absorbs.
- **Call:** `m.f64.roomConstant(absorption_area, mean_coefficient)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `absorption_area` | number | m^2 | Absorption area of the room. | Finite and greater than 0. |
  | `mean_coefficient` | number | none | Mean absorption coefficient. | Greater than 0 and not more than 1. |

- **Result:** Number, m^2.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.roomConstant(30, 0.2));
  ```

  Printed result:

  ```text
  37.5
  ```

- **Method:** It divides the absorption area by one minus the mean coefficient.

### `criticalDistance`

- **In plain words:** Tells you the distance at which direct sound and echo sound are equally strong.
- **Call:** `m.f64.criticalDistance(directivity, room_constant)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `directivity` | number | none | Directivity factor of the source. | Finite and greater than 0. |
  | `room_constant` | number | m^2 | The room constant. | Finite and greater than 0. |

- **Result:** Number, metres.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.criticalDistance(1, 20));
  ```

  Printed result:

  ```text
  0.63078313050504
  ```

- **Method:** It uses the directivity and the room constant.

### `directReverberantLevel`

- **In plain words:** Tells you the level at a distance from a source in a room.
- **Call:** `m.f64.directReverberantLevel(power_level, directivity, distance, room_constant)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power_level` | number | dB | Sound power level of the source. | Finite. |
  | `directivity` | number | none | Directivity factor of the source. | Finite and greater than 0. |
  | `distance` | number | m | Distance from the source. | Finite and greater than 0. |
  | `room_constant` | number | m^2 | The room constant. | Finite and greater than 0. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.directReverberantLevel(90, 1, 3, 20));
  ```

  Printed result:

  ```text
  83.19817721526447
  ```

- **Method:** It adds the direct sound and the echo sound of the room.

### `schroederFrequency`

- **In plain words:** Tells you the frequency above which a room acts as a diffuse field.
- **Call:** `m.f64.schroederFrequency(reverberation_time, volume, speed)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reverberation_time` | number | s | Reverberation time. | Finite and greater than 0. |
  | `volume` | number | m^3 | Room volume. | Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. | Finite and greater than 0. |

- **Result:** Number, Hz.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.schroederFrequency(1.2, 200, 343));
  ```

  Printed result:

  ```text
  162.13581734918614
  ```

- **Method:** It uses the reverberation time and the volume.

### `rectangularModeFrequency`

- **In plain words:** Tells you the frequency of one mode of a box-shaped room.
- **Call:** `m.f64.rectangularModeFrequency(speed, lengths, orders)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed` | number | m/s | Speed of sound. | Finite and greater than 0. |
  | `lengths` | array of numbers | m | Three room lengths: x, y, z. | Exactly 3 values. Each is finite and greater than 0. |
  | `orders` | array of numbers | none | Three mode orders: x, y, z. | Exactly 3 whole numbers, not negative. |

- **Result:** Number, Hz.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.rectangularModeFrequency(343, [5, 4, 3], [1, 0, 0]));
  ```

  Printed result:

  ```text
  34.3
  ```

- **Method:** It uses the standard formula for a rectangular room.

### `modeCount`

- **In plain words:** Tells you how many room modes there are below a frequency.
- **Call:** `m.f64.modeCount(volume, area, edge_length, frequency, speed)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | Room volume. | Finite and greater than 0. |
  | `area` | number | m^2 | Total surface area of the room. | Finite and greater than 0. |
  | `edge_length` | number | m | Sum of all edge lengths of the room. | Finite and greater than 0. |
  | `frequency` | number | Hz | Frequency. | Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. | Finite and greater than 0. |

- **Result:** Number, modes.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.modeCount(200, 210, 100, 500, 343));
  ```

  Printed result:

  ```text
  2963.7528758467442
  ```

- **Method:** It uses the standard asymptotic formula with volume, area and edge length.

### `modalDensity`

- **In plain words:** Tells you how many room modes there are for each hertz near a frequency.
- **Call:** `m.f64.modalDensity(volume, area, edge_length, frequency, speed)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | Room volume. | Finite and greater than 0. |
  | `area` | number | m^2 | Total surface area of the room. | Finite and greater than 0. |
  | `edge_length` | number | m | Sum of all edge lengths of the room. | Finite and greater than 0. |
  | `frequency` | number | Hz | Frequency. | Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. | Finite and greater than 0. |

- **Result:** Number, modes for each Hz.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.modalDensity(200, 210, 100, 500, 343));
  ```

  Printed result:

  ```text
  17.00867466265102
  ```

- **Method:** It uses the standard asymptotic formula with volume, area and edge length.

### `meanFreePath`

- **In plain words:** Tells you the average distance that a sound ray goes between two hits on a wall.
- **Call:** `m.f64.meanFreePath(volume, area)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | Room volume. | Finite and greater than 0. |
  | `area` | number | m^2 | Total surface area of the room. | Finite and greater than 0. |

- **Result:** Number, metres.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.meanFreePath(200, 210));
  ```

  Printed result:

  ```text
  3.8095238095238093
  ```

- **Method:** It uses four times the volume divided by the surface area.

### `fitzroyReverberationTime`

- **In plain words:** Tells you the reverberation time of a room whose walls absorb differently in each direction.
- **Call:** `m.f64.fitzroyReverberationTime(volume, speed, areas, coefficients)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | number | m^3 | Room volume. | Finite and greater than 0. |
  | `speed` | number | m/s | Speed of sound. | Finite and greater than 0. |
  | `areas` | array of numbers | m^2 | The list of surface areas. | Same length as coefficients. Each value is finite and greater than 0 (3 values for fitzroyReverberationTime). |
  | `coefficients` | array of numbers | none | The absorption coefficient of each surface. | Same length as areas. Each value is from 0 to 1. |

- **Result:** Number, seconds.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.fitzroyReverberationTime(200, 343, [20, 40, 50], [0.2, 0.1, 0.3]));
  ```

  Printed result:

  ```text
  1.6230178807688476
  ```

- **Method:** It uses the Fitzroy equation with three pairs of surfaces.

### `weightingFilter`

- **In plain words:** Gives the filter that applies A or C weighting to a signal.
- **Call:** `m.f64.weightingFilter(weighting, sample_rate)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weighting` | number | none | Weighting code: A is 0, C is 1, Z is 2. | One of 0, 1, 2. |
  | `sample_rate` | number | Hz | Samples each second. | Finite and greater than 0. |

- **Result:** Array of numbers, flat: 6 numbers for each active section.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.weightingFilter(0, 48000));
  ```

  Printed result:

  ```text
  [
        1.2584392894470595,  -2.516878578894119,
        1.2584392894470595,                   1,
       -1.9946144592366002,  0.9946217102489288,
                         1,                  -2,
                         1,                   1,
       -1.8939389909436022,  0.8952272888746267,
       0.47104703144154975, 0.14454717626585437,
     -0.015452246737624875,                   1,
       -0.4053225490428304, 0.04107159219064441
  ]
  ```

- **Method:** It builds the standard weighting curve as second-order sections.

### `sosResponseDb`

- **In plain words:** Tells you the gain in dB of a second-order-section filter at one frequency.
- **Call:** `m.f64.sosResponseDb(frequency, sample_rate, sos)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frequency` | number | Hz | Frequency. | Finite and greater than 0. |
  | `sample_rate` | number | Hz | Samples each second. | Finite and greater than 0. |
  | `sos` | array of numbers | none | Filter sections, flat: 6 numbers [b0, b1, b2, a0, a1, a2] for each section. | A multiple of 6 values. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.sosResponseDb(1000, 48000, [1, 0, 0, 1, 0, 0]));
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** It evaluates the transfer function on the unit circle.

### `sosFilter`

- **In plain words:** Runs a signal through a filter that is a chain of second-order sections.
- **Call:** `m.f64.sosFilter(sos, state, input)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sos` | array of numbers | none | Filter sections, flat: 6 numbers [b0, b1, b2, a0, a1, a2] for each section. | A multiple of 6 values. |
  | `state` | array of numbers | none | Filter state, flat: 2 numbers for each section. | 2 values for each section. |
  | `input` | array of numbers | none | The samples to filter. | Each value is finite. |

- **Result:** Array of numbers: the filtered samples, then the new state (2 numbers for each section).
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.sosFilter([1, 0, 0, 1, 0, 0], [0, 0], [1, 2, 3]));
  ```

  Printed result:

  ```text
  [ 1, 2, 3, 0, 0 ]
  ```

- **Method:** It runs each section as a direct form II transposed filter.

### `weightedBandLevels`

- **In plain words:** Applies A, C or Z weighting to a list of band levels.
- **Call:** `m.f64.weightedBandLevels(weighting, fraction, first_index, band_levels)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weighting` | number | none | Weighting code: A is 0, C is 1, Z is 2. | One of 0, 1, 2. |
  | `fraction` | number | none | Bands in each octave (1 for octave, 3 for third-octave). | A whole number, 1 or more. |
  | `first_index` | number | none | Index of the first band in the list. | A whole number. |
  | `band_levels` | array of numbers | dB | Levels of consecutive bands, from the first index. | At least one value. Each value is finite. |

- **Result:** Array of numbers, dB, one for each band.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.weightedBandLevels(0, 3, 0, [60, 62]));
  ```

  Printed result:

  ```text
  [ 60.000344464332755, 62.59150838750115 ]
  ```

- **Method:** It adds the weighting at the centre of each band.

### `weightedTotalLevel`

- **In plain words:** Gives one total level from band levels with a weighting.
- **Call:** `m.f64.weightedTotalLevel(weighting, fraction, first_index, band_levels)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weighting` | number | none | Weighting code: A is 0, C is 1, Z is 2. | One of 0, 1, 2. |
  | `fraction` | number | none | Bands in each octave (1 for octave, 3 for third-octave). | A whole number, 1 or more. |
  | `first_index` | number | none | Index of the first band in the list. | A whole number. |
  | `band_levels` | array of numbers | dB | Levels of consecutive bands, from the first index. | At least one value. Each value is finite. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.weightedTotalLevel(0, 3, 0, [60, 62]));
  ```

  Printed result:

  ```text
  64.49667450386136
  ```

- **Method:** It weights each band, then adds the energy of all bands.

### `recordingBandLevels`

- **In plain words:** Gives the level of each octave band of a recording, from its pressure samples.
- **Call:** `m.f64.recordingBandLevels(fraction, first_index, order, sample_rate, calibration, reference, bands, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | number | none | Bands in each octave (1 for octave, 3 for third-octave). | A whole number, 1 or more. |
  | `first_index` | number | none | Index of the first band. Band 0 is centred on 1000 Hz. | A whole number. |
  | `order` | number | none | Order of the band filters. | A whole number from 1 to 4. 3 or 4 is usual. |
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |
  | `calibration` | number | Pa per sample unit | Factor from sample values to pascal. Use 1 when the samples are in pascal. | Finite, above 0. |
  | `reference` | number | Pa | Reference pressure. 0.00002 is usual for air. | Finite, above 0. |
  | `bands` | number | none | How many bands to give, from the first index. | A whole number, 1 or more. Each band must be below half of the sample rate. |
  | `samples` | array of numbers | sample unit | Pressure samples of the recording, one channel. | At least one value. Each value is finite. |

- **Result:** Array of numbers, dB: one level for each band.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  const x = Array.from({ length: 48000 }, (_, i) => Math.sin(2 * Math.PI * 1000 * i / 48000));
  console.log(m.f64.recordingBandLevels(1, 0, 4, 48000, 1, 1, 1, x));
  ```

  Printed result:

  ```text
  [ -3.0160715689140556 ]
  ```

- **Method:** It filters the recording with a Butterworth band-pass filter for each band, then gives 10 log10 of the mean square over the square of the reference. The streaming forms of the Rust crate are not in this package: the caller gives the whole recording.

### `recordingTotalLevel`

- **In plain words:** Gives the A, C or Z level of a whole recording.
- **Call:** `m.f64.recordingTotalLevel(weighting, sample_rate, calibration, reference, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weighting` | number | none | Weighting code: A is 0, C is 1, Z is 2. | One of 0, 1, 2. |
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |
  | `calibration` | number | Pa per sample unit | Factor from sample values to pascal. Use 1 when the samples are in pascal. | Finite, above 0. |
  | `reference` | number | Pa | Reference pressure. 0.00002 is usual for air. | Finite, above 0. |
  | `samples` | array of numbers | sample unit | Pressure samples of the recording, one channel. | At least one value. Each value is finite. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  const x = Array.from({ length: 48000 }, (_, i) => Math.sin(2 * Math.PI * 1000 * i / 48000));
  console.log(m.f64.recordingTotalLevel(0, 48000, 1, 1, x));
  ```

  Printed result:

  ```text
  -3.011201536535017
  ```

- **Method:** It filters the recording with the weighting filter (none for Z), then gives 10 log10 of the mean square over the square of the reference.

### `recordingLevelSeries`

- **In plain words:** Gives the Fast or Slow level of a recording at each sample.
- **Call:** `m.f64.recordingLevelSeries(weighting, sample_rate, calibration, reference, time_constant, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weighting` | number | none | Weighting code: A is 0, C is 1, Z is 2. | One of 0, 1, 2. |
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |
  | `calibration` | number | Pa per sample unit | Factor from sample values to pascal. Use 1 when the samples are in pascal. | Finite, above 0. |
  | `reference` | number | Pa | Reference pressure. 0.00002 is usual for air. | Finite, above 0. |
  | `time_constant` | number | s | Time constant: 0.125 is Fast, 1 is Slow. | Finite, above 0. |
  | `samples` | array of numbers | sample unit | Pressure samples of the recording, one channel. | At least one value. Each value is finite. |

- **Result:** Array of numbers, dB: one level for each sample.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  const x = Array.from({ length: 48000 }, (_, i) => Math.sin(2 * Math.PI * 1000 * i / 48000));
  console.log(m.f64.recordingLevelSeries(2, 48000, 1, 1, 0.125, x).slice(-1));
  ```

  Printed result:

  ```text
  [ -3.011396939811946 ]
  ```

- **Method:** It weights the recording, then takes the exponentially weighted mean square, which starts at 0 before the first sample.

### `programmeLoudness`

- **In plain words:** Gives the loudness of a programme in LUFS (the same unit as LKFS), with the gating of Recommendation ITU-R BS.1770. This library is not certified for any standard.
- **Call:** `m.f64.programmeLoudness(layout, frames, sample_rate, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | number | none | Channel layout: mono is 0, stereo is 1, 5.1 is 2. | One of 0, 1, 2. |
  | `frames` | number | none | Samples in each channel. | A whole number, 1 or more. |
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |
  | `samples` | array of numbers | full scale 1 | The channels one after the other (channel 0 first). For 5.1 the order is left, right, centre, low frequency, left surround, right surround. | Length is frames times the channels of the layout. |

- **Result:** Number, LUFS.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value. A `layout` that is not 0, 1 or 2 throws `invalid_input` with `e.input` set to `layout`.
- **Example:**

  ```js
  const x = Array.from({ length: 96000 }, (_, i) => 0.1 * Math.sin(2 * Math.PI * 997 * i / 48000));
  console.log(m.f64.programmeLoudness(0, 96000, 48000, x));
  ```

  Printed result:

  ```text
  -23.010251969611705
  ```

- **Method:** It applies the K-weighting filter to each channel, cuts the signal into 100 ms segments, then averages the blocks that pass the absolute gate (-70) and the relative gate (10 below the mean). A programme with no block above the gate throws `no_value`. The meter that takes a programme in pieces, and the series of momentary and short-term loudness, are not in this package: the caller gives the whole programme.


### `highestBandIndex`

- **In plain words:** Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give.
- **Call:** `m.f64.highestBandIndex(fraction, sample_rate)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | number | none | Bands in each octave: 1 is octave, 3 is third octave. | A whole number, 1 or more. |
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |

- **Result:** Number, a whole band index.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.highestBandIndex(1, 8000));
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** It finds the last band whose upper edge is below the Nyquist frequency (half the sample rate).

### `calibrationFactor`

- **In plain words:** Tells you the factor that turns your samples into pascal, from a recording of a calibrator.
- **Call:** `m.f64.calibrationFactor(known_rms, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `known_rms` | number | Pa | The known RMS (root mean square) pressure of the calibrator. | Finite, above 0. |
  | `samples` | array of numbers | sample unit | The recording of the calibrator. | At least one value. Each value is finite. Not all zero. |

- **Result:** Number, Pa per sample unit.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.calibrationFactor(1, [1, -1, 1, -1]));
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** It divides the known RMS by the RMS of the samples.

### `calibrationLevelU`

- **In plain words:** Tells you how many decibels of uncertainty a calibration factor adds to every level.
- **Call:** `m.f64.calibrationLevelU(calibration, calibration_u)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `calibration` | number | Pa per sample unit | The calibration factor. | Finite, above 0. |
  | `calibration_u` | number | Pa per sample unit | The standard uncertainty of the factor. | Finite, 0 or more. |

- **Result:** Number, dB.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.calibrationLevelU(1, 0.01));
  ```

  Printed result:

  ```text
  0.08685889638065035
  ```

- **Method:** First order: 20 log10(e) times `calibration_u` over `calibration`. This is the C function `calibration_level_u`. The uncertain call form (a record with `value` and `stdDev`) is not offered for it.

### `bandBankDesign`

- **In plain words:** Designs the band filters of consecutive bands for a sample rate.
- **Call:** `m.f64.bandBankDesign(fraction, first_index, order, sample_rate, bands)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | number | none | Bands in each octave. | A whole number, 1 or more. |
  | `first_index` | number | none | Band index of the first band. | A whole number. |
  | `order` | number | none | Filter order. | 1 to 4. |
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |
  | `bands` | number | none | Count of bands. | A whole number, 1 or more. |

- **Result:** Array of numbers: `bands` times `order` rows of six numbers (b0, b1, b2, a0, a1, a2).
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.bandBankDesign(1, 0, 2, 48000, 1).length);
  ```

  Printed result:

  ```text
  12
  ```

- **Method:** It designs a Butterworth band-pass filter for each band, one band after the other.

### `bandBankAccumulate`

- **In plain words:** Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts.
- **Call:** `m.f64.bandBankAccumulate(order, sos, state, calibration, energy, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `order` | number | none | Filter order. | 1 to 4. |
  | `sos` | array of numbers | none | Rows of six numbers from `bandBankDesign`. | A multiple of 6 times `order`. |
  | `state` | array of numbers | none | Two numbers for each row. Use zeros for the first part. | Two numbers for each row of `sos`. |
  | `calibration` | number | Pa per sample unit | Calibration factor. | Finite, above 0. |
  | `energy` | array of numbers | Pa squared | One energy for each band. Use zeros for the first part. | Finite. |
  | `samples` | array of numbers | sample unit | The part of the recording. | Each value is finite. |

- **Result:** Array of numbers: the new `state`, then the new `energy`. Give both back for the next part.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  const x = Array.from({ length: 4800 }, (_, i) => 0.5 * Math.sin(2 * Math.PI * 1000 * i / 48000));
  const sos = m.f64.bandBankDesign(1, 0, 2, 48000, 1);
  const r = m.f64.bandBankAccumulate(2, sos, [0, 0, 0, 0], 1, [0], x);
  console.log(r[4]);
  ```

  Printed result:

  ```text
  595.208317233524
  ```

- **Method:** It runs each band filter over the samples and adds the squares. Any split into parts gives the same result as one call.

### `bandBankLevels`

- **In plain words:** Turns the band energies of a recording into levels in decibels.
- **Call:** `m.f64.bandBankLevels(count, reference, energy)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `count` | number | none | Count of samples that made the energies. | A whole number, 1 or more. |
  | `reference` | number | Pa | Reference pressure. | Finite, above 0. |
  | `energy` | array of numbers | Pa squared | Summed energies from `bandBankAccumulate`. | Finite, 0 or more. |

- **Result:** Array of numbers, dB: one level for each band.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.bandBankLevels(4, 1, [4]));
  ```

  Printed result:

  ```text
  [ 0 ]
  ```

- **Method:** For each band it gives 10 log10 of the mean square (energy over count) over the square of the reference.

### `weightedEnergyAccumulate`

- **In plain words:** Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level.
- **Call:** `m.f64.weightedEnergyAccumulate(sos, state, calibration, energy, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sos` | array of numbers | none | Rows of six numbers of the weighting filter. An empty array means Z weighting. | A multiple of 6. |
  | `state` | array of numbers | none | Two numbers for each row. Use zeros for the first part. | Two numbers for each row of `sos`. |
  | `calibration` | number | Pa per sample unit | Calibration factor. | Finite, above 0. |
  | `energy` | number | Pa squared | Energy so far. Use 0 for the first part. | Finite. |
  | `samples` | array of numbers | sample unit | The part of the recording. | Each value is finite. |

- **Result:** Array of numbers: the new `state`, then the new `energy` as the last number.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.weightedEnergyAccumulate([], [], 1, 0, [1, 2]));
  ```

  Printed result:

  ```text
  [ 5 ]
  ```

- **Method:** It filters each sample, calibrates it and adds the square.

### `channelWeights`

- **In plain words:** Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel.
- **Call:** `m.f64.channelWeights(layout)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | number | none | Channel layout: mono is 0, stereo is 1, 5.1 is 2. | One of 0, 1, 2. |

- **Result:** Array of numbers: one weight for each channel.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.channelWeights(2));
  ```

  Printed result:

  ```text
  [ 1, 1, 1, 0, 1.41, 1.41 ]
  ```

- **Method:** The weights are 1 for the front channels, about 1.41 for the surround channels and 0 for the low frequency channel.

### `kWeightingDesign`

- **In plain words:** Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate.
- **Call:** `m.f64.kWeightingDesign(sample_rate)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |

- **Result:** Array of numbers: 12 numbers, two rows of six.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.kWeightingDesign(48000).length);
  ```

  Printed result:

  ```text
  12
  ```

- **Method:** It scales the filter of the Recommendation to the sample rate.

### `segmentLength`

- **In plain words:** Tells you how many samples are in a segment of 100 ms.
- **Call:** `m.f64.segmentLength(sample_rate)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |

- **Result:** Number, a count of samples.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.segmentLength(48000));
  ```

  Printed result:

  ```text
  4800
  ```

- **Method:** It rounds the sample rate over 10.

### `segmentPowers`

- **In plain words:** Tells you the weighted mean power of each 100 ms segment of the filtered channels.
- **Call:** `m.f64.segmentPowers(frames, sample_rate, weights, state, samples)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frames` | number | none | Samples in each channel. | A whole number, 1 or more. |
  | `sample_rate` | number | Hz | Samples in each second. | Finite, above 0. |
  | `weights` | array of numbers | none | One weight for each channel from `channelWeights`. | At least one value. |
  | `state` | array of numbers | none | Four numbers for each channel. Use zeros for the first part. | Four numbers for each channel. |
  | `samples` | array of numbers | full scale 1 | The channels one after the other. | Length is frames times the channels. |

- **Result:** Array of numbers: the segment powers, then the new `state` (four numbers for each channel).
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  const x = Array.from({ length: 4800 }, (_, i) => 0.5 * Math.sin(2 * Math.PI * 1000 * i / 48000));
  const r = m.f64.segmentPowers(4800, 48000, [1], [0, 0, 0, 0], x);
  console.log(r.length, r[0]);
  ```

  Printed result:

  ```text
  5 0.14674406856558087
  ```

- **Method:** It applies the K-weighting filter to each channel, then gives the weighted mean square of each segment.

### `loudnessFromPower`

- **In plain words:** Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`.
- **Call:** `m.f64.loudnessFromPower(power)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | number | none | Weighted mean square. | Finite, above 0. |

- **Result:** Number, LUFS.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.loudnessFromPower(0.5));
  ```

  Printed result:

  ```text
  -3.701299956639812
  ```

- **Method:** It gives -0.691 plus 10 log10 of the power.

### `loudnessFromPowerU`

- **In plain words:** Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power.
- **Call:** `m.f64.loudnessFromPowerU(power, power_u)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | number | none | Weighted mean square. | Finite, above 0. |
  | `power_u` | number | none | Standard uncertainty of the power. | Finite, 0 or more. |

- **Result:** Number, LU.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.loudnessFromPowerU(1, 0.1));
  ```

  Printed result:

  ```text
  0.43429448190325176
  ```

- **Method:** First order: 10 log10(e) times `power_u` over `power`. This is the C function `loudness_from_power_u`. The record form is not offered for it.

### `windowedLoudness`

- **In plain words:** Tells you the loudness of each window of successive segments.
- **Call:** `m.f64.windowedLoudness(window, segments)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `window` | number | none | Segments in each window. 4 is 400 ms. | A whole number, 1 or more. |
  | `segments` | array of numbers | none | Segment powers from `segmentPowers`. | Each value is finite, 0 or more. At least `window` values. |

- **Result:** Array of numbers, LUFS: one value for each window. A window with no power gives -Infinity.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.windowedLoudness(2, [0.02, 0.03, 0.04]));
  ```

  Printed result:

  ```text
  [ -16.71159991327962, -15.250319556497244 ]
  ```

- **Method:** It averages the powers of each window, then gives the loudness.

### `momentaryLoudnessSeries`

- **In plain words:** Tells you the momentary loudness (the last 400 ms) at each segment.
- **Call:** `m.f64.momentaryLoudnessSeries(segments)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | array of numbers | none | Segment powers from `segmentPowers`. | Each value is finite, 0 or more. At least 4 values. |

- **Result:** Array of numbers, LUFS.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.momentaryLoudnessSeries([0.02, 0.03, 0.04, 0.03, 0.02]));
  ```

  Printed result:

  ```text
  [ -15.919787452803376, -15.919787452803376 ]
  ```

- **Method:** It is `windowedLoudness` with a window of 4 segments.

### `shortTermLoudnessSeries`

- **In plain words:** Tells you the short-term loudness (the last 3 s) at each segment.
- **Call:** `m.f64.shortTermLoudnessSeries(segments)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | array of numbers | none | Segment powers from `segmentPowers`. | Each value is finite, 0 or more. At least 30 values. |

- **Result:** Array of numbers, LUFS.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.shortTermLoudnessSeries(new Array(31).fill(0.02)));
  ```

  Printed result:

  ```text
  [ -17.680700043360186, -17.680700043360186 ]
  ```

- **Method:** It is `windowedLoudness` with a window of 30 segments.

### `integratedLoudness`

- **In plain words:** Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out.
- **Call:** `m.f64.integratedLoudness(segments)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | array of numbers | none | Segment powers from `segmentPowers`. | Each value is finite, 0 or more. At least 4 values. |

- **Result:** Number, LUFS.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  console.log(m.f64.integratedLoudness(new Array(8).fill(0.02)));
  ```

  Printed result:

  ```text
  -17.680700043360186
  ```

- **Method:** It applies the absolute gate (-70) and the relative gate (10 below the mean) to blocks of 400 ms. A programme with no block above the gate throws `no_value`.


### `levelSumAndDistance`

- **In plain words:** Tells you the level of several sources together, and the level of all of them at another distance, in one call. One call gives the whole answer in one record.
- **Call:** `m.f64.levelSumAndDistance(reference_distance, distance, levels)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reference_distance` | number | m | The distance of the measurement. | Finite and above 0. |
  | `distance` | number | m | The distance where you want the level. | Finite and above 0. |
  | `levels` | array of numbers | dB | The level of each source, each one measured alone at `reference_distance`. These are plain numbers: the standard deviation of one level goes to the sum with the weight 10^(L_i/10) / sum of 10^(L_j/10). | At least 1 value. Each value is finite. |

- **Result:** A plain object with `levelSum` (dB, all sources together at the reference distance), `attenuation` (dB; below 0 when `distance` is shorter), `level` (dB at the distance), `loudest` (the index of the largest level, from 0) and `aboveLoudest` (dB, how much `levelSum` is above the largest level). No field is absent.
- **Errors:** The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when `levels` is empty. `e.input` names the input: correct it. Code `no_value` means that the result has no value.
- **Example:**

  ```js
  const r = m.f64.levelSumAndDistance(1, 10, [85, 88, 80]);
  console.log(r.level.toFixed(6), r.loudest);
  ```

  Printed result:

  ```text
  70.200235 1
  ```

- **Method:** It adds the energies of the levels, then removes the spreading loss of a point source in a free field: 20 log10 of `distance / reference_distance`. It is not right near a large source, in a room, over a reflecting ground, or for equal tones that are coherent.


## Errors

A core input error or a no-value error throws `AcousticsError`. It extends `Error`. It has these fields:

- `status`: the full error number, for example `513`.
- `code`: the kind name, for example `invalid_input`.
- `input`: the name of the input that failed.
- `reason`: the explanation from the core.

These are the codes:

| `code` | When it is thrown | What to correct |
|---|---|---|
| `invalid_input` | An input is not finite, is out of its limits, or an array has the wrong length. | The input that `input` names. |
| `no_value` | The inputs are valid, but the result has no value (for example, a ratio of 0 in a logarithm). | The inputs, so that a value exists. |
| `bad_call` (status 100) | The function name is unknown, or the call is malformed. An unknown name makes no module call. | The name or the arguments. |
| `null_pointer`, `unknown_error` | A fault in the module. It should not happen. | Report it on the issues page. |

A panic in the module traps as a `WebAssembly.RuntimeError`, not as `AcousticsError`. The `STATUS` export lists the kind numbers.

## Number types

Use `m.f64.nameF32` to round real inputs with `Math.fround` and compute with the single precision binding.
The same suffix forms exist on `m.f32`. Integer selectors keep their integer values.
Use `nameRatio` with a `bigint` or `{ num, den }` with `bigint` parts for each real input.
You can mix those two input forms. Integer selectors remain numbers.
Each part must fit a signed 64-bit integer. A zero denominator throws `AcousticsError`.
Rounded ratio functions reject integers that double precision cannot hold exactly, including `2^53 + 1`.
Exact ratio functions return a reduced `{ num, den }`; other ratio functions return a number.

```js
import { load } from '@ricemath/acoustics';
const m = await load();
console.log(m.f64.wavelengthF32(340, 1000));
console.log(m.f64.wavelengthRatio(340n, 1000n));
console.log(m.f64.wavelengthRatio({ num: 340n, den: 1n }, 1000n));
```

Printed result:

```text
0.3400000035762787
{ num: 17n, den: 50n }
{ num: 17n, den: 50n }
```

The shared number-form index controls availability. A dash in that index disables that form.
The following forms cannot use the present binding:

<!-- number-form-exceptions -->
- `bandFilterRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `speed_of_sound_air_batch`: the present module has no plain binding.
- `air_density_batch`: the present module has no plain binding.
- `characteristic_impedance_air_batch`: the present module has no plain binding.
- `wavelength_batch`: the present module has no plain binding.
- `clarityRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `definitionRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `centreTimeRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `dbSumRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `dbMeanRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `equivalentLevelRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `exposureLevelRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `maxTimeWeightedLevelRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `peakLevelRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `dailyExposureLevelRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `noiseDoseRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `kWeightingDesignRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `integratedLoudnessRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `calibrationFactorRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `bandBankDesignRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `weightedEnergyAccumulateRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `recordingTotalLevelRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `absorptionAreaRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `meanAbsorptionCoefficientRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `millingtonReverberationTimeRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `rectangularModeFrequencyRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `fitzroyReverberationTimeRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `weightingFilterRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `sosResponseDbRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `weightedTotalLevelRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `levelSumAndDistanceRatio`: the present C binding has no ratio scratch storage for lists, arrays or records.
<!-- /number-form-exceptions -->

- Plain arguments and results are JavaScript numbers or arrays of numbers. The function `bandEdges` returns a frozen `Band` object.
- The file `acoustics.d.ts` has the TypeScript type of each function. The main types are `NumericArray` (any array-like of numbers), `Band` (`lower`, `centre`, `upper`), `Functions`, `Acoustics` and `AcousticsError`.
- Integer arguments, such as `fraction` or `index`, must be whole numbers.
- Weighting codes are numbers: A is 0, C is 1, Z is 2. Decay range codes are EDT 0, T20 1, T30 2.
- The `f64` functions use double precision. The `f32` functions round their inputs to single precision, compute in single precision and widen the results exactly to JavaScript numbers. Their results differ from `f64` results in the last digits. Integer arguments stay exact.
- Arrays are copied. The caller keeps the arrays.

## Uncertainty

A measured number is a plain object `{ value, stdDev }`. The `stdDev` has the unit of `value`; for a temperature it is a difference in kelvin. A plain number is an exact input. Give numbers and records in the order of the arguments in the plain call. The calls that have an uncertain form are the functions of the air, level, partition, room and weighting groups with real arguments only (for example `speedOfSoundAir`, `airDensity`, `humidAirDensity`, `sabineReverberationTime`, `frequencyWeighting`). `frequencyWeighting` takes its weighting code as a number.

The plain call and the call with records, side by side:

```js
import { load } from '@ricemath/acoustics';

const m = await load();
const plain = m.f64.airDensity(293.15, 101325);
const r = m.f64.airDensity({ value: 293.15, stdDev: 0.5 }, { value: 101325, stdDev: 100 });
console.log(plain);
console.log(r.value, r.stdDev, r.gradient);
```

Plain calls do not change: they take numbers, return a number and have the same bits as before. A call with a record returns `{ value, stdDev, gradient, warnings, unavailable }`. `value` has the bits of the plain result. `gradient` holds the partial derivative of the value for every real input, in argument order, also for an exact input. `warnings` holds `near_limit: <input>` when an input plus or minus two standard deviations leaves its range; the same text goes to `console.warn`. `unavailable` is empty for these one-output functions. When a nearby jump of the formula removes the only output, the call throws `AcousticsError` with code `all_unavailable` and the reason.

The wrapper treats the records as independent. The variance is the sum of the squared products of gradient and `stdDev`. For inputs that are correlated, use the gradient with your own correlation `rho`: the variance adds `2 * rho * g0 * g1 * u0 * u1` for each pair.

```js
const [gt, gp] = r.gradient, rho = 0.5;
const variance = (gt * 0.5) ** 2 + (gp * 100) ** 2 + 2 * rho * gt * gp * 0.5 * 100;
console.log(Math.sqrt(variance));
```

A negative, infinite or NaN `stdDev` throws `AcousticsError` with code `bad_std_dev` and `input` set to the argument. A RiceMath `Uncertain` object, or any other object that is not a plain `{ value, stdDev }` record, throws `bad_call`, because its correlations would be lost.

## Accuracy

The tests run each recorded case under Node and compare the result bits with the native Rust build of the same library. The largest difference is 0: the bits are equal for every case, for `f64` and for `f32`. This shows that the WebAssembly build computes the same numbers as the native build. It does not guarantee the accuracy for every input. The numeric method of each function is in its `Method` line.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-11):** first release on npm as `@ricemath/acoustics`. It has all the functions of the Rust library, for `f64` and `f32` numbers, in a WebAssembly module with a JavaScript wrapper. Errors come back as `AcousticsError` with the name of the bad input.

## Help

Report a problem or ask a question on the issues page: https://github.com/ricemath/ricemath-acoustics/issues

## Technical notes

For maintainers. Full text: [docs/wasm.md](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/wasm.md).

- The module has no imports. It needs no WASI and no JavaScript math imports. `load` makes no network request, except the fetch of `acoustics.wasm` in a browser when no bytes are given.
- Each instance owns mutable argument, result and error buffers, so calls on one instance must be one at a time.
- The limit is 16,777,216 values for each buffer request. Larger counts are rejected before allocation.
- Weighting filters and band filters return flat second-order-section rows in the order `[b0, b1, b2, a0, a1, a2]`. `sosFilter` returns the filtered samples, then the new state. A cascade with zero sections passes the input through.
- Build the module from a checkout: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-acoustics-wasm`. The output is `target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm`.
- Checks in the gate: `wasm/tests/check-types.mjs` (the exports match `acoustics.d.ts`), `wasm/tests/replay.mjs` (each fixture row runs through the wrapper and its result bits equal the native result bits), `wasm/tests/readme.mjs` (each example of this page runs and prints the shown result) and `wasm/tests/package.mjs` (the package files).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
