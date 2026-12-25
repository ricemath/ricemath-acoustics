# Math::RiceMath::Acoustics, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

This page is for the Perl module `Math::RiceMath::Acoustics`. It has 84 functions, and each has a `_f32` twin. The module calls the Rust core through a C library.

## Install

Install the Perl module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Acoustics
```

The CPAN page is [https://metacpan.org/pod/Math::RiceMath::Acoustics](https://metacpan.org/pod/Math::RiceMath::Acoustics).

The module needs the C library. Download a prebuilt shared library from the [releases page](https://github.com/ricemath/ricemath-acoustics/releases). Then set `RICEMATH_ACOUSTICS_LIB` to its absolute path. You can also install the library in a system folder.

```sh
RICEMATH_ACOUSTICS_LIB=/absolute/path/libricemath_acoustics_capi.so perl -MMath::RiceMath::Acoustics -e 'print "ok\n"'
```

To build the module from source, follow the steps below.

- **Perl:** version 5.20 or later.
- **Platforms:** Linux and macOS. The shared library is a `.so` file on Linux and a `.dylib` file on macOS.
- **Perl modules:** `FFI::Platypus` 2.00 or later. The tests also use `Test2::V0`. Install them with your Perl package manager.
- **Rust:** a Rust toolchain, to build the C library.

From the repository root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-acoustics-capi
perl -I perl/lib perl/examples/example.pl
```

The loader looks for `target/release/libricemath_acoustics_capi.so` (`.dylib` on macOS). To use another shared library, set `RICEMATH_ACOUSTICS_LIB` to its absolute path **before** you load the module:

```sh
RICEMATH_ACOUSTICS_LIB=/absolute/path/libricemath_acoustics_capi.so perl -I perl/lib perl/examples/example.pl
```

To install the Perl files, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. This does not install the C library. An installed module needs `RICEMATH_ACOUSTICS_LIB` to point to a shared library that you built.

The module exports no names by default. Import the names that you use. This is the import line:

```sh
perl -I perl/lib -e 'use Math::RiceMath::Acoustics qw(db_sum); print db_sum([60, 60]), "\n"'
```

## Quick start

This program gets five results and then shows an error. It is `perl/examples/example.pl`. Run it from the repository root with `perl -I perl/lib perl/examples/example.pl`. A test runs it and compares its output with the block after it.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                      qw(croak);
use Math::RiceMath::Acoustics qw(
    db_sum speed_of_sound_air band_edges a_weighting absorption_area
    db_from_power_ratio
);

printf "Combined level: %.3f dB\n", db_sum( [ 60, 60 ] );
printf "Dry-air speed: %.3f m/s\n", speed_of_sound_air(293.15);
my $band = band_edges( 3, 0 );
printf "Third-octave band: %.3f / %.3f / %.3f Hz\n", @{$band}{qw(lower centre upper)};
printf "A weighting at 1000 Hz: %.6f dB\n",          a_weighting(1000);
printf "Absorption area: %.3f m2\n",                 absorption_area( [ 10, 20 ], [ 0.2, 0.5 ] );

