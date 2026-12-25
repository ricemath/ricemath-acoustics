# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and 36 calls | done |
| 2: partition, room and weighting calls | done |
| 3: JavaScript wrapper | done |
| 4: WASM gate and fixture replay | done |
| 5: document and Node example | done |

## Install from npm

```sh
npm install @ricemath/acoustics
```

Use Node 22 or later. The package is an ES module. It holds the `.wasm` file, so `load()` needs no argument.
The npm page is https://www.npmjs.com/package/@ricemath/acoustics.
The source repository is https://github.com/ricemath/ricemath-acoustics.

## Build

The owner installs the Rust target once:

```sh
rustup target add wasm32-unknown-unknown
```

From the repository root, build the module:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-acoustics-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm`.
The gate also copies it to `target/wasm/acoustics.wasm` for its Node checks.

## Use from Node

Use Node 22 or later. The wrapper is an ES module; read the module bytes and pass them to `load`:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/acoustics.js';

const acoustics = await load(readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm'));
console.log(acoustics.f64.dbFromPowerRatio(10));
```

Run this snippet from the repository root with `node --input-type=module`.
Use `f32` instead of `f64` for single precision. Catch `AcousticsError` to read
`status`, `code`, `input` and `reason`; the example below prints all four.
The member table below lists the calls and their arguments.

## Rules

- Use one instance per thread (or JavaScript worker). Each instance owns mutable
  argument, result and error buffers; calls on an instance must be sequential.
- The module import list is empty: `WebAssembly.Module.imports(module)` returns `[]`.
  It needs no WASI or JavaScript math imports. `load` performs no network requests.
- The `f32` calls round float inputs to f32 and widen f32 results exactly to JavaScript
  numbers. Integer arguments remain exact and must be integral.
- The value limit is 16,777,216 slots per buffer request; counts above it are rejected
  before allocation. Counts refer to values, not bytes.
- A panic traps as a `WebAssembly.RuntimeError`. Core input and no-value errors
  instead throw `AcousticsError` through the wrapper.
- The JavaScript package is private (`private: true`) and is not published.
  Use the wrapper files and the built module from this checkout.

## Module ABI

