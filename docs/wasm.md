# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and 36 calls | Implemented |
| 2: partition, room and weighting calls | Implemented |
| 3: JavaScript wrapper | Pending |
| 4: WASM gate and fixture replay | Pending |
| 5: browser example | Pending |

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-acoustics-wasm`.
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