my $error;
{
    local $@ = q{};
    eval { db_from_power_ratio(-1); 1 } or $error = $@;
}
if ( ref $error && $error->isa('Math::RiceMath::Acoustics::Error::InvalidInput') ) {
    printf "Caught error: %s (%s)\n", $error->kind_name, $error->field;
}
else {
    croak $error // 'Expected InvalidInput';
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
Combined level: 63.010 dB
Dry-air speed: 343.236 m/s
Third-octave band: 891.251 / 1000.000 / 1122.018 Hz
A weighting at 1000 Hz: 0.000344 dB
Absorption area: 12.000 m2
Caught error: invalid_input (ratio)
```

The last call fails. The program catches the error with `eval` and reads the fields of the error object. The Errors section explains them.

## Functions

Arguments below are positional, in Perl order. Every row lists both export names;
they take the same arguments. `_f32` rounds floating inputs and outputs to single
precision; the unsuffixed name uses double precision. Both return Perl numbers.
Array arguments are array references; separate C lengths and output pointers are
supplied internally. `band_edges` returns a hash reference. Scalar functions
return a number; buffer functions return `undef`, except filter constructors,
which return the number of sections written.

Units are SI: temperature K, pressure Pa, speed m/s, frequency and sample rate Hz,
time/duration s, length m, area m², volume m³, surface mass kg/m², density kg/m³,
Young modulus Pa, impedance Pa s/m, attenuation m⁻¹ and angles radians.
Levels and weighting corrections are dB. Pressure samples and their reference
must share units. Impulse amplitudes have arbitrary common units. Ratios,
coefficients, vapour fractions, directivity, band fractions, indices and mode
orders are dimensionless; dose and exceedance are percentages.

`weighting` is A=0, C=1 or Z=2. Decay `range` is EarlyDecay=0, T20=1 or T30=2;
returned decay times extrapolate to 60 dB. `fraction` is the denominator of a
1/b-octave band, with reference 1000 Hz. Only exact band frequencies are returned.

| Functions | Arguments | Result |
|---|---|---|
| [`speed_of_sound_air`](#speed_of_sound_air), `speed_of_sound_air_f32` | `temperature` | Speed (m/s) |
| [`air_density`](#air_density), `air_density_f32` | `temperature, pressure` | Density (kg/m³) |
| `molar_mass_humid_air`, `molar_mass_humid_air_f32` | `vapour_fraction` | Molar mass (kg/mol) |
| `heat_capacity_ratio_humid_air`, `heat_capacity_ratio_humid_air_f32` | `vapour_fraction` | Heat capacity ratio |
| `speed_of_sound_humid_air`, `speed_of_sound_humid_air_f32` | `temperature, vapour_fraction` | Sound speed (m/s) |
| `humid_air_density`, `humid_air_density_f32` | `temperature, pressure, vapour_fraction` | Density (kg/m³) |
| [`characteristic_impedance_air`](#characteristic_impedance_air), `characteristic_impedance_air_f32` | `temperature, pressure` | Impedance (Pa s/m) |
| [`wavelength`](#wavelength), `wavelength_f32` | `speed, frequency` | Wavelength (m) |
| [`exact_centre_frequency`](#exact_centre_frequency), `exact_centre_frequency_f32` | `fraction, index` | Centre (Hz) |
| [`band_edges`](#band_edges), `band_edges_f32` | `fraction, index` | Hash reference: `lower`, `centre`, `upper` (Hz) |
| [`band_index`](#band_index), `band_index_f32` | `fraction, frequency` | Index (1) |
| `band_filter`, `band_filter_f32` | `fraction, index, order, sample_rate, sos` | Section count; writes `sos` |
| [`clarity`](#clarity), `clarity_f32` | `impulse, sample_rate, early_time` | Clarity (dB) |
| [`definition`](#definition), `definition_f32` | `impulse, sample_rate, early_time` | Early energy fraction (1) |
| [`centre_time`](#centre_time), `centre_time_f32` | `impulse, sample_rate` | Centre time (s) |
| [`db_from_power_ratio`](#db_from_power_ratio), `db_from_power_ratio_f32` | `ratio` | Level (dB) |
| [`db_from_amplitude_ratio`](#db_from_amplitude_ratio), `db_from_amplitude_ratio_f32` | `ratio` | Level (dB) |
| [`power_ratio_from_db`](#power_ratio_from_db), `power_ratio_from_db_f32` | `level` | Power ratio (1) |
| [`amplitude_ratio_from_db`](#amplitude_ratio_from_db), `amplitude_ratio_from_db_f32` | `level` | Amplitude ratio (1) |
| [`db_sum`](#db_sum), `db_sum_f32` | `levels` | Energy sum (dB) |
| [`db_mean`](#db_mean), `db_mean_f32` | `levels` | Energy mean (dB) |
| [`db_difference`](#db_difference), `db_difference_f32` | `total, background` | Source level (dB) |
| [`schroeder_decay`](#schroeder_decay), `schroeder_decay_f32` | `impulse, out` | `undef`; writes decay (dB) to `out` |
| [`decay_time`](#decay_time), `decay_time_f32` | `impulse, sample_rate, range, scratch` | Time (s) |
| [`decay_time_between`](#decay_time_between), `decay_time_between_f32` | `impulse, sample_rate, start_db, end_db, scratch` | Time (s) |
| [`equivalent_level`](#equivalent_level), `equivalent_level_f32` | `pressures, reference` | Leq (dB re reference) |
| [`exposure_level`](#exposure_level), `exposure_level_f32` | `pressures, sample_rate, reference` | SEL (dB re reference² × 1 s) |
| [`exposure_level_from_leq`](#exposure_level_from_leq), `exposure_level_from_leq_f32` | `leq, duration` | SEL (dB re reference² × 1 s) |
| [`exceedance_level`](#exceedance_level), `exceedance_level_f32` | `levels, percent` | Ln (dB) |
| `exponential_mean_squares`, `exponential_mean_squares_f32` | `pressures, sample_rate, time_constant, out` | `undef`; writes mean-square pressures to `out` |
| `max_time_weighted_level`, `max_time_weighted_level_f32` | `pressures, sample_rate, time_constant, reference` | Maximum time-weighted level (dB re reference) |
| `peak_level`, `peak_level_f32` | `pressures, reference` | Peak level (dB re reference) |
| `daily_exposure_level`, `daily_exposure_level_f32` | `levels, durations, reference_duration` | Daily exposure level (dB) |
| `noise_dose`, `noise_dose_f32` | `levels, durations, criterion_level, criterion_duration, exchange_rate, threshold` | Dose (%) |
| `allowed_duration`, `allowed_duration_f32` | `level, criterion_level, criterion_duration, exchange_rate` | Duration (s) |
| `dose_to_twa`, `dose_to_twa_f32` | `dose, criterion_level, exchange_rate` | Time-weighted average (dB) |
| [`mass_law_normal`](#mass_law_normal), `mass_law_normal_f32` | `surface_mass, frequency, impedance` | Loss (dB) |
| [`mass_law_diffuse`](#mass_law_diffuse), `mass_law_diffuse_f32` | `surface_mass, frequency, impedance, limit_angle` | Loss (dB) |
| [`critical_frequency`](#critical_frequency), `critical_frequency_f32` | `speed, thickness, young_modulus, density, poisson_ratio` | Frequency (Hz) |
| [`absorption_area`](#absorption_area), `absorption_area_f32` | `areas, coefficients` | Area (m²) |
| [`mean_absorption_coefficient`](#mean_absorption_coefficient), `mean_absorption_coefficient_f32` | `areas, coefficients` | Mean coefficient (1) |
| [`sabine_reverberation_time`](#sabine_reverberation_time), `sabine_reverberation_time_f32` | `volume, absorption_area, speed, attenuation` | Time (s) |
| [`eyring_reverberation_time`](#eyring_reverberation_time), `eyring_reverberation_time_f32` | `volume, surface_area, mean_coefficient, speed, attenuation` | Time (s) |
| `sabine_absorption_area`, `sabine_absorption_area_f32` | `volume, reverberation_time, speed, attenuation` | Absorption area (m²) |
| `eyring_mean_coefficient`, `eyring_mean_coefficient_f32` | `volume, surface_area, reverberation_time, speed, attenuation` | Mean absorption coefficient |
| [`millington_reverberation_time`](#millington_reverberation_time), `millington_reverberation_time_f32` | `volume, areas, coefficients, speed, attenuation` | Time (s) |
| `room_constant`, `room_constant_f32` | `absorption_area, mean_coefficient` | Room constant (m²) |
| `critical_distance`, `critical_distance_f32` | `directivity, room_constant` | Distance (m) |
| `direct_reverberant_level`, `direct_reverberant_level_f32` | `power_level, directivity, distance, room_constant` | Level (dB) |
| `schroeder_frequency`, `schroeder_frequency_f32` | `reverberation_time, volume, speed` | Frequency (Hz) |
| `rectangular_mode_frequency`, `rectangular_mode_frequency_f32` | `lengths, orders, speed` | Frequency (Hz) |
| `mode_count`, `mode_count_f32` | `volume, area, edge_length, frequency, speed` | Mode count |
| `modal_density`, `modal_density_f32` | `volume, area, edge_length, frequency, speed` | Modes per Hz |
| `mean_free_path`, `mean_free_path_f32` | `volume, area` | Path length (m) |
| `fitzroy_reverberation_time`, `fitzroy_reverberation_time_f32` | `volume, areas, coefficients, speed` | Reverberation time (s) |
| [`a_weighting`](#a_weighting), `a_weighting_f32` | `frequency` | Correction (dB) |
| [`c_weighting`](#c_weighting), `c_weighting_f32` | `frequency` | Correction (dB) |
| [`frequency_weighting`](#frequency_weighting), `frequency_weighting_f32` | `weighting, frequency` | Correction (dB) |
| `weighting_filter`, `weighting_filter_f32` | `weighting, sample_rate, sos` | Section count; writes `sos` |
| `sos_response_db`, `sos_response_db_f32` | `sos, frequency, sample_rate` | Response (dB) |
| `sos_filter`, `sos_filter_f32` | `sos, state, input, out` | `undef`; writes `out` and updates `state` |
| `weighted_band_levels`, `weighted_band_levels_f32` | `weighting, fraction, first_index, band_levels, out` | `undef`; writes weighted levels (dB) to `out` |
| `weighted_total_level`, `weighted_total_level_f32` | `weighting, fraction, first_index, band_levels` | Total weighted level (dB) |
| `highest_band_index`, `highest_band_index_f32` | `fraction, sample_rate` | the index of the highest band |
| `calibration_factor`, `calibration_factor_f32` | `samples, known_rms` | the factor in pascal for each sample unit |
| `calibration_level_u`, `calibration_level_u_f32` | `calibration, calibration_u` | the uncertainty in dB |
| `band_bank_design`, `band_bank_design_f32` | `fraction, first_index, order, sample_rate, sos` | the number of bands written |
| `band_bank_accumulate`, `band_bank_accumulate_f32` | `order, sos, state, samples, calibration, energy` | `energy`, changed in place |
| `band_bank_levels`, `band_bank_levels_f32` | `energy, count, reference, out` | `out`, written in place |
| `recording_band_levels`, `recording_band_levels_f32` | `fraction, first_index, order, samples, sample_rate, calibration, reference, sos, state, out` | `out`, written in place |
| `weighted_energy_accumulate`, `weighted_energy_accumulate_f32` | `sos, state, samples, calibration, energy_sum` | `energy`, changed in place |
| `recording_total_level`, `recording_total_level_f32` | `weighting, samples, sample_rate, calibration, reference, sos, state` | the level in dB |
| `recording_level_series`, `recording_level_series_f32` | `weighting, samples, sample_rate, calibration, reference, time_constant, sos, state, out` | `out`, written in place |
| `channel_weights`, `channel_weights_f32` | `layout, weights` | the number of weights written |
| `k_weighting_design`, `k_weighting_design_f32` | `sample_rate, out` | `out`, written in place |
| `segment_length`, `segment_length_f32` | `sample_rate` | the number of samples |
| `segment_powers`, `segment_powers_f32` | `samples, frames, channel_count, weights, sample_rate, state, out` | the number of segments written |
| `loudness_from_power`, `loudness_from_power_f32` | `power` | the loudness in LUFS |
| `loudness_from_power_u`, `loudness_from_power_u_f32` | `power, power_u` | the uncertainty in LU |
| `windowed_loudness`, `windowed_loudness_f32` | `segments, window, out` | the number of values written |
| `momentary_loudness_series`, `momentary_loudness_series_f32` | `segments, out` | the number of values written |
| `short_term_loudness_series`, `short_term_loudness_series_f32` | `segments, out` | the number of values written |
| `integrated_loudness`, `integrated_loudness_f32` | `segments` | the loudness in LUFS |
| `programme_loudness`, `programme_loudness_f32` | `layout, samples, frames, sample_rate, segments` | the loudness in LUFS |
| `highest_band_index`, `highest_band_index_f32` | `fraction, sample_rate` | the index of the highest band |
| `calibration_factor`, `calibration_factor_f32` | `samples, known_rms` | the factor in pascal for each sample unit |
| `calibration_level_u`, `calibration_level_u_f32` | `calibration, calibration_u` | the uncertainty in dB |
| `band_bank_design`, `band_bank_design_f32` | `fraction, first_index, order, sample_rate, sos` | the number of bands written |
| `band_bank_accumulate`, `band_bank_accumulate_f32` | `order, sos, state, samples, calibration, energy` | `energy`, changed in place |
| `band_bank_levels`, `band_bank_levels_f32` | `energy, count, reference, out` | `out`, written in place |
| `recording_band_levels`, `recording_band_levels_f32` | `fraction, first_index, order, samples, sample_rate, calibration, reference, sos, state, out` | `out`, written in place |
| `weighted_energy_accumulate`, `weighted_energy_accumulate_f32` | `sos, state, samples, calibration, energy_sum` | `energy`, changed in place |
| `recording_total_level`, `recording_total_level_f32` | `weighting, samples, sample_rate, calibration, reference, sos, state` | the level in dB |
| `recording_level_series`, `recording_level_series_f32` | `weighting, samples, sample_rate, calibration, reference, time_constant, sos, state, out` | `out`, written in place |
| `channel_weights`, `channel_weights_f32` | `layout, weights` | the number of weights written |
| `k_weighting_design`, `k_weighting_design_f32` | `sample_rate, out` | `out`, written in place |
| `segment_length`, `segment_length_f32` | `sample_rate` | the number of samples |
| `segment_powers`, `segment_powers_f32` | `samples, frames, channel_count, weights, sample_rate, state, out` | the number of segments written |
| `loudness_from_power`, `loudness_from_power_f32` | `power` | the loudness in LUFS |
| `loudness_from_power_u`, `loudness_from_power_u_f32` | `power, power_u` | the uncertainty in LU |
| `windowed_loudness`, `windowed_loudness_f32` | `segments, window, out` | the number of values written |
| `momentary_loudness_series`, `momentary_loudness_series_f32` | `segments, out` | the number of values written |
| `short_term_loudness_series`, `short_term_loudness_series_f32` | `segments, out` | the number of values written |
| `integrated_loudness`, `integrated_loudness_f32` | `segments` | the loudness in LUFS |
| `programme_loudness`, `programme_loudness_f32` | `layout, samples, frames, sample_rate, segments` | the loudness in LUFS |

`areas`, `coefficients`, `pressures`, `levels`, `durations`, `impulse`, `input`,
`band_levels`, `out` and `scratch` are flat array references. `lengths` and
`orders` each hold three values, one per rectangular-room axis. `orders` are
nonnegative integers. `sos` holds six-element rows `[b0, b1, b2, a0, a1, a2]`;
`state` holds two-element rows, one per section. Preallocate output buffers:
`out` and decay `scratch` need at least as many entries as the input samples;
weighted-band `out` needs at least as many entries as `band_levels`.
`band_filter` needs `order` rows in `sos`; `weighting_filter` needs three for A,
two for C and zero for Z (an empty array reference is sufficient). Initialize
`state` with zeros for a new stream.

Mutable arrays (`out`, `scratch`, `sos`, `state`, and `exceedance_level`'s
`levels`) are copied back into the caller's array reference. Exceedance sorts
levels largest first; scratch may change on error. Do not assume mutable data
is preserved after an exception. Impulse responses start at the direct sound;
remove any earlier samples before calling. Input rules and formulas are in
[the specifications](../spec/); the [C guide](c-api.md) describes buffer and
error conventions. `threshold` in `noise_dose` is a dB level, not an optional
Perl value. `criterion_duration` and `reference_duration` use seconds.

Each name that is a link has its own section below. The other functions follow the same rules. Their arguments are in the table.

### Words to know

- **Decibel (dB):** a unit for how strong a sound is, on a scale that grows slowly. Ten times more power adds 10 dB.
- **Level:** a sound strength in decibels, compared to a reference value.
- **Reference:** the fixed value that a level is compared to. For sound pressure in air it is 20 micropascals.
- **Pressure:** the small push of the air that your ear senses. Its unit is the pascal (Pa).
- **Frequency:** how many times each second a sound wave repeats. Its unit is the hertz (Hz). A high frequency sounds high.
- **Wavelength:** the distance in metres between two equal points of a sound wave.
- **Octave band:** a group of frequencies from one frequency to double that frequency. A third-octave band is narrower: three of them fill one octave.
- **Band edge:** the lowest or the highest frequency of a band.
- **Centre frequency:** the frequency in the middle of a band.
- **Frequency weighting (A, C, Z):** a correction in dB that makes a meter hear like a person. A follows quiet hearing. C follows loud hearing. Z adds nothing.
- **Leq (equivalent level):** the steady level that has the same sound energy as a changing sound.
- **SEL (sound exposure level):** the total sound energy of an event, shown as the level of a one-second sound.
- **Exceedance level (Ln):** the level that the sound is louder than for n percent of the time.
- **Impulse response:** the list of numbers that a room gives back after a short loud click.
- **Sample rate:** how many numbers each second an audio signal has. Its unit is Hz.
- **Reverberation time:** the time that a sound needs to fall by 60 dB in a room. It is the length of the echo.
- **Decay curve:** a line that shows how fast the sound energy in a room falls.
- **EDT, T20, T30:** three ways to measure reverberation time, from different parts of the decay curve.
- **Absorption coefficient:** a number from 0 to 1 for a surface. 0 means it reflects all sound. 1 means it takes in all sound.
- **Absorption area:** the surface area times its absorption coefficient, added for all surfaces.
- **Sabine, Eyring, Millington:** three methods to find the reverberation time of a room from its absorption.
- **Clarity (C50, C80):** how much early sound there is compared to late sound. It shows how clear speech or music is.
- **Definition (D50):** the part of the sound energy that comes early, as a fraction from 0 to 1.
- **Centre time:** the average arrival time of the sound energy.
- **Transmission loss:** how many dB a wall removes from the sound that goes through it.
- **Mass law:** the rule that a heavier wall stops more sound.
- **Critical frequency:** the frequency where a thin plate lets more sound through than the mass law says.
- **Impedance:** how much the air resists the movement of sound. Its unit is the rayl.

## Air

### `speed_of_sound_air`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:** `speed_of_sound_air( temperature )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(speed_of_sound_air);`. The single-precision twin is `speed_of_sound_air_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | number | K | air temperature in kelvin (K). | Finite and greater than 0. Add 273.15 to a Celsius value. |

- **Result:** Perl number. Speed of sound in metres per second (m/s).
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(speed_of_sound_air);

printf "%.3f m/s\n", speed_of_sound_air(293.15);
```

```text
343.236 m/s
```

- **Method:** It uses the ideal-gas rule for dry air.

### `air_density`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:** `air_density( temperature, pressure )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(air_density);`. The single-precision twin is `air_density_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | number | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | number | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. Do not use gauge pressure. |

- **Result:** Perl number. Density in kilograms per cubic metre (kg/m^3).
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(air_density);

printf "%.4f kg/m3\n", air_density( 293.15, 101325 );
```

```text
1.2041 kg/m3
```

- **Method:** It uses the ideal-gas rule for dry air.

### `characteristic_impedance_air`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:** `characteristic_impedance_air( temperature, pressure )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(characteristic_impedance_air);`. The single-precision twin is `characteristic_impedance_air_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | number | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | number | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. |

- **Result:** Perl number. Impedance in rayl (Pa s/m).
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(characteristic_impedance_air);

printf "%.3f Pa s/m\n", characteristic_impedance_air( 293.15, 101325 );
```

```text
413.287 Pa s/m
```

- **Method:** It multiplies the air density by the speed of sound.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:** `wavelength( speed, frequency )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(wavelength);`. The single-precision twin is `wavelength_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | number | none | speed of sound in m/s. | Finite and greater than 0. |
| `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. |

- **Result:** Perl number. Wavelength in metres (m) when the inputs are in m/s and Hz.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(wavelength);

printf "%.4f m\n", wavelength( 343, 1000 );
```

```text
0.3430 m
```

- **Method:** It divides the speed by the frequency.

## Frequency bands

### `exact_centre_frequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:** `exact_centre_frequency( fraction, index )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(exact_centre_frequency);`. The single-precision twin is `exact_centre_frequency_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
| `index` | integer | none | the band number. | Any whole number. Band 0 is at or near 1000 Hz. |

- **Result:** Perl number. The exact centre frequency in Hz.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(exact_centre_frequency);

printf "%.3f Hz\n", exact_centre_frequency( 3, 0 );
```

```text
1000.000 Hz
```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

### `band_edges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:** `band_edges( fraction, index )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_edges);`. The single-precision twin is `band_edges_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `index` | integer | none | the band number. | Any whole number. |

- **Result:** A hash reference with the keys `lower`, `centre` and `upper`. Each value is a number in Hz. a band with three values in Hz: `lower`, `centre` and `upper`.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_edges);

my $band = band_edges( 3, 0 );
printf "%.3f %.3f %.3f Hz\n", @{$band}{qw(lower centre upper)};
```

```text
891.251 1000.000 1122.018 Hz
```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

### `band_index`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:** `band_index( fraction, frequency )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_index);`. The single-precision twin is `band_index_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `frequency` | number | Hz | the frequency in Hz. | Finite and greater than 0. |

- **Result:** Perl number. The band number, a whole number.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_index);

