# Excel XLL

## Which route

Use the Office.js add-in where it is available: Excel on the web, Mac and Windows.
Use this XLL for Windows desktop without a web server; native calls can be faster
on large sheets. Both routes use the same names, `ACOUSTICS.<ID>`: load only one
route in a session to avoid name collisions. The Office.js guide is not yet present
in this checkout. The [C API guide](c-api.md) describes the underlying functions,
domains and numerical methods.

## Functions

The table lists the 63 plain UDFs, their arguments in call order and their C
functions. All numbers use double precision. Ratios and coefficients have no unit.
Use your locale's argument separator (the example uses semicolons).
A range is a rectangular numeric range, flattened in row order; ranges are copied,
so sorting and scratch work do not change worksheet cells. Text, empty and error
cells in numeric ranges return `#NUM!`.

A numeric capacity range supplies storage size and initial contents; it is an
argument, not a destination on the sheet. `out` and `scratch` must have at least
as many values as the corresponding signal. Array results spill as a single row:
`BAND_EDGES` returns lower, centre, upper in Hz; `SCHROEDER_DECAY` returns dB;
`EXPONENTIAL_MEAN_SQUARES` returns Pa²; `WEIGHTED_BAND_LEVELS` returns dB.
`DECAY_TIME` and `DECAY_TIME_BETWEEN` return seconds, not scratch contents.
`BAND_FILTER` and `WEIGHTING_FILTER` return packed SOS coefficients, six per
section (`b0, b1, b2, a0, a1, a2`); supply capacity divisible by six.
`SOS_FILTER` takes two state values per section and returns the filtered samples
followed by the updated state. Its output capacity covers the input samples.
The SOS and state ranges may be rectangular; their flattened lengths determine
the section count. Impulse responses begin at the direct sound.
Durations in dose and daily-exposure calls may use any consistent time unit;
`ALLOWED_DURATION` returns that same unit. `MODAL_DENSITY` returns modes/Hz,
`MODE_COUNT` a dimensionless count, and `MEAN_FREE_PATH` metres.

Integer arguments must be whole numbers within the C parameter's range;
integers above 2^53 are rejected with `#NUM!`. Fractions and orders use unsigned
32-bit values; band indices use signed 32-bit values. Mode orders are nonnegative.

| Enum argument | Number | Meaning |
|---|---|---|
| weighting | 0 | A |
| weighting | 1 | C |
| weighting | 2 | Z |
| range | 0 | EDT: fit 0 to -10 dB |
| range | 1 | T20: fit -5 to -25 dB |
| range | 2 | T30: fit -5 to -35 dB |

Decay times extrapolate the fitted slope to a 60 dB drop. Other enum numbers are invalid.

