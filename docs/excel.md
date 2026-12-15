# Excel add-in (Office.js custom functions)

## Status

Nothing is published: no AppSource listing and no npm package. The add-in is built and checked by the gate only.
The XLL chain (a native add-in for desktop Excel) follows in later rows.

## Functions

The namespace is `ACOUSTICS`. Type `=ACOUSTICS.` in a cell to see the list. Each function calculates in double precision only.
A range argument is a block of cells; a function with an array result spills into the cells below or to the right.
Units are SI. The Rust function is the one of the crate `ricemath-acoustics` that the wasm module calls.

| Excel name                                | Arguments (units and ranges)                                                                                                                                                                                                                                                                                                                                  | Rust function                   |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------- |
| `ACOUSTICS.SPEED_OF_SOUND_AIR`            | `temperature` (Temperature in kelvin; finite and above zero)                                                                                                                                                                                                                                                                                                  | `speed_of_sound_air`            |
| `ACOUSTICS.AIR_DENSITY`                   | `temperature` (Temperature in kelvin; finite and above zero), `pressure` (Absolute pressure in pascal; finite and above zero)                                                                                                                                                                                                                                 | `air_density`                   |
| `ACOUSTICS.MOLAR_MASS_HUMID_AIR`          | `vapourFraction` (Water vapour mole fraction in [0, 1])                                                                                                                                                                                                                                                                                                       | `molar_mass_humid_air`          |
| `ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR` | `vapourFraction` (Water vapour mole fraction in [0, 1])                                                                                                                                                                                                                                                                                                       | `heat_capacity_ratio_humid_air` |
| `ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR`      | `temperature` (Temperature in K; finite and positive), `vapourFraction` (Vapour mole fraction; finite in [0, 1])                                                                                                                                                                                                                                              | `speed_of_sound_humid_air`      |
| `ACOUSTICS.HUMID_AIR_DENSITY`             | `temperature` (Temperature in K; finite and positive), `pressure` (Absolute pressure in Pa; finite and positive), `vapourFraction` (Vapour mole fraction; finite in [0, 1])                                                                                                                                                                                   | `humid_air_density`             |
| `ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR`  | `temperature` (Temperature in K; finite and positive), `pressure` (Absolute pressure in Pa; finite and positive)                                                                                                                                                                                                                                              | `characteristic_impedance_air`  |
| `ACOUSTICS.WAVELENGTH`                    | `speed` (Sound speed in m/s; finite and positive), `frequency` (Frequency in Hz; finite and positive)                                                                                                                                                                                                                                                         | `wavelength`                    |
| `ACOUSTICS.EXACT_CENTRE_FREQUENCY`        | `fraction` (Octave denominator; integer in [1, 4294967295]), `index` (Band index; integer in [-2147483648, 2147483647])                                                                                                                                                                                                                                       | `exact_centre_frequency`        |
| `ACOUSTICS.BAND_EDGES`                    | `fraction` (Octave denominator; integer in [1, 4294967295]), `index` (Band index; integer in [-2147483648, 2147483647])                                                                                                                                                                                                                                       | `band_edges`                    |
| `ACOUSTICS.BAND_INDEX`                    | `fraction` (Octave denominator; integer in [1, 4294967295]), `frequency` (Frequency in Hz; finite and positive)                                                                                                                                                                                                                                               | `band_index`                    |
| `ACOUSTICS.BAND_FILTER`                   | `fraction` (Octave denominator; integer in [1, 4294967295]), `index` (Band index; integer in [-2147483648, 2147483647]), `order` (Filter order; integer in [1, 4]), `sampleRate` (Sample rate in Hz; finite and above twice the upper band edge)                                                                                                              | `band_filter`                   |
| `ACOUSTICS.CLARITY`                       | `impulse` (Impulse range from direct sound; nonempty, finite samples), `sampleRate` (Sample rate in Hz; finite and positive), `earlyTime` (Early interval in s; finite and positive)                                                                                                                                                                          | `clarity`                       |
| `ACOUSTICS.DEFINITION`                    | `impulse` (Impulse range from direct sound; nonempty, finite samples), `sampleRate` (Sample rate in Hz; finite and positive), `earlyTime` (Early interval in s; finite and positive)                                                                                                                                                                          | `definition`                    |
| `ACOUSTICS.CENTRE_TIME`                   | `impulse` (Impulse range from direct sound; nonempty, finite samples), `sampleRate` (Sample rate in Hz; finite and positive)                                                                                                                                                                                                                                  | `centre_time`                   |
| `ACOUSTICS.DB_FROM_POWER_RATIO`           | `ratio` (Dimensionless ratio; finite and nonnegative)                                                                                                                                                                                                                                                                                                         | `db_from_power_ratio`           |
| `ACOUSTICS.DB_FROM_AMPLITUDE_RATIO`       | `ratio` (Dimensionless ratio; finite and nonnegative)                                                                                                                                                                                                                                                                                                         | `db_from_amplitude_ratio`       |
| `ACOUSTICS.POWER_RATIO_FROM_DB`           | `level` (Level in dB; finite)                                                                                                                                                                                                                                                                                                                                 | `power_ratio_from_db`           |
| `ACOUSTICS.AMPLITUDE_RATIO_FROM_DB`       | `level` (Level in dB; finite)                                                                                                                                                                                                                                                                                                                                 | `amplitude_ratio_from_db`       |
| `ACOUSTICS.DB_SUM`                        | `levels` (Level range in dB; nonempty and finite)                                                                                                                                                                                                                                                                                                             | `db_sum`                        |
| `ACOUSTICS.DB_MEAN`                       | `levels` (Level range in dB; nonempty and finite)                                                                                                                                                                                                                                                                                                             | `db_mean`                       |
| `ACOUSTICS.DB_DIFFERENCE`                 | `total` (Total level in dB; finite and above background), `background` (Background level in dB; finite)                                                                                                                                                                                                                                                       | `db_difference`                 |
| `ACOUSTICS.SCHROEDER_DECAY`               | `impulse` (Impulse range from direct sound; nonempty, finite samples)                                                                                                                                                                                                                                                                                         | `schroeder_decay`               |
| `ACOUSTICS.DECAY_TIME`                    | `impulse` (Impulse range from direct sound; nonempty, finite samples), `sampleRate` (Sample rate in Hz; finite and positive), `range` (Decay enum: 0 EarlyDecay, 1 T20, 2 T30)                                                                                                                                                                                | `decay_time`                    |
| `ACOUSTICS.DECAY_TIME_BETWEEN`            | `impulse` (Impulse range from direct sound; nonempty, finite samples), `sampleRate` (Sample rate in Hz; finite and positive), `startDb` (Start level in dB; finite and at most zero), `endDb` (End level in dB; finite and below startDb)                                                                                                                     | `decay_time_between`            |
| `ACOUSTICS.EQUIVALENT_LEVEL`              | `pressures` (Pressure range in Pa; nonempty and finite), `reference` (Reference pressure in Pa; finite and positive)                                                                                                                                                                                                                                          | `equivalent_level`              |
| `ACOUSTICS.EXPOSURE_LEVEL`                | `pressures` (Pressure range in Pa; nonempty and finite), `sampleRate` (Sample rate in Hz; finite and positive), `reference` (Reference pressure in Pa; finite and positive)                                                                                                                                                                                   | `exposure_level`                |
| `ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ`       | `leq` (Equivalent level in dB; finite), `duration` (Duration in s; finite and positive)                                                                                                                                                                                                                                                                       | `exposure_level_from_leq`       |
| `ACOUSTICS.EXCEEDANCE_LEVEL`              | `levels` (Level range in dB; nonempty and finite), `percent` (Exceedance percentage; finite in [0, 100])                                                                                                                                                                                                                                                      | `exceedance_level`              |
| `ACOUSTICS.EXPONENTIAL_MEAN_SQUARES`      | `pressures` (Pressure range in Pa; nonempty and finite), `sampleRate` (Sample rate in Hz; finite and positive), `timeConstant` (Averaging time in s; finite and positive)                                                                                                                                                                                     | `exponential_mean_squares`      |
| `ACOUSTICS.MAX_TIME_WEIGHTED_LEVEL`       | `pressures` (Pressure range in Pa; nonempty and finite), `sampleRate` (Sample rate in Hz; finite and positive), `timeConstant` (Averaging time in s; finite and positive), `reference` (Reference pressure in Pa; finite and positive)                                                                                                                        | `max_time_weighted_level`       |
| `ACOUSTICS.PEAK_LEVEL`                    | `pressures` (Pressure range in Pa; nonempty and finite), `reference` (Reference pressure in Pa; finite and positive)                                                                                                                                                                                                                                          | `peak_level`                    |
| `ACOUSTICS.DAILY_EXPOSURE_LEVEL`          | `levels` (Level range in dB; nonempty and finite), `durations` (Duration range in s; finite, nonnegative, same count as levels), `referenceDuration` (Reference duration in s; finite and positive)                                                                                                                                                           | `daily_exposure_level`          |
| `ACOUSTICS.NOISE_DOSE`                    | `levels` (Level range in dB; nonempty and finite), `durations` (Duration range in s; finite, nonnegative, same count as levels), `criterionLevel` (Criterion level in dB; finite), `criterionDuration` (Criterion duration in s; finite and positive), `exchangeRate` (Exchange rate in dB; finite and positive), `threshold` (Threshold level in dB; finite) | `noise_dose`                    |
| `ACOUSTICS.ALLOWED_DURATION`              | `level` (Level in dB; finite), `criterionLevel` (Criterion level in dB; finite), `criterionDuration` (Criterion duration in the desired time unit; finite and positive), `exchangeRate` (Exchange rate in dB; finite and positive)                                                                                                                            | `allowed_duration`              |
| `ACOUSTICS.DOSE_TO_TWA`                   | `dose` (Dose in percent; finite and nonnegative), `criterionLevel` (Criterion level in dB; finite), `exchangeRate` (Exchange rate in dB; finite and positive)                                                                                                                                                                                                 | `dose_to_twa`                   |
| `ACOUSTICS.MASS_LAW_NORMAL`               | `surfaceMass` (Surface mass in kg/m^2; finite and positive), `frequency` (Frequency in Hz; finite and positive), `impedance` (Fluid impedance in rayl; finite and positive)                                                                                                                                                                                   | `mass_law_normal`               |
| `ACOUSTICS.MASS_LAW_DIFFUSE`              | `surfaceMass` (Surface mass in kg/m^2; finite and positive), `frequency` (Frequency in Hz; finite and positive), `impedance` (Fluid impedance in rayl; finite and positive), `limitAngle` (Limit angle in radians; finite in (0, pi/2])                                                                                                                       | `mass_law_diffuse`              |
| `ACOUSTICS.CRITICAL_FREQUENCY`            | `speed` (Sound speed in m/s; finite and positive), `thickness` (Plate thickness in m; finite and positive), `youngModulus` (Young modulus in Pa; finite and positive), `density` (Density in kg/m^3; finite and positive), `poissonRatio` (Poisson ratio, dimensionless; finite in [0, 1))                                                                    | `critical_frequency`            |
| `ACOUSTICS.ABSORPTION_AREA`               | `areas` (Area range in m^2; nonempty, finite and nonnegative), `coefficients` (Coefficient range, dimensionless; finite in [0, 1], matching areas)                                                                                                                                                                                                            | `absorption_area`               |
| `ACOUSTICS.MEAN_ABSORPTION_COEFFICIENT`   | `areas` (Area range in m^2; nonempty, finite and nonnegative), `coefficients` (Coefficient range, dimensionless; finite in [0, 1], matching areas)                                                                                                                                                                                                            | `mean_absorption_coefficient`   |
| `ACOUSTICS.SABINE_REVERBERATION_TIME`     | `volume` (Volume in m^3; finite and positive), `absorptionArea` (Absorption area in m^2; finite and nonnegative), `speed` (Sound speed in m/s; finite and positive), `attenuation` (Air power attenuation in 1/m; finite and nonnegative)                                                                                                                     | `sabine_reverberation_time`     |
| `ACOUSTICS.EYRING_REVERBERATION_TIME`     | `volume` (Volume in m^3; finite and positive), `surfaceArea` (Surface area in m^2; finite and positive), `meanCoefficient` (Mean coefficient, dimensionless; finite in [0, 1]), `speed` (Sound speed in m/s; finite and positive), `attenuation` (Air power attenuation in 1/m; finite and nonnegative)                                                       | `eyring_reverberation_time`     |
| `ACOUSTICS.SABINE_ABSORPTION_AREA`        | `volume` (Volume in m^3; finite and positive), `reverberationTime` (Reverberation time in s; finite and positive), `speed` (Sound speed in m/s; finite and positive), `attenuation` (Air power attenuation in 1/m; finite and nonnegative)                                                                                                                    | `sabine_absorption_area`        |
| `ACOUSTICS.EYRING_MEAN_COEFFICIENT`       | `volume` (Volume in m^3; finite and positive), `surfaceArea` (Surface area in m^2; finite and positive), `reverberationTime` (Reverberation time in s; finite and positive), `speed` (Sound speed in m/s; finite and positive), `attenuation` (Air power attenuation in 1/m; finite and nonnegative)                                                          | `eyring_mean_coefficient`       |
| `ACOUSTICS.MILLINGTON_REVERBERATION_TIME` | `volume` (Volume in m^3; finite and positive), `areas` (Area range in m^2; nonempty, finite and nonnegative), `coefficients` (Coefficient range, dimensionless; finite in [0, 1], matching areas), `speed` (Sound speed in m/s; finite and positive), `attenuation` (Air power attenuation in 1/m; finite and nonnegative)                                    | `millington_reverberation_time` |
| `ACOUSTICS.ROOM_CONSTANT`                 | `absorptionArea` (Absorption area in m^2; finite and positive), `meanCoefficient` (Mean coefficient, dimensionless; finite in [0, 1))                                                                                                                                                                                                                         | `room_constant`                 |
| `ACOUSTICS.CRITICAL_DISTANCE`             | `directivity` (Directivity factor, dimensionless; finite and positive), `roomConstant` (Room constant in m^2; finite and positive)                                                                                                                                                                                                                            | `critical_distance`             |
| `ACOUSTICS.DIRECT_REVERBERANT_LEVEL`      | `powerLevel` (Power level in dB; finite and positive), `directivity` (Directivity factor, dimensionless; finite and positive), `distance` (Distance in m; finite and positive), `roomConstant` (Room constant in m^2; finite and positive)                                                                                                                    | `direct_reverberant_level`      |
| `ACOUSTICS.SCHROEDER_FREQUENCY`           | `reverberationTime` (Reverberation time in s; finite and positive), `volume` (Volume in m^3; finite and positive), `speed` (Sound speed in m/s; finite and positive)                                                                                                                                                                                          | `schroeder_frequency`           |
| `ACOUSTICS.RECTANGULAR_MODE_FREQUENCY`    | `lengths` (Three lengths in m; finite and positive), `orders` (Three mode orders; integers in [0, 4294967295], not all zero), `speed` (Sound speed in m/s; finite and positive)                                                                                                                                                                               | `rectangular_mode_frequency`    |
| `ACOUSTICS.MODE_COUNT`                    | `volume` (Volume in m^3; finite and positive), `area` (Total surface area in m^2; finite and positive), `edgeLength` (Total edge length in m; finite and positive), `frequency` (Frequency in Hz; finite and nonnegative), `speed` (Sound speed in m/s; finite and positive)                                                                                  | `mode_count`                    |
| `ACOUSTICS.MODAL_DENSITY`                 | `volume` (Volume in m^3; finite and positive), `area` (Total surface area in m^2; finite and positive), `edgeLength` (Total edge length in m; finite and positive), `frequency` (Frequency in Hz; finite and nonnegative), `speed` (Sound speed in m/s; finite and positive)                                                                                  | `modal_density`                 |
| `ACOUSTICS.MEAN_FREE_PATH`                | `volume` (Volume in m^3; finite and positive), `area` (Total surface area in m^2; finite and positive)                                                                                                                                                                                                                                                        | `mean_free_path`                |
| `ACOUSTICS.FITZROY_REVERBERATION_TIME`    | `volume` (Volume in m^3; finite and positive), `areas` (Three wall-pair areas in m^2; finite and positive), `coefficients` (Three wall-pair coefficients, dimensionless; finite in (0, 1]), `speed` (Sound speed in m/s; finite and positive)                                                                                                                 | `fitzroy_reverberation_time`    |
| `ACOUSTICS.A_WEIGHTING`                   | `frequency` (Frequency in Hz; finite and positive)                                                                                                                                                                                                                                                                                                            | `a_weighting`                   |
| `ACOUSTICS.C_WEIGHTING`                   | `frequency` (Frequency in Hz; finite and positive)                                                                                                                                                                                                                                                                                                            | `c_weighting`                   |
| `ACOUSTICS.FREQUENCY_WEIGHTING`           | `weighting` (Weighting enum: 0 A, 1 C, 2 Z), `frequency` (Frequency in Hz; finite and positive)                                                                                                                                                                                                                                                               | `frequency_weighting`           |
| `ACOUSTICS.WEIGHTING_FILTER`              | `weighting` (Weighting enum: 0 A, 1 C, 2 Z), `sampleRate` (Sample rate in Hz; finite and positive, above 2000 for A/C)                                                                                                                                                                                                                                        | `weighting_filter`              |
| `ACOUSTICS.SOS_RESPONSE_DB`               | `sos` (Finite normalized SOS range; b0,b1,b2,1,a1,a2 per section), `frequency` (Frequency in Hz; finite, positive and below half the sample rate), `sampleRate` (Sample rate in Hz; finite and positive)                                                                                                                                                      | `sos_response_db`               |
| `ACOUSTICS.SOS_FILTER`                    | `sos` (Finite normalized SOS range; b0,b1,b2,1,a1,a2 per section), `state` (Finite initial state range; two values per SOS section), `input` (Finite input sample range in the signal unit)                                                                                                                                                                   | `sos_filter`                    |
| `ACOUSTICS.WEIGHTED_BAND_LEVELS`          | `weighting` (Weighting enum: 0 A, 1 C, 2 Z), `fraction` (Octave denominator; integer in [1, 4294967295]), `firstIndex` (First band index; integer in [-2147483648, 2147483647]), `bandLevels` (Nonempty finite level range in dB, ascending band indices)                                                                                                     | `weighted_band_levels`          |
| `ACOUSTICS.WEIGHTED_TOTAL_LEVEL`          | `weighting` (Weighting enum: 0 A, 1 C, 2 Z), `fraction` (Octave denominator; integer in [1, 4294967295]), `firstIndex` (First band index; integer in [-2147483648, 2147483647]), `bandLevels` (Nonempty finite level range in dB, ascending band indices)                                                                                                     | `weighted_total_level`          |

