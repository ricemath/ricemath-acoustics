# C library

`capi/` is a thin C layer for 63 acoustics functions in f64 and f32.
It has no formula of its own: each result has the bits of the Rust result.
The library is not published. The core allocates nothing; `unsafe` is confined
to the C boundary. Input rules and formulas are in [the specifications](../spec/).

## Build and link

Build the host static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-acoustics-capi
```

Include `ricemath_acoustics.h` in a C99 program. On Linux, link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and provide its location when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_acoustics_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

`python3 -I tools/gen_capi.py` generates the header
[`capi/include/ricemath_acoustics.h`](../capi/include/ricemath_acoustics.h).
The gate checks that it matches the generator and exported symbols.

For a microcontroller, install the target first (`rustup target add
thumbv7em-none-eabihf`), then build:

```sh
cargo rustc --release -p ricemath-acoustics-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Link `target/thumbv7em-none-eabihf/release/libricemath_acoustics_capi.a`
with the firmware toolchain and linker script, without `-ldl -lpthread -lm`.
A firmware links only one Rust static library. The supplied panic handler
spins forever. Panics are caught only with `std`; the microcontroller build
cannot return a panic code from that handler.

## Names, types and units

Names are `rm_acoustics_<function>` for f64 (`double`), with `_f32` appended
for f32 (`float`). Float inputs, arrays and result storage use that precision.
Counts are `size_t`, band fractions are `uint32_t`, indices and codes are
`int32_t`. The return value is a status code; numerical results use output pointers.

`rm_acoustics_band` holds `double lower`, `centre`, `upper`, in that order,
in Hz. `rm_acoustics_band_f32` holds the same fields as `float`.

| Constant suffix (prefix `RM_ACOUSTICS_`) | Code | Meaning |
|---|---|---|
| `WEIGHTING_A` | 0 | A weighting |
| `WEIGHTING_C` | 1 | C weighting |
| `WEIGHTING_Z` | 2 | Z weighting |
| `DECAY_RANGE_EARLY_DECAY` | 0 | Fit from 0 to -10 dB |
| `DECAY_RANGE_T20` | 1 | Fit from -5 to -25 dB |
| `DECAY_RANGE_T30` | 2 | Fit from -5 to -35 dB |

Decay times extrapolate the fitted slope to a 60 dB drop.
The Rust method `DecayRange::levels_db` has no C function; its limits are above.
Unknown weighting or range codes give `invalid_input` at that parameter.

The tables list the 63 function stems, in C parameter order. Every row ends
with `out, detail`, except `schroeder_decay`, which has its output buffer and
length before `detail`. Array names below include their separate lengths.
`out` points to a scalar in the selected precision, except `band_edges`
(a band struct) and `band_index` (`int32_t`). `detail` is described below.
Units are SI; ratios and coefficients are dimensionless. Pressures and their
reference must share units; impulse amplitude units cancel.

