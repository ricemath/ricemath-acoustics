# ricemath-acoustics for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

This page is for MATLAB and GNU Octave. The package is `ricemath.acoustics`. It has 75 functions. Each call goes to the Rust core through a C library and one MEX file. No MATLAB code does numeric work.

## Install

The package is in no package registry. It is not on the MATLAB File Exchange and not on an Octave package list. Build it from a checkout of the repository.

- **Octave:** use a current release with `mkoctfile`. The checks of this repository run with Octave.
- **MATLAB:** use a release that has the `mex` command and a C compiler. The checks of this repository do not run with MATLAB, so test your release first.
- **Platforms:** Linux and macOS.
- **Tools:** Rust with `cargo`, to build the C library.

Build with Octave:

```sh
cargo build --release -p ricemath-acoustics-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_acoustics_mex.mex
```

Build with MATLAB. Build the C library as above, then compile the gateway:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_acoustics_capi.a -output ricemath_acoustics_mex
```

Put the folders on the path. This is the include line for each session:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make an Octave package, call `build_pkg` with an output folder and the MEX file, then install the archive:

```matlab
addpath('matlab/pkg');
archive = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_acoustics_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-acoustics-0.1.2.tar.gz
pkg load ricemath-acoustics
```

`build_pkg` writes only into the output folder.

## Quick start

This program calls five functions and one call with a bad input. Copy it into a file and run it. It prints the lines below it.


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

To catch an error, use `try` and `catch`. The call with one output throws an exception. The identifier of the exception starts with `ricemath:acoustics:`.

```matlab
try
    ricemath.acoustics.db_from_power_ratio(-1);
catch e
    fprintf('%s\n', e.identifier);
end
```

```text
ricemath:acoustics:invalid_input
```

## Functions

Each function is in the package `ricemath.acoustics`. Each takes `double` or `single` arrays. A scalar input expands to the size of the other inputs. A function with a list input returns a column vector. A band function returns a struct with the fields `lower`, `centre` and `upper`, all in Hz.

| Function | Short description |
|---|---|
| [`air_density`](#air_density) | Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. |
| [`characteristic_impedance_air`](#characteristic_impedance_air) | Tells you how much the air resists a sound wave. |
| [`speed_of_sound_air`](#speed_of_sound_air) | Tells you how fast sound moves through dry air at a given temperature. |
| [`wavelength`](#wavelength) | Tells you how long one sound wave is, when you know the speed of sound and the frequency. |
| [`band_edges`](#band_edges) | Tells you the lowest frequency, the middle frequency and the highest frequency of one band. |
| [`band_index`](#band_index) | Tells you which band a frequency is in. |
| [`exact_centre_frequency`](#exact_centre_frequency) | Tells you the exact middle frequency of one band, for example one third-octave band. |
| [`centre_time`](#centre_time) | Tells you the average time at which the sound energy arrives. |
| [`clarity`](#clarity) | Tells you how clear a room sounds. |
| [`definition`](#definition) | Tells you what part of the sound energy comes early. |
| [`amplitude_ratio_from_db`](#amplitude_ratio_from_db) | Turns decibels back into a pressure ratio or a voltage ratio. |
| [`db_difference`](#db_difference) | Tells you the level of a sound source when you know the total level and the level of the background noise. |
| [`db_from_amplitude_ratio`](#db_from_amplitude_ratio) | Turns a pressure ratio or a voltage ratio into decibels. |
| [`db_from_power_ratio`](#db_from_power_ratio) | Turns a power ratio into decibels. |
| [`db_mean`](#db_mean) | Tells you the average level of several sounds of equal length. |
| [`db_sum`](#db_sum) | Tells you the total level of several sounds that play at the same time. |
| [`power_ratio_from_db`](#power_ratio_from_db) | Turns decibels back into a power ratio. |
| [`decay_time`](#decay_time) (withdrawn, see [WITHDRAWN.md](WITHDRAWN.md)) | Tells you the reverberation time of a room from its measured impulse response. |
| [`decay_time_between`](#decay_time_between) | Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. |
| [`schroeder_decay`](#schroeder_decay) | Turns the response of a room into a decay curve. |
| [`equivalent_level`](#equivalent_level) | Tells you the steady level that has the same energy as a sound that changes. |
| [`exceedance_level`](#exceedance_level) | Tells you the level that a sound is louder than for a chosen percent of the time. |
| [`exposure_level`](#exposure_level) | Tells you the total sound energy of an event. |
| [`exposure_level_from_leq`](#exposure_level_from_leq) | Turns a known average level and a duration into the exposure level. |
| [`critical_frequency`](#critical_frequency) | Tells you the frequency where a plate, such as glass or a board, lets much more sound through. |
| [`mass_law_diffuse`](#mass_law_diffuse) | Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. |
| [`mass_law_normal`](#mass_law_normal) | Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. |
| [`absorption_area`](#absorption_area) | Tells you how much sound all the surfaces of a room take in, as one number. |
| [`eyring_reverberation_time`](#eyring_reverberation_time) | Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. |
| [`mean_absorption_coefficient`](#mean_absorption_coefficient) | Tells you the average absorption of a room, when large surfaces count more than small ones. |
| [`millington_reverberation_time`](#millington_reverberation_time) | Tells you how long sound rings in a room, with the absorption of each surface counted on its own. |
| [`sabine_reverberation_time`](#sabine_reverberation_time) | Tells you how long sound rings in a room, when you know the room volume and its absorption area. |
| [`a_weighting`](#a_weighting) | Tells you the correction that makes a level match how a person hears at one frequency. |
| [`c_weighting`](#c_weighting) | Tells you the correction for the C weighting at one frequency. |
| [`frequency_weighting`](#frequency_weighting) | Gives you the A, C or Z correction, and you choose which one when you call it. |

The sections below show one function each. The table at the end of this part lists the other functions of the package.

### `air_density`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:** `ricemath.acoustics.air_density(temperature, pressure)`. Use it as `result = ricemath.acoustics.air_density(temperature, pressure)`. For a second output use `[result, err] = ricemath.acoustics.air_density(temperature, pressure)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | numeric scalar or array (double or single) | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | numeric scalar or array (double or single) | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. Do not use gauge pressure. |