## Errors

A failed call returns an Excel error with a message that shows when you hover over the cell.

| Excel error | When                                                                        | Message                                                                                     |
| ----------- | --------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `#NUM!`     | the library reports `invalid_input` or `no_value`                           | the input name and the reason, for example `temperature: must be finite and greater than 0` |
| `#VALUE!`   | any other library error, for example a range with the wrong number of cells | the reason, for example `expected three elements: lengths[3]`                               |
| `#N/A`      | reserved for a value that does not exist                                    | the reason                                                                                  |

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module once and associates every function with its Excel name.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`. The gate checks that the committed file is current.
- Every function calls the wasm wrapper in `wasm/js/`, and the wrapper calls the Rust code. The TypeScript has no math.
- An `AcousticsError` of the wrapper becomes the Excel error of the table above.

## Build and sideload

These are owner steps. The gate does not run them.

1. Build the add-in files: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, choose Insert > Add-ins > Upload My Add-in and select the manifest.

The URLs in `excel/manifest.xml` are placeholders. The online `office-addin-manifest validate` check is an owner check too.

## Lint and tests

The gate runs these steps for `excel/`:

- `node excel/tools/addin.mjs functions-json --check` and `check-manifest`;
- `tsc` with `--noEmit`, then `eslint --max-warnings 0` and `prettier --check`;
- every `excel/tests/*.test.ts` with `node --experimental-strip-types --test`; no Excel is needed.

The host tool prefix is installed once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception is not allowed in `excel/`: the gate fails on an `eslint-disable` comment.

## Example

The example loads the module from its first argument, sets the engine and prints what a user sees in the cells.
Run it from the repository root: `node --experimental-strip-types excel/examples/example.ts target/wasm/acoustics.wasm`.
The test `excel/tests/docs.test.ts` runs it and compares the output with this document.

<!-- expected output of excel/examples/example.ts -->

```text
=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)                        343.236165599
=ACOUSTICS.AIR_DENSITY(293.15, 101325)                       1.20408893298
=ACOUSTICS.DB_SUM(A1:A3)                                     64.7712125472
=ACOUSTICS.MASS_LAW_NORMAL(10, 1000, 413.3)                  37.6184409327
=ACOUSTICS.EYRING_REVERBERATION_TIME(200, 190, 0.2, 343, 0)  0.760019726268
=ACOUSTICS.SPEED_OF_SOUND_AIR(-5)                            #NUM! temperature: must be finite and greater than 0
=ACOUSTICS.RECTANGULAR_MODE_FREQUENCY(A1:B1, C1:E1, 343)     #VALUE! expected three elements: lengths[3]
```

The source:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import {
  airDensity,
  dbSum,
  eyringReverberationTime,
  massLawNormal,
  rectangularModeFrequency,
  speedOfSoundAir,
} from "../src/functions.ts";

/** One cell as an Excel user sees it: a number with 12 significant digits, or an error text. */
function show(formula: string, run: () => number): string {
  try {
    return `${formula.padEnd(60)} ${run().toPrecision(12)}`;
  } catch (error) {
    return `${formula.padEnd(60)} ${error instanceof Error ? error.message : String(error)}`;
  }
}

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: node example.ts <acoustics.wasm>");
}
setEngine(await load(await readFile(path)));

const lines = [
  show("=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)", () => speedOfSoundAir(293.15)),
  show("=ACOUSTICS.AIR_DENSITY(293.15, 101325)", () => airDensity(293.15, 101325)),
  show("=ACOUSTICS.DB_SUM(A1:A3)", () => dbSum([[60], [60], [60]])),
  show("=ACOUSTICS.MASS_LAW_NORMAL(10, 1000, 413.3)", () => massLawNormal(10, 1000, 413.3)),
  show("=ACOUSTICS.EYRING_REVERBERATION_TIME(200, 190, 0.2, 343, 0)", () =>
    eyringReverberationTime(200, 190, 0.2, 343, 0),
  ),
  show("=ACOUSTICS.SPEED_OF_SOUND_AIR(-5)", () => speedOfSoundAir(-5)),
  show("=ACOUSTICS.RECTANGULAR_MODE_FREQUENCY(A1:B1, C1:E1, 343)", () =>
    rectangularModeFrequency([[5, 4]], [[1, 0, 0]], 343),
  ),
];
console.log(lines.join("\n"));
```