| Function stem | Parameters before `out, detail` | Result (unit) |
|---|---|---|
| `db_from_power_ratio` | `ratio` | Level (dB) |
| `db_from_amplitude_ratio` | `ratio` | Level (dB) |
| `power_ratio_from_db` | `level` (dB) | Power ratio (1) |
| `amplitude_ratio_from_db` | `level` (dB) | Amplitude ratio (1) |
| `db_sum` | `levels, levels_len` (dB array) | Energy sum (dB) |
| `db_mean` | `levels, levels_len` (dB array) | Energy mean (dB) |
| `db_difference` | `total, background` (dB) | Source level (dB) |
| `speed_of_sound_air` | `temperature` (K) | Speed (m/s) |
| `air_density` | `temperature` (K), `pressure` (Pa) | Density (kg/m³) |
| `characteristic_impedance_air` | `temperature` (K), `pressure` (Pa) | Impedance (Pa s/m) |
| `wavelength` | `speed` (m/s), `frequency` (Hz) | Wavelength (m) |
| `mass_law_normal` | `surface_mass` (kg/m²), `frequency` (Hz), `impedance` (Pa s/m) | Loss (dB) |
| `mass_law_diffuse` | `surface_mass` (kg/m²), `frequency` (Hz), `impedance` (Pa s/m), `limit_angle` (rad) | Loss (dB) |
| `critical_frequency` | `speed` (m/s), `thickness` (m), `young_modulus` (Pa), `density` (kg/m³), `poisson_ratio` | Frequency (Hz) |
| `exact_centre_frequency` | `fraction, index` | Centre (Hz) |
| `band_edges` | `fraction, index` | Lower, centre, upper (Hz) |
| `band_index` | `fraction`, `frequency` (Hz) | Index (1) |
| `a_weighting` | `frequency` (Hz) | Correction (dB) |
| `c_weighting` | `frequency` (Hz) | Correction (dB) |
| `frequency_weighting` | `weighting`, `frequency` (Hz) | Correction (dB) |
| `equivalent_level` | `pressures, pressures_len`, `reference` | Leq (dB re reference) |
| `exposure_level` | `pressures, pressures_len`, `sample_rate` (Hz), `reference` | SEL (dB re reference² × 1 s) |
| `exposure_level_from_leq` | `leq` (dB), `duration` (s) | SEL (dB re reference² × 1 s) |
| `exceedance_level` | `levels, levels_len` (dB), `percent` (%) | Ln (dB) |
| `absorption_area` | `areas, areas_len` (m²), `coefficients, coefficients_len` | Area (m²) |
| `mean_absorption_coefficient` | `areas, areas_len` (m²), `coefficients, coefficients_len` | Mean coefficient (1) |
| `sabine_reverberation_time` | `volume` (m³), `absorption_area` (m²), `speed` (m/s), `attenuation` (m⁻¹) | Time (s) |
| `eyring_reverberation_time` | `volume` (m³), `surface_area` (m²), `mean_coefficient`, `speed` (m/s), `attenuation` (m⁻¹) | Time (s) |
| `millington_reverberation_time` | `volume` (m³), `areas, areas_len` (m²), `coefficients, coefficients_len`, `speed` (m/s), `attenuation` (m⁻¹) | Time (s) |
| `schroeder_decay` | `impulse, impulse_len, out, out_len, detail` (complete list) | Writes decay (dB) |
| `decay_time` | `impulse, impulse_len`, `sample_rate` (Hz), `range, scratch, scratch_len` | Time (s) |
| `decay_time_between` | `impulse, impulse_len`, `sample_rate` (Hz), `start_db, end_db, scratch, scratch_len` | Time (s) |
| `clarity` | `impulse, impulse_len`, `sample_rate` (Hz), `early_time` (s) | Clarity (dB) |
| `definition` | `impulse, impulse_len`, `sample_rate` (Hz), `early_time` (s) | Early energy fraction (1) |
| `centre_time` | `impulse, impulse_len`, `sample_rate` (Hz) | Centre time (s) |

## Arrays, buffers and outputs

Array pointers must be nonnull even for zero length. Nonnull pointers must
be aligned and valid for the stated number of initialized, contiguous elements.
Lengths count elements, not bytes. Required input arrays must be nonempty;
area and coefficient lengths must match. See the specs for numeric input rules.
Output pointers and mutable buffers must be writable and must not overlap
input arrays or each other. The caller retains ownership of every buffer.

Scalar outputs are written once on success and remain unchanged on error.
`exceedance_level` sorts valid levels largest first in place.
`schroeder_decay` requires `out_len >= impulse_len`, writes only `impulse_len`
elements, and leaves any extra elements unchanged. A trailing zero-energy
tail can produce negative infinity in the curve.
Decay-time functions require `scratch_len >= impulse_len`; scratch may change
even on error. Check the returned code before using a result.

## Stateless codes and error details

Success is 0. Otherwise the code is `kind + 256 * (position + 1)`.
`position` is the zero-based place in the C parameter list: lengths and outputs
count. If no parameter applies, the code is the kind alone. Required null
pointer checks precede conversions and core checks; the first null pointer
in C parameter order wins. Numeric validation follows the core's input rules.