The module has no imports. It owns one thread-local argument buffer, result buffer and error detail.
Call `rm_acoustics_wasm_args(count)` to resize and zero arguments; it returns their byte address.
Write f64 slots in linear memory, then call `rm_acoustics_wasm_call(function)` or
`rm_acoustics_wasm_call_f32(function)`. Read `rm_acoustics_wasm_result_ptr()` and
`rm_acoustics_wasm_result_len()` after success. Counts are slots, addresses are u32 bytes.
Pointers remain valid until the next buffer-changing call; memory growth can invalidate JavaScript views.
`rm_acoustics_wasm_error_ptr()` points to the 208-byte C error detail record described in
[c-api.md](c-api.md#stateless-codes-and-error-details), with identical offsets and layout.
`rm_acoustics_wasm_function_count()` counts names; `rm_acoustics_wasm_function_name(function)`
returns static nul-terminated text, or zero for an unknown number.
`rm_acoustics_wasm_status_name(status)` returns C kind text, or `bad_call` for 100;
`rm_acoustics_wasm_version()` returns static nul-terminated version text.
Status is 0 on success, a full C error code on core failure, or 100 for malformed/unavailable calls.
Every failed call clears results. Counts above 16777216 are rejected before allocation.
Float arguments round to f32 in the f32 call; integer arguments remain exact and must be integral.
The f64 result slots contain exact widening of f32 results. Future integers wider than 53 bits
use `f64::from_bits` transport, for a future wrapper to decode as BigInt.
Scalars precede a trailing slice. With two slices, scalars precede the first-slice length,
then first-slice elements and second-slice elements. Scratch/output arrays are allocated internally.
Band filters return flattened SOS rows in coefficient order `[b0,b1,b2,a0,a1,a2]`.
The current C export set has 63 stems. Numbers 0 through 46 retain their original positions.
Weighting codes are A=0, C=1, Z=2. Fixed arrays are flattened in component order.
For SOS response, trailing coefficients must form complete rows of six scalars.
SOS filtering accepts a row count, then six coefficients and two initial state scalars per row,
then input samples; results contain the filtered samples followed by the updated state.
A zero-row cascade passes the input through. Weighting filters return only active SOS rows.

| Number | Function | Argument slots | Result slots |
|---|---|---|---|
| 0 | `db_from_power_ratio` | `ratio` | scalar |
| 1 | `db_from_amplitude_ratio` | `ratio` | scalar |
| 2 | `power_ratio_from_db` | `level` | scalar |
| 3 | `amplitude_ratio_from_db` | `level` | scalar |
| 4 | `db_sum` | `samples…` | scalar |
| 5 | `db_mean` | `samples…` | scalar |
| 6 | `db_difference` | `total, background` | scalar |
| 7 | `speed_of_sound_air` | `temperature` | scalar |
| 8 | `air_density` | `temperature, pressure` | scalar |
| 9 | `characteristic_impedance_air` | `temperature, pressure` | scalar |
| 10 | `wavelength` | `speed, frequency` | scalar |
| 11 | `mass_law_normal` | `surface_mass, frequency, impedance` | scalar |
| 12 | `mass_law_diffuse` | `surface_mass, frequency, impedance, limit_angle` | scalar |
| 13 | `critical_frequency` | `speed, thickness, young_modulus, density, poisson_ratio` | scalar |
| 14 | `exact_centre_frequency` | `fraction, index` | scalar |
| 15 | `band_edges` | `fraction, index` | lower, centre, upper |
| 16 | `band_index` | `fraction, frequency` | scalar |
| 17 | `a_weighting` | `frequency` | scalar |
| 18 | `c_weighting` | `frequency` | scalar |
| 19 | `frequency_weighting` | `weighting, frequency` | scalar |
| 20 | `equivalent_level` | `reference, samples…` | scalar |
| 21 | `exposure_level` | `sample_rate, reference, samples…` | scalar |
| 22 | `exposure_level_from_leq` | `leq, duration` | scalar |
| 23 | `exceedance_level` | `percent, samples…` | scalar |
| 24 | `absorption_area` | `first_slice_length, areas…, coefficients…` | scalar |
| 25 | `mean_absorption_coefficient` | `first_slice_length, areas…, coefficients…` | scalar |
| 26 | `sabine_reverberation_time` | `volume, absorption_area, speed, attenuation` | scalar |
| 27 | `eyring_reverberation_time` | `volume, surface_area, mean_coefficient, speed, attenuation` | scalar |
| 28 | `millington_reverberation_time` | `volume, speed, attenuation, first_slice_length, areas…, coefficients…` | scalar |
| 29 | `schroeder_decay` | `samples…` | one per sample |
| 30 | `decay_time` | `sample_rate, range, samples…` | scalar |
| 31 | `decay_time_between` | `sample_rate, start_db, end_db, samples…` | scalar |
| 32 | `clarity` | `sample_rate, early_time, samples…` | scalar |
| 33 | `definition` | `sample_rate, early_time, samples…` | scalar |
| 34 | `centre_time` | `sample_rate, samples…` | scalar |
| 35 | `molar_mass_humid_air` | `vapour_fraction` | scalar |
| 36 | `heat_capacity_ratio_humid_air` | `vapour_fraction` | scalar |
| 37 | `speed_of_sound_humid_air` | `temperature, vapour_fraction` | scalar |
| 38 | `humid_air_density` | `temperature, pressure, vapour_fraction` | scalar |
| 39 | `band_filter` | `fraction, index, order, sample_rate` | 6 × order coefficients |
| 40 | `exponential_mean_squares` | `sample_rate, time_constant, samples…` | one per sample |
| 41 | `max_time_weighted_level` | `sample_rate, time_constant, reference, samples…` | scalar |
| 42 | `peak_level` | `reference, samples…` | scalar |
| 43 | `daily_exposure_level` | `reference_duration, first_slice_length, samples…` | scalar |
| 44 | `noise_dose` | `criterion_level, criterion_duration, exchange_rate, threshold, first_slice_length, samples…` | scalar |
| 45 | `allowed_duration` | `level, criterion_level, criterion_duration, exchange_rate` | scalar |
| 46 | `dose_to_twa` | `dose, criterion_level, exchange_rate` | scalar |
| 47 | `sabine_absorption_area` | `volume, reverberation_time, speed, attenuation` | scalar |
| 48 | `eyring_mean_coefficient` | `volume, surface_area, reverberation_time, speed, attenuation` | scalar |
| 49 | `room_constant` | `absorption_area, mean_coefficient` | scalar |
| 50 | `critical_distance` | `directivity, room_constant` | scalar |
| 51 | `direct_reverberant_level` | `power_level, directivity, distance, room_constant` | scalar |
| 52 | `schroeder_frequency` | `reverberation_time, volume, speed` | scalar |
| 53 | `rectangular_mode_frequency` | `speed, lengths[3], orders[3]` | scalar |
| 54 | `mode_count` | `volume, area, edge_length, frequency, speed` | scalar |
| 55 | `modal_density` | `volume, area, edge_length, frequency, speed` | scalar |
| 56 | `mean_free_path` | `volume, area` | scalar |
| 57 | `fitzroy_reverberation_time` | `volume, speed, areas[3], coefficients[3]` | scalar |
| 58 | `weighting_filter` | `weighting, sample_rate` | 6 × active sections |
| 59 | `sos_response_db` | `frequency, sample_rate, sos…` | scalar |
| 60 | `sos_filter` | `sos_row_count, sos…, state…, input…` | input length samples, then 2 × rows state |
| 61 | `weighted_band_levels` | `weighting, fraction, first_index, band_levels…` | one per band |
| 62 | `weighted_total_level` | `weighting, fraction, first_index, band_levels…` | scalar |
| 63 | `highest_band_index` | `fraction, sample_rate` | scalar |
| 64 | `calibration_factor` | `known_rms, samples…` | scalar |
| 65 | `calibration_level_u` | `calibration, calibration_u` | scalar |
| 66 | `band_bank_design` | `fraction, first_index, order, sample_rate, bands` | 6 × order × bands |
| 67 | `band_bank_accumulate` | `order, calibration, sos_row_count, sos…, state…, energy…, samples…` | energy for each band, then 2 × rows state |
| 68 | `band_bank_levels` | `count, reference, energy…` | one per band |
| 69 | `recording_band_levels` | `fraction, first_index, order, sample_rate, calibration, reference, bands, samples…` | one per band |
| 70 | `weighted_energy_accumulate` | `calibration, energy, sos_row_count, sos…, state…, samples…` | energy, then 2 × rows state |
| 71 | `recording_total_level` | `weighting, sample_rate, calibration, reference, samples…` | scalar |
| 72 | `recording_level_series` | `weighting, sample_rate, calibration, reference, time_constant, samples…` | one per sample |
| 73 | `channel_weights` | `layout` | one per channel |
| 74 | `k_weighting_design` | `sample_rate` | 12 (two sections) |
| 75 | `segment_length` | `sample_rate` | scalar |
| 76 | `segment_powers` | `layout, sample_rate, state…, samples…` | one per segment, then 4 × channels state |
| 77 | `loudness_from_power` | `power` | scalar |
| 78 | `loudness_from_power_u` | `power, power_u` | scalar |
| 79 | `windowed_loudness` | `window, segments…` | one per window |
| 80 | `momentary_loudness_series` | `segments…` | one per window |
| 81 | `short_term_loudness_series` | `segments…` | one per window |
| 82 | `integrated_loudness` | `segments…` | scalar |
| 83 | `programme_loudness` | `layout, sample_rate, samples…` | scalar |

## Recording levels and programme loudness

`recordingTotalLevel` gives the level in dB of a recording through the A (0), C (1) or Z (2) weighting.
`recordingBandLevels` gives the level of each octave or 1/b-octave band. `recordingLevelSeries` gives the Fast
(0.125 s) or Slow (1 s) level after each sample. `programmeLoudness` gives the integrated loudness in LKFS of a
programme: `layout` is 0 for mono, 1 for stereo (L, R) or 2 for 5.1 (L, R, C, LFE, Ls, Rs), and `samples` holds the
channels one after the other, all of one length. Inputs: sample rate in Hz, calibration in pascal for each sample
unit, reference pressure in pascal. Each call allocates its own work memory. An invalid input throws
`AcousticsError` with the name of the input in `input`; a valid input with no result (for example a band with no
energy) throws code `no_value`. Call the plain function first. The stream calls (`bandBankAccumulate`,
`weightedEnergyAccumulate`, `segmentPowers`) take the filter state and give it back, so a recording in parts gives the
same bits as one call.

Not in this module: `LoudnessMeter`. It keeps its memory between calls, and the module keeps no object between
calls. Use `segmentPowers` with its state, then `integratedLoudness`, to measure a programme in parts.

```js
console.log(m.f64.recordingTotalLevel(2, 48000, 1, 1, [2, 2, 2, 2, 2, 2, 2, 2]).toFixed(4), m.f64.loudnessFromPower(1));
```

Printed result: `6.0206 -0.691`.

## JavaScript wrapper

`wasm/js/acoustics.js` is an ES module for Node 22 and browsers. Its exports are
`STATUS` (frozen C error kinds plus `BAD_CALL: 100`), `AcousticsError`, and `load`.
`load(source)` accepts an ArrayBuffer, typed array, DataView, or WebAssembly.Module, without network access.
It returns exactly `version`, `exports` (raw), `functionNames`, `f64`, and `f32`.
Both precisions resolve numbers from `functionNames` and expose `call(name, args)` plus this table.
`call` takes a snake_case name and raw ABI slots, returning a copied number array.
Members return scalars, arrays as in the ABI table, or a frozen `Band` with `lower`, `centre`, `upper`.
SOS arrays hold flat rows of six coefficients; `sosFilter` returns samples then updated state.
Inputs are copied; views are recreated after module calls. Weighting and range codes follow the ABI.
Here `[]` means an array, `[3]` three elements; other arguments are numbers. The wrapper supplies counts.

| Member | Arguments in order |
|---|---|
| `dbFromPowerRatio` | `ratio` |
| `dbFromAmplitudeRatio` | `ratio` |
| `powerRatioFromDb` | `level` |
| `amplitudeRatioFromDb` | `level` |
| `dbSum` | `levels[]` |
| `dbMean` | `levels[]` |
| `dbDifference` | `total, background` |
| `speedOfSoundAir` | `temperature` |
| `airDensity` | `temperature, pressure` |
| `characteristicImpedanceAir` | `temperature, pressure` |
| `wavelength` | `speed, frequency` |
| `massLawNormal` | `surface_mass, frequency, impedance` |
| `massLawDiffuse` | `surface_mass, frequency, impedance, limit_angle` |
| `criticalFrequency` | `speed, thickness, young_modulus, density, poisson_ratio` |
| `exactCentreFrequency` | `fraction, index` |
| `bandEdges` | `fraction, index` |
| `bandIndex` | `fraction, frequency` |
| `aWeighting` | `frequency` |
| `cWeighting` | `frequency` |
| `frequencyWeighting` | `weighting, frequency` |
| `equivalentLevel` | `reference, pressures[]` |
| `exposureLevel` | `sample_rate, reference, pressures[]` |
| `exposureLevelFromLeq` | `leq, duration` |
| `exceedanceLevel` | `percent, levels[]` |
| `absorptionArea` | `areas[], coefficients[]` |
| `meanAbsorptionCoefficient` | `areas[], coefficients[]` |
| `sabineReverberationTime` | `volume, absorption_area, speed, attenuation` |
| `eyringReverberationTime` | `volume, surface_area, mean_coefficient, speed, attenuation` |
| `millingtonReverberationTime` | `volume, speed, attenuation, areas[], coefficients[]` |
| `schroederDecay` | `impulse[]` |
| `decayTime` | `sample_rate, range, impulse[]` |
| `decayTimeBetween` | `sample_rate, start_db, end_db, impulse[]` |
| `clarity` | `sample_rate, early_time, impulse[]` |
| `definition` | `sample_rate, early_time, impulse[]` |
| `centreTime` | `sample_rate, impulse[]` |
| `molarMassHumidAir` | `vapour_fraction` |
| `heatCapacityRatioHumidAir` | `vapour_fraction` |
| `speedOfSoundHumidAir` | `temperature, vapour_fraction` |
| `humidAirDensity` | `temperature, pressure, vapour_fraction` |
| `bandFilter` | `fraction, index, order, sample_rate` |
| `exponentialMeanSquares` | `sample_rate, time_constant, pressures[]` |
| `maxTimeWeightedLevel` | `sample_rate, time_constant, reference, pressures[]` |
| `peakLevel` | `reference, pressures[]` |
| `dailyExposureLevel` | `reference_duration, levels[], durations[]` |
| `noiseDose` | `criterion_level, criterion_duration, exchange_rate, threshold, levels[], durations[]` |
| `allowedDuration` | `level, criterion_level, criterion_duration, exchange_rate` |
| `doseToTwa` | `dose, criterion_level, exchange_rate` |
| `sabineAbsorptionArea` | `volume, reverberation_time, speed, attenuation` |
| `eyringMeanCoefficient` | `volume, surface_area, reverberation_time, speed, attenuation` |
| `roomConstant` | `absorption_area, mean_coefficient` |
| `criticalDistance` | `directivity, room_constant` |
| `directReverberantLevel` | `power_level, directivity, distance, room_constant` |
| `schroederFrequency` | `reverberation_time, volume, speed` |
| `rectangularModeFrequency` | `speed, lengths[3], orders[3]` |
| `modeCount` | `volume, area, edge_length, frequency, speed` |
| `modalDensity` | `volume, area, edge_length, frequency, speed` |
| `meanFreePath` | `volume, area` |
| `fitzroyReverberationTime` | `volume, speed, areas[3], coefficients[3]` |
| `weightingFilter` | `weighting, sample_rate` |
| `sosResponseDb` | `frequency, sample_rate, sos[]` |
| `sosFilter` | `sos[], state[], input[]` |
| `weightedBandLevels` | `weighting, fraction, first_index, band_levels[]` |
| `weightedTotalLevel` | `weighting, fraction, first_index, band_levels[]` |
| `highestBandIndex` | `fraction, sample_rate` |
| `calibrationFactor` | `known_rms, samples[]` |
| `calibrationLevelU` | `calibration, calibration_u` |
| `bandBankDesign` | `fraction, first_index, order, sample_rate, bands` |
| `bandBankAccumulate` | `order, calibration, sos[], state[], energy[], samples[]` |
| `bandBankLevels` | `count, reference, energy[]` |
| `recordingBandLevels` | `fraction, first_index, order, sample_rate, calibration, reference, bands, samples[]` |
| `weightedEnergyAccumulate` | `calibration, energy, sos[], state[], samples[]` |
| `recordingTotalLevel` | `weighting, sample_rate, calibration, reference, samples[]` |
| `recordingLevelSeries` | `weighting, sample_rate, calibration, reference, time_constant, samples[]` |
| `channelWeights` | `layout` |
| `kWeightingDesign` | `sample_rate` |
| `segmentLength` | `sample_rate` |
| `segmentPowers` | `layout, sample_rate, state[], samples[]` |
| `loudnessFromPower` | `power` |
| `loudnessFromPowerU` | `power, power_u` |
| `windowedLoudness` | `window, segments[]` |
| `momentaryLoudnessSeries` | `segments[]` |
| `shortTermLoudnessSeries` | `segments[]` |
| `integratedLoudness` | `segments[]` |
| `programmeLoudness` | `layout, sample_rate, samples[]` |

`AcousticsError` extends `Error`: `status` is the full C code, `code` its kind name,
`input` the detail field, and `reason` the core explanation. Unknown names and malformed
wrapper calls throw `bad_call` with status 100; an unknown name makes no module call.

Build as above; run this checked example from the repository root with `node --input-type=module`.
In a browser, pass bytes supplied by the caller.

```js
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, STATUS, AcousticsError } from './wasm/js/acoustics.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm');
const m = await load(bytes);
console.log(m.f64.dbFromPowerRatio(10), m.f64.bandEdges(3, 0));
for (const f of [m.f64, m.f32]) {
  assert.equal(f.dbFromPowerRatio(10), f.call('db_from_power_ratio', [10])[0]);
  assert(Object.isFrozen(f.bandEdges(3, 0)));
  assert.throws(() => f.airDensity(300, -1), e => e instanceof AcousticsError &&
    e.status === 513 && e.code === 'invalid_input' && e.input === 'pressure' && !!e.reason);
  f.call('db_from_power_ratio', [10]);
  const before = m.exports.rm_acoustics_wasm_result_len();
  assert.throws(() => f.call('missing', []), e => e instanceof AcousticsError && e.status === STATUS.BAD_CALL);
  assert.equal(m.exports.rm_acoustics_wasm_result_len(), before);
  assert.deepEqual(f.sosFilter([], [], [1, 2]), [1, 2]);
}
const declaration = readFileSync('wasm/js/acoustics.d.ts', 'utf8');
const body = declaration.split('export interface Functions {')[1].split('\n}')[0];
assert.deepEqual([...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]).sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32), Object.keys(m.f64));
for (const source of [bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength),
  new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), await WebAssembly.compile(bytes)])
  assert.equal((await load(source)).version, m.version);
const saved = m.f64.schroederDecay([1, 0.5]);
m.exports.memory.grow(1);
assert.deepEqual(m.f64.schroederDecay([1, 0.5]), saved);
console.log('Node wrapper checks passed');
```

## Uncertain calls

Module exports `rm_acoustics_wasm_u_count`, `rm_acoustics_wasm_u_name(n)`, `rm_acoustics_wasm_call_u(n)` and `rm_acoustics_wasm_call_u_f32(n)` give the uncertain form of the real-valued functions that have one in the core. Put the slots with `rm_acoustics_wasm_args` as for a plain call: first the weighting code of `frequency_weighting` (the only non-real argument), then the values, then the standard deviations in the plain order. The result holds the value, the standard deviation, the 1-based position of the input named by a `near_limit` warning (0 for none), then the full gradient. The inputs are independent. Errors use the C codes: kind 16 for a bad standard deviation, 18 when the output is unavailable, with the input position added as for a plain error.

In JavaScript, pass `{ value, stdDev }` records where a number is expected. The wrapper looks for records only after it finds a nonnumeric argument, so the numeric path is the same as before. Plain calls do not change. A call with a record returns `{ value, stdDev, gradient, warnings, unavailable }`. The record values are independent; use the gradient for correlated inputs. A RiceMath `Uncertain` object is refused.

```js
const r = m.f64.airDensity({ value: 293.15, stdDev: 0.5 }, { value: 101325, stdDev: 100 });
```

## Tests and proof of equal bits

The gate step "WebAssembly: module builds; types check and fixture replay under Node" runs when `node` and the target `wasm32-unknown-unknown` exist; else it prints `SKIPPED:`.

- `wasm/tests/check-types.mjs`: the value exports of `acoustics.js` equal the module keys and the declarations of `acoustics.d.ts`; `Functions` equals the keys of `f64`; `package.json` is private and has no dependencies.
- `wasm/examples/fixture_results.rs` (native): one `R` line per fixture row (`tests/fixtures/values*.tsv`, `tests/data/*.tsv`; `band_filters.tsv` runs for f64 and f32), then `END <count>`. A row without an error must give `Ok`; a row with an error must give the error of its column.
- `wasm/tests/replay.mjs`: calls each `R` line through `call` and compares status, detail field and result bits (NaN by bits).

The native example passes the fixture's output capacity (and, for `sos_filter`,
state capacity) to `call_with_buffers`. The replay sets the same capacities through
`rm_acoustics_wasm_buffers(output, state)` before calling the wrapper. The override
applies to one call and then clears; ordinary calls keep their normal allocation sizes.
The extra final column of each `R` line lists these capacities, or is empty for defaults.
Capacity errors are required to match the fixture column, including `InvalidInput:sos`
for a band filter of order 3 with capacity 2. No capacity error is exempted.

The replay also rejects module imports, missing function numbers and an incorrect
`END` count, and compares three named wrapper members with `call`.

## Example

Run the complete example from the repository root:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm
```

It calls the decibel, air, band, weighting and room modules, then reports an
invalid pressure. Every result and error detail below comes from the module.
The gate compares this block with the example output byte for byte.

<!-- expected output of wasm/js/example.mjs -->
```text
Power ratio 10: 10 dB
Sound speed at 293.15 K: 343.23616559880764 m/s
Third-octave centre at index 0: 1000 Hz
A weighting at 1000 Hz: 0.00034446433275821947 dB
Absorption area: 12 m^2
Error: status=513 code=invalid_input input=pressure reason=must be finite and greater than 0
```