| Excel name | Arguments (units) | C function |
|---|---|---|
| `ACOUSTICS.VERSION` | no arguments; returns version text | `rm_acoustics_version` |
| `ACOUSTICS.DB_FROM_POWER_RATIO` | ratio (dimensionless) | `rm_acoustics_db_from_power_ratio` |
| `ACOUSTICS.DB_FROM_AMPLITUDE_RATIO` | ratio (dimensionless) | `rm_acoustics_db_from_amplitude_ratio` |
| `ACOUSTICS.POWER_RATIO_FROM_DB` | level (dB) | `rm_acoustics_power_ratio_from_db` |
| `ACOUSTICS.AMPLITUDE_RATIO_FROM_DB` | level (dB) | `rm_acoustics_amplitude_ratio_from_db` |
| `ACOUSTICS.DB_SUM` | levels (range, dB) | `rm_acoustics_db_sum` |
| `ACOUSTICS.DB_MEAN` | levels (range, dB) | `rm_acoustics_db_mean` |
| `ACOUSTICS.DB_DIFFERENCE` | total (dB), background (dB) | `rm_acoustics_db_difference` |
| `ACOUSTICS.SPEED_OF_SOUND_AIR` | temperature (K) | `rm_acoustics_speed_of_sound_air` |
| `ACOUSTICS.AIR_DENSITY` | temperature (K), pressure (Pa) | `rm_acoustics_air_density` |
| `ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR` | temperature (K), pressure (Pa) | `rm_acoustics_characteristic_impedance_air` |
| `ACOUSTICS.WAVELENGTH` | speed (m/s), frequency (Hz) | `rm_acoustics_wavelength` |
| `ACOUSTICS.MASS_LAW_NORMAL` | surface_mass (kg/m²), frequency (Hz), impedance (rayl) | `rm_acoustics_mass_law_normal` |
| `ACOUSTICS.MASS_LAW_DIFFUSE` | surface_mass (kg/m²), frequency (Hz), impedance (rayl), limit_angle (rad) | `rm_acoustics_mass_law_diffuse` |
| `ACOUSTICS.CRITICAL_FREQUENCY` | speed (m/s), thickness (m), young_modulus (Pa), density (kg/m³), poisson_ratio (dimensionless) | `rm_acoustics_critical_frequency` |
| `ACOUSTICS.EXACT_CENTRE_FREQUENCY` | fraction (positive integer b), index (integer) | `rm_acoustics_exact_centre_frequency` |
| `ACOUSTICS.BAND_EDGES` | fraction (positive integer b), index (integer) | `rm_acoustics_band_edges` |
| `ACOUSTICS.BAND_INDEX` | fraction (positive integer b), frequency (Hz) | `rm_acoustics_band_index` |
| `ACOUSTICS.A_WEIGHTING` | frequency (Hz) | `rm_acoustics_a_weighting` |
| `ACOUSTICS.C_WEIGHTING` | frequency (Hz) | `rm_acoustics_c_weighting` |
| `ACOUSTICS.FREQUENCY_WEIGHTING` | weighting (enum), frequency (Hz) | `rm_acoustics_frequency_weighting` |
| `ACOUSTICS.EQUIVALENT_LEVEL` | pressures (range, Pa), reference (Pa) | `rm_acoustics_equivalent_level` |
| `ACOUSTICS.EXPOSURE_LEVEL` | pressures (range, Pa), sample_rate (Hz), reference (Pa) | `rm_acoustics_exposure_level` |
| `ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ` | leq (dB), duration (s) | `rm_acoustics_exposure_level_from_leq` |
| `ACOUSTICS.EXCEEDANCE_LEVEL` | levels (range, dB), percent (%) | `rm_acoustics_exceedance_level` |
| `ACOUSTICS.ABSORPTION_AREA` | areas (range, m²), coefficients (range, dimensionless) | `rm_acoustics_absorption_area` |
| `ACOUSTICS.MEAN_ABSORPTION_COEFFICIENT` | areas (range, m²), coefficients (range, dimensionless) | `rm_acoustics_mean_absorption_coefficient` |
| `ACOUSTICS.SABINE_REVERBERATION_TIME` | volume (m³), absorption_area (m²), speed (m/s), attenuation (m⁻¹) | `rm_acoustics_sabine_reverberation_time` |
| `ACOUSTICS.EYRING_REVERBERATION_TIME` | volume (m³), surface_area (m²), mean_coefficient (dimensionless), speed (m/s), attenuation (m⁻¹) | `rm_acoustics_eyring_reverberation_time` |
| `ACOUSTICS.MILLINGTON_REVERBERATION_TIME` | volume (m³), areas (range, m²), coefficients (range, dimensionless), speed (m/s), attenuation (m⁻¹) | `rm_acoustics_millington_reverberation_time` |
| `ACOUSTICS.SCHROEDER_DECAY` | impulse (range, relative amplitude), out (numeric capacity range) | `rm_acoustics_schroeder_decay` |
| `ACOUSTICS.DECAY_TIME` | impulse (range, relative amplitude), sample_rate (Hz), range (decay enum), scratch (numeric scratch range) | `rm_acoustics_decay_time` |
| `ACOUSTICS.DECAY_TIME_BETWEEN` | impulse (range, relative amplitude), sample_rate (Hz), start_db (dB), end_db (dB), scratch (numeric scratch range) | `rm_acoustics_decay_time_between` |
| `ACOUSTICS.CLARITY` | impulse (range, relative amplitude), sample_rate (Hz), early_time (s) | `rm_acoustics_clarity` |
| `ACOUSTICS.DEFINITION` | impulse (range, relative amplitude), sample_rate (Hz), early_time (s) | `rm_acoustics_definition` |
| `ACOUSTICS.CENTRE_TIME` | impulse (range, relative amplitude), sample_rate (Hz) | `rm_acoustics_centre_time` |
| `ACOUSTICS.MOLAR_MASS_HUMID_AIR` | vapour_fraction (mole fraction) | `rm_acoustics_molar_mass_humid_air` |
| `ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR` | vapour_fraction (mole fraction) | `rm_acoustics_heat_capacity_ratio_humid_air` |
| `ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR` | temperature (K), vapour_fraction (mole fraction) | `rm_acoustics_speed_of_sound_humid_air` |
| `ACOUSTICS.HUMID_AIR_DENSITY` | temperature (K), pressure (Pa), vapour_fraction (mole fraction) | `rm_acoustics_humid_air_density` |
| `ACOUSTICS.BAND_FILTER` | fraction (positive integer b), index (integer), order (integer), sample_rate (Hz), sos (numeric SOS range) | `rm_acoustics_band_filter` |
| `ACOUSTICS.EXPONENTIAL_MEAN_SQUARES` | pressures (range, Pa), sample_rate (Hz), time_constant (s), out (numeric capacity range) | `rm_acoustics_exponential_mean_squares` |
| `ACOUSTICS.MAX_TIME_WEIGHTED_LEVEL` | pressures (range, Pa), sample_rate (Hz), time_constant (s), reference (Pa) | `rm_acoustics_max_time_weighted_level` |
| `ACOUSTICS.PEAK_LEVEL` | pressures (range, Pa), reference (Pa) | `rm_acoustics_peak_level` |
| `ACOUSTICS.DAILY_EXPOSURE_LEVEL` | levels (range, dB), durations (range, s), reference_duration (s) | `rm_acoustics_daily_exposure_level` |
| `ACOUSTICS.NOISE_DOSE` | levels (range, dB), durations (range, s), criterion_level (dB), criterion_duration (s), exchange_rate (dB), threshold (dB) | `rm_acoustics_noise_dose` |
| `ACOUSTICS.ALLOWED_DURATION` | level (dB), criterion_level (dB), criterion_duration (s), exchange_rate (dB) | `rm_acoustics_allowed_duration` |
| `ACOUSTICS.DOSE_TO_TWA` | dose (%), criterion_level (dB), exchange_rate (dB) | `rm_acoustics_dose_to_twa` |
| `ACOUSTICS.SABINE_ABSORPTION_AREA` | volume (m³), reverberation_time (s), speed (m/s), attenuation (m⁻¹) | `rm_acoustics_sabine_absorption_area` |
| `ACOUSTICS.EYRING_MEAN_COEFFICIENT` | volume (m³), surface_area (m²), reverberation_time (s), speed (m/s), attenuation (m⁻¹) | `rm_acoustics_eyring_mean_coefficient` |
| `ACOUSTICS.ROOM_CONSTANT` | absorption_area (m²), mean_coefficient (dimensionless) | `rm_acoustics_room_constant` |
| `ACOUSTICS.CRITICAL_DISTANCE` | directivity (dimensionless), room_constant (m²) | `rm_acoustics_critical_distance` |
| `ACOUSTICS.DIRECT_REVERBERANT_LEVEL` | power_level (dB), directivity (dimensionless), distance (m), room_constant (m²) | `rm_acoustics_direct_reverberant_level` |
| `ACOUSTICS.SCHROEDER_FREQUENCY` | reverberation_time (s), volume (m³), speed (m/s) | `rm_acoustics_schroeder_frequency` |
| `ACOUSTICS.RECTANGULAR_MODE_FREQUENCY` | lengths (three values, m), orders (three integers), speed (m/s) | `rm_acoustics_rectangular_mode_frequency` |
| `ACOUSTICS.MODE_COUNT` | volume (m³), area (m²), edge_length (m), frequency (Hz), speed (m/s) | `rm_acoustics_mode_count` |
| `ACOUSTICS.MODAL_DENSITY` | volume (m³), area (m²), edge_length (m), frequency (Hz), speed (m/s) | `rm_acoustics_modal_density` |
| `ACOUSTICS.MEAN_FREE_PATH` | volume (m³), area (m²) | `rm_acoustics_mean_free_path` |
| `ACOUSTICS.FITZROY_REVERBERATION_TIME` | volume (m³), areas (range, m²), coefficients (range, dimensionless), speed (m/s) | `rm_acoustics_fitzroy_reverberation_time` |
| `ACOUSTICS.WEIGHTING_FILTER` | weighting (enum), sample_rate (Hz), sos (numeric SOS range) | `rm_acoustics_weighting_filter` |
| `ACOUSTICS.SOS_RESPONSE_DB` | sos (numeric SOS range), frequency (Hz), sample_rate (Hz) | `rm_acoustics_sos_response_db` |
| `ACOUSTICS.SOS_FILTER` | sos (numeric SOS range), state (two values per section), input (pressure range), out (numeric capacity range) | `rm_acoustics_sos_filter` |
| `ACOUSTICS.WEIGHTED_BAND_LEVELS` | weighting (enum), fraction (positive integer b), first_index (integer), band_levels (range, dB), out (numeric capacity range) | `rm_acoustics_weighted_band_levels` |
| `ACOUSTICS.WEIGHTED_TOTAL_LEVEL` | weighting (enum), fraction (positive integer b), first_index (integer), band_levels (range, dB) | `rm_acoustics_weighted_total_level` |
| `ACOUSTICS.BAND_BANK_DESIGN` | fraction (positive integer b), first_index (integer), order (1 to 4), sample_rate (Hz) | `rm_acoustics_band_bank_design` |
| `ACOUSTICS.BAND_BANK_ACCUMULATE` | order, sos (SOS range), state (two values per section), samples (range, Pa), calibration (factor), energy (range, one for each band) | `rm_acoustics_band_bank_accumulate` |
| `ACOUSTICS.BAND_BANK_LEVELS` | energy (range), count (bands), reference (Pa) | `rm_acoustics_band_bank_levels` |
| `ACOUSTICS.CALIBRATION_FACTOR` | samples (range, Pa), known_rms (Pa) | `rm_acoustics_calibration_factor` |
| `ACOUSTICS.CALIBRATION_LEVEL_U` | calibration (factor), calibration_u (factor) | `rm_acoustics_calibration_level_u` |
| `ACOUSTICS.CHANNEL_WEIGHTS` | layout (0 mono, 1 stereo, 2 5.1) | `rm_acoustics_channel_weights` |
| `ACOUSTICS.HIGHEST_BAND_INDEX` | fraction (positive integer b), sample_rate (Hz) | `rm_acoustics_highest_band_index` |
| `ACOUSTICS.INTEGRATED_LOUDNESS` | segments (range, segment powers) | `rm_acoustics_integrated_loudness` |
| `ACOUSTICS.K_WEIGHTING_DESIGN` | sample_rate (Hz) | `rm_acoustics_k_weighting_design` |
| `ACOUSTICS.LOUDNESS_FROM_POWER` | power (mean square) | `rm_acoustics_loudness_from_power` |
| `ACOUSTICS.LOUDNESS_FROM_POWER_U` | power, power_std_dev | `rm_acoustics_loudness_from_power_u` |
| `ACOUSTICS.MOMENTARY_LOUDNESS_SERIES` | segments (range, segment powers) | `rm_acoustics_momentary_loudness_series` |
| `ACOUSTICS.PROGRAMME_LOUDNESS` | layout (enum), samples (range, planar), frames, sample_rate (Hz) | `rm_acoustics_programme_loudness` |
| `ACOUSTICS.RECORDING_BAND_LEVELS` | fraction, first_index, order, samples (range, Pa), sample_rate (Hz), calibration, reference (Pa) | `rm_acoustics_recording_band_levels` |
| `ACOUSTICS.RECORDING_LEVEL_SERIES` | weighting (enum), samples (range, Pa), sample_rate (Hz), calibration, reference (Pa), time_constant (s) | `rm_acoustics_recording_level_series` |
| `ACOUSTICS.RECORDING_TOTAL_LEVEL` | weighting (enum), samples (range, Pa), sample_rate (Hz), calibration, reference (Pa) | `rm_acoustics_recording_total_level` |
| `ACOUSTICS.SEGMENT_LENGTH` | sample_rate (Hz) | `rm_acoustics_segment_length` |
| `ACOUSTICS.SEGMENT_POWERS` | samples (range, planar), frames, channel_count, weights (range), sample_rate (Hz), state (four values for each channel) | `rm_acoustics_segment_powers` |
| `ACOUSTICS.SHORT_TERM_LOUDNESS_SERIES` | segments (range, segment powers) | `rm_acoustics_short_term_loudness_series` |
| `ACOUSTICS.WEIGHTED_ENERGY_ACCUMULATE` | sos (SOS range), state (two values per section), samples (range, Pa), calibration (factor), energy | `rm_acoustics_weighted_energy_accumulate` |
| `ACOUSTICS.WINDOWED_LOUDNESS` | segments (range, segment powers), window (segments) | `rm_acoustics_windowed_loudness` |