- **Result:** A numeric array with the same size as the inputs. Density in kilograms per cubic metre (kg/m^3).
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.4f kg/m3\n', ricemath.acoustics.air_density(293.15, 101325));
```

```text
1.2041 kg/m3
```

- **Method:** It uses the ideal-gas rule for dry air.

### `characteristic_impedance_air`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:** `ricemath.acoustics.characteristic_impedance_air(temperature, pressure)`. Use it as `result = ricemath.acoustics.characteristic_impedance_air(temperature, pressure)`. For a second output use `[result, err] = ricemath.acoustics.characteristic_impedance_air(temperature, pressure)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | numeric scalar or array (double or single) | K | air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | numeric scalar or array (double or single) | Pa | absolute air pressure in pascal (Pa). | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. Impedance in rayl (Pa s/m).
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f Pa s/m\n', ricemath.acoustics.characteristic_impedance_air(293.15, 101325));
```

```text
413.287 Pa s/m
```

- **Method:** It multiplies the air density by the speed of sound.

### `speed_of_sound_air`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:** `ricemath.acoustics.speed_of_sound_air(temperature)`. Use it as `result = ricemath.acoustics.speed_of_sound_air(temperature)`. For a second output use `[result, err] = ricemath.acoustics.speed_of_sound_air(temperature)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | numeric scalar or array (double or single) | K | air temperature in kelvin (K). | Finite and greater than 0. Add 273.15 to a Celsius value. |

- **Result:** A numeric array with the same size as the inputs. Speed of sound in metres per second (m/s).
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f m/s\n', ricemath.acoustics.speed_of_sound_air(293.15));
```

```text
343.236 m/s
```

- **Method:** It uses the ideal-gas rule for dry air.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:** `ricemath.acoustics.wavelength(speed, frequency)`. Use it as `result = ricemath.acoustics.wavelength(speed, frequency)`. For a second output use `[result, err] = ricemath.acoustics.wavelength(speed, frequency)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | numeric scalar or array (double or single) | none | speed of sound in m/s. | Finite and greater than 0. |
| `frequency` | numeric scalar or array (double or single) | Hz | frequency in Hz. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. Wavelength in metres (m) when the inputs are in m/s and Hz.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.4f m\n', ricemath.acoustics.wavelength(343, 1000));
```

```text
0.3430 m
```

- **Method:** It divides the speed by the frequency.

### `band_edges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:** `ricemath.acoustics.band_edges(fraction, index)`. Use it as `result = ricemath.acoustics.band_edges(fraction, index)`. For a second output use `[result, err] = ricemath.acoustics.band_edges(fraction, index)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | whole number (double) | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `index` | whole number (double) | none | the band number. | Any whole number. |

- **Result:** A struct with the fields `lower`, `centre` and `upper`. Each value is a number in Hz. It is the band that has three values in Hz.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
band = ricemath.acoustics.band_edges(3, 0);
fprintf('%.3f %.3f %.3f Hz\n', band.lower, band.centre, band.upper);
```

```text
891.251 1000.000 1122.018 Hz
```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

### `band_index`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:** `ricemath.acoustics.band_index(fraction, frequency)`. Use it as `result = ricemath.acoustics.band_index(fraction, frequency)`. For a second output use `[result, err] = ricemath.acoustics.band_index(fraction, frequency)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | whole number (double) | none | the band size as a part of an octave. | A whole number of 1 or more. |
| `frequency` | numeric scalar or array (double or single) | Hz | the frequency in Hz. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The band number, a whole number.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%d\n', ricemath.acoustics.band_index(3, 1000));
```

```text
0
```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### `exact_centre_frequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:** `ricemath.acoustics.exact_centre_frequency(fraction, index)`. Use it as `result = ricemath.acoustics.exact_centre_frequency(fraction, index)`. For a second output use `[result, err] = ricemath.acoustics.exact_centre_frequency(fraction, index)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | whole number (double) | none | the band size as a part of an octave. | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
| `index` | whole number (double) | none | the band number. | Any whole number. Band 0 is at or near 1000 Hz. |

- **Result:** A numeric array with the same size as the inputs. The exact centre frequency in Hz.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f Hz\n', ricemath.acoustics.exact_centre_frequency(3, 0));
```

```text
1000.000 Hz
```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

### `centre_time`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:** `ricemath.acoustics.centre_time(impulse, sample_rate)`. Use it as `result = ricemath.acoustics.centre_time(impulse, sample_rate)`. For a second output use `[result, err] = ricemath.acoustics.centre_time(impulse, sample_rate)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | numeric vector (double or single) | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | numeric scalar or array (double or single) | Hz | samples each second, in Hz. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The centre time in seconds.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
impulse = exp(-(0:999) / 100);
fprintf('%.4f s\n', ricemath.acoustics.centre_time(impulse, 1000));
```

```text
0.0495 s
```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:** `ricemath.acoustics.clarity(impulse, sample_rate, early_time)`. Use it as `result = ricemath.acoustics.clarity(impulse, sample_rate, early_time)`. For a second output use `[result, err] = ricemath.acoustics.clarity(impulse, sample_rate, early_time)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | numeric vector (double or single) | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | numeric scalar or array (double or single) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | numeric scalar or array (double or single) | not milliseconds | the end of the early part, in seconds (not milliseconds). | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The clarity in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
impulse = exp(-(0:999) / 100);
fprintf('%.3f dB\n', ricemath.acoustics.clarity(impulse, 1000, 0.05));
```

```text
2.351 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:** `ricemath.acoustics.definition(impulse, sample_rate, early_time)`. Use it as `result = ricemath.acoustics.definition(impulse, sample_rate, early_time)`. For a second output use `[result, err] = ricemath.acoustics.definition(impulse, sample_rate, early_time)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | numeric vector (double or single) | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | numeric scalar or array (double or single) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | numeric scalar or array (double or single) | seconds | the end of the early part, in seconds. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. A fraction from 0 to 1. It is not a percent.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
impulse = exp(-(0:999) / 100);
fprintf('%.4f\n', ricemath.acoustics.definition(impulse, 1000, 0.05));
```

