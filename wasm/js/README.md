# @ricemath/acoustics

This package calculates acoustics values: decibel levels, sound in air, octave bands, frequency weighting, room acoustics, noise exposure and filters. Every number comes from the packaged `.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/acoustics
```

Use Node 22 or later. The package is an ES module only. The package has no dependencies.

## Example (Node)

```js
import { load } from '@ricemath/acoustics';

const m = await load(); // no argument: loads acoustics.wasm packaged next to acoustics.js
console.log(m.f64.dbFromPowerRatio(10)); // 10
console.log(m.f64.exactCentreFrequency(3, 0)); // 1000
console.log(m.f64.absorptionArea([10, 20], [0.2, 0.5])); // 12
```

## Example (browser)

In a browser, `load()` fetches `acoustics.wasm` from the URL next to `acoustics.js`. It makes no other network request.
When a bundler moves the `.wasm` file, give the bytes to `load`. Pass an `ArrayBuffer` or a typed array. Or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/acoustics';

const bytes = await (await fetch('/assets/acoustics.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same functions. Use one instance for each thread, and call it one call at a time.

| Function or group | What it does |
|---|---|
| `call(name, args)` | Calls a function by its name with an array of numbers. |
| `dbFromPowerRatio`, `dbFromAmplitudeRatio`, `powerRatioFromDb`, `amplitudeRatioFromDb` | Convert between ratios and decibels. |
| `dbSum`, `dbMean`, `dbDifference` | Add, average and subtract levels. |
| `speedOfSoundAir`, `airDensity`, `characteristicImpedanceAir`, `wavelength` | Air and wave values. |
| `molarMassHumidAir`, `heatCapacityRatioHumidAir`, `speedOfSoundHumidAir`, `humidAirDensity` | Humid air values. |
| `massLawNormal`, `massLawDiffuse`, `criticalFrequency` | Sound insulation of a wall. |
| `exactCentreFrequency`, `bandEdges`, `bandIndex`, `bandFilter` | Octave and fractional-octave bands. |
| `aWeighting`, `cWeighting`, `frequencyWeighting`, `weightingFilter`, `weightedBandLevels`, `weightedTotalLevel` | Frequency weighting. |
| `equivalentLevel`, `exposureLevel`, `exposureLevelFromLeq`, `exceedanceLevel`, `exponentialMeanSquares`, `maxTimeWeightedLevel`, `peakLevel` | Sound level from pressure samples. |
| `dailyExposureLevel`, `noiseDose`, `allowedDuration`, `doseToTwa` | Noise exposure at work. |
| `absorptionArea`, `meanAbsorptionCoefficient`, `sabineAbsorptionArea`, `eyringMeanCoefficient` | Absorption of a room. |
| `sabineReverberationTime`, `eyringReverberationTime`, `millingtonReverberationTime`, `fitzroyReverberationTime` | Reverberation time from a model. |
| `schroederDecay`, `decayTime`, `decayTimeBetween`, `clarity`, `definition`, `centreTime` | Values from an impulse response. |
| `roomConstant`, `criticalDistance`, `directReverberantLevel`, `schroederFrequency` | Room sound field. |
| `rectangularModeFrequency`, `modeCount`, `modalDensity`, `meanFreePath` | Room modes. |
| `sosResponseDb`, `sosFilter` | Second-order-section filters. The arrays are flat. |

The file `acoustics.d.ts` has the type of each function.

## Errors

A core input error or a no-value error throws `AcousticsError`. It extends `Error`. It has these fields:

- `status`: the full C error code, for example `513`.
- `code`: the kind name, for example `invalid_input`.
- `input`: the name of the input that failed.
- `reason`: the explanation from the core.

An unknown function name or a malformed call throws `bad_call` with status 100. An unknown name makes no module call. A panic traps as a `WebAssembly.RuntimeError`.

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

## Numbers and accuracy

All arguments and results are JavaScript numbers. Temperature is in kelvin in the examples of the full documentation, and frequency is in hertz. Integer arguments must be integral. Weighting codes are A=0, C=1, Z=2.
The `f64` functions use double precision. The `f32` functions round float inputs to single precision and widen the results exactly. Arrays are copied. The caller keeps the arrays.
The values are checked against recorded fixture results: the repository tests run each case under Node and compare the result bits with the native Rust build. This describes the fixtures. It does not guarantee the accuracy for every input.

## Documentation

Full reference: https://github.com/ricemath/ricemath-acoustics/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