### Recording and loudness functions

Each function in this group makes its own work memory (filter rows, filter state, output). The caller gives no buffer. A filter starts at rest in `RECORDING_TOTAL_LEVEL`, `RECORDING_LEVEL_SERIES` and `RECORDING_BAND_LEVELS`. A function with filter state (`BAND_BANK_ACCUMULATE`, `WEIGHTED_ENERGY_ACCUMULATE`, `SEGMENT_POWERS`) takes the state as an input and returns the result, then the new state values, in one row. An invalid input gives `#NUM!`. `CALIBRATION_LEVEL_U` gives only the std_dev of the level, because the C library has no plain calibration level. No function of the C header is left out.

## Uncertain forms

Existing formulas do not change. The same name cannot return a value and a standard
deviation, because a cell holds one number. A function that has an uncertain form therefore has a
second function with `_U` at the end. It takes the inputs in the order of the plain function,
then one standard deviation for each real input in the same order. An empty standard
deviation cell counts as 0, which is an exact input. The weighting code of
`FREQUENCY_WEIGHTING_U` is a whole number and has no standard deviation.

The result is one row of three cells: value, std_dev and note. The value has the bits of the plain
result. The note cell is empty, or holds `near_limit: <input>` when the input plus or minus two
standard deviations leaves its range. An output that is unavailable shows `#N/A` in the first two
cells and the reason in the note cell. A refused call shows `#NUM!`, as the plain call does.