```text
0.6321
```

- **Method:** It divides the early energy by the total energy.

### `amplitude_ratio_from_db`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:** `ricemath.acoustics.amplitude_ratio_from_db(level)`. Use it as `result = ricemath.acoustics.amplitude_ratio_from_db(level)`. For a second output use `[result, err] = ricemath.acoustics.amplitude_ratio_from_db(level)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | numeric scalar or array (double or single) | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** A numeric array with the same size as the inputs. The amplitude ratio, no unit.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f\n', ricemath.acoustics.amplitude_ratio_from_db(40));
```

```text
100.000
```

- **Method:** It computes 10 to the power of the level divided by 20.

### `db_difference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:** `ricemath.acoustics.db_difference(total, background)`. Use it as `result = ricemath.acoustics.db_difference(total, background)`. For a second output use `[result, err] = ricemath.acoustics.db_difference(total, background)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total` | numeric scalar or array (double or single) | dB | the level of source and background together, in dB. | Finite. |
| `background` | numeric scalar or array (double or single) | dB | the level of the background alone, in dB. | Finite. It must be lower than `total`. |

- **Result:** A numeric array with the same size as the inputs. The level of the source alone, in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.db_difference(70, 60));
```

```text
69.542 dB
```

- **Method:** It subtracts the energy of the background from the energy of the total.

### `db_from_amplitude_ratio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:** `ricemath.acoustics.db_from_amplitude_ratio(ratio)`. Use it as `result = ricemath.acoustics.db_from_amplitude_ratio(ratio)`. For a second output use `[result, err] = ricemath.acoustics.db_from_amplitude_ratio(ratio)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | numeric scalar or array (double or single) | none | amplitude divided by the reference amplitude. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** A numeric array with the same size as the inputs. The level in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.db_from_amplitude_ratio(10));
```

```text
20.000 dB
```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

### `db_from_power_ratio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:** `ricemath.acoustics.db_from_power_ratio(ratio)`. Use it as `result = ricemath.acoustics.db_from_power_ratio(ratio)`. For a second output use `[result, err] = ricemath.acoustics.db_from_power_ratio(ratio)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | numeric scalar or array (double or single) | none | power divided by the reference power. | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** A numeric array with the same size as the inputs. The level in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.db_from_power_ratio(100));
```

```text
20.000 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

### `db_mean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:** `ricemath.acoustics.db_mean(levels)`. Use it as `result = ricemath.acoustics.db_mean(levels)`. For a second output use `[result, err] = ricemath.acoustics.db_mean(levels)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | numeric vector (double or single) | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. |

- **Result:** A numeric array with the same size as the inputs. The mean level in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.db_mean([60, 70]));
```

```text
67.404 dB
```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `db_sum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:** `ricemath.acoustics.db_sum(levels)`. Use it as `result = ricemath.acoustics.db_sum(levels)`. For a second output use `[result, err] = ricemath.acoustics.db_sum(levels)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | numeric vector (double or single) | dB | a list of levels in dB with the same reference. | At least one value. Each value is finite. A negative level is allowed. |

- **Result:** A numeric array with the same size as the inputs. The total level in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.db_sum([60, 60]));
```

```text
63.010 dB
```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

### `power_ratio_from_db`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:** `ricemath.acoustics.power_ratio_from_db(level)`. Use it as `result = ricemath.acoustics.power_ratio_from_db(level)`. For a second output use `[result, err] = ricemath.acoustics.power_ratio_from_db(level)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | numeric scalar or array (double or single) | dB | a level in dB. | Finite. A negative level is allowed. |

- **Result:** A numeric array with the same size as the inputs. The power ratio, no unit.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f\n', ricemath.acoustics.power_ratio_from_db(30));
```

```text
1000.000
```

- **Method:** It computes 10 to the power of the level divided by 10.

### `decay_time`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:** `ricemath.acoustics.decay_time(impulse, sample_rate, range)`. Use it as `result = ricemath.acoustics.decay_time(impulse, sample_rate, range)`. For a second output use `[result, err] = ricemath.acoustics.decay_time(impulse, sample_rate, range)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | numeric vector (double or single) | none | the impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | numeric scalar or array (double or single) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `range` | whole number (double) | none | which part of the decay curve: EarlyDecay is 0 (0 to -10 dB), T20 is 1 (-5 to -25 dB), T30 is 2 (-5 to -35 dB). | 0, 1 or 2. |
| `scratch` | numeric vector (double or single) | none | a working list. | It must be as long as `impulse` or longer. |