| Constant (prefix `RM_ACOUSTICS_`) | Kind | Name |
|---|---|---|
| `OK` | 0 | `ok` |
| `INVALID_INPUT` | 1 | `invalid_input` |
| `NO_VALUE` | 2 | `no_value` |
| `NULL_POINTER` | 3 | `null_pointer` |
| `PANIC` | 4 | `panic` |
| `UNKNOWN_ERROR` | 5 | `unknown_error` |

`invalid_input` represents the core's named invalid argument; `no_value`
means no result exists for the supplied inputs. `unknown_error` reserves a
code for an error variant this boundary does not recognize.

Core error names map unchanged to C parameters. The identity map below groups
the names; each entry maps to the identically spelled parameter in the table.
Length and output pointers also have C positions for boundary errors.

| Core names | C parameters |
|---|---|
| `ratio, level, levels, total, background` | Same names |
| `temperature, pressure, speed, frequency` | Same names |
| `surface_mass, impedance, limit_angle, thickness, young_modulus, density, poisson_ratio` | Same names |
| `fraction, index, weighting` | Same names |
| `pressures, reference, sample_rate, leq, duration, percent` | Same names |
| `areas, coefficients, volume, absorption_area, surface_area, mean_coefficient, attenuation` | Same names |
| `impulse, out, range, scratch, start_db, end_db, early_time` | Same names |

For example, `rm_acoustics_air_density(300, -1, &out, &d)` returns
`1 + 256 * (1 + 1) = 513`: `invalid_input`, position 1 (`pressure`).
`out` stays unchanged; `d.code` is 513 and `d.field` is `pressure`.
The reason and the core name come back only in the caller's detail struct.

Every fallible function has an optional final `rm_acoustics_error_detail *detail`.
Null is allowed and never causes a null pointer error. A nonnull detail is
written once for every outcome, after panic handling; it is never read.
On success the whole struct is zero. Use one struct for each call in progress;
it must be aligned, writable, and must not overlap another argument.
The same struct layout serves f64 and f32: size 208 bytes, with these offsets:

| Field | C type | Offset (bytes) |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`set` is a bit mask of valid numeric fields:

| Bit constant (prefix `RM_ACOUSTICS_DETAIL_`) | Value | Valid field |
|---|---|---|
| `EXPECTED` | 1 | `expected` |
| `FOUND` | 2 | `found` |
| `INDEX` | 4 | `index` |
| `EXPECTED_VALUE` | 8 | `expected_value` |
| `FOUND_VALUE` | 16 | `found_value` |

`set` is always 0 in this version because no core error holds a number;
unset numeric fields are zero. `field` preserves the core name, while the
code identifies the C parameter. For a null pointer, `field` is its C name.
`reason` holds the core text, or fixed text for a null pointer, unknown code,
or panic. Unknown weighting/range codes say `the code is not 0, 1 or 2`;
null pointers say `the pointer is null`; panics say `the library had an internal error`.
Both text arrays are bounded, nul-terminated UTF-8, truncated at a character
boundary when necessary. Errors without a core name have an empty `field`.

`rm_acoustics_error_kind(code)` extracts the low eight bits.
`rm_acoustics_error_kind_name(code)` returns the static nul-terminated name
of that kind (`unknown` for an unrecognized kind).
`rm_acoustics_version()` returns the static nul-terminated core version.
These three functions take no detail pointer. Do not free or modify their text.

There is no `last_error` function and no stored error: async code and virtual
threads can change the OS thread between two calls. Keep the returned code
and caller-owned detail together. Calls are thread safe with separate outputs,
mutable buffers and details; concurrent calls must not share mutable storage.
With `std`, caught panics return kind 4 without unwinding across the C boundary.
Invalid nonnull pointers, invalid lengths and overlapping storage violate the
caller contract; the library cannot validate that memory.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) is a C99 program using
only the C standard library and this header. Build it with either Linux link
command above, replacing `prog.c` with `capi/examples/example.c`.
The gate compiles both variants and compares their output to this block.