Plain and uncertain call side by side (select three cells for the second one):

```text
=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)
=ACOUSTICS.SPEED_OF_SOUND_AIR_U(293.15;0.5)
```

| Function | Arguments in call order | C function |
| --- | --- | --- |
| `ACOUSTICS.SPEED_OF_SOUND_AIR_U` | temperature, then temperature std_dev | `rm_acoustics_speed_of_sound_air_u` |
| `ACOUSTICS.AIR_DENSITY_U` | temperature, pressure, then temperature std_dev, pressure std_dev | `rm_acoustics_air_density_u` |
| `ACOUSTICS.CHARACTERISTIC_IMPEDANCE_AIR_U` | temperature, pressure, then temperature std_dev, pressure std_dev | `rm_acoustics_characteristic_impedance_air_u` |
| `ACOUSTICS.WAVELENGTH_U` | speed, frequency, then speed std_dev, frequency std_dev | `rm_acoustics_wavelength_u` |
| `ACOUSTICS.MOLAR_MASS_HUMID_AIR_U` | vapour_fraction, then vapour_fraction std_dev | `rm_acoustics_molar_mass_humid_air_u` |
| `ACOUSTICS.HEAT_CAPACITY_RATIO_HUMID_AIR_U` | vapour_fraction, then vapour_fraction std_dev | `rm_acoustics_heat_capacity_ratio_humid_air_u` |
| `ACOUSTICS.SPEED_OF_SOUND_HUMID_AIR_U` | temperature, vapour_fraction, then temperature std_dev, vapour_fraction std_dev | `rm_acoustics_speed_of_sound_humid_air_u` |
| `ACOUSTICS.HUMID_AIR_DENSITY_U` | temperature, pressure, vapour_fraction, then temperature std_dev, pressure std_dev, vapour_fraction std_dev | `rm_acoustics_humid_air_density_u` |
| `ACOUSTICS.DB_FROM_POWER_RATIO_U` | ratio, then ratio std_dev | `rm_acoustics_db_from_power_ratio_u` |
| `ACOUSTICS.DB_FROM_AMPLITUDE_RATIO_U` | ratio, then ratio std_dev | `rm_acoustics_db_from_amplitude_ratio_u` |
| `ACOUSTICS.POWER_RATIO_FROM_DB_U` | level, then level std_dev | `rm_acoustics_power_ratio_from_db_u` |
| `ACOUSTICS.AMPLITUDE_RATIO_FROM_DB_U` | level, then level std_dev | `rm_acoustics_amplitude_ratio_from_db_u` |
| `ACOUSTICS.DB_DIFFERENCE_U` | total, background, then total std_dev, background std_dev | `rm_acoustics_db_difference_u` |
| `ACOUSTICS.EXPOSURE_LEVEL_FROM_LEQ_U` | leq, duration, then leq std_dev, duration std_dev | `rm_acoustics_exposure_level_from_leq_u` |
| `ACOUSTICS.ALLOWED_DURATION_U` | level, criterion_level, criterion_duration, exchange_rate, then level std_dev, criterion_level std_dev, criterion_duration std_dev, exchange_rate std_dev | `rm_acoustics_allowed_duration_u` |
| `ACOUSTICS.DOSE_TO_TWA_U` | dose, criterion_level, exchange_rate, then dose std_dev, criterion_level std_dev, exchange_rate std_dev | `rm_acoustics_dose_to_twa_u` |
| `ACOUSTICS.MASS_LAW_NORMAL_U` | surface_mass, frequency, impedance, then surface_mass std_dev, frequency std_dev, impedance std_dev | `rm_acoustics_mass_law_normal_u` |
| `ACOUSTICS.MASS_LAW_DIFFUSE_U` | surface_mass, frequency, impedance, limit_angle, then surface_mass std_dev, frequency std_dev, impedance std_dev, limit_angle std_dev | `rm_acoustics_mass_law_diffuse_u` |
| `ACOUSTICS.CRITICAL_FREQUENCY_U` | speed, thickness, young_modulus, density, poisson_ratio, then speed std_dev, thickness std_dev, young_modulus std_dev, density std_dev, poisson_ratio std_dev | `rm_acoustics_critical_frequency_u` |
| `ACOUSTICS.SABINE_REVERBERATION_TIME_U` | volume, absorption_area, speed, attenuation, then volume std_dev, absorption_area std_dev, speed std_dev, attenuation std_dev | `rm_acoustics_sabine_reverberation_time_u` |
| `ACOUSTICS.EYRING_REVERBERATION_TIME_U` | volume, surface_area, mean_coefficient, speed, attenuation, then volume std_dev, surface_area std_dev, mean_coefficient std_dev, speed std_dev, attenuation std_dev | `rm_acoustics_eyring_reverberation_time_u` |
| `ACOUSTICS.SABINE_ABSORPTION_AREA_U` | volume, reverberation_time, speed, attenuation, then volume std_dev, reverberation_time std_dev, speed std_dev, attenuation std_dev | `rm_acoustics_sabine_absorption_area_u` |
| `ACOUSTICS.EYRING_MEAN_COEFFICIENT_U` | volume, surface_area, reverberation_time, speed, attenuation, then volume std_dev, surface_area std_dev, reverberation_time std_dev, speed std_dev, attenuation std_dev | `rm_acoustics_eyring_mean_coefficient_u` |
| `ACOUSTICS.ROOM_CONSTANT_U` | absorption_area, mean_coefficient, then absorption_area std_dev, mean_coefficient std_dev | `rm_acoustics_room_constant_u` |
| `ACOUSTICS.CRITICAL_DISTANCE_U` | directivity, room_constant, then directivity std_dev, room_constant std_dev | `rm_acoustics_critical_distance_u` |
| `ACOUSTICS.DIRECT_REVERBERANT_LEVEL_U` | power_level, directivity, distance, room_constant, then power_level std_dev, directivity std_dev, distance std_dev, room_constant std_dev | `rm_acoustics_direct_reverberant_level_u` |
| `ACOUSTICS.SCHROEDER_FREQUENCY_U` | reverberation_time, volume, speed, then reverberation_time std_dev, volume std_dev, speed std_dev | `rm_acoustics_schroeder_frequency_u` |
| `ACOUSTICS.MODE_COUNT_U` | volume, area, edge_length, frequency, speed, then volume std_dev, area std_dev, edge_length std_dev, frequency std_dev, speed std_dev | `rm_acoustics_mode_count_u` |
| `ACOUSTICS.MODAL_DENSITY_U` | volume, area, edge_length, frequency, speed, then volume std_dev, area std_dev, edge_length std_dev, frequency std_dev, speed std_dev | `rm_acoustics_modal_density_u` |
| `ACOUSTICS.MEAN_FREE_PATH_U` | volume, area, then volume std_dev, area std_dev | `rm_acoustics_mean_free_path_u` |
| `ACOUSTICS.A_WEIGHTING_U` | frequency, then frequency std_dev | `rm_acoustics_a_weighting_u` |
| `ACOUSTICS.C_WEIGHTING_U` | frequency, then frequency std_dev | `rm_acoustics_c_weighting_u` |
| `ACOUSTICS.FREQUENCY_WEIGHTING_U` | weighting, frequency, then frequency std_dev | `rm_acoustics_frequency_weighting_u` |