- **Result:** A numeric array with the same size as the inputs. The reverberation time in seconds.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value). To fix the fault, change the input that the message names.
- **Example:** None. This function is withdrawn. See [WITHDRAWN.md](WITHDRAWN.md). The binding stays.

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `decay_time_between`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:** `ricemath.acoustics.decay_time_between(impulse, sample_rate, start_db, end_db)`. Use it as `result = ricemath.acoustics.decay_time_between(impulse, sample_rate, start_db, end_db)`. For a second output use `[result, err] = ricemath.acoustics.decay_time_between(impulse, sample_rate, start_db, end_db)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | numeric vector (double or single) | none | the impulse response, a list of samples. | At least one value. Each value is finite. |
| `sample_rate` | numeric scalar or array (double or single) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `start_db` | numeric scalar or array (double or single) | dB | the level where the fit starts, in dB. | Finite and 0 or less. |
| `end_db` | numeric scalar or array (double or single) | dB | the level where the fit ends, in dB. | Finite and lower than `start_db`. |
| `scratch` | numeric vector (double or single) | none | a working list. | It must be as long as `impulse` or longer. |

- **Result:** A numeric array with the same size as the inputs. The reverberation time in seconds.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
impulse = exp(-(0:999) / 100);
fprintf('%.4f s\n', ricemath.acoustics.decay_time_between(impulse, 1000, -5, -25));
```

```text
0.6908 s
```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### `schroeder_decay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:** `ricemath.acoustics.schroeder_decay(impulse)`. Use it as `result = ricemath.acoustics.schroeder_decay(impulse)`. For a second output use `[result, err] = ricemath.acoustics.schroeder_decay(impulse)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | numeric vector (double or single) | none | the impulse response, a list of samples. | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
| `out` | numeric vector (double or single) | none | an empty list for the result. | It must be as long as `impulse` or longer. |

- **Result:** A column vector with one level in dB for each sample. The curve starts at 0 dB and does not rise.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
curve = ricemath.acoustics.schroeder_decay([1, 0.5, 0.25, 0.125]);
fprintf('%.3f\n', curve);
```

```text
0.000
-6.072
-12.304
-19.294
```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `equivalent_level`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:** `ricemath.acoustics.equivalent_level(pressures, reference)`. Use it as `result = ricemath.acoustics.equivalent_level(pressures, reference)`. For a second output use `[result, err] = ricemath.acoustics.equivalent_level(pressures, reference)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | numeric vector (double or single) | for example Pa | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. A negative sample is allowed. |
| `reference` | numeric scalar or array (double or single) | none | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The level (Leq) in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.equivalent_level([0.1, -0.1, 0.1, -0.1], 0.00002));
```

```text
73.979 dB
```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exceedance_level`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:** `ricemath.acoustics.exceedance_level(levels, percent)`. Use it as `result = ricemath.acoustics.exceedance_level(levels, percent)`. For a second output use `[result, err] = ricemath.acoustics.exceedance_level(levels, percent)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | numeric vector (double or single) | dB | a list of measured levels in dB. | At least one value. Each value is finite. The function sorts this list in place, largest first. |
| `percent` | numeric scalar or array (double or single) | none | the percent of time, from 0 to 100. | Finite. Give 10 for 10 percent, not 0.1. |

- **Result:** A numeric array with the same size as the inputs. The level in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case. To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.exceedance_level([50, 60, 70, 80], 10));
```

```text
80.000 dB
```

- **Method:** It sorts the levels and picks the one at the nearest rank.

### `exposure_level`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:** `ricemath.acoustics.exposure_level(pressures, sample_rate, reference)`. Use it as `result = ricemath.acoustics.exposure_level(pressures, sample_rate, reference)`. For a second output use `[result, err] = ricemath.acoustics.exposure_level(pressures, sample_rate, reference)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | numeric vector (double or single) | for example Pa | sound pressure samples, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. |
| `sample_rate` | numeric scalar or array (double or single) | Hz | samples each second, in Hz. | Finite and greater than 0. |
| `reference` | numeric scalar or array (double or single) | none | the reference pressure, in the same unit. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The sound exposure level (SEL) in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.exposure_level([0.1, -0.1, 0.1, -0.1], 4, 0.00002));
```

```text
73.979 dB
```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposure_level_from_leq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:** `ricemath.acoustics.exposure_level_from_leq(leq, duration)`. Use it as `result = ricemath.acoustics.exposure_level_from_leq(leq, duration)`. For a second output use `[result, err] = ricemath.acoustics.exposure_level_from_leq(leq, duration)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leq` | numeric scalar or array (double or single) | dB | the average level in dB. | Finite. |
| `duration` | numeric scalar or array (double or single) | seconds | the time of the event in seconds. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The sound exposure level in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.exposure_level_from_leq(70, 3600));
```

```text
105.563 dB
```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `critical_frequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:** `ricemath.acoustics.critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)`. Use it as `result = ricemath.acoustics.critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)`. For a second output use `[result, err] = ricemath.acoustics.critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | numeric scalar or array (double or single) | none | speed of sound in the air, in m/s. | Finite and greater than 0. |
| `thickness` | numeric scalar or array (double or single) | not millimetres | plate thickness in metres (not millimetres). | Finite and greater than 0. |
| `young_modulus` | numeric scalar or array (double or single) | Pa | stiffness of the material in pascal (Pa). | Finite and greater than 0. |
| `density` | numeric scalar or array (double or single) | none | density of the material in kg/m^3. | Finite and greater than 0. |
| `poisson_ratio` | numeric scalar or array (double or single) | none | how much the material gets thinner when you stretch it. | No unit. Finite, from 0 up to but not including 1. |

- **Result:** A numeric array with the same size as the inputs. The critical frequency in Hz.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.1f Hz\n', ricemath.acoustics.critical_frequency(343, 0.01, 70e9, 2500, 0.22));
```

```text
1195.8 Hz
```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### `mass_law_diffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:** `ricemath.acoustics.mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)`. Use it as `result = ricemath.acoustics.mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)`. For a second output use `[result, err] = ricemath.acoustics.mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | numeric scalar or array (double or single) | none | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | numeric scalar or array (double or single) | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | numeric scalar or array (double or single) | none | impedance of the air in rayl. | Finite and greater than 0. |
| `limit_angle` | numeric scalar or array (double or single) | not degrees | the largest angle of the sound to the wall, in radians (not degrees). | Finite, greater than 0 and at most pi/2. |

- **Result:** A numeric array with the same size as the inputs. Transmission loss in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.mass_law_diffuse(10, 1000, 413.3, 1.3));
```