printf "%d\n", band_index( 3, 1000 );
```

```text
0
```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

## Decibel arithmetic

### `db_from_power_ratio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:** `db_from_power_ratio( ratio )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(db_from_power_ratio);`. The single-precision twin is `db_from_power_ratio_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | number | none | power divided by the reference power. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** Perl number. The level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(db_from_power_ratio);

printf "%.3f dB\n", db_from_power_ratio(100);
```

```text
20.000 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

### `db_from_amplitude_ratio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:** `db_from_amplitude_ratio( ratio )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(db_from_amplitude_ratio);`. The single-precision twin is `db_from_amplitude_ratio_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | number | none | amplitude divided by the reference amplitude. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** Perl number. The level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(db_from_amplitude_ratio);

printf "%.3f dB\n", db_from_amplitude_ratio(10);
```

```text
20.000 dB
```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

### `power_ratio_from_db`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:** `power_ratio_from_db( level )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(power_ratio_from_db);`. The single-precision twin is `power_ratio_from_db_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | number | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** Perl number. The power ratio, no unit.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(power_ratio_from_db);

printf "%.3f\n", power_ratio_from_db(30);
```

```text
1000.000
```

- **Method:** It computes 10 to the power of the level divided by 10.

### `amplitude_ratio_from_db`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:** `amplitude_ratio_from_db( level )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(amplitude_ratio_from_db);`. The single-precision twin is `amplitude_ratio_from_db_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | number | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** Perl number. The amplitude ratio, no unit.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(amplitude_ratio_from_db);

printf "%.3f\n", amplitude_ratio_from_db(40);
```

```text
100.000
```

- **Method:** It computes 10 to the power of the level divided by 20.

### `db_sum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:** `db_sum( levels )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(db_sum);`. The single-precision twin is `db_sum_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | array reference of numbers | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. A negative level is allowed. |

- **Result:** Perl number. The total level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(db_sum);

printf "%.3f dB\n", db_sum( [ 60, 60 ] );
```

```text
63.010 dB
```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

### `db_mean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:** `db_mean( levels )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(db_mean);`. The single-precision twin is `db_mean_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | array reference of numbers | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. |

- **Result:** Perl number. The mean level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(db_mean);

printf "%.3f dB\n", db_mean( [ 60, 70 ] );
```

```text
67.404 dB
```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `db_difference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:** `db_difference( total, background )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(db_difference);`. The single-precision twin is `db_difference_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total` | number | dB | the level of source and background together, in dB. | Finite. |
| `background` | number | dB | the level of the background alone, in dB. | Finite. It must be lower than `total`. |

- **Result:** Perl number. The level of the source alone, in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(db_difference);

printf "%.3f dB\n", db_difference( 70, 60 );
```

```text
69.542 dB
```

- **Method:** It subtracts the energy of the background from the energy of the total.

## Reverberation from a measured decay

### `schroeder_decay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:** `schroeder_decay( impulse, out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(schroeder_decay);`. The single-precision twin is `schroeder_decay_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | array reference of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
| `out` | array reference of numbers | none | an empty list for the result. | It must be as long as `impulse` or longer. |

- **Result:** The call returns `undef`. It writes the curve (dB) into the array that `out` refers to. The curve starts at 0 dB and does not rise.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(schroeder_decay);

my @out = (0) x 4;
schroeder_decay( [ 1, 0.5, 0.25, 0.125 ], \@out );
printf "%.3f\n", $_ for @out;
```

```text
0.000
-6.072
-12.304
-19.294
```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `decay_time`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:** `decay_time( impulse, sample_rate, range, scratch )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(decay_time);`. The single-precision twin is `decay_time_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | array reference of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `range` | integer | none | which part of the decay curve: EarlyDecay is 0 (0 to -10 dB), T20 is 1 (-5 to -25 dB), T30 is 2 (-5 to -35 dB). | 0, 1 or 2. |
| `scratch` | array reference of numbers | none | a working list. | It must be as long as `impulse` or longer. |

- **Result:** Perl number. The reverberation time in seconds.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(decay_time);

my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ];
my @scratch = (0) x 1000;
printf "%.4f s\n", decay_time( $impulse, 1000, 1, \@scratch );
```

```text
0.6908 s
```

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `decay_time_between`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:** `decay_time_between( impulse, sample_rate, start_db, end_db, scratch )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(decay_time_between);`. The single-precision twin is `decay_time_between_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | array reference of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. |
| `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `start_db` | number | dB | the level where the fit starts, in dB. | Finite and 0 or less. |
| `end_db` | number | dB | the level where the fit ends, in dB. | Finite and lower than `start_db`. |
| `scratch` | array reference of numbers | none | a working list. | It must be as long as `impulse` or longer. |

- **Result:** Perl number. The reverberation time in seconds.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(decay_time_between);

my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ];
my @scratch = (0) x 1000;
printf "%.4f s\n", decay_time_between( $impulse, 1000, -5, -25, \@scratch );
```

```text
0.6908 s
```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

## Sound levels over time

### `equivalent_level`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:** `equivalent_level( pressures, reference )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(equivalent_level);`. The single-precision twin is `equivalent_level_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | array reference of numbers | for example Pa | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. A negative sample is allowed. |
| `reference` | number | none | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** Perl number. The level (Leq) in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(equivalent_level);