## Errors

`#NUM!` represents invalid numeric input or a result with no finite value (C
`INVALID_INPUT` or `NO_VALUE`), including an invalid enum, insufficient capacity,
or an invalid numeric range. `#VALUE!` represents other C failures, such as a
panic, null pointer or unknown error. Excel can also reject a formula before
calling the XLL. The C status detail is not exposed as a worksheet result.

## The declarations

`excel-xll/src/xll_abi.h` is our own declaration text, written from interface facts
in the public reference for the Excel C API. As recorded in `PROVENANCE.md`, the
Microsoft Learn documentation is CC BY 4.0; only interoperability facts were
used. The repository code is MIT OR Apache-2.0. There is no Microsoft SDK file
in the tree, and none is fetched for this build.

Compile-time size checks pin `XCHAR` to two bytes, `XLOPER12` to 32 bytes and its
`xltype` offset to 24 bytes. These declarations cover the needed 64-bit ABI;
they do not provide an SDK. The harness supplies the Excel callback and checks
registration and unregistration using the Windows loader.

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is not published
and is not signed. The add-in is never code-signed.
It wraps the double-precision C library; it has no web server or runtime package dependency.

The build writes `target/xll/ricemath_acoustics.xll`. There is no signing step and
no certificate placeholder in the build. See Technical notes for the build command.

