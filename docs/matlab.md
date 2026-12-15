# MATLAB and Octave

The functions of ricemath-acoustics for MATLAB and GNU Octave. Each call goes to the C library through one MEX file. No MATLAB code does numeric work.

## Status

Not published. There is no File Exchange upload and no package on an Octave package list. Build the package from a checkout.

## Build with Octave

```sh
cargo build --release -p ricemath-acoustics-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_acoustics_mex.mex
```

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make an Octave package, call `build_pkg` with an output folder and the MEX file, then install the archive:

```matlab
addpath('matlab/pkg');
archive = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_acoustics_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-acoustics-0.1.1.tar.gz
pkg load ricemath-acoustics
```

`build_pkg` writes only into the output folder, never into the tree.

## Build with MATLAB

Build the C library as above, then compile the gateway with the `mex` command:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_acoustics_capi.a -output ricemath_acoustics_mex
```

The gate does not run this step (it needs a MATLAB licence). Running `checkcode` is an owner step (D54).

## API

Each function is in the package `ricemath.acoustics`. Each takes `double` or `single` arrays. An empty `single` selects the `f32` function. A scalar input expands to the size of the other inputs. A band function returns a struct with the fields `lower`, `centre` and `upper` (Hz). A function with a list input returns a column vector, or a matrix.

Two output forms:

- One output: an error throws an exception with the identifier `ricemath:acoustics:<kind>`, for example `ricemath:acoustics:invalid_input`, and the message of the C library.
- Two outputs `[result, err]`: `result` is empty on error and `err` is a struct with `status` (the C status), `code`, `kind_name`, `field`, `reason`, `set` and `message`; `err` is empty when the call is good.

`ricemath.acoustics.version()` returns the version text of the C library.

| Function | C export | MATLAB call | Result |
| --- | --- | --- | --- |
| `a_weighting` | `rm_acoustics_a_weighting` | `ricemath.acoustics.a_weighting(frequency)` | numeric array |
| `absorption_area` | `rm_acoustics_absorption_area` | `ricemath.acoustics.absorption_area(areas, coefficients)` | column vector |
| `air_density` | `rm_acoustics_air_density` | `ricemath.acoustics.air_density(temperature, pressure)` | numeric array |
| `allowed_duration` | `rm_acoustics_allowed_duration` | `ricemath.acoustics.allowed_duration(level, criterion_level, criterion_duration, exchange_rate)` | numeric array |
| `amplitude_ratio_from_db` | `rm_acoustics_amplitude_ratio_from_db` | `ricemath.acoustics.amplitude_ratio_from_db(level)` | numeric array |
| `band_edges` | `rm_acoustics_band_edges` | `ricemath.acoustics.band_edges(fraction, index)` | `lower`, `centre`, `upper` |
| `band_filter` | `rm_acoustics_band_filter` | `ricemath.acoustics.band_filter(fraction, index, order, sample_rate)` | column vector |
| `band_index` | `rm_acoustics_band_index` | `ricemath.acoustics.band_index(fraction, frequency)` | numeric array |
| `c_weighting` | `rm_acoustics_c_weighting` | `ricemath.acoustics.c_weighting(frequency)` | numeric array |
| `centre_time` | `rm_acoustics_centre_time` | `ricemath.acoustics.centre_time(impulse, sample_rate)` | column vector |
| `characteristic_impedance_air` | `rm_acoustics_characteristic_impedance_air` | `ricemath.acoustics.characteristic_impedance_air(temperature, pressure)` | numeric array |
| `clarity` | `rm_acoustics_clarity` | `ricemath.acoustics.clarity(impulse, sample_rate, early_time)` | column vector |
| `critical_distance` | `rm_acoustics_critical_distance` | `ricemath.acoustics.critical_distance(directivity, room_constant)` | numeric array |
| `critical_frequency` | `rm_acoustics_critical_frequency` | `ricemath.acoustics.critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)` | numeric array |
| `daily_exposure_level` | `rm_acoustics_daily_exposure_level` | `ricemath.acoustics.daily_exposure_level(levels, durations, reference_duration)` | column vector |
| `db_difference` | `rm_acoustics_db_difference` | `ricemath.acoustics.db_difference(total, background)` | numeric array |
| `db_from_amplitude_ratio` | `rm_acoustics_db_from_amplitude_ratio` | `ricemath.acoustics.db_from_amplitude_ratio(ratio)` | numeric array |
| `db_from_power_ratio` | `rm_acoustics_db_from_power_ratio` | `ricemath.acoustics.db_from_power_ratio(ratio)` | numeric array |
| `db_mean` | `rm_acoustics_db_mean` | `ricemath.acoustics.db_mean(levels)` | column vector |
| `db_sum` | `rm_acoustics_db_sum` | `ricemath.acoustics.db_sum(levels)` | column vector |
| `decay_time` | `rm_acoustics_decay_time` | `ricemath.acoustics.decay_time(impulse, sample_rate, range)` | column vector |
| `decay_time_between` | `rm_acoustics_decay_time_between` | `ricemath.acoustics.decay_time_between(impulse, sample_rate, start_db, end_db)` | column vector |
| `definition` | `rm_acoustics_definition` | `ricemath.acoustics.definition(impulse, sample_rate, early_time)` | column vector |
| `direct_reverberant_level` | `rm_acoustics_direct_reverberant_level` | `ricemath.acoustics.direct_reverberant_level(power_level, directivity, distance, room_constant)` | numeric array |
| `dose_to_twa` | `rm_acoustics_dose_to_twa` | `ricemath.acoustics.dose_to_twa(dose, criterion_level, exchange_rate)` | numeric array |
| `equivalent_level` | `rm_acoustics_equivalent_level` | `ricemath.acoustics.equivalent_level(pressures, reference)` | column vector |
| `exact_centre_frequency` | `rm_acoustics_exact_centre_frequency` | `ricemath.acoustics.exact_centre_frequency(fraction, index)` | numeric array |
| `exceedance_level` | `rm_acoustics_exceedance_level` | `ricemath.acoustics.exceedance_level(levels, percent)` | column vector |
| `exponential_mean_squares` | `rm_acoustics_exponential_mean_squares` | `ricemath.acoustics.exponential_mean_squares(pressures, sample_rate, time_constant)` | column vector |
| `exposure_level` | `rm_acoustics_exposure_level` | `ricemath.acoustics.exposure_level(pressures, sample_rate, reference)` | column vector |
| `exposure_level_from_leq` | `rm_acoustics_exposure_level_from_leq` | `ricemath.acoustics.exposure_level_from_leq(leq, duration)` | numeric array |
| `eyring_mean_coefficient` | `rm_acoustics_eyring_mean_coefficient` | `ricemath.acoustics.eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation)` | numeric array |
| `eyring_reverberation_time` | `rm_acoustics_eyring_reverberation_time` | `ricemath.acoustics.eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)` | numeric array |
| `fitzroy_reverberation_time` | `rm_acoustics_fitzroy_reverberation_time` | `ricemath.acoustics.fitzroy_reverberation_time(volume, areas, coefficients, speed)` | column vector |
| `frequency_weighting` | `rm_acoustics_frequency_weighting` | `ricemath.acoustics.frequency_weighting(weighting, frequency)` | numeric array |
| `heat_capacity_ratio_humid_air` | `rm_acoustics_heat_capacity_ratio_humid_air` | `ricemath.acoustics.heat_capacity_ratio_humid_air(vapour_fraction)` | numeric array |
| `humid_air_density` | `rm_acoustics_humid_air_density` | `ricemath.acoustics.humid_air_density(temperature, pressure, vapour_fraction)` | numeric array |
| `mass_law_diffuse` | `rm_acoustics_mass_law_diffuse` | `ricemath.acoustics.mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)` | numeric array |
| `mass_law_normal` | `rm_acoustics_mass_law_normal` | `ricemath.acoustics.mass_law_normal(surface_mass, frequency, impedance)` | numeric array |
| `max_time_weighted_level` | `rm_acoustics_max_time_weighted_level` | `ricemath.acoustics.max_time_weighted_level(pressures, sample_rate, time_constant, reference)` | column vector |
| `mean_absorption_coefficient` | `rm_acoustics_mean_absorption_coefficient` | `ricemath.acoustics.mean_absorption_coefficient(areas, coefficients)` | column vector |
| `mean_free_path` | `rm_acoustics_mean_free_path` | `ricemath.acoustics.mean_free_path(volume, area)` | numeric array |
| `millington_reverberation_time` | `rm_acoustics_millington_reverberation_time` | `ricemath.acoustics.millington_reverberation_time(volume, areas, coefficients, speed, attenuation)` | column vector |
| `modal_density` | `rm_acoustics_modal_density` | `ricemath.acoustics.modal_density(volume, area, edge_length, frequency, speed)` | numeric array |
| `mode_count` | `rm_acoustics_mode_count` | `ricemath.acoustics.mode_count(volume, area, edge_length, frequency, speed)` | numeric array |
| `molar_mass_humid_air` | `rm_acoustics_molar_mass_humid_air` | `ricemath.acoustics.molar_mass_humid_air(vapour_fraction)` | numeric array |
| `noise_dose` | `rm_acoustics_noise_dose` | `ricemath.acoustics.noise_dose(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold)` | column vector |
| `peak_level` | `rm_acoustics_peak_level` | `ricemath.acoustics.peak_level(pressures, reference)` | column vector |
| `power_ratio_from_db` | `rm_acoustics_power_ratio_from_db` | `ricemath.acoustics.power_ratio_from_db(level)` | numeric array |
| `rectangular_mode_frequency` | `rm_acoustics_rectangular_mode_frequency` | `ricemath.acoustics.rectangular_mode_frequency(lengths, orders, speed)` | column vector |
| `room_constant` | `rm_acoustics_room_constant` | `ricemath.acoustics.room_constant(absorption_area, mean_coefficient)` | numeric array |
| `sabine_absorption_area` | `rm_acoustics_sabine_absorption_area` | `ricemath.acoustics.sabine_absorption_area(volume, reverberation_time, speed, attenuation)` | numeric array |
| `sabine_reverberation_time` | `rm_acoustics_sabine_reverberation_time` | `ricemath.acoustics.sabine_reverberation_time(volume, absorption_area, speed, attenuation)` | numeric array |
| `schroeder_decay` | `rm_acoustics_schroeder_decay` | `ricemath.acoustics.schroeder_decay(impulse)` | column vector |
| `schroeder_frequency` | `rm_acoustics_schroeder_frequency` | `ricemath.acoustics.schroeder_frequency(reverberation_time, volume, speed)` | numeric array |
| `sos_filter` | `rm_acoustics_sos_filter` | `ricemath.acoustics.sos_filter(sos, state, input)` | column vector |
| `sos_response_db` | `rm_acoustics_sos_response_db` | `ricemath.acoustics.sos_response_db(sos, frequency, sample_rate)` | column vector |
| `speed_of_sound_air` | `rm_acoustics_speed_of_sound_air` | `ricemath.acoustics.speed_of_sound_air(temperature)` | numeric array |
| `speed_of_sound_humid_air` | `rm_acoustics_speed_of_sound_humid_air` | `ricemath.acoustics.speed_of_sound_humid_air(temperature, vapour_fraction)` | numeric array |
| `wavelength` | `rm_acoustics_wavelength` | `ricemath.acoustics.wavelength(speed, frequency)` | numeric array |
| `weighted_band_levels` | `rm_acoustics_weighted_band_levels` | `ricemath.acoustics.weighted_band_levels(weighting, fraction, first_index, band_levels)` | column vector |
| `weighted_total_level` | `rm_acoustics_weighted_total_level` | `ricemath.acoustics.weighted_total_level(weighting, fraction, first_index, band_levels)` | column vector |
| `weighting_filter` | `rm_acoustics_weighting_filter` | `ricemath.acoustics.weighting_filter(weighting, sample_rate)` | column vector |

## Bits

Each result has the same bits as the Rust function for the same inputs. The Octave replay test (`matlab/tests/test_replay.m`) compares every fixture row by bits, status code and detail fields.

## Lint and tests

- `miss_hit` runs `mh_style`, `mh_lint` and `mh_metric --ci` on `matlab/`.
- The gateway C file has a C lint step (gcc warnings, clang-tidy, cppcheck).
- `python3 -I tools/matlab/gen_mex.py --check` checks that the generated files match the C header.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` (the `%!test` blocks), including the fixture replay.
- A style exception is a comment `mh:ignore_style -- <reason>`; a metric exception is `pragma Justify` with a reason. The gate rejects one with no reason.

## Example

```matlab
% Example calls of the ricemath acoustics functions for Octave and MATLAB.
% Copyright (c) 2026 Kevin J. Rice

lambda = ricemath.acoustics.wavelength(343, 1000);
fprintf('wavelength %.12g\n', lambda);
total = ricemath.acoustics.db_sum([60, 60]);
fprintf('db_sum %.12g\n', total);
speed = ricemath.acoustics.speed_of_sound_air(293.15);
fprintf('speed_of_sound_air %.12g\n', speed);
weight = ricemath.acoustics.a_weighting(1000);
fprintf('a_weighting %.12g\n', weight);
rt = ricemath.acoustics.sabine_reverberation_time(200, 100, 343, 0);
fprintf('sabine_reverberation_time %.12g\n', rt);
[value, err] = ricemath.acoustics.db_from_power_ratio(-1);
fprintf('empty %d status %d %s\n', isempty(value), err.status, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
wavelength 0.343
db_sum 63.0102999566
speed_of_sound_air 343.236165599
a_weighting 0.000344464332758
sabine_reverberation_time 0.322227651498
empty 1 status 257 invalid input ratio: must be finite and at least 0
```
