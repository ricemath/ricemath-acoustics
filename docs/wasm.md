# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and 36 calls | Implemented |
| 2: remaining calls | Pending |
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
The historical packet count was 63; the current C export set has 47 stems after 12 appended exports.
Numbers 0 through 34 retain their original positions. Later-part functions return 100.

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
| 11 | `mass_law_normal` | Part 2 | unavailable |
| 12 | `mass_law_diffuse` | Part 2 | unavailable |
| 13 | `critical_frequency` | Part 2 | unavailable |
| 14 | `exact_centre_frequency` | `fraction, index` | scalar |
| 15 | `band_edges` | `fraction, index` | lower, centre, upper |
| 16 | `band_index` | `fraction, frequency` | scalar |
| 17 | `a_weighting` | Part 2 | unavailable |
| 18 | `c_weighting` | Part 2 | unavailable |
| 19 | `frequency_weighting` | Part 2 | unavailable |
| 20 | `equivalent_level` | `reference, samples…` | scalar |
| 21 | `exposure_level` | `sample_rate, reference, samples…` | scalar |
| 22 | `exposure_level_from_leq` | `leq, duration` | scalar |
| 23 | `exceedance_level` | `percent, samples…` | scalar |
| 24 | `absorption_area` | Part 2 | unavailable |
| 25 | `mean_absorption_coefficient` | Part 2 | unavailable |
| 26 | `sabine_reverberation_time` | Part 2 | unavailable |
| 27 | `eyring_reverberation_time` | Part 2 | unavailable |
| 28 | `millington_reverberation_time` | Part 2 | unavailable |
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