Do these steps by hand on your computer for a locally built or obtained XLL:

1. Copy `ricemath_acoustics.xll` to a folder you trust and control. Keep the file
   there after installation; use only a build you trust.
2. For a downloaded file, right-click the XLL in File Explorer, select
   **Properties**, tick **Unblock** if shown, then select **Apply** and **OK**.
   Do this before adding the XLL to Excel.
3. In 64-bit Windows Excel, choose **File > Options > Add-ins**. Select
   **Excel Add-ins** in Manage, select **Go**, then **Browse** to the XLL.
   Select it and leave its add-in checkbox enabled.
4. Enter a formula such as `=ACOUSTICS.DB_FROM_POWER_RATIO(2)`.

The add-in is never signed. Windows SmartScreen or Excel may warn about
an unsigned add-in. Unblock removes the downloaded-file block; it does not sign
the file or override an organisation's security policy. If local policy prevents
loading it, you must resolve that policy with the administrator.


## Example

The harness prints these three exported UDF results from the decibel, air and
frequency-weighting modules, then a `#NUM!` case. Numeric output uses 12 significant digits
(`%.12g`), which may omit trailing zeros. The harness also prints replay and
registration summaries outside this checked block.

<!-- expected output of the XLL harness example -->
```text
ACOUSTICS.DB_FROM_POWER_RATIO(2) = 3.01029995664
ACOUSTICS.SPEED_OF_SOUND_AIR(293.15) = 343.236165599
ACOUSTICS.A_WEIGHTING(1000) = 0.000344464332758
ACOUSTICS.DB_FROM_POWER_RATIO(-1) = #NUM!
```