printf "%.3f dB\n", equivalent_level( [ 0.1, -0.1, 0.1, -0.1 ], 0.00002 );
```

```text
73.979 dB
```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exposure_level`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:** `exposure_level( pressures, sample_rate, reference )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(exposure_level);`. The single-precision twin is `exposure_level_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | array reference of numbers | for example Pa | sound pressure samples, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. |
| `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `reference` | number | none | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** Perl number. The sound exposure level (SEL) in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(exposure_level);

printf "%.3f dB\n", exposure_level( [ 0.1, -0.1, 0.1, -0.1 ], 4, 0.00002 );
```

```text
73.979 dB
```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposure_level_from_leq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:** `exposure_level_from_leq( leq, duration )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(exposure_level_from_leq);`. The single-precision twin is `exposure_level_from_leq_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leq` | number | dB | the average level in dB. | Finite. |
| `duration` | number | seconds | the time of the event in seconds. | Finite and greater than 0. |

- **Result:** Perl number. The sound exposure level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(exposure_level_from_leq);

printf "%.3f dB\n", exposure_level_from_leq( 70, 3600 );
```

```text
105.563 dB
```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `exceedance_level`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:** `exceedance_level( levels, percent )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(exceedance_level);`. The single-precision twin is `exceedance_level_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | array reference of numbers | dB | a list of measured levels in dB. | At least one value. Each value is finite. The function sorts this list in place, largest first. |
| `percent` | number | none | the percent of time, from 0 to 100. | Finite. Give 10 for 10 percent, not 0.1. |

- **Result:** Perl number. The level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(exceedance_level);

my @levels = ( 50, 60, 70, 80 );
printf "%.3f dB\n", exceedance_level( \@levels, 10 );
```

```text
80.000 dB
```

- **Method:** It sorts the levels and picks the one at the nearest rank.

## Wall sound insulation

### `mass_law_normal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:** `mass_law_normal( surface_mass, frequency, impedance )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(mass_law_normal);`. The single-precision twin is `mass_law_normal_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | number | none | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | number | none | impedance of the air in rayl. | Finite and greater than 0. |

- **Result:** Perl number. Transmission loss in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(mass_law_normal);

printf "%.3f dB\n", mass_law_normal( 10, 1000, 413.3 );
```

```text
37.618 dB
```

- **Method:** It uses the mass law for a limp wall at normal incidence.

### `mass_law_diffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:** `mass_law_diffuse( surface_mass, frequency, impedance, limit_angle )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(mass_law_diffuse);`. The single-precision twin is `mass_law_diffuse_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | number | none | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | number | none | impedance of the air in rayl. | Finite and greater than 0. |
| `limit_angle` | number | not degrees | the largest angle of the sound to the wall, in radians (not degrees). | Finite, greater than 0 and at most pi/2. |

- **Result:** Perl number. Transmission loss in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(mass_law_diffuse);

printf "%.3f dB\n", mass_law_diffuse( 10, 1000, 413.3, 1.3 );
```

```text
33.087 dB
```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `critical_frequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:** `critical_frequency( speed, thickness, young_modulus, density, poisson_ratio )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(critical_frequency);`. The single-precision twin is `critical_frequency_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | number | none | speed of sound in the air, in m/s. | Finite and greater than 0. |
| `thickness` | number | not millimetres | plate thickness in metres (not millimetres). | Finite and greater than 0. |
| `young_modulus` | number | Pa | stiffness of the material in pascal (Pa). | Finite and greater than 0. |
| `density` | number | none | density of the material in kg/m^3. | Finite and greater than 0. |
| `poisson_ratio` | number | none | how much the material gets thinner when you stretch it. | No unit. Finite, from 0 up to but not including 1. |

- **Result:** Perl number. The critical frequency in Hz.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(critical_frequency);

printf "%.1f Hz\n", critical_frequency( 343, 0.01, 70e9, 2500, 0.22 );
```

```text
1195.8 Hz
```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

## Room absorption and reverberation time

### `absorption_area`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:** `absorption_area( areas, coefficients )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(absorption_area);`. The single-precision twin is `absorption_area_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | array reference of numbers | none | the area of each surface, for example in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | array reference of numbers | none | the absorption coefficient of each surface. | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

- **Result:** Perl number. The absorption area in the same unit as the areas (for example m^2).
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(absorption_area);

printf "%.3f m2\n", absorption_area( [ 10, 20 ], [ 0.2, 0.5 ] );
```

```text
12.000 m2
```

- **Method:** It multiplies each area by its coefficient and adds the results.

### `mean_absorption_coefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:** `mean_absorption_coefficient( areas, coefficients )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(mean_absorption_coefficient);`. The single-precision twin is `mean_absorption_coefficient_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | array reference of numbers | none | the area of each surface, in one unit. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | array reference of numbers | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** Perl number. The mean coefficient, from 0 to 1, no unit.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(mean_absorption_coefficient);

printf "%.4f\n", mean_absorption_coefficient( [ 10, 20 ], [ 0.2, 0.5 ] );
```

```text
0.4000
```

- **Method:** It divides the absorption area by the total area.

### `sabine_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:** `sabine_reverberation_time( volume, absorption_area, speed, attenuation )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(sabine_reverberation_time);`. The single-precision twin is `sabine_reverberation_time_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | none | room volume in m^3. | Finite and greater than 0. |
| `absorption_area` | number | none | absorption area in m^2. | Finite and 0 or more. |
| `speed` | number | none | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | number | none | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** Perl number. Reverberation time in seconds.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(sabine_reverberation_time);

printf "%.3f s\n", sabine_reverberation_time( 200, 20, 343, 0 );
```

```text
1.611 s
```

- **Method:** It uses the Sabine formula.

### `eyring_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:** `eyring_reverberation_time( volume, surface_area, mean_coefficient, speed, attenuation )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(eyring_reverberation_time);`. The single-precision twin is `eyring_reverberation_time_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | none | room volume in m^3. | Finite and greater than 0. |
| `surface_area` | number | none | total area of all room surfaces in m^2. | Finite and greater than 0. |
| `mean_coefficient` | number | none | mean absorption coefficient. | Finite and from 0 to 1. |
| `speed` | number | none | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | number | none | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** Perl number. Reverberation time in seconds. A coefficient of 1 gives 0.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(eyring_reverberation_time);

printf "%.3f s\n", eyring_reverberation_time( 200, 220, 0.1, 343, 0 );
```

```text
1.390 s
```

- **Method:** It uses the Eyring formula.

### `millington_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:** `millington_reverberation_time( volume, areas, coefficients, speed, attenuation )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(millington_reverberation_time);`. The single-precision twin is `millington_reverberation_time_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | none | room volume in m^3. | Finite and greater than 0. |
| `areas` | array reference of numbers | none | the area of each surface in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | array reference of numbers | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |
| `speed` | number | none | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | number | none | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** Perl number. Reverberation time in seconds.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(millington_reverberation_time);

printf "%.3f s\n", millington_reverberation_time( 200, [ 100, 120 ], [ 0.1, 0.2 ], 343, 0 );
```

```text
0.864 s
```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

## Clarity and definition

### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:** `clarity( impulse, sample_rate, early_time )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(clarity);`. The single-precision twin is `clarity_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | array reference of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | number | not milliseconds | the end of the early part, in seconds (not milliseconds). | Finite and greater than 0. |

- **Result:** Perl number. The clarity in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(clarity);

my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ];
printf "%.3f dB\n", clarity( $impulse, 1000, 0.05 );
```

```text
2.351 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:** `definition( impulse, sample_rate, early_time )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(definition);`. The single-precision twin is `definition_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | array reference of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | number | seconds | the end of the early part, in seconds. | Finite and greater than 0. |

- **Result:** Perl number. A fraction from 0 to 1. It is not a percent.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(definition);

my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ];
printf "%.4f\n", definition( $impulse, 1000, 0.05 );
```

```text
0.6321
```

- **Method:** It divides the early energy by the total energy.

### `centre_time`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:** `centre_time( impulse, sample_rate )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(centre_time);`. The single-precision twin is `centre_time_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | array reference of numbers | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | number | Hz | samples each second, in Hz. | Finite and greater than 0. |

- **Result:** Perl number. The centre time in seconds.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(centre_time);

my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ];
printf "%.4f s\n", centre_time( $impulse, 1000 );
```

```text
0.0495 s
```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

## Frequency weighting

### `a_weighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:** `a_weighting( frequency )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(a_weighting);`. The single-precision twin is `a_weighting_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | number | not radians for each second | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** Perl number. The A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(a_weighting);

printf "%.3f dB\n", a_weighting(100);
```

```text
-19.142 dB
```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

### `c_weighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:** `c_weighting( frequency )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(c_weighting);`. The single-precision twin is `c_weighting_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | number | not radians for each second | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** Perl number. The C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(c_weighting);

printf "%.3f dB\n", c_weighting(100);
```

```text
-0.300 dB
```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequency_weighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:** `frequency_weighting( weighting, frequency )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(frequency_weighting);`. The single-precision twin is `frequency_weighting_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | integer | none | which weighting: A is 0, C is 1, Z is 2. | 0, 1 or 2. |
| `frequency` | number | Hz | frequency in Hz. | Finite and greater than 0. This is also true for Z. |

- **Result:** Perl number. The correction in dB. For Z it is exactly 0.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(frequency_weighting);

printf "%.3f dB\n", frequency_weighting( 0, 100 );
```

```text
-19.142 dB
```

- **Method:** It calls the A function, the C function or returns 0 for Z.

---

## Recordings and loudness

### `highest_band_index`

- **In plain words:** Gives you the number of the highest band of one octave fraction that the sample rate can hold.
- **Call:** `highest_band_index( $fraction, $sample_rate )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(highest_band_index);`. The single-precision twin is `highest_band_index_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |

- **Result:** Integer; the index of the highest band.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(highest_band_index);

print highest_band_index( 1, 22050 ), "\n";
```

```text
2
```

- **Method:** It finds the last band whose upper edge is below half of the sample rate.

### `calibration_factor`

- **In plain words:** Gives you the factor from sample values to pascal, from a recording of a known RMS pressure.
- **Call:** `calibration_factor( $samples, $known_rms )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(calibration_factor);`. The single-precision twin is `calibration_factor_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | array reference of numbers | sample units | the recording of the calibrator. | At least one value. Not all zero. |
| `known_rms` | number | Pa | the known RMS pressure. | Finite and above 0. |