<!-- expected output of capi/examples/example.c -->
```text
db_sum: 93.0102999566398
speed_of_sound_air: 343.236165598808
band_edges: 891.250938133746 1000 1122.01845430196
sabine_reverberation_time: 0.805569128744273
exceedance_level: 40; sorted: 80 40 20
db_sum_f32: 93.0103
air_density: code=513 kind=1 invalid_input position=1 field=pressure
```

## Additional exports

The following stems have both precisions and optional final `detail`.
Band-filter `sos_len` counts rows of six scalars; `out` is a `size_t` section count.
Other outputs use the selected float precision. Units and errors follow the core specifications.

| Stem | Parameters before detail |
|---|---|
| `molar_mass_humid_air` | `vapour_fraction: val, out: out` |
| `heat_capacity_ratio_humid_air` | `vapour_fraction: val, out: out` |
| `speed_of_sound_humid_air` | `temperature: val, vapour_fraction: val, out: out` |
| `humid_air_density` | `temperature: val, pressure: val, vapour_fraction: val, out: out` |
| `band_filter` | `fraction: uint, index: int, order: uint, sample_rate: val, sos: buf, sos_len: len, out: out_len` |
| `exponential_mean_squares` | `pressures: arr, pressures_len: len, sample_rate: val, time_constant: val, out: buf, out_len: len` |
| `max_time_weighted_level` | `pressures: arr, pressures_len: len, sample_rate: val, time_constant: val, reference: val, out: out` |
| `peak_level` | `pressures: arr, pressures_len: len, reference: val, out: out` |
| `daily_exposure_level` | `levels: arr, levels_len: len, durations: arr, durations_len: len, reference_duration: val, out: out` |
| `noise_dose` | `levels: arr, levels_len: len, durations: arr, durations_len: len, criterion_level: val, criterion_duration: val, exchange_rate: val, threshold: val, out: out` |
| `allowed_duration` | `level: val, criterion_level: val, criterion_duration: val, exchange_rate: val, out: out` |
| `dose_to_twa` | `dose: val, criterion_level: val, exchange_rate: val, out: out` |
| `sabine_absorption_area` | `volume: val, reverberation_time: val, speed: val, attenuation: val, out: out` |
| `eyring_mean_coefficient` | `volume: val, surface_area: val, reverberation_time: val, speed: val, attenuation: val, out: out` |
| `room_constant` | `absorption_area: val, mean_coefficient: val, out: out` |
| `critical_distance` | `directivity: val, room_constant: val, out: out` |
| `direct_reverberant_level` | `power_level: val, directivity: val, distance: val, room_constant: val, out: out` |
| `schroeder_frequency` | `reverberation_time: val, volume: val, speed: val, out: out` |
| `rectangular_mode_frequency` | `lengths: arr, lengths_len: len, orders: uint_arr, orders_len: len, speed: val, out: out` |
| `mode_count` | `volume: val, area: val, edge_length: val, frequency: val, speed: val, out: out` |
| `modal_density` | `volume: val, area: val, edge_length: val, frequency: val, speed: val, out: out` |
| `mean_free_path` | `volume: val, area: val, out: out` |
| `fitzroy_reverberation_time` | `volume: val, areas: arr, coefficients: arr, speed: val, out: out` |
| `weighting_filter` | `weighting: code, sample_rate: val, sos: buf, sos_len: len, out: out_len` |
| `sos_response_db` | `sos: arr, sos_len: len, frequency: val, sample_rate: val, out: out` |
| `sos_filter` | `sos: arr, sos_len: len, state: buf, state_len: len, input: arr, input_len: len, out: buf, out_len: len` |
| `weighted_band_levels` | `weighting: code, fraction: uint, first_index: int, band_levels: arr, band_levels_len: len, out: buf, out_len: len` |
| `weighted_total_level` | `weighting: code, fraction: uint, first_index: int, band_levels: arr, band_levels_len: len, out: out` |

SOS lengths count rows; state rows hold two scalars. Fixed arrays for room modes and Fitzroy hold three elements.