## Technical notes

### Build

Run from the repository root on a host with the gate's required tools installed,
including mingw-w64, the Rust `x86_64-pc-windows-gnu` target, Wine, clang-tidy and
cppcheck. The gate is offline and requires all configured tools and targets;
it fails and names missing prerequisites.

```sh
nice -n 10 tools/gate.sh
```

The gate uses `cargo build --offline --locked -j 2 --release --target
x86_64-pc-windows-gnu -p ricemath-acoustics-capi` and links the C static library
with `x86_64-w64-mingw32-gcc -shared -static-libgcc`. It discovers the Rust native
link libraries with `cargo rustc --print native-static-libs`.
The output is `target/xll/ricemath_acoustics.xll`. There is no signing step and
no certificate placeholder in the build. A successful gate ends with `GATE GREEN`.


### Lint and tests

The cross compiler uses C11, `-O2`, `-Wall -Wextra -Wpedantic -Werror`,
`-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes`,
`-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference`,
`-Wdouble-promotion -Wvla -fanalyzer`. Both the XLL and harness link with
`-static-libgcc`, so no libgcc DLL needs to accompany the XLL.

The gate runs clang-tidy with `excel-xll/.clang-tidy` and the mingw headers, then
cppcheck with `--enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11 --platform=win64`. Exceptions use only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>` and are
counted in `tools/lint/baseline.txt`. The two included test C files each have a
local `bugprone-suspicious-include` exception because the gate builds one harness
translation unit.

The Wine harness checks 63 registrations, C result bits, invalid inputs, range
preservation, integer limits and failed registration cleanup. Fixture replay
uses the native Rust fixture-results producer. `excel-xll/tests/docs.c` calls
exported UDFs, checks every registered Excel ID has exactly one table row, checks
installation and declaration text, and compares the example below line by line.
A changed example fails and prints the first differing line with expected and
actual text. No fixture is edited to produce the example.

After building, the gate runs the equivalent of this command from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
WINEDLLOVERRIDES="mscoree,mshtml=" \
XDG_RUNTIME_DIR="$PWD/target/xll/runtime" \
TMPDIR="$PWD/target/xll/tmp" TEMP="$PWD/target/xll/tmp" TMP="$PWD/target/xll/tmp" \
wine target/xll/harness.exe target/xll/ricemath_acoustics.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The gate creates these directories and makes `target/xll/runtime` private.
The Wine prefix is `target/xll/wine`; the DLL overrides disable Mono and HTML
components so the harness needs no downloads. Wine exercises the XLL without
an Excel installation; loading it in Excel is a check that you can run.

The combined `level_sum_and_distance` record has no worksheet function of its own;
use the individual level and distance calls. This is also recorded in the language coverage table.