- **Result:** Perl number; the factor in pascal for each sample unit.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(calibration_factor);

printf "%.2f\n", calibration_factor( [ 1, -1, 1, -1 ], 2 );
```

```text
2.00
```

- **Method:** It divides the known RMS value by the RMS value of the samples.

### `calibration_level_u`

- **In plain words:** Gives you the uncertainty of a calibration factor in dB, to the first order.
- **Call:** `calibration_level_u( $calibration, $calibration_u )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(calibration_level_u);`. The single-precision twin is `calibration_level_u_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `calibration` | number | none | the calibration factor. | Finite and above 0. |
| `calibration_u` | number | none | its standard uncertainty. | Finite and 0 or more. |

- **Result:** Perl number; the uncertainty in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(calibration_level_u);

printf "%.4f dB\n", calibration_level_u( 1, 0.01 );
```

```text
0.0869 dB
```

- **Method:** It scales the relative uncertainty by 20 / ln(10).

### `band_bank_design`

- **In plain words:** Designs a bank of band filters and writes the sections to a buffer.
- **Call:** `band_bank_design( $fraction, $first_index, $order, $sample_rate, $sos )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_bank_design);`. The single-precision twin is `band_bank_design_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `first_index` | integer | none | the band number of the first filter. | Any whole number. |
| `order` | integer | none | the filter order, which is the number of bands in the bank. | A whole number of 1 or more. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `sos` | array reference of numbers | none | the buffer for the sections, six values for each section. | At least `6 * order` values. |

- **Result:** Integer; the number of bands written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_bank_design);

my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ];
print band_bank_design( 1, 0, 2, 48000, $sos ), "\n";
```

```text
1
```

- **Method:** It designs one band filter for each band and writes its sections.

### `band_bank_accumulate`

- **In plain words:** Adds the band energies of a part of a recording to the sums in `energy`. Call it for each part in order.
- **Call:** `band_bank_accumulate( $order, $sos, $state, $samples, $calibration, $energy )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_bank_accumulate);`. The single-precision twin is `band_bank_accumulate_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | integer | none | the number of bands. | A whole number of 1 or more. |
| `sos` | array reference of numbers | none | the section values from `band_bank_design`. | Six values for each section. |
| `state` | array reference of numbers | none | the filter state, two values for each section. | Zero at the start. The call changes it. |
| `samples` | array reference of numbers | sample units | the part of the recording. | Finite values. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `energy` | array reference of numbers | Pa² | the energy of each band. | One value for each band. The call adds to it. |

- **Result:** Nothing; `energy`, changed in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_bank_accumulate);

my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ];
band_bank_design( 1, 0, 2, 48000, $sos );
my $energy = [0];
band_bank_accumulate( 2, $sos, [ [ 0, 0 ], [ 0, 0 ] ], [ (0.1) x 480 ], 1, $energy );
printf "%.3e\n", $energy->[0];
```

```text
1.906e-02
```

- **Method:** It filters each band and adds the squares of the output.

### `band_bank_levels`

- **In plain words:** Gives you the band levels in dB from the summed energies of a recording.
- **Call:** `band_bank_levels( $energy, $count, $reference, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_bank_levels);`. The single-precision twin is `band_bank_levels_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | array reference of numbers | Pa² | the summed energy of each band. | Finite and 0 or more. |
| `count` | integer | none | the number of samples that were summed. | A whole number of 1 or more. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `out` | array reference of numbers | dB | the buffer for the levels. | One value for each band. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_bank_levels);

my $out = [0];
band_bank_levels( [4], 4, 1, $out );
printf "%.1f\n", $out->[0];
```

```text
0.0
```

- **Method:** It divides each energy by the count and turns the mean square into a level.

### `recording_band_levels`

- **In plain words:** Gives you the band levels in dB of a whole recording, in one call.
- **Call:** `recording_band_levels( $fraction, $first_index, $order, $samples, $sample_rate, $calibration, $reference, $sos, $state, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(recording_band_levels);`. The single-precision twin is `recording_band_levels_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `first_index` | integer | none | the band number of the first band. | Any whole number. |
| `order` | integer | none | the number of bands. | A whole number of 1 or more. |
| `samples` | array reference of numbers | sample units | the recording. | At least one finite value. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `sos` | array reference of numbers | none | work buffer, six values for each band. | At least `6 * order` values. |
| `state` | array reference of numbers | none | work buffer, two values for each band. | At least `2 * order` values. |
| `out` | array reference of numbers | dB | the buffer for the levels. | One value for each band. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(recording_band_levels);

my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ];
my $state = [ map { [ 0, 0 ] } 1 .. 2 ];
my $out = [0];
recording_band_levels( 1, 0, 2, [ (0.1) x 480 ], 48000, 1, 1, $sos, $state, $out );
printf "%.2f dB\n", $out->[0];
```

```text
-44.01 dB
```

- **Method:** It designs the bank, runs the filters over the samples and turns the energies into levels.

### `weighted_energy_accumulate`

- **In plain words:** Adds the weighted energy of a part of a recording to a sum in `energy`.
- **Call:** `weighted_energy_accumulate( $sos, $state, $samples, $calibration, $energy_sum )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(weighted_energy_accumulate);`. The single-precision twin is `weighted_energy_accumulate_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sos` | array reference of numbers | none | the weighting sections. | Six values for each section. An empty list means no weighting. |
| `state` | array reference of numbers | none | the filter state, two values for each section. | The call changes it. |
| `samples` | array reference of numbers | sample units | the part of the recording. | Finite values. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `energy_sum` | array reference of numbers | Pa² | the sum. | Exactly one value. The call adds to it. |

- **Result:** Nothing; `energy`, changed in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(weighted_energy_accumulate);

printf "%.1f\n", weighted_energy_accumulate( [], [], [ 1, -1 ], 1, 0 );
```

```text
2.0
```

- **Method:** It filters the samples, squares them and adds the squares.

### `recording_total_level`

- **In plain words:** Gives you the weighted total level of a recording in dB.
- **Call:** `recording_total_level( $weighting, $samples, $sample_rate, $calibration, $reference, $sos, $state )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(recording_total_level);`. The single-precision twin is `recording_total_level_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | integer | none | the weighting: 0 for A, 1 for C, 2 for Z. | A whole number from 0 to 2. |
| `samples` | array reference of numbers | sample units | the recording. | At least one finite value. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `sos` | array reference of numbers | none | work buffer, six values for each section. | At least 18 values. |
| `state` | array reference of numbers | none | work buffer, two values for each section. | At least 6 values. |

- **Result:** Perl number; the level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(recording_total_level);

my $sos = [ map { [ (0) x 6 ] } 1 .. 3 ];
my $state = [ map { [ 0, 0 ] } 1 .. 3 ];
printf "%.2f dB\n", recording_total_level( 2, [ (0.1) x 480 ], 48000, 1, 2e-5, $sos, $state );
```

```text
73.98 dB
```

- **Method:** It filters, adds the energy and turns the mean square into a level.

### `recording_level_series`

- **In plain words:** Gives you the time-weighted level of a recording at each sample, in dB.
- **Call:** `recording_level_series( $weighting, $samples, $sample_rate, $calibration, $reference, $time_constant, $sos, $state, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(recording_level_series);`. The single-precision twin is `recording_level_series_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | integer | none | the weighting: 0 for A, 1 for C, 2 for Z. | A whole number from 0 to 2. |
| `samples` | array reference of numbers | sample units | the recording. | At least one finite value. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `time_constant` | number | s | the time constant, 0.125 for F and 1 for S. | Finite and above 0. |
| `sos` | array reference of numbers | none | work buffer, six values for each section. | At least 18 values. |
| `state` | array reference of numbers | none | work buffer, two values for each section. | At least 6 values. |
| `out` | array reference of numbers | dB | the buffer for the levels. | One value for each sample. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(recording_level_series);

my $sos = [ map { [ (0) x 6 ] } 1 .. 3 ];
my $state = [ map { [ 0, 0 ] } 1 .. 3 ];
my $out = [ (0) x 480 ];
recording_level_series( 2, [ (0.1) x 480 ], 48000, 1, 2e-5, 0.125, $sos, $state, $out );
printf "%.2f dB\n", $out->[-1];
```

```text
62.84 dB
```

- **Method:** It weights the samples, smooths the squares with the time constant and turns them into levels.

### `channel_weights`

- **In plain words:** Gives you the channel weights of a layout, as BS.1770 sets them.
- **Call:** `channel_weights( $layout, $weights )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(channel_weights);`. The single-precision twin is `channel_weights_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | integer | none | the layout: 0 mono, 1 stereo, 2 five channels and a low-frequency channel. | A whole number from 0 to 2. |
| `weights` | array reference of numbers | none | the buffer for the weights. | At least six values. |

- **Result:** Integer; the number of weights written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(channel_weights);

my $w = [ (0) x 6 ];
my $n = channel_weights( 2, $w );
print "$n @{$w}\n";
```

```text
6 1 1 1 0 1.41 1.41
```

- **Method:** It gives 1 for a front channel, 1.41 for a surround channel and 0 for the low-frequency channel.

### `k_weighting_design`

- **In plain words:** Designs the two K-weighting filter sections for a sample rate.
- **Call:** `k_weighting_design( $sample_rate, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(k_weighting_design);`. The single-precision twin is `k_weighting_design_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `out` | array reference of numbers | none | the buffer for two sections of six values. | At least 12 values. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(k_weighting_design);

my $k = [ (0) x 12 ];
k_weighting_design( 48000, $k );
printf "%.6f\n", $k->[0];
```

```text
1.535125
```

- **Method:** It maps the analogue stage and the high-pass stage to a sample rate with the bilinear transform.

### `segment_length`

- **In plain words:** Gives you the number of samples in one segment of 100 ms.
- **Call:** `segment_length( $sample_rate )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(segment_length);`. The single-precision twin is `segment_length_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |

- **Result:** Integer; the number of samples.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(segment_length);

print segment_length(8000), "\n";
```

```text
800
```

- **Method:** It rounds 0.1 s times the sample rate.

### `segment_powers`