```text
33.087 dB
```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `mass_law_normal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:** `ricemath.acoustics.mass_law_normal(surface_mass, frequency, impedance)`. Use it as `result = ricemath.acoustics.mass_law_normal(surface_mass, frequency, impedance)`. For a second output use `[result, err] = ricemath.acoustics.mass_law_normal(surface_mass, frequency, impedance)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | numeric scalar or array (double or single) | none | mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | numeric scalar or array (double or single) | Hz | frequency in Hz. | Finite and greater than 0. |
| `impedance` | numeric scalar or array (double or single) | none | impedance of the air in rayl. | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. Transmission loss in dB.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.mass_law_normal(10, 1000, 413.3));
```

```text
37.618 dB
```

- **Method:** It uses the mass law for a limp wall at normal incidence.

### `absorption_area`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:** `ricemath.acoustics.absorption_area(areas, coefficients)`. Use it as `result = ricemath.acoustics.absorption_area(areas, coefficients)`. For a second output use `[result, err] = ricemath.acoustics.absorption_area(areas, coefficients)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | numeric vector (double or single) | none | the area of each surface, for example in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | numeric vector (double or single) | none | the absorption coefficient of each surface. | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

- **Result:** A numeric array with the same size as the inputs. The absorption area in the same unit as the areas (for example m^2).
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f m2\n', ricemath.acoustics.absorption_area([10, 20], [0.2, 0.5]));
```

```text
12.000 m2
```

- **Method:** It multiplies each area by its coefficient and adds the results.

### `eyring_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:** `ricemath.acoustics.eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)`. Use it as `result = ricemath.acoustics.eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)`. For a second output use `[result, err] = ricemath.acoustics.eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | numeric scalar or array (double or single) | none | room volume in m^3. | Finite and greater than 0. |
| `surface_area` | numeric scalar or array (double or single) | none | total area of all room surfaces in m^2. | Finite and greater than 0. |
| `mean_coefficient` | numeric scalar or array (double or single) | none | mean absorption coefficient. | Finite and from 0 to 1. |
| `speed` | numeric scalar or array (double or single) | none | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | numeric scalar or array (double or single) | none | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** A numeric array with the same size as the inputs. Reverberation time in seconds. A coefficient of 1 gives 0.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f s\n', ricemath.acoustics.eyring_reverberation_time(200, 220, 0.1, 343, 0));
```

```text
1.390 s
```

- **Method:** It uses the Eyring formula.

### `mean_absorption_coefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:** `ricemath.acoustics.mean_absorption_coefficient(areas, coefficients)`. Use it as `result = ricemath.acoustics.mean_absorption_coefficient(areas, coefficients)`. For a second output use `[result, err] = ricemath.acoustics.mean_absorption_coefficient(areas, coefficients)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | numeric vector (double or single) | none | the area of each surface, in one unit. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | numeric vector (double or single) | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** A numeric array with the same size as the inputs. The mean coefficient, from 0 to 1, no unit.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.4f\n', ricemath.acoustics.mean_absorption_coefficient([10, 20], [0.2, 0.5]));
```

```text
0.4000
```

- **Method:** It divides the absorption area by the total area.

### `millington_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:** `ricemath.acoustics.millington_reverberation_time(volume, areas, coefficients, speed, attenuation)`. Use it as `result = ricemath.acoustics.millington_reverberation_time(volume, areas, coefficients, speed, attenuation)`. For a second output use `[result, err] = ricemath.acoustics.millington_reverberation_time(volume, areas, coefficients, speed, attenuation)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | numeric scalar or array (double or single) | none | room volume in m^3. | Finite and greater than 0. |
| `areas` | numeric vector (double or single) | none | the area of each surface in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | numeric vector (double or single) | none | the absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |
| `speed` | numeric scalar or array (double or single) | none | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | numeric scalar or array (double or single) | none | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** A numeric array with the same size as the inputs. Reverberation time in seconds.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f s\n', ricemath.acoustics.millington_reverberation_time(200, [100, 120], [0.1, 0.2], 343, 0));
```

```text
0.864 s
```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### `sabine_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:** `ricemath.acoustics.sabine_reverberation_time(volume, absorption_area, speed, attenuation)`. Use it as `result = ricemath.acoustics.sabine_reverberation_time(volume, absorption_area, speed, attenuation)`. For a second output use `[result, err] = ricemath.acoustics.sabine_reverberation_time(volume, absorption_area, speed, attenuation)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | numeric scalar or array (double or single) | none | room volume in m^3. | Finite and greater than 0. |
| `absorption_area` | numeric scalar or array (double or single) | none | absorption area in m^2. | Finite and 0 or more. |
| `speed` | numeric scalar or array (double or single) | none | speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | numeric scalar or array (double or single) | none | how much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** A numeric array with the same size as the inputs. Reverberation time in seconds.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f s\n', ricemath.acoustics.sabine_reverberation_time(200, 20, 343, 0));
```

```text
1.611 s
```

- **Method:** It uses the Sabine formula.

### `a_weighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:** `ricemath.acoustics.a_weighting(frequency)`. Use it as `result = ricemath.acoustics.a_weighting(frequency)`. For a second output use `[result, err] = ricemath.acoustics.a_weighting(frequency)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | numeric scalar or array (double or single) | not radians for each second | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.a_weighting(100));
```

```text
-19.142 dB
```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