- **In plain words:** Gives you the weighted power of each 100 ms segment of planar channels.
- **Call:** `segment_powers( $samples, $frames, $channel_count, $weights, $sample_rate, $state, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(segment_powers);`. The single-precision twin is `segment_powers_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | array reference of numbers | sample units | the channels one after the other: channel c starts at `c * frames`. | `frames * channel_count` values. |
| `frames` | integer | none | the samples in each channel. | A whole number of 1 or more. |
| `channel_count` | integer | none | the number of channels. | A whole number of 1 or more. |
| `weights` | array reference of numbers | none | the weight of each channel. | One value for each channel. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `state` | array reference of numbers | none | the filter state, four values for each channel. | The call changes it. |
| `out` | array reference of numbers | none | the buffer for the powers. | One value for each segment. |

- **Result:** Integer; the number of segments written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(segment_powers);

my $out = [ (0) x 2 ];
print segment_powers( [ (0.1) x 9600 ], 9600, 1, [1], 48000, [ [ 0, 0, 0, 0 ] ], $out ), "\n";
```

```text
2
```

- **Method:** It filters each channel with the K-weighting and takes the weighted mean square of each segment.

### `loudness_from_power`

- **In plain words:** Gives you the loudness in LUFS from a weighted power.
- **Call:** `loudness_from_power( $power )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(loudness_from_power);`. The single-precision twin is `loudness_from_power_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | none | the weighted mean square. | Finite and above 0. |

- **Result:** Perl number; the loudness in LUFS.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(loudness_from_power);

printf "%.4f\n", loudness_from_power(0.5);
```

```text
-3.7013
```

- **Method:** It computes -0.691 + 10 log10(power).

### `loudness_from_power_u`

- **In plain words:** Gives you the uncertainty of a loudness in LU from a power and its uncertainty.
- **Call:** `loudness_from_power_u( $power, $power_u )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(loudness_from_power_u);`. The single-precision twin is `loudness_from_power_u_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | none | the weighted mean square. | Finite and above 0. |
| `power_u` | number | none | its standard uncertainty. | Finite and 0 or more. |

- **Result:** Perl number; the uncertainty in LU.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(loudness_from_power_u);

printf "%.4f\n", loudness_from_power_u( 1, 0.1 );
```

```text
0.4343
```

- **Method:** It scales the relative uncertainty by 10 / ln(10).

### `windowed_loudness`

- **In plain words:** Gives you the loudness of each sliding window of segments, in LUFS.
- **Call:** `windowed_loudness( $segments, $window, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(windowed_loudness);`. The single-precision twin is `windowed_loudness_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least `window` values. |
| `window` | integer | none | the segments in one window. | A whole number of 1 or more. |
| `out` | array reference of numbers | LUFS | the buffer for the loudness values. | One value for each window. |

- **Result:** Integer; the number of values written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(windowed_loudness);

my $out = [ (0) x 4 ];
print windowed_loudness( [ (0.02) x 6 ], 4, $out ), "\n";
```

```text
3
```

- **Method:** It averages the powers in each window and converts the mean.

### `momentary_loudness_series`

- **In plain words:** Gives you the momentary loudness (400 ms windows) in LUFS.
- **Call:** `momentary_loudness_series( $segments, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(momentary_loudness_series);`. The single-precision twin is `momentary_loudness_series_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least four values. |
| `out` | array reference of numbers | LUFS | the buffer for the loudness values. | One value for each window. |

- **Result:** Integer; the number of values written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(momentary_loudness_series);

my $out = [ (0) x 4 ];
print momentary_loudness_series( [ (0.02) x 6 ], $out ), "\n";
```

```text
3
```

- **Method:** It is `windowed_loudness` with a window of four segments.

### `short_term_loudness_series`

- **In plain words:** Gives you the short-term loudness (3 s windows) in LUFS.
- **Call:** `short_term_loudness_series( $segments, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(short_term_loudness_series);`. The single-precision twin is `short_term_loudness_series_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least thirty values. |
| `out` | array reference of numbers | LUFS | the buffer for the loudness values. | One value for each window. |

- **Result:** Integer; the number of values written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(short_term_loudness_series);

my $out = [ (0) x 4 ];
print short_term_loudness_series( [ (0.02) x 32 ], $out ), "\n";
```

```text
3
```

- **Method:** It is `windowed_loudness` with a window of thirty segments.

### `integrated_loudness`

- **In plain words:** Gives you the gated integrated loudness in LUFS.
- **Call:** `integrated_loudness( $segments )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(integrated_loudness);`. The single-precision twin is `integrated_loudness_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least four values. At least one passes the gates. |

- **Result:** Perl number; the loudness in LUFS.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(integrated_loudness);

printf "%.2f LUFS\n", integrated_loudness( [ (0.02) x 8 ] );
```

```text
-17.68 LUFS
```

- **Method:** It applies the absolute gate and the relative gate of BS.1770 to the 400 ms blocks.

### `programme_loudness`

- **In plain words:** Gives you the gated loudness in LUFS of a programme of planar channels.
- **Call:** `programme_loudness( $layout, $samples, $frames, $sample_rate, $segments )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(programme_loudness);`. The single-precision twin is `programme_loudness_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | integer | none | the layout: 0 mono, 1 stereo, 2 five channels and a low-frequency channel. | A whole number from 0 to 2. |
| `samples` | array reference of numbers | sample units | the channels one after the other. | `frames` values for each channel. |
| `frames` | integer | none | the samples in each channel. | At least four segments. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `segments` | array reference of numbers | none | work buffer for the segment powers. | One value for each segment. |

- **Result:** Perl number; the loudness in LUFS.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(programme_loudness);

my $x = [ map { 0.1 * sin( 6.283185307179586 * 997 * $_ / 48000 ) } 0 .. 47999 ];
printf "%.2f LUFS\n", programme_loudness( 0, $x, 48000, 48000, [ (0) x 16 ] );
```

```text
-23.01 LUFS
```

- **Method:** It makes the segment powers, then gates them and converts the result.

## Errors

A nonzero C status throws a subclass of `Math::RiceMath::Acoustics::Error`:
`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
Catch with `eval`, save `$@` immediately, and use `->isa` to select the class,
as in the example. The object stringifies to a message with kind, field and
reason. Missing shared libraries throw `LibraryNotFound` on a function call;
its message names the environment override and repository fallback path.
Perl argument-count, array-reference and row-width errors are plain exceptions,
so check `ref` before using an error object's methods.

C error objects provide `status`, `kind`, `kind_name`, `field`, `reason` and
`position`. The position is a zero-based **C** parameter index, including length
and output parameters, and can be `undef` when no parameter applies.
Optional numeric accessors `expected`, `found`, `index`, `expected_value` and
`found_value` return `undef` when absent. LibraryNotFound only supplies a message.
Errors are per-call objects; the library stores no global error state.

To catch an error, use `eval`. Save `$@` at once, because other code can change it:

```perl
my $error;
{
    local $@ = q{};
    eval { db_from_power_ratio(-1); 1 } or $error = $@;
}
if ( ref $error && $error->isa('Math::RiceMath::Acoustics::Error::InvalidInput') ) {
    printf "%s: bad input %s\n", $error->kind_name, $error->field;
}
```

The error classes are:

- `Math::RiceMath::Acoustics::Error::InvalidInput`: an input is outside its limits.
- `Math::RiceMath::Acoustics::Error::NoValue`: the inputs are valid but no result exists.
- `Math::RiceMath::Acoustics::Error::NullPointer`, `Panic` and `UnknownError`: faults inside the library. You should not see them.

## Number types

- Every function takes Perl numbers and returns a Perl number (a double-precision float).
- Each function has a `_f32` twin. It rounds the inputs and the result to single precision (32 bits). Use it to match single-precision data. The name without the suffix is the normal choice.
- Integer arguments (`fraction`, `index`, `order`, `weighting`, `range`) are Perl integers.
- A list argument is an array reference of numbers, for example `[ 60, 60 ]`.

## Accuracy

The test data compares each function with a reference value that is worked out with 60 decimal digits. It covers each function that has reference rows. The 35 release functions have double-precision and single-precision rows. The loudness and recording functions have double-precision rows only. The Perl tests replay these rows through the Perl module and compare the result bits with the Rust core.

The largest error is for `band_edges`. It is 14.563 for double precision and 33.236 for single precision. The unit is `eps × scale`, where `eps` is the rounding step of the number type. The allowed limit for these rows is 64 for double precision and 256 for single precision. The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json) lists every function.

These checks describe the test data. They do not promise the same accuracy for every input.

## Measured inputs

A function that has a measured form accepts a plain number or a record `{ value => ..., std_dev => ... }` for each argument, in argument order. A plain call is the same as before:

```text
my $speed = speed_of_sound_air(293.15);
```

A call with a record returns a hash reference with `value`, `std_dev` and `gradient`:

```text
my $r = speed_of_sound_air( { value => 293.15, std_dev => 0.5 } );
# $r->{value}, $r->{std_dev}, $r->{gradient}[0]
```

Plain calls do not change: numbers give the same result, the same errors and the same bits as before. The module looks at records only after it finds an argument that is a reference. A plain number in a measured call counts as exact. `std_dev` has the unit of the value; for a temperature it is a temperature difference. It must be finite and not below 0. The `_f32` twins accept records in the same way. Functions that take arrays, and `band_edges`, have no measured form.

The inputs are independent. The `std_dev` result is the square root of the sum of the squares of each gradient entry times its input `std_dev`. For correlated inputs, use the gradient `g` and your own covariance matrix `C`: the variance is the sum over i and j of `g[i] * C[i][j] * g[j]`.

```text
my @g   = @{ $r->{gradient} };
my $var = 0;
for my $i ( 0 .. $#g ) { for my $j ( 0 .. $#g ) { $var += $g[$i] * $cov->[$i][$j] * $g[$j]; } }
```

A RiceMath Uncertain object is an error, because its correlations would be lost. A call warns with `carp` and the text `near_limit` and the input name when the two-standard-deviation interval of an input leaves its valid range, or when the nominal point is near a seam; the result is complete. When no output can be found, the call throws an `all_unavailable` error.

### `highest_band_index`

- **In plain words:** Gives you the number of the highest band of one octave fraction that the sample rate can hold.
- **Call:** `highest_band_index( $fraction, $sample_rate )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(highest_band_index);`. The single-precision twin is `highest_band_index_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |

- **Result:** Integer; the index of the highest band.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(highest_band_index);

print highest_band_index( 1, 22050 ), "\n";
```

```text
2
```

- **Method:** It finds the last band whose upper edge is below half of the sample rate.

### `calibration_factor`

- **In plain words:** Gives you the factor from sample values to pascal, from a recording of a known RMS pressure.
- **Call:** `calibration_factor( $samples, $known_rms )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(calibration_factor);`. The single-precision twin is `calibration_factor_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | array reference of numbers | sample units | the recording of the calibrator. | At least one value. Not all zero. |
| `known_rms` | number | Pa | the known RMS pressure. | Finite and above 0. |

- **Result:** Perl number; the factor in pascal for each sample unit.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(calibration_factor);

printf "%.2f\n", calibration_factor( [ 1, -1, 1, -1 ], 2 );
```

```text
2.00
```

- **Method:** It divides the known RMS value by the RMS value of the samples.

### `calibration_level_u`

- **In plain words:** Gives you the uncertainty of a calibration factor in dB, to the first order.
- **Call:** `calibration_level_u( $calibration, $calibration_u )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(calibration_level_u);`. The single-precision twin is `calibration_level_u_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `calibration` | number | none | the calibration factor. | Finite and above 0. |
| `calibration_u` | number | none | its standard uncertainty. | Finite and 0 or more. |

- **Result:** Perl number; the uncertainty in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(calibration_level_u);

printf "%.4f dB\n", calibration_level_u( 1, 0.01 );
```

```text
0.0869 dB
```

- **Method:** It scales the relative uncertainty by 20 / ln(10).

### `band_bank_design`

- **In plain words:** Designs a bank of band filters and writes the sections to a buffer.
- **Call:** `band_bank_design( $fraction, $first_index, $order, $sample_rate, $sos )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_bank_design);`. The single-precision twin is `band_bank_design_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `first_index` | integer | none | the band number of the first filter. | Any whole number. |
| `order` | integer | none | the filter order, which is the number of bands in the bank. | A whole number of 1 or more. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `sos` | array reference of numbers | none | the buffer for the sections, six values for each section. | At least `6 * order` values. |