### `c_weighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:** `ricemath.acoustics.c_weighting(frequency)`. Use it as `result = ricemath.acoustics.c_weighting(frequency)`. For a second output use `[result, err] = ricemath.acoustics.c_weighting(frequency)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | numeric scalar or array (double or single) | not radians for each second | frequency in Hz (not radians for each second). | Finite and greater than 0. |

- **Result:** A numeric array with the same size as the inputs. The C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.c_weighting(100));
```

```text
-0.300 dB
```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequency_weighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:** `ricemath.acoustics.frequency_weighting(weighting, frequency)`. Use it as `result = ricemath.acoustics.frequency_weighting(weighting, frequency)`. For a second output use `[result, err] = ricemath.acoustics.frequency_weighting(weighting, frequency)`. The package name `ricemath.acoustics` is part of the call.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | whole number (double) | none | which weighting: A is 0, C is 1, Z is 2. | 0, 1 or 2. |
| `frequency` | numeric scalar or array (double or single) | Hz | frequency in Hz. | Finite and greater than 0. This is also true for Z. |

- **Result:** A numeric array with the same size as the inputs. The correction in dB. For Z it is exactly 0.
- **Errors:** With one output, a bad call throws an exception. Its identifier is `ricemath:acoustics:invalid_input` for a bad input and `ricemath:acoustics:no_value` when no result exists. Catch it with `try` and `catch`, as the Quick start shows. Causes: the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value). To fix the fault, change the input that the message names.
- **Example:**

```matlab
fprintf('%.3f dB\n', ricemath.acoustics.frequency_weighting(0, 100));
```

```text
-19.142 dB
```

- **Method:** It calls the A function, the C function or returns 0 for Z.

### Other functions

These functions are in the package too. They work with filters and with lists of bands or rooms. Each has the same error rules as the functions above. The call form is in the table.

| Function | C export | MATLAB call | Result |
|---|---|---|---|
| `allowed_duration` | `rm_acoustics_allowed_duration` | `ricemath.acoustics.allowed_duration(level, criterion_level, criterion_duration, exchange_rate)` | numeric array |
| `band_filter` | `rm_acoustics_band_filter` | `ricemath.acoustics.band_filter(fraction, index, order, sample_rate)` | column vector |
| `critical_distance` | `rm_acoustics_critical_distance` | `ricemath.acoustics.critical_distance(directivity, room_constant)` | numeric array |
| `daily_exposure_level` | `rm_acoustics_daily_exposure_level` | `ricemath.acoustics.daily_exposure_level(levels, durations, reference_duration)` | column vector |
| `direct_reverberant_level` | `rm_acoustics_direct_reverberant_level` | `ricemath.acoustics.direct_reverberant_level(power_level, directivity, distance, room_constant)` | numeric array |
| `dose_to_twa` | `rm_acoustics_dose_to_twa` | `ricemath.acoustics.dose_to_twa(dose, criterion_level, exchange_rate)` | numeric array |
| `exponential_mean_squares` | `rm_acoustics_exponential_mean_squares` | `ricemath.acoustics.exponential_mean_squares(pressures, sample_rate, time_constant)` | column vector |
| `eyring_mean_coefficient` | `rm_acoustics_eyring_mean_coefficient` | `ricemath.acoustics.eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation)` | numeric array |
| `fitzroy_reverberation_time` | `rm_acoustics_fitzroy_reverberation_time` | `ricemath.acoustics.fitzroy_reverberation_time(volume, areas, coefficients, speed)` | column vector |
| `heat_capacity_ratio_humid_air` | `rm_acoustics_heat_capacity_ratio_humid_air` | `ricemath.acoustics.heat_capacity_ratio_humid_air(vapour_fraction)` | numeric array |
| `humid_air_density` | `rm_acoustics_humid_air_density` | `ricemath.acoustics.humid_air_density(temperature, pressure, vapour_fraction)` | numeric array |
| `max_time_weighted_level` | `rm_acoustics_max_time_weighted_level` | `ricemath.acoustics.max_time_weighted_level(pressures, sample_rate, time_constant, reference)` | column vector |
| `mean_free_path` | `rm_acoustics_mean_free_path` | `ricemath.acoustics.mean_free_path(volume, area)` | numeric array |
| `modal_density` | `rm_acoustics_modal_density` | `ricemath.acoustics.modal_density(volume, area, edge_length, frequency, speed)` | numeric array |
| `mode_count` | `rm_acoustics_mode_count` | `ricemath.acoustics.mode_count(volume, area, edge_length, frequency, speed)` | numeric array |
| `molar_mass_humid_air` | `rm_acoustics_molar_mass_humid_air` | `ricemath.acoustics.molar_mass_humid_air(vapour_fraction)` | numeric array |
| `noise_dose` | `rm_acoustics_noise_dose` | `ricemath.acoustics.noise_dose(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold)` | column vector |
| `peak_level` | `rm_acoustics_peak_level` | `ricemath.acoustics.peak_level(pressures, reference)` | column vector |
| `rectangular_mode_frequency` | `rm_acoustics_rectangular_mode_frequency` | `ricemath.acoustics.rectangular_mode_frequency(lengths, orders, speed)` | column vector |
| `room_constant` | `rm_acoustics_room_constant` | `ricemath.acoustics.room_constant(absorption_area, mean_coefficient)` | numeric array |
| `sabine_absorption_area` | `rm_acoustics_sabine_absorption_area` | `ricemath.acoustics.sabine_absorption_area(volume, reverberation_time, speed, attenuation)` | numeric array |
| `schroeder_frequency` | `rm_acoustics_schroeder_frequency` | `ricemath.acoustics.schroeder_frequency(reverberation_time, volume, speed)` | numeric array |
| `sos_filter` | `rm_acoustics_sos_filter` | `ricemath.acoustics.sos_filter(sos, state, input)` | column vector |
| `sos_response_db` | `rm_acoustics_sos_response_db` | `ricemath.acoustics.sos_response_db(sos, frequency, sample_rate)` | column vector |
| `speed_of_sound_humid_air` | `rm_acoustics_speed_of_sound_humid_air` | `ricemath.acoustics.speed_of_sound_humid_air(temperature, vapour_fraction)` | numeric array |
| `weighted_band_levels` | `rm_acoustics_weighted_band_levels` | `ricemath.acoustics.weighted_band_levels(weighting, fraction, first_index, band_levels)` | column vector |
| `weighted_total_level` | `rm_acoustics_weighted_total_level` | `ricemath.acoustics.weighted_total_level(weighting, fraction, first_index, band_levels)` | column vector |
| `weighting_filter` | `rm_acoustics_weighting_filter` | `ricemath.acoustics.weighting_filter(weighting, sample_rate)` | column vector |
| `highest_band_index` | `rm_acoustics_highest_band_index` | `ricemath.acoustics.highest_band_index(fraction, sample_rate)` | numeric array |
| `calibration_factor` | `rm_acoustics_calibration_factor` | `ricemath.acoustics.calibration_factor(samples, known_rms)` | numeric array |
| `calibration_level_u` | `rm_acoustics_calibration_level_u` | `ricemath.acoustics.calibration_level_u(calibration, calibration_u)` | numeric array |
| `band_bank_levels` | `rm_acoustics_band_bank_levels` | `ricemath.acoustics.band_bank_levels(energy, count, reference)` | column vector |
| `loudness_from_power` | `rm_acoustics_loudness_from_power` | `ricemath.acoustics.loudness_from_power(power)` | numeric array |
| `loudness_from_power_u` | `rm_acoustics_loudness_from_power_u` | `ricemath.acoustics.loudness_from_power_u(power, power_u)` | numeric array |
| `k_weighting_design` | `rm_acoustics_k_weighting_design` | `ricemath.acoustics.k_weighting_design(sample_rate)` | column vector |
| `segment_length` | `rm_acoustics_segment_length` | `ricemath.acoustics.segment_length(sample_rate)` | numeric array |
| `windowed_loudness` | `rm_acoustics_windowed_loudness` | `ricemath.acoustics.windowed_loudness(segments, window)` | column vector |
| `momentary_loudness_series` | `rm_acoustics_momentary_loudness_series` | `ricemath.acoustics.momentary_loudness_series(segments)` | column vector |
| `short_term_loudness_series` | `rm_acoustics_short_term_loudness_series` | `ricemath.acoustics.short_term_loudness_series(segments)` | column vector |
| `integrated_loudness` | `rm_acoustics_integrated_loudness` | `ricemath.acoustics.integrated_loudness(segments)` | numeric array |
| `band_bank_design` | `rm_acoustics_band_bank_design` | `ricemath.acoustics.band_bank_design(fraction, first_index, order, sample_rate, band_count)` | matrix, six columns |
| `band_bank_accumulate` | `rm_acoustics_band_bank_accumulate` | `ricemath.acoustics.band_bank_accumulate(order, sos, state, samples, calibration, energy)` | column vector of energies; second output error, third output state |
| `recording_band_levels` | `rm_acoustics_recording_band_levels` | `ricemath.acoustics.recording_band_levels(fraction, first_index, order, samples, sample_rate, calibration, reference, band_count)` | column vector of levels in dB |
| `weighted_energy_accumulate` | `rm_acoustics_weighted_energy_accumulate` | `ricemath.acoustics.weighted_energy_accumulate(sos, state, samples, calibration, energy)` | scalar energy; third output state; `sos` may be empty |
| `recording_total_level` | `rm_acoustics_recording_total_level` | `ricemath.acoustics.recording_total_level(weighting, samples, sample_rate, calibration, reference)` | scalar level in dB |
| `recording_level_series` | `rm_acoustics_recording_level_series` | `ricemath.acoustics.recording_level_series(weighting, samples, sample_rate, calibration, reference, time_constant)` | column vector of levels in dB |
| `channel_weights` | `rm_acoustics_channel_weights` | `ricemath.acoustics.channel_weights(layout)` | column vector of weights |
| `segment_powers` | `rm_acoustics_segment_powers` | `ricemath.acoustics.segment_powers(samples, weights, sample_rate, state)` | column vector of powers; third output state; one column of `samples` for each channel |
| `programme_loudness` | `rm_acoustics_programme_loudness` | `ricemath.acoustics.programme_loudness(layout, samples, sample_rate)` | scalar loudness in LUFS; one column of `samples` for each channel |

The nine recording and loudness functions in the table take matrices and state: a bad shape, such as the wrong number of columns of `samples`, throws `ricemath:acoustics:invalid_input`. Results are `double`, also for `single` input. `level_sum_and_distance` is not in the package: it gives a record of several results; the single functions that it joins are in this language. Use the C library or one of the other languages for it.

The table at the start of this part and the sections above also name the C export of each function. The C export has the name `rm_acoustics_` and then the function name, for example `rm_acoustics_wavelength`. The names of the functions above are: `air_density` (`rm_acoustics_air_density`), `characteristic_impedance_air` (`rm_acoustics_characteristic_impedance_air`), `speed_of_sound_air` (`rm_acoustics_speed_of_sound_air`), `wavelength` (`rm_acoustics_wavelength`), `band_edges` (`rm_acoustics_band_edges`), `band_index` (`rm_acoustics_band_index`), `exact_centre_frequency` (`rm_acoustics_exact_centre_frequency`), `centre_time` (`rm_acoustics_centre_time`), `clarity` (`rm_acoustics_clarity`), `definition` (`rm_acoustics_definition`), `amplitude_ratio_from_db` (`rm_acoustics_amplitude_ratio_from_db`), `db_difference` (`rm_acoustics_db_difference`), `db_from_amplitude_ratio` (`rm_acoustics_db_from_amplitude_ratio`), `db_from_power_ratio` (`rm_acoustics_db_from_power_ratio`), `db_mean` (`rm_acoustics_db_mean`), `db_sum` (`rm_acoustics_db_sum`), `power_ratio_from_db` (`rm_acoustics_power_ratio_from_db`), `decay_time` (`rm_acoustics_decay_time`), `decay_time_between` (`rm_acoustics_decay_time_between`), `schroeder_decay` (`rm_acoustics_schroeder_decay`), `equivalent_level` (`rm_acoustics_equivalent_level`), `exceedance_level` (`rm_acoustics_exceedance_level`), `exposure_level` (`rm_acoustics_exposure_level`), `exposure_level_from_leq` (`rm_acoustics_exposure_level_from_leq`), `critical_frequency` (`rm_acoustics_critical_frequency`), `mass_law_diffuse` (`rm_acoustics_mass_law_diffuse`), `mass_law_normal` (`rm_acoustics_mass_law_normal`), `absorption_area` (`rm_acoustics_absorption_area`), `eyring_reverberation_time` (`rm_acoustics_eyring_reverberation_time`), `mean_absorption_coefficient` (`rm_acoustics_mean_absorption_coefficient`), `millington_reverberation_time` (`rm_acoustics_millington_reverberation_time`), `sabine_reverberation_time` (`rm_acoustics_sabine_reverberation_time`), `a_weighting` (`rm_acoustics_a_weighting`), `c_weighting` (`rm_acoustics_c_weighting`), `frequency_weighting` (`rm_acoustics_frequency_weighting`).

## Errors

With one output, an error throws an exception. The identifier is `ricemath:acoustics:<kind>`, for example `ricemath:acoustics:invalid_input`. The message comes from the C library. The two kinds that you can see are:

- `invalid_input`: an input is outside its limits. Change the input that the message names.
- `no_value`: the inputs are valid, but no result exists. Change the inputs.

With two outputs, `[result, err] = ...`, the call does not throw. `result` is empty on error. `err` is a struct with the fields `status`, `code`, `kind_name`, `field`, `reason`, `set` and `message`. `err` is empty when the call is good.

```matlab
[value, err] = ricemath.acoustics.db_from_power_ratio(-1);
if ~isempty(err)
    fprintf('%s\n', err.message);