- **Result:** Integer; the number of bands written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_bank_design);

my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ];
print band_bank_design( 1, 0, 2, 48000, $sos ), "\n";
```

```text
1
```

- **Method:** It designs one band filter for each band and writes its sections.

### `band_bank_accumulate`

- **In plain words:** Adds the band energies of a part of a recording to the sums in `energy`. Call it for each part in order.
- **Call:** `band_bank_accumulate( $order, $sos, $state, $samples, $calibration, $energy )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_bank_accumulate);`. The single-precision twin is `band_bank_accumulate_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | integer | none | the number of bands. | A whole number of 1 or more. |
| `sos` | array reference of numbers | none | the section values from `band_bank_design`. | Six values for each section. |
| `state` | array reference of numbers | none | the filter state, two values for each section. | Zero at the start. The call changes it. |
| `samples` | array reference of numbers | sample units | the part of the recording. | Finite values. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `energy` | array reference of numbers | Pa² | the energy of each band. | One value for each band. The call adds to it. |

- **Result:** Nothing; `energy`, changed in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_bank_accumulate);

my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ];
band_bank_design( 1, 0, 2, 48000, $sos );
my $energy = [0];
band_bank_accumulate( 2, $sos, [ [ 0, 0 ], [ 0, 0 ] ], [ (0.1) x 480 ], 1, $energy );
printf "%.3e\n", $energy->[0];
```

```text
1.906e-02
```

- **Method:** It filters each band and adds the squares of the output.

### `band_bank_levels`

- **In plain words:** Gives you the band levels in dB from the summed energies of a recording.
- **Call:** `band_bank_levels( $energy, $count, $reference, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(band_bank_levels);`. The single-precision twin is `band_bank_levels_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | array reference of numbers | Pa² | the summed energy of each band. | Finite and 0 or more. |
| `count` | integer | none | the number of samples that were summed. | A whole number of 1 or more. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `out` | array reference of numbers | dB | the buffer for the levels. | One value for each band. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(band_bank_levels);

my $out = [0];
band_bank_levels( [4], 4, 1, $out );
printf "%.1f\n", $out->[0];
```

```text
0.0
```

- **Method:** It divides each energy by the count and turns the mean square into a level.

### `recording_band_levels`

- **In plain words:** Gives you the band levels in dB of a whole recording, in one call.
- **Call:** `recording_band_levels( $fraction, $first_index, $order, $samples, $sample_rate, $calibration, $reference, $sos, $state, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(recording_band_levels);`. The single-precision twin is `recording_band_levels_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | integer | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `first_index` | integer | none | the band number of the first band. | Any whole number. |
| `order` | integer | none | the number of bands. | A whole number of 1 or more. |
| `samples` | array reference of numbers | sample units | the recording. | At least one finite value. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `sos` | array reference of numbers | none | work buffer, six values for each band. | At least `6 * order` values. |
| `state` | array reference of numbers | none | work buffer, two values for each band. | At least `2 * order` values. |
| `out` | array reference of numbers | dB | the buffer for the levels. | One value for each band. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(recording_band_levels);

my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ];
my $state = [ map { [ 0, 0 ] } 1 .. 2 ];
my $out = [0];
recording_band_levels( 1, 0, 2, [ (0.1) x 480 ], 48000, 1, 1, $sos, $state, $out );
printf "%.2f dB\n", $out->[0];
```

```text
-44.01 dB
```

- **Method:** It designs the bank, runs the filters over the samples and turns the energies into levels.

### `weighted_energy_accumulate`

- **In plain words:** Adds the weighted energy of a part of a recording to a sum in `energy`.
- **Call:** `weighted_energy_accumulate( $sos, $state, $samples, $calibration, $energy_sum )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(weighted_energy_accumulate);`. The single-precision twin is `weighted_energy_accumulate_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sos` | array reference of numbers | none | the weighting sections. | Six values for each section. An empty list means no weighting. |
| `state` | array reference of numbers | none | the filter state, two values for each section. | The call changes it. |
| `samples` | array reference of numbers | sample units | the part of the recording. | Finite values. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `energy_sum` | array reference of numbers | Pa² | the sum. | Exactly one value. The call adds to it. |

- **Result:** Nothing; `energy`, changed in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(weighted_energy_accumulate);

printf "%.1f\n", weighted_energy_accumulate( [], [], [ 1, -1 ], 1, 0 );
```

```text
2.0
```

- **Method:** It filters the samples, squares them and adds the squares.

### `recording_total_level`

- **In plain words:** Gives you the weighted total level of a recording in dB.
- **Call:** `recording_total_level( $weighting, $samples, $sample_rate, $calibration, $reference, $sos, $state )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(recording_total_level);`. The single-precision twin is `recording_total_level_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | integer | none | the weighting: 0 for A, 1 for C, 2 for Z. | A whole number from 0 to 2. |
| `samples` | array reference of numbers | sample units | the recording. | At least one finite value. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `sos` | array reference of numbers | none | work buffer, six values for each section. | At least 18 values. |
| `state` | array reference of numbers | none | work buffer, two values for each section. | At least 6 values. |

- **Result:** Perl number; the level in dB.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(recording_total_level);

my $sos = [ map { [ (0) x 6 ] } 1 .. 3 ];
my $state = [ map { [ 0, 0 ] } 1 .. 3 ];
printf "%.2f dB\n", recording_total_level( 2, [ (0.1) x 480 ], 48000, 1, 2e-5, $sos, $state );
```

```text
73.98 dB
```

- **Method:** It filters, adds the energy and turns the mean square into a level.

### `recording_level_series`

- **In plain words:** Gives you the time-weighted level of a recording at each sample, in dB.
- **Call:** `recording_level_series( $weighting, $samples, $sample_rate, $calibration, $reference, $time_constant, $sos, $state, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(recording_level_series);`. The single-precision twin is `recording_level_series_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | integer | none | the weighting: 0 for A, 1 for C, 2 for Z. | A whole number from 0 to 2. |
| `samples` | array reference of numbers | sample units | the recording. | At least one finite value. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `calibration` | number | Pa per unit | the calibration factor. | Finite and above 0. |
| `reference` | number | Pa | the reference pressure. | Finite and above 0. |
| `time_constant` | number | s | the time constant, 0.125 for F and 1 for S. | Finite and above 0. |
| `sos` | array reference of numbers | none | work buffer, six values for each section. | At least 18 values. |
| `state` | array reference of numbers | none | work buffer, two values for each section. | At least 6 values. |
| `out` | array reference of numbers | dB | the buffer for the levels. | One value for each sample. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(recording_level_series);

my $sos = [ map { [ (0) x 6 ] } 1 .. 3 ];
my $state = [ map { [ 0, 0 ] } 1 .. 3 ];
my $out = [ (0) x 480 ];
recording_level_series( 2, [ (0.1) x 480 ], 48000, 1, 2e-5, 0.125, $sos, $state, $out );
printf "%.2f dB\n", $out->[-1];
```

```text
62.84 dB
```

- **Method:** It weights the samples, smooths the squares with the time constant and turns them into levels.

### `channel_weights`

- **In plain words:** Gives you the channel weights of a layout, as BS.1770 sets them.
- **Call:** `channel_weights( $layout, $weights )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(channel_weights);`. The single-precision twin is `channel_weights_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | integer | none | the layout: 0 mono, 1 stereo, 2 five channels and a low-frequency channel. | A whole number from 0 to 2. |
| `weights` | array reference of numbers | none | the buffer for the weights. | At least six values. |

- **Result:** Integer; the number of weights written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(channel_weights);

my $w = [ (0) x 6 ];
my $n = channel_weights( 2, $w );
print "$n @{$w}\n";
```

```text
6 1 1 1 0 1.41 1.41
```

- **Method:** It gives 1 for a front channel, 1.41 for a surround channel and 0 for the low-frequency channel.

### `k_weighting_design`

- **In plain words:** Designs the two K-weighting filter sections for a sample rate.
- **Call:** `k_weighting_design( $sample_rate, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(k_weighting_design);`. The single-precision twin is `k_weighting_design_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `out` | array reference of numbers | none | the buffer for two sections of six values. | At least 12 values. |

- **Result:** Nothing; `out`, written in place.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(k_weighting_design);

my $k = [ (0) x 12 ];
k_weighting_design( 48000, $k );
printf "%.6f\n", $k->[0];
```

```text
1.535125
```

- **Method:** It maps the analogue stage and the high-pass stage to a sample rate with the bilinear transform.

### `segment_length`

- **In plain words:** Gives you the number of samples in one segment of 100 ms.
- **Call:** `segment_length( $sample_rate )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(segment_length);`. The single-precision twin is `segment_length_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |

- **Result:** Integer; the number of samples.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(segment_length);

print segment_length(8000), "\n";
```

```text
800
```

- **Method:** It rounds 0.1 s times the sample rate.

### `segment_powers`

- **In plain words:** Gives you the weighted power of each 100 ms segment of planar channels.
- **Call:** `segment_powers( $samples, $frames, $channel_count, $weights, $sample_rate, $state, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(segment_powers);`. The single-precision twin is `segment_powers_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | array reference of numbers | sample units | the channels one after the other: channel c starts at `c * frames`. | `frames * channel_count` values. |
| `frames` | integer | none | the samples in each channel. | A whole number of 1 or more. |
| `channel_count` | integer | none | the number of channels. | A whole number of 1 or more. |
| `weights` | array reference of numbers | none | the weight of each channel. | One value for each channel. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `state` | array reference of numbers | none | the filter state, four values for each channel. | The call changes it. |
| `out` | array reference of numbers | none | the buffer for the powers. | One value for each segment. |

- **Result:** Integer; the number of segments written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(segment_powers);

my $out = [ (0) x 2 ];
print segment_powers( [ (0.1) x 9600 ], 9600, 1, [1], 48000, [ [ 0, 0, 0, 0 ] ], $out ), "\n";
```

```text
2
```

- **Method:** It filters each channel with the K-weighting and takes the weighted mean square of each segment.

### `loudness_from_power`

- **In plain words:** Gives you the loudness in LUFS from a weighted power.
- **Call:** `loudness_from_power( $power )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(loudness_from_power);`. The single-precision twin is `loudness_from_power_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | none | the weighted mean square. | Finite and above 0. |

- **Result:** Perl number; the loudness in LUFS.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(loudness_from_power);

printf "%.4f\n", loudness_from_power(0.5);
```

```text
-3.7013
```

- **Method:** It computes -0.691 + 10 log10(power).

### `loudness_from_power_u`

- **In plain words:** Gives you the uncertainty of a loudness in LU from a power and its uncertainty.
- **Call:** `loudness_from_power_u( $power, $power_u )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(loudness_from_power_u);`. The single-precision twin is `loudness_from_power_u_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | none | the weighted mean square. | Finite and above 0. |
| `power_u` | number | none | its standard uncertainty. | Finite and 0 or more. |

- **Result:** Perl number; the uncertainty in LU.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(loudness_from_power_u);

printf "%.4f\n", loudness_from_power_u( 1, 0.1 );
```

```text
0.4343
```

- **Method:** It scales the relative uncertainty by 10 / ln(10).

### `windowed_loudness`

- **In plain words:** Gives you the loudness of each sliding window of segments, in LUFS.
- **Call:** `windowed_loudness( $segments, $window, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(windowed_loudness);`. The single-precision twin is `windowed_loudness_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least `window` values. |
| `window` | integer | none | the segments in one window. | A whole number of 1 or more. |
| `out` | array reference of numbers | LUFS | the buffer for the loudness values. | One value for each window. |

- **Result:** Integer; the number of values written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(windowed_loudness);

my $out = [ (0) x 4 ];
print windowed_loudness( [ (0.02) x 6 ], 4, $out ), "\n";
```

```text
3
```

- **Method:** It averages the powers in each window and converts the mean.

### `momentary_loudness_series`

- **In plain words:** Gives you the momentary loudness (400 ms windows) in LUFS.
- **Call:** `momentary_loudness_series( $segments, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(momentary_loudness_series);`. The single-precision twin is `momentary_loudness_series_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least four values. |
| `out` | array reference of numbers | LUFS | the buffer for the loudness values. | One value for each window. |

- **Result:** Integer; the number of values written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(momentary_loudness_series);

my $out = [ (0) x 4 ];
print momentary_loudness_series( [ (0.02) x 6 ], $out ), "\n";
```

```text
3
```

- **Method:** It is `windowed_loudness` with a window of four segments.

### `short_term_loudness_series`

- **In plain words:** Gives you the short-term loudness (3 s windows) in LUFS.
- **Call:** `short_term_loudness_series( $segments, $out )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(short_term_loudness_series);`. The single-precision twin is `short_term_loudness_series_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least thirty values. |
| `out` | array reference of numbers | LUFS | the buffer for the loudness values. | One value for each window. |

- **Result:** Integer; the number of values written.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(short_term_loudness_series);

my $out = [ (0) x 4 ];
print short_term_loudness_series( [ (0.02) x 32 ], $out ), "\n";
```

```text
3
```

- **Method:** It is `windowed_loudness` with a window of thirty segments.

### `integrated_loudness`

- **In plain words:** Gives you the gated integrated loudness in LUFS.
- **Call:** `integrated_loudness( $segments )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(integrated_loudness);`. The single-precision twin is `integrated_loudness_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | array reference of numbers | none | the segment powers. | At least four values. At least one passes the gates. |

- **Result:** Perl number; the loudness in LUFS.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(integrated_loudness);

printf "%.2f LUFS\n", integrated_loudness( [ (0.02) x 8 ] );
```

```text
-17.68 LUFS
```

- **Method:** It applies the absolute gate and the relative gate of BS.1770 to the 400 ms blocks.

### `programme_loudness`

- **In plain words:** Gives you the gated loudness in LUFS of a programme of planar channels.
- **Call:** `programme_loudness( $layout, $samples, $frames, $sample_rate, $segments )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(programme_loudness);`. The single-precision twin is `programme_loudness_f32`. It takes the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | integer | none | the layout: 0 mono, 1 stereo, 2 five channels and a low-frequency channel. | A whole number from 0 to 2. |
| `samples` | array reference of numbers | sample units | the channels one after the other. | `frames` values for each channel. |
| `frames` | integer | none | the samples in each channel. | At least four segments. |
| `sample_rate` | number | Hz | the sample rate. | Finite and above 0. |
| `segments` | array reference of numbers | none | work buffer for the segment powers. | One value for each segment. |

- **Result:** Perl number; the loudness in LUFS.
- **Errors:** The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Acoustics qw(programme_loudness);

my $x = [ map { 0.1 * sin( 6.283185307179586 * 997 * $_ / 48000 ) } 0 .. 47999 ];
printf "%.2f LUFS\n", programme_loudness( 0, $x, 48000, 48000, [ (0) x 16 ] );
```

```text
-23.01 LUFS
```

- **Method:** It makes the segment powers, then gates them and converts the result.

## Release notes

Only changes that a user of the Perl module can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

- **0.1.2:** the Perl module `Math::RiceMath::Acoustics` calls the C library. It has 84 functions in double precision and 84 `_f32` twins. It is on CPAN: `cpanm Math::RiceMath::Acoustics` installs it. You can also build it from a checkout, as the Install section shows.
- The Rust crate `ricemath-acoustics` has the same functions. Its releases are 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07) on crates.io. The Perl module has its own release, 0.1.2, on CPAN.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).

## Technical notes

This part is for people who maintain the binding.

### Why this route

FFI::Platypus calls the shared [C library](c-api.md), which calls the Rust core.
There is no second implementation of the acoustics formulas. The binding exposes
84 functions with double precision and 84 `_f32` twins. The fixture replay checks
the result bits and structured error details against the Rust core.
FFI::Platypus 2.00 or later is the only runtime dependency; tests use Test2::V0.
The Rust core allocates nothing; the Perl wrapper creates per-call buffers.

### Setup details

Use Perl 5.20 or later. Install FFI::Platypus 2.00 or later and Test2::V0 using your
Perl package manager. From the repository root, build the shared C library and run:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-acoustics-capi
perl -I perl/lib perl/examples/example.pl
```

The repository loader searches `target/release/libricemath_acoustics_capi.so`
(`.dylib` on macOS). To select another shared library, set
`RICEMATH_ACOUSTICS_LIB` to its absolute path **before loading** the module:

```sh
RICEMATH_ACOUSTICS_LIB=/absolute/path/libricemath_acoustics_capi.so perl -I perl/lib perl/examples/example.pl
```

To install the Perl files locally, run `perl Makefile.PL`, `make`, and
`make install` from `perl/`, with your usual local installation options.
The distribution does not bundle or build the C library. An installed module
needs `RICEMATH_ACOUSTICS_LIB` pointing to a separately built shared library.
No functions are imported by default; request names with
`use Math::RiceMath::Acoustics qw(db_sum);`.

### Tests and checks

Run `nice -n 10 tools/gate.sh` from the repository root. It must finish with
`GATE GREEN`. Its Perl steps are:

- `perl -Iperl/lib -c` on modules, tests, scripts and Makefile.PL, plus
  `podchecker -warnings -warnings` on modules (POD warnings fail).
- `perlcritic --profile perl/.perlcriticrc` at severity 3 and an independent
  check of exception syntax. An exception uses
  `## no critic (Policy::Name) -- reason` on the smallest necessary scope.
- `perltidy --profile=perl/.perltidyrc -st` compared with each original file.
- Build the C library, generate native Rust fixture results, and run
  `prove -I perl/lib -r perl/t` with library and results paths in the environment.

The gate reports skips for unavailable optional Perl tooling or test dependencies.
It includes `$HOME/perl5/lib/perl5` in `PERL5LIB` and `$HOME/perl5/bin` in `PATH`.
To run the Perl tests directly after building the shared library:

```sh
mkdir -p target/perl
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-acoustics-wasm --example fixture_results > target/perl/fixture_results.tsv
prove -I perl/lib -r perl/t
```

`RICEMATH_ACOUSTICS_RESULTS` can override the default native results path.
`t/20-docs.t` runs the example, compares each output line with this document,
checks that its Perl block equals the script, and checks every exported name.
`t/21-dist.t` copies `perl/` into an automatically cleaned temporary directory
outside the checkout, checks manifest completeness, then runs `perl Makefile.PL`,
`make distcheck` and `make dist`. It skips with a reason when make is unavailable.
No distribution artifact is written into the checkout. Tests use the source
checkout's documentation, Cargo version and fixtures; `make dist` checks packaging
without running that checkout test suite from the archive. No upload occurs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