end
```

```text
invalid input ratio: must be finite and at least 0
```

MATLAB and Octave differ little here. Both use `try` and `catch`. In MATLAB the caught value is an `MException`. In Octave it is an `MException` object too, with the same `identifier` and `message` fields.

## Number types

- Each function takes `double` or `single` arrays. It returns the same class.
- An empty `single` array as an extra argument selects the single-precision function.
- A scalar input expands to the size of the other inputs.
- `ricemath.acoustics.version()` returns the version text of the C library.

## Uncertainty

Some functions accept a measured number: a scalar struct with the fields `value` and `std_dev`. The standard deviation has the unit of the value. For a temperature it is a temperature difference. You can mix plain numbers and structs in one call, in argument order. A plain number counts as an exact input. These are the same calls, side by side:

```matlab
plain = ricemath.acoustics.air_density(293.15, 101325);
r = ricemath.acoustics.air_density(struct('value', 293.15, 'std_dev', 0.5), ...
                                   struct('value', 101325, 'std_dev', 100));
disp(r.value); disp(r.std_dev); disp(r.gradient);
```

Plain calls do not change: they take numbers, return a number and give the same bits as before. A call with a struct returns a struct with `value`, `std_dev`, `gradient` and `unavailable`. `value` has the bits of the plain result. `gradient` is a row with the partial derivative for each real input, in argument order, also for an exact input. A struct array is an error.

The function treats the inputs as independent. The variance is the sum of the squared products of gradient and `std_dev`. For inputs that are correlated, use the gradient with your own correlation matrix `C`:

```matlab
u = [0.5, 100];
variance = (r.gradient .* u) * C * (r.gradient .* u)';
disp(sqrt(variance));
```

A negative, infinite or NaN `std_dev` raises an error that names `std_dev`. When the interval of two standard deviations around an input leaves the valid range of that input, you get the full result and the warning `ricemath:acoustics:near_limit`. Near a seam of the function, an output that cannot be given is NaN and the field `unavailable` tells why. If no output is left, the call raises an error.

A RiceMath Uncertain handle that is stored in plain doubles cannot be recognized: the call sees only numbers, so the correlations of the handle are lost. Pass the value and the `std_dev` in a struct instead.

## Accuracy

Each result has the same bits as the Rust function for the same inputs. The Octave test replays every row of the test data through the package and compares the result bits, the status code and the detail fields. The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json) lists the accuracy of each function that has reference rows against a reference worked out with 60 decimal digits. These checks describe the test data. They do not promise the same accuracy for every input.

## Release notes

Only changes that a user of the package can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

- **Unreleased (package version 0.1.1):** the package `ricemath.acoustics` has 63 functions. It is in no package registry. Build it from a checkout, as the Install section shows.
- The Rust crate `ricemath-acoustics` has the same functions. Its releases are 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07) on crates.io.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).

## Technical notes

This part is for people who maintain the binding.

- One MEX file (`matlab/src/mex_core.c`) calls the C library. The files in `matlab/generated` come from the C header. Run `python3 -I tools/matlab/gen_mex.py --check` to see that they match.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m`. `test_docs.m` checks this page.
- The gateway C file has a C lint step. `miss_hit` checks the MATLAB files. Running `checkcode` is a step for the owner.
- The gate does not build with MATLAB, because that needs a licence.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
