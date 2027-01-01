# ricemath-acoustics, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.


## Install

The C library is in this repository. It is in no package registry.
Build from a checkout with Rust 1.85 or later and a C99 compiler.
The header also works in C++11 and later.
The commands below target Linux. Other targets need their own linker options.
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

The shared library records only its short name (`libricemath_acoustics_capi.so` on Linux, `@rpath/libricemath_acoustics_capi.dylib` on macOS), so a program finds it through an rpath or a folder of the loader search path, not through the build folder.


Use this include line:

```c-declaration
#include "ricemath_acoustics.h"
```

## Quick start

Save either complete program as `prog.c`. Build it with an Install command.

```c
#include <stdio.h>
#include "ricemath_acoustics.h"

int main(void) {
    double levels[] = {90.0, 90.0};
    double out;
    rm_acoustics_error_detail detail;
    int32_t status = rm_acoustics_db_sum(levels, 2, &out, &detail);
    if (status != RM_ACOUSTICS_OK) return 1;
    printf("total %.2f dB\n", out);
    float levels_f32[] = {90.0f, 90.0f};
    float out_f32;
    status = rm_acoustics_db_sum_f32(levels_f32, 2, &out_f32, &detail);
    if (status != RM_ACOUSTICS_OK) return 1;
    printf("total float %.2f dB\n", (double)out_f32);
    return 0;
}
```

```text
total 93.01 dB
total float 93.01 dB
```

This program reports an invalid pressure:

```c
#include <stdio.h>
#include "ricemath_acoustics.h"

int main(void) {
    double out = -1.0;
    rm_acoustics_error_detail detail;
    int32_t status = rm_acoustics_air_density(300.0, -1.0, &out, &detail);
    printf("%s: %s: %s\n", rm_acoustics_error_kind_name(status),
           detail.field, detail.reason);
    printf("output unchanged: %.1f\n", out);
    return rm_acoustics_error_kind(status) == RM_ACOUSTICS_INVALID_INPUT ? 0 : 1;
}
```

```text
invalid_input: pressure: must be finite and greater than 0
output unchanged: -1.0
```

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
- **Definition:** the part of the sound energy that comes early, as a fraction from 0 to 1.
- **Centre time:** the average arrival time of the sound energy.
- **Transmission loss:** how many dB a wall removes from the sound that goes through it.
- **Mass law:** the rule that a heavier wall stops more sound.
- **Critical frequency:** the frequency where a thin plate lets more sound through than the mass law says.
- **Impedance:** how much the air resists the movement of sound. Its unit is the rayl.


## Functions

Each name links to its call and example. The short name is the function stem.

- [`rm_acoustics_db_from_power_ratio`](#db_from_power_ratio)
- [`rm_acoustics_db_from_amplitude_ratio`](#db_from_amplitude_ratio)
- [`rm_acoustics_power_ratio_from_db`](#power_ratio_from_db)
- [`rm_acoustics_amplitude_ratio_from_db`](#amplitude_ratio_from_db)
- [`rm_acoustics_db_sum`](#db_sum)
- [`rm_acoustics_db_mean`](#db_mean)
- [`rm_acoustics_db_difference`](#db_difference)
- [`rm_acoustics_speed_of_sound_air`](#speed_of_sound_air)
- [`rm_acoustics_air_density`](#air_density)
- [`rm_acoustics_characteristic_impedance_air`](#characteristic_impedance_air)
- [`rm_acoustics_wavelength`](#wavelength)
- [`rm_acoustics_mass_law_normal`](#mass_law_normal)
- [`rm_acoustics_mass_law_diffuse`](#mass_law_diffuse)
- [`rm_acoustics_critical_frequency`](#critical_frequency)
- [`rm_acoustics_exact_centre_frequency`](#exact_centre_frequency)
- [`rm_acoustics_band_edges`](#band_edges)
- [`rm_acoustics_band_index`](#band_index)
- [`rm_acoustics_a_weighting`](#a_weighting)
- [`rm_acoustics_c_weighting`](#c_weighting)
- [`rm_acoustics_frequency_weighting`](#frequency_weighting)
- [`rm_acoustics_equivalent_level`](#equivalent_level)
- [`rm_acoustics_exposure_level`](#exposure_level)
- [`rm_acoustics_exposure_level_from_leq`](#exposure_level_from_leq)
- [`rm_acoustics_exceedance_level`](#exceedance_level)
- [`rm_acoustics_absorption_area`](#absorption_area)
- [`rm_acoustics_mean_absorption_coefficient`](#mean_absorption_coefficient)
- [`rm_acoustics_sabine_reverberation_time`](#sabine_reverberation_time)
- [`rm_acoustics_eyring_reverberation_time`](#eyring_reverberation_time)
- [`rm_acoustics_millington_reverberation_time`](#millington_reverberation_time)
- [`rm_acoustics_schroeder_decay`](#schroeder_decay)
- [`rm_acoustics_decay_time`](#decay_time)
- [`rm_acoustics_decay_time_between`](#decay_time_between)
- [`rm_acoustics_clarity`](#clarity)
- [`rm_acoustics_definition`](#definition)
- [`rm_acoustics_centre_time`](#centre_time)
- [`rm_acoustics_molar_mass_humid_air`](#molar_mass_humid_air)
- [`rm_acoustics_heat_capacity_ratio_humid_air`](#heat_capacity_ratio_humid_air)
- [`rm_acoustics_speed_of_sound_humid_air`](#speed_of_sound_humid_air)
- [`rm_acoustics_humid_air_density`](#humid_air_density)
- [`rm_acoustics_band_filter`](#band_filter)
- [`rm_acoustics_exponential_mean_squares`](#exponential_mean_squares)
- [`rm_acoustics_max_time_weighted_level`](#max_time_weighted_level)
- [`rm_acoustics_peak_level`](#peak_level)
- [`rm_acoustics_daily_exposure_level`](#daily_exposure_level)
- [`rm_acoustics_noise_dose`](#noise_dose)
- [`rm_acoustics_allowed_duration`](#allowed_duration)
- [`rm_acoustics_dose_to_twa`](#dose_to_twa)
- [`rm_acoustics_sabine_absorption_area`](#sabine_absorption_area)
- [`rm_acoustics_eyring_mean_coefficient`](#eyring_mean_coefficient)
- [`rm_acoustics_room_constant`](#room_constant)
- [`rm_acoustics_critical_distance`](#critical_distance)
- [`rm_acoustics_direct_reverberant_level`](#direct_reverberant_level)
- [`rm_acoustics_schroeder_frequency`](#schroeder_frequency)
- [`rm_acoustics_rectangular_mode_frequency`](#rectangular_mode_frequency)
- [`rm_acoustics_mode_count`](#mode_count)
- [`rm_acoustics_modal_density`](#modal_density)
- [`rm_acoustics_mean_free_path`](#mean_free_path)
- [`rm_acoustics_fitzroy_reverberation_time`](#fitzroy_reverberation_time)
- [`rm_acoustics_weighting_filter`](#weighting_filter)
- [`rm_acoustics_sos_response_db`](#sos_response_db)
- [`rm_acoustics_sos_filter`](#sos_filter)
- [`rm_acoustics_weighted_band_levels`](#weighted_band_levels)
- [`rm_acoustics_weighted_total_level`](#weighted_total_level)
- [`rm_acoustics_highest_band_index`](#highest_band_index)
- [`rm_acoustics_calibration_factor`](#calibration_factor)
- [`rm_acoustics_calibration_level_u`](#calibration_level_u)
- [`rm_acoustics_band_bank_design`](#band_bank_design)
- [`rm_acoustics_band_bank_accumulate`](#band_bank_accumulate)
- [`rm_acoustics_band_bank_levels`](#band_bank_levels)
- [`rm_acoustics_recording_band_levels`](#recording_band_levels)
- [`rm_acoustics_weighted_energy_accumulate`](#weighted_energy_accumulate)
- [`rm_acoustics_recording_total_level`](#recording_total_level)
- [`rm_acoustics_recording_level_series`](#recording_level_series)
- [`rm_acoustics_channel_weights`](#channel_weights)
- [`rm_acoustics_k_weighting_design`](#k_weighting_design)
- [`rm_acoustics_segment_length`](#segment_length)
- [`rm_acoustics_segment_powers`](#segment_powers)
- [`rm_acoustics_loudness_from_power`](#loudness_from_power)
- [`rm_acoustics_loudness_from_power_u`](#loudness_from_power_u)
- [`rm_acoustics_windowed_loudness`](#windowed_loudness)
- [`rm_acoustics_momentary_loudness_series`](#momentary_loudness_series)
- [`rm_acoustics_short_term_loudness_series`](#short_term_loudness_series)
- [`rm_acoustics_integrated_loudness`](#integrated_loudness)
- [`rm_acoustics_programme_loudness`](#programme_loudness)
- [`rm_acoustics_level_sum_and_distance`](#level_sum_and_distance)
- [`rm_acoustics_error_kind`](#error_kind)
- [`rm_acoustics_error_kind_name`](#error_kind_name)
- [`rm_acoustics_version`](#version)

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


Array pointers must be nonnull even for zero length. Nonnull pointers must
be aligned and valid for the stated number of initialized, contiguous elements.
Lengths count elements, not bytes. Required input arrays must be nonempty;
area and coefficient lengths must match. Each function below gives its numeric input rules.
Output pointers and mutable buffers must be writable and must not overlap
input arrays or each other. The caller retains ownership of every buffer.

Scalar outputs are written once on success and remain unchanged on error.
`exceedance_level` sorts valid levels largest first in place.
`schroeder_decay` requires `out_len >= impulse_len`, writes only `impulse_len`
elements, and leaves any extra elements unchanged. A trailing zero-energy
tail can produce negative infinity in the curve.
Decay-time functions require `scratch_len >= impulse_len`; scratch may change
even on error. Check the returned code before using a result.


The examples below are function bodies. Put a short example inside `int main(void)`
and include `<stdio.h>`, `<math.h>` and `"ricemath_acoustics.h"`.
Check the status before you use an output. Examples print six decimal places.
For arrays, examples print the first three values.
A second-order section (SOS) is one filter stage with six coefficients.
SOS lengths count rows of six scalars. State lengths count rows of two scalars.

### db_from_power_ratio

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**Call:**

```c-declaration
int32_t rm_acoustics_db_from_power_ratio(double ratio, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_power_ratio_f32(float ratio, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `double` | 1 | power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the level in dB. The output type is `double *`.

**Errors:** The ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_db_from_power_ratio(10.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
10.000000
```

**Method:** It computes 10 times the base-10 logarithm of the ratio.

### db_from_amplitude_ratio

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**Call:**

```c-declaration
int32_t rm_acoustics_db_from_amplitude_ratio(double ratio, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_amplitude_ratio_f32(float ratio, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `double` | 1 | amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the level in dB. The output type is `double *`.

**Errors:** The ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_db_from_amplitude_ratio(10.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
20.000000
```

**Method:** It computes 20 times the base-10 logarithm of the ratio.

### power_ratio_from_db

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**Call:**

```c-declaration
int32_t rm_acoustics_power_ratio_from_db(double level, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_power_ratio_from_db_f32(float level, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `double` | dB | a level in dB. Finite. A negative level is allowed. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the power ratio, no unit. The output type is `double *`.

**Errors:** The level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_power_ratio_from_db(60.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1000000.000000
```

**Method:** It computes 10 to the power of the level divided by 10.

### amplitude_ratio_from_db

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**Call:**

```c-declaration
int32_t rm_acoustics_amplitude_ratio_from_db(double level, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_amplitude_ratio_from_db_f32(float level, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `double` | dB | a level in dB. Finite. A negative level is allowed. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the amplitude ratio, no unit. The output type is `double *`.

**Errors:** The level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_amplitude_ratio_from_db(60.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1000.000000
```

**Method:** It computes 10 to the power of the level divided by 20.

### db_sum

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**Call:**

```c-declaration
int32_t rm_acoustics_db_sum(const double *levels, size_t levels_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_sum_f32(const float *levels, size_t levels_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `const double *` | dB | a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `levels_len` | `size_t` | elements | Number of levels elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the total level in dB. The output type is `double *`.

**Errors:** The list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double levels[3] = {60.0, 65.0, 70.0};
double out = {0};
int32_t status = rm_acoustics_db_sum(levels, 3, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
71.511331
```

**Method:** It adds the energies of the levels and turns the sum back into dB.

### db_mean

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**Call:**

```c-declaration
int32_t rm_acoustics_db_mean(const double *levels, size_t levels_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_mean_f32(const float *levels, size_t levels_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `const double *` | dB | a list of levels in dB with the same reference. At least one value. Each value is finite. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `levels_len` | `size_t` | elements | Number of levels elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the mean level in dB. The output type is `double *`.

**Errors:** The list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double levels[3] = {60.0, 65.0, 70.0};
double out = {0};
int32_t status = rm_acoustics_db_mean(levels, 3, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
66.740119
```

**Method:** It takes the mean of the energies of the levels and turns it back into dB.

### db_difference

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**Call:**

```c-declaration
int32_t rm_acoustics_db_difference(double total, double background, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_difference_f32(float total, float background, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total` | `double` | dB | the level of source and background together, in dB. Finite. | Use the range stated in Meaning. |
| `background` | `double` | dB | the level of the background alone, in dB. Finite. It must be lower than `total`. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the level of the source alone, in dB. The output type is `double *`.

**Errors:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_db_difference(63.0, 50.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
62.776693
```

**Method:** It subtracts the energy of the background from the energy of the total.

### speed_of_sound_air

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**Call:**

```c-declaration
int32_t rm_acoustics_speed_of_sound_air(double temperature, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_air_f32(float temperature, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. speed of sound in metres per second (m/s). The output type is `double *`.

**Errors:** The temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_speed_of_sound_air(293.15, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
343.236166
```

**Method:** It uses the ideal-gas rule for dry air.

### air_density

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**Call:**

```c-declaration
int32_t rm_acoustics_air_density(double temperature, double pressure, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_air_density_f32(float temperature, float pressure, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | air temperature in kelvin (K). Finite and greater than 0. | Use the range stated in Meaning. |
| `pressure` | `double` | Pa | absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. density in kilograms per cubic metre (kg/m^3). The output type is `double *`.

**Errors:** The temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_air_density(293.15, 101325.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1.204089
```

**Method:** It uses the ideal-gas rule for dry air.

### characteristic_impedance_air

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**Call:**

```c-declaration
int32_t rm_acoustics_characteristic_impedance_air(double temperature, double pressure, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_characteristic_impedance_air_f32(float temperature, float pressure, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | air temperature in kelvin (K). Finite and greater than 0. | Use the range stated in Meaning. |
| `pressure` | `double` | Pa | absolute air pressure in pascal (Pa). Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. impedance in rayl (Pa s/m). The output type is `double *`.

**Errors:** The temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_characteristic_impedance_air(293.15, 101325.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
413.286868
```

**Method:** It multiplies the air density by the speed of sound.

### wavelength

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**Call:**

```c-declaration
int32_t rm_acoustics_wavelength(double speed, double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_wavelength_f32(float speed, float frequency, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `double` | m/s | speed of sound in m/s. Finite and greater than 0. | Use the range stated in Meaning. |
| `frequency` | `double` | Hz | frequency in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. wavelength in metres (m) when the inputs are in m/s and Hz. The output type is `double *`.

**Errors:** The speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_wavelength(343.0, 1000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.343000
```

**Method:** It divides the speed by the frequency.

### mass_law_normal

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**Call:**

```c-declaration
int32_t rm_acoustics_mass_law_normal(double surface_mass, double frequency, double impedance, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_normal_f32(float surface_mass, float frequency, float impedance, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `double` | kg/m^2 | mass of the wall for each square metre, in kg/m^2. Finite and greater than 0. | Use the range stated in Meaning. |
| `frequency` | `double` | Hz | frequency in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `impedance` | `double` | Pa s/m | impedance of the air in rayl. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. transmission loss in dB. The output type is `double *`.

**Errors:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_mass_law_normal(10.0, 1000.0, 413.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
37.624747
```

**Method:** It uses the mass law for a limp wall at normal incidence.

### mass_law_diffuse

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**Call:**

```c-declaration
int32_t rm_acoustics_mass_law_diffuse(double surface_mass, double frequency, double impedance, double limit_angle, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_diffuse_f32(float surface_mass, float frequency, float impedance, float limit_angle, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `double` | kg/m^2 | mass of the wall for each square metre, in kg/m^2. Finite and greater than 0. | Use the range stated in Meaning. |
| `frequency` | `double` | Hz | frequency in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `impedance` | `double` | Pa s/m | impedance of the air in rayl. Finite and greater than 0. | Use the range stated in Meaning. |
| `limit_angle` | `double` | rad | the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. transmission loss in dB. The output type is `double *`.

**Errors:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_mass_law_diffuse(10.0, 1000.0, 413.0, 1.4, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
32.008483
```

**Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### critical_frequency

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

**Call:**

```c-declaration
int32_t rm_acoustics_critical_frequency(double speed, double thickness, double young_modulus, double density, double poisson_ratio, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_frequency_f32(float speed, float thickness, float young_modulus, float density, float poisson_ratio, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `double` | m/s | speed of sound in the air, in m/s. Finite and greater than 0. | Use the range stated in Meaning. |
| `thickness` | `double` | m | plate thickness in metres (not millimetres). Finite and greater than 0. | Use the range stated in Meaning. |
| `young_modulus` | `double` | Pa | stiffness of the material in pascal (Pa). Finite and greater than 0. | Use the range stated in Meaning. |
| `density` | `double` | kg/m^3 | density of the material in kg/m^3. Finite and greater than 0. | Use the range stated in Meaning. |
| `poisson_ratio` | `double` | 1 | how much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the critical frequency in Hz. The output type is `double *`.

**Errors:** an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_critical_frequency(343.0, 0.006, 7e10, 2500.0, 0.22, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1992.947900
```

**Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### exact_centre_frequency

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**Call:**

```c-declaration
int32_t rm_acoustics_exact_centre_frequency(uint32_t fraction, int32_t index, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exact_centre_frequency_f32(uint32_t fraction, int32_t index, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | 1 | the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more. | Use the range stated in Meaning. |
| `index` | `int32_t` | 1 | the band number. Any whole number. Band 0 is at or near 1000 Hz. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the exact centre frequency in Hz. The output type is `double *`.

**Errors:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_exact_centre_frequency(3, 0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1000.000000
```

**Method:** It uses the base-10 octave ratio from 1000 Hz.

### band_edges

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**Call:**

```c-declaration
int32_t rm_acoustics_band_edges(uint32_t fraction, int32_t index, rm_acoustics_band *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_edges_f32(uint32_t fraction, int32_t index, rm_acoustics_band_f32 *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | 1 | the band size as a part of an octave. A whole number of 1 or more. | Use the range stated in Meaning. |
| `index` | `int32_t` | 1 | the band number. Any whole number. | Use the range stated in Meaning. |
| `out` | `rm_acoustics_band *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. a band with three values in Hz: `lower`, `centre` and `upper`. The output type is `rm_acoustics_band *`. Fields `lower`, `centre` and `upper` are the lower edge, centre and upper edge in Hz.

**Errors:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
rm_acoustics_band out = {0};
int32_t status = rm_acoustics_band_edges(3, 0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f %.6f %.6f\n", out.lower, out.centre, out.upper);
```

```text
891.250938 1000.000000 1122.018454
```

**Method:** It puts the edges half a band below and above the exact centre frequency.

### band_index

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**Call:**

```c-declaration
int32_t rm_acoustics_band_index(uint32_t fraction, double frequency, int32_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_index_f32(uint32_t fraction, float frequency, int32_t *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | 1 | the band size as a part of an octave. A whole number of 1 or more. | Use the range stated in Meaning. |
| `frequency` | `double` | Hz | the frequency in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `int32_t *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the band number, a whole number. The output type is `int32_t *`.

**Errors:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
int32_t out = {0};
int32_t status = rm_acoustics_band_index(3, 1000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%d\n", (int)out);
```

```text
0
```

**Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### a_weighting

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**Call:**

```c-declaration
int32_t rm_acoustics_a_weighting(double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_a_weighting_f32(float frequency, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `double` | Hz | frequency in Hz (not radians for each second). Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. The output type is `double *`.

**Errors:** The frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_a_weighting(1000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.000344
```

**Method:** It uses the standard A curve with four fixed pole frequencies.

### c_weighting

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**Call:**

```c-declaration
int32_t rm_acoustics_c_weighting(double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_c_weighting_f32(float frequency, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `double` | Hz | frequency in Hz (not radians for each second). Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. The output type is `double *`.

**Errors:** The frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_c_weighting(1000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.000098
```

**Method:** It uses the standard C curve with two fixed pole frequencies.

### frequency_weighting

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

**Call:**

```c-declaration
int32_t rm_acoustics_frequency_weighting(int32_t weighting, double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_frequency_weighting_f32(int32_t weighting, float frequency, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `int32_t` | code | `A`, `C` or `Z`. | Use the range stated in Meaning. |
| `frequency` | `double` | Hz | frequency in Hz. Finite and greater than 0. This is also true for Z. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the correction in dB. For Z it is exactly 0. The output type is `double *`.

**Errors:** The frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_frequency_weighting(RM_ACOUSTICS_WEIGHTING_A, 1000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.000344
```

**Method:** It calls the A function, the C function or returns 0 for Z.

---

### equivalent_level

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**Call:**

```c-declaration
int32_t rm_acoustics_equivalent_level(const double *pressures, size_t pressures_len, double reference, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_equivalent_level_f32(const float *pressures, size_t pressures_len, float reference, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `const double *` | Pa | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `pressures_len` | `size_t` | elements | Number of pressures elements | Must fit the supplied storage; see the buffer rules above. |
| `reference` | `double` | Pa | the reference pressure, in the same unit. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the level (Leq) in dB. The output type is `double *`.

**Errors:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double pressures[3] = {0.01, -0.02, 0.01};
double out = {0};
int32_t status = rm_acoustics_equivalent_level(pressures, 3, 0.00002, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
56.989700
```

**Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### exposure_level

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**Call:**

```c-declaration
int32_t rm_acoustics_exposure_level(const double *pressures, size_t pressures_len, double sample_rate, double reference, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exposure_level_f32(const float *pressures, size_t pressures_len, float sample_rate, float reference, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `const double *` | Pa | sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `pressures_len` | `size_t` | elements | Number of pressures elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | samples each second, in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `reference` | `double` | Pa | the reference pressure, in the same unit. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the sound exposure level (SEL) in dB. The output type is `double *`.

**Errors:** `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double pressures[3] = {0.01, -0.02, 0.01};
double out = {0};
int32_t status = rm_acoustics_exposure_level(pressures, 3, 48000.0, 0.00002, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
14.948500
```

**Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### exposure_level_from_leq

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**Call:**

```c-declaration
int32_t rm_acoustics_exposure_level_from_leq(double leq, double duration, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exposure_level_from_leq_f32(float leq, float duration, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leq` | `double` | dB | the average level in dB. Finite. | Use the range stated in Meaning. |
| `duration` | `double` | s | the time of the event in seconds. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the sound exposure level in dB. The output type is `double *`.

**Errors:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_exposure_level_from_leq(70.0, 10.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
80.000000
```

**Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### exceedance_level

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**Call:**

```c-declaration
int32_t rm_acoustics_exceedance_level(double *levels, size_t levels_len, double percent, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exceedance_level_f32(float *levels, size_t levels_len, float percent, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `double *` | dB | a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `levels_len` | `size_t` | elements | Number of levels elements | Must fit the supplied storage; see the buffer rules above. |
| `percent` | `double` | % | the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the level in dB. The output type is `double *`.

**Errors:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case. Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double levels[3] = {60.0, 65.0, 70.0};
double out = {0};
int32_t status = rm_acoustics_exceedance_level(levels, 3, 10.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f; sorted %.6f %.6f %.6f\n", out, levels[0], levels[1], levels[2]);
```

```text
70.000000; sorted 70.000000 65.000000 60.000000
```

**Method:** It sorts the levels and picks the one at the nearest rank.

### absorption_area

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**Call:**

```c-declaration
int32_t rm_acoustics_absorption_area(const double *areas, size_t areas_len, const double *coefficients, size_t coefficients_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_absorption_area_f32(const float *areas, size_t areas_len, const float *coefficients, size_t coefficients_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `const double *` | 1 | the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `areas_len` | `size_t` | elements | Number of areas elements | Must fit the supplied storage; see the buffer rules above. |
| `coefficients` | `const double *` | 1 | the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `coefficients_len` | `size_t` | elements | Number of coefficients elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the absorption area in the same unit as the areas (for example m^2). The output type is `double *`.

**Errors:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double areas[3] = {60.0, 80.0, 60.0};
double coefficients[3] = {0.1, 0.2, 0.3};
double out = {0};
int32_t status = rm_acoustics_absorption_area(areas, 3, coefficients, 3, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
40.000000
```

**Method:** It multiplies each area by its coefficient and adds the results.

### mean_absorption_coefficient

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**Call:**

```c-declaration
int32_t rm_acoustics_mean_absorption_coefficient(const double *areas, size_t areas_len, const double *coefficients, size_t coefficients_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mean_absorption_coefficient_f32(const float *areas, size_t areas_len, const float *coefficients, size_t coefficients_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `const double *` | 1 | the area of each surface, in one unit. At least one value. Each value is finite and 0 or more. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `areas_len` | `size_t` | elements | Number of areas elements | Must fit the supplied storage; see the buffer rules above. |
| `coefficients` | `const double *` | 1 | the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `coefficients_len` | `size_t` | elements | Number of coefficients elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the mean coefficient, from 0 to 1, no unit. The output type is `double *`.

**Errors:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double areas[3] = {60.0, 80.0, 60.0};
double coefficients[3] = {0.1, 0.2, 0.3};
double out = {0};
int32_t status = rm_acoustics_mean_absorption_coefficient(areas, 3, coefficients, 3, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.200000
```

**Method:** It divides the absorption area by the total area.

### sabine_reverberation_time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**Call:**

```c-declaration
int32_t rm_acoustics_sabine_reverberation_time(double volume, double absorption_area, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_reverberation_time_f32(float volume, float absorption_area, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | room volume in m^3. Finite and greater than 0. | Use the range stated in Meaning. |
| `absorption_area` | `double` | m^2 | absorption area in m^2. Finite and 0 or more. | Use the range stated in Meaning. |
| `speed` | `double` | m/s | speed of sound in m/s. Finite and greater than 0. | Use the range stated in Meaning. |
| `attenuation` | `double` | 1/m | how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. reverberation time in seconds. The output type is `double *`.

**Errors:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_sabine_reverberation_time(150.0, 30.0, 343.0, 0.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.805569
```

**Method:** It uses the Sabine formula.

### eyring_reverberation_time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**Call:**

```c-declaration
int32_t rm_acoustics_eyring_reverberation_time(double volume, double surface_area, double mean_coefficient, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_reverberation_time_f32(float volume, float surface_area, float mean_coefficient, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | room volume in m^3. Finite and greater than 0. | Use the range stated in Meaning. |
| `surface_area` | `double` | m^2 | total area of all room surfaces in m^2. Finite and greater than 0. | Use the range stated in Meaning. |
| `mean_coefficient` | `double` | 1 | mean absorption coefficient. Finite and from 0 to 1. | Use the range stated in Meaning. |
| `speed` | `double` | m/s | speed of sound in m/s. Finite and greater than 0. | Use the range stated in Meaning. |
| `attenuation` | `double` | 1/m | how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. reverberation time in seconds. A coefficient of 1 gives 0. The output type is `double *`.

**Errors:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_eyring_reverberation_time(150.0, 200.0, 0.15, 343.0, 0.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.743516
```

**Method:** It uses the Eyring formula.

### millington_reverberation_time

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**Call:**

```c-declaration
int32_t rm_acoustics_millington_reverberation_time(double volume, const double *areas, size_t areas_len, const double *coefficients, size_t coefficients_len, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_millington_reverberation_time_f32(float volume, const float *areas, size_t areas_len, const float *coefficients, size_t coefficients_len, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | room volume in m^3. Finite and greater than 0. | Use the range stated in Meaning. |
| `areas` | `const double *` | 1 | the area of each surface in m^2. At least one value. Each value is finite and 0 or more. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `areas_len` | `size_t` | elements | Number of areas elements | Must fit the supplied storage; see the buffer rules above. |
| `coefficients` | `const double *` | 1 | the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `coefficients_len` | `size_t` | elements | Number of coefficients elements | Must fit the supplied storage; see the buffer rules above. |
| `speed` | `double` | m/s | speed of sound in m/s. Finite and greater than 0. | Use the range stated in Meaning. |
| `attenuation` | `double` | 1/m | how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. reverberation time in seconds. The output type is `double *`.

**Errors:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double areas[3] = {60.0, 80.0, 60.0};
double coefficients[3] = {0.1, 0.2, 0.3};
double out = {0};
int32_t status = rm_acoustics_millington_reverberation_time(150.0, areas, 3, coefficients, 3, 343.0, 0.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.530287
```

**Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### schroeder_decay

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**Call:**

```c-declaration
int32_t rm_acoustics_schroeder_decay(const double *impulse, size_t impulse_len, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_schroeder_decay_f32(const float *impulse, size_t impulse_len, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | 1 | the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `impulse_len` | `size_t` | elements | Number of impulse elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `out_len` | `size_t` | elements | Number of out elements | Must fit the supplied storage; see the buffer rules above. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise. The output type is `double *`.

**Errors:** `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double impulse[256];
for (size_t i = 0; i < 256; ++i) impulse[i] = exp(-0.03 * (double)i);
double out[256] = {0};
int32_t status = rm_acoustics_schroeder_decay(impulse, 256, out, 256, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f %.6f %.6f\n", out[0], out[1], out[2]);
```

```text
0.000000 -0.260577 -0.521153
```

**Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### decay_time

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

Withdrawn: this function gives an error and no value. See docs/WITHDRAWN.md.

**Call:**

```c-declaration
int32_t rm_acoustics_decay_time(const double *impulse, size_t impulse_len, double sample_rate, int32_t range, double *scratch, size_t scratch_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_decay_time_f32(const float *impulse, size_t impulse_len, float sample_rate, int32_t range, float *scratch, size_t scratch_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | 1 | the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `impulse_len` | `size_t` | elements | Number of impulse elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | samples each second, in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `range` | `int32_t` | code | `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB). | Use the range stated in Meaning. |
| `scratch` | `double *` | dB | Caller-owned work buffer | Required; at least impulse_len values; may change on error. |
| `scratch_len` | `size_t` | elements | Number of scratch elements | At least impulse_len. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the reverberation time in seconds. The output type is `double *`.

**Errors:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### decay_time_between

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**Call:**

```c-declaration
int32_t rm_acoustics_decay_time_between(const double *impulse, size_t impulse_len, double sample_rate, double start_db, double end_db, double *scratch, size_t scratch_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_decay_time_between_f32(const float *impulse, size_t impulse_len, float sample_rate, float start_db, float end_db, float *scratch, size_t scratch_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | 1 | the impulse response, a list of samples. At least one value. Each value is finite. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `impulse_len` | `size_t` | elements | Number of impulse elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | samples each second, in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `start_db` | `double` | dB | the level where the fit starts, in dB. Finite and 0 or less. | Use the range stated in Meaning. |
| `end_db` | `double` | dB | the level where the fit ends, in dB. Finite and lower than `start_db`. | Use the range stated in Meaning. |
| `scratch` | `double *` | dB | Caller-owned work buffer | Required; at least impulse_len values; may change on error. |
| `scratch_len` | `size_t` | elements | Number of scratch elements | At least impulse_len. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the reverberation time in seconds. The output type is `double *`.

**Errors:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double impulse[256];
for (size_t i = 0; i < 256; ++i) impulse[i] = exp(-0.03 * (double)i);
double scratch[256];
double out = {0};
int32_t status = rm_acoustics_decay_time_between(impulse, 256, 1000.0, -5.0, -25.0, scratch, 256, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.230256
```

**Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### clarity

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**Call:**

```c-declaration
int32_t rm_acoustics_clarity(const double *impulse, size_t impulse_len, double sample_rate, double early_time, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_clarity_f32(const float *impulse, size_t impulse_len, float sample_rate, float early_time, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | 1 | the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `impulse_len` | `size_t` | elements | Number of impulse elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | samples each second, in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `early_time` | `double` | s | the end of the early part, in seconds (not milliseconds). Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the clarity in dB. The output type is `double *`.

**Errors:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double impulse[256];
for (size_t i = 0; i < 256; ++i) impulse[i] = exp(-0.03 * (double)i);
double out = {0};
int32_t status = rm_acoustics_clarity(impulse, 256, 1000.0, 0.05, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
12.807062
```

**Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### definition

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**Call:**

```c-declaration
int32_t rm_acoustics_definition(const double *impulse, size_t impulse_len, double sample_rate, double early_time, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_definition_f32(const float *impulse, size_t impulse_len, float sample_rate, float early_time, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | 1 | the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `impulse_len` | `size_t` | elements | Number of impulse elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | samples each second, in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `early_time` | `double` | s | the end of the early part, in seconds. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. a fraction from 0 to 1. It is not a percent. The output type is `double *`.

**Errors:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double impulse[256];
for (size_t i = 0; i < 256; ++i) impulse[i] = exp(-0.03 * (double)i);
double out = {0};
int32_t status = rm_acoustics_definition(impulse, 256, 1000.0, 0.05, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.950213
```

**Method:** It divides the early energy by the total energy.

### centre_time

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**Call:**

```c-declaration
int32_t rm_acoustics_centre_time(const double *impulse, size_t impulse_len, double sample_rate, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_centre_time_f32(const float *impulse, size_t impulse_len, float sample_rate, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | 1 | the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound. | Use the range stated in Meaning. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `impulse_len` | `size_t` | elements | Number of impulse elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | samples each second, in Hz. Finite and greater than 0. | Use the range stated in Meaning. |
| `out` | `double *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. the centre time in seconds. The output type is `double *`.

**Errors:** `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value). Correct the named input or use inputs with a representable result. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double impulse[256];
for (size_t i = 0; i < 256; ++i) impulse[i] = exp(-0.03 * (double)i);
double out = {0};
int32_t status = rm_acoustics_centre_time(impulse, 256, 1000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.016172
```

**Method:** It weights each sample time by the sample energy and divides by the total energy.

### molar_mass_humid_air

**In plain words:** Tells you the mass of one mole of a dry-air and water-vapour mixture.

**Call:**

```c-declaration
int32_t rm_acoustics_molar_mass_humid_air(double vapour_fraction, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_molar_mass_humid_air_f32(float vapour_fraction, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vapour_fraction` | `double` | 1 | vapour fraction | Finite; 0 to 1. |
| `out` | `double *` | kg/mol | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the molar mass humid air result in kg/mol to `out`. The output type is `double *`.

**Errors:** `invalid_input`: vapour_fraction is not finite or is outside 0 to 1. Supply a mole fraction in that range. `no_value`: the mixture result is not finite; use a representable input. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_molar_mass_humid_air(0.01, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.028855
```

**Method:** It adds the component molar masses in proportion to their mole fractions.

### heat_capacity_ratio_humid_air

**In plain words:** Tells you the ratio of the two heat capacities of humid air.

**Call:**

```c-declaration
int32_t rm_acoustics_heat_capacity_ratio_humid_air(double vapour_fraction, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_heat_capacity_ratio_humid_air_f32(float vapour_fraction, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vapour_fraction` | `double` | 1 | vapour fraction | Finite; 0 to 1. |
| `out` | `double *` | 1 | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the heat capacity ratio humid air result in 1 to `out`. The output type is `double *`.

**Errors:** `invalid_input`: vapour_fraction is not finite or is outside 0 to 1. Supply a mole fraction in that range. `no_value`: the heat-capacity ratio is not finite; use a representable input. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_heat_capacity_ratio_humid_air(0.01, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1.399202
```

**Method:** It divides the mixture heat capacity at constant pressure by that at constant volume.

### speed_of_sound_humid_air

**In plain words:** Tells you how fast sound moves in a dry-air and water-vapour mixture.

**Call:**

```c-declaration
int32_t rm_acoustics_speed_of_sound_humid_air(double temperature, double vapour_fraction, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_humid_air_f32(float temperature, float vapour_fraction, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | temperature | Finite and greater than 0. |
| `vapour_fraction` | `double` | 1 | vapour fraction | Finite; 0 to 1. |
| `out` | `double *` | m/s | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the speed of sound humid air result in m/s to `out`. The output type is `double *`.

**Errors:** `invalid_input`: temperature is not finite and positive, or vapour_fraction is outside 0 to 1 or not finite. Correct the named value. `no_value`: the speed is not finite; reduce the temperature or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_speed_of_sound_humid_air(293.15, 0.01, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
343.788694
```

**Method:** It uses the ideal-gas sound-speed formula with mixture properties.

### humid_air_density

**In plain words:** Tells you the mass of a cubic metre of humid air.

**Call:**

```c-declaration
int32_t rm_acoustics_humid_air_density(double temperature, double pressure, double vapour_fraction, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_humid_air_density_f32(float temperature, float pressure, float vapour_fraction, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | temperature | Finite and greater than 0. |
| `pressure` | `double` | Pa | pressure | Finite and greater than 0. |
| `vapour_fraction` | `double` | 1 | vapour fraction | Finite; 0 to 1. |
| `out` | `double *` | kg/m^3 | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the humid air density result in kg/m^3 to `out`. The output type is `double *`.

**Errors:** `invalid_input`: temperature or pressure is not finite and positive, or vapour_fraction is not finite or is outside 0 to 1. Correct the named value. `no_value`: the density is not finite; use less extreme pressure and temperature. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_humid_air_density(293.15, 101325.0, 0.01, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1.199537
```

**Method:** It uses the ideal-gas density formula with the mixture molar mass.

### band_filter

**In plain words:** Makes a filter that keeps one frequency band and reduces sound outside it.

**Call:**

```c-declaration
int32_t rm_acoustics_band_filter(uint32_t fraction, int32_t index, uint32_t order, double sample_rate, double *sos, size_t sos_len, size_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_filter_f32(uint32_t fraction, int32_t index, uint32_t order, float sample_rate, float *sos, size_t sos_len, size_t *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | 1 | fraction | 1 to UINT32_MAX. |
| `index` | `int32_t` | 1 | index | INT32_MIN to INT32_MAX. |
| `order` | `uint32_t` | 1 | order | 1 to 4. |
| `sample_rate` | `double` | Hz | sample rate | Finite and greater than twice the upper band edge. |
| `sos` | `double *` | 1 | sos | Writable caller-owned storage for at least order rows. Nonnull. |
| `sos_len` | `size_t` | rows | Number of six-coefficient rows | Must fit the supplied storage. |
| `out` | `size_t *` | section count | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes filter coefficients to `sos` and their section count to `out`. The output type is `size_t *`. `out` gives the row count. Each SOS row holds `[b0, b1, b2, 1, a1, a2]`; rows after the written ones stay unchanged.

**Errors:** `invalid_input`: fraction is zero, order is outside 1 to 4, sample_rate is not finite and positive or is at most twice the upper edge, or sos has fewer than order rows. Correct the band, rate or buffer. `no_value`: a band edge or coefficient cannot be represented; use a less extreme band or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double sos[18] = {0};
size_t out = {0};
int32_t status = rm_acoustics_band_filter(3, 0, 2, 48000.0, sos, 2, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu sections; first b0 %.6f\n", out, sos[0]);
```

```text
2 sections; first b0 0.000223
```

**Method:** It uses a bilinear transform of a Butterworth filter with adjusted band edges.

### exponential_mean_squares

**In plain words:** Smooths squared pressure samples over time, as a sound level meter does.

**Call:**

```c-declaration
int32_t rm_acoustics_exponential_mean_squares(const double *pressures, size_t pressures_len, double sample_rate, double time_constant, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exponential_mean_squares_f32(const float *pressures, size_t pressures_len, float sample_rate, float time_constant, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `const double *` | Pa | pressures | Finite; nonempty. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `pressures_len` | `size_t` | elements | Number of pressures elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | sample rate | Finite and greater than 0. |
| `time_constant` | `double` | s | time constant | Finite and greater than 0. |
| `out` | `double *` | Pa^2 | Caller-owned result storage | Required; at least pressures_len writable values; no overlap. |
| `out_len` | `size_t` | elements | Number of out elements | At least pressures_len. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the mean-square pressure after each sample to `out`, in Pa^2 for Pa inputs. The output type is `double *`.

**Errors:** `invalid_input`: pressures is empty or not finite, sample_rate or time_constant is not finite and positive, or out is too short. Correct the named input or buffer. `no_value`: a mean square overflows; reduce the pressure scale or use double precision. Earlier output may already have changed. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double pressures[3] = {0.01, -0.02, 0.01};
double out[3] = {0};
int32_t status = rm_acoustics_exponential_mean_squares(pressures, 3, 48000.0, 0.125, out, 3, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f %.6f %.6f\n", out[0], out[1], out[2]);
```

```text
0.000000 0.000000 0.000000
```

**Method:** It uses an exponential average that starts at zero.

### max_time_weighted_level

**In plain words:** Tells you the highest level after time averaging of a pressure signal.

**Call:**

```c-declaration
int32_t rm_acoustics_max_time_weighted_level(const double *pressures, size_t pressures_len, double sample_rate, double time_constant, double reference, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_max_time_weighted_level_f32(const float *pressures, size_t pressures_len, float sample_rate, float time_constant, float reference, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `const double *` | Pa | pressures | Finite; nonempty. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `pressures_len` | `size_t` | elements | Number of pressures elements | Must fit the supplied storage; see the buffer rules above. |
| `sample_rate` | `double` | Hz | sample rate | Finite and greater than 0. |
| `time_constant` | `double` | s | time constant | Finite and greater than 0. |
| `reference` | `double` | Pa | reference | Finite and greater than 0. |
| `out` | `double *` | dB | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the max time weighted level result in dB to `out`. The output type is `double *`.

**Errors:** `invalid_input`: pressures is empty or not finite, or sample_rate, time_constant or reference is not finite and positive. Correct the named input. `no_value`: the largest mean square is zero or the result is not finite. Supply a nonzero signal or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double pressures[3] = {0.01, -0.02, 0.01};
double out = {0};
int32_t status = rm_acoustics_max_time_weighted_level(pressures, 3, 48000.0, 0.125, 0.00002, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
23.978314
```

**Method:** It converts the largest exponential mean square to a level.

### peak_level

**In plain words:** Tells you the level of the largest pressure sample, without time averaging.

**Call:**

```c-declaration
int32_t rm_acoustics_peak_level(const double *pressures, size_t pressures_len, double reference, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_peak_level_f32(const float *pressures, size_t pressures_len, float reference, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `const double *` | Pa | pressures | Finite; nonempty. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `pressures_len` | `size_t` | elements | Number of pressures elements | Must fit the supplied storage; see the buffer rules above. |
| `reference` | `double` | Pa | reference | Finite and greater than 0. |
| `out` | `double *` | dB | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the peak level result in dB to `out`. The output type is `double *`.

**Errors:** `invalid_input`: pressures is empty or not finite, or reference is not finite and positive. Correct the signal or reference. `no_value`: all pressures are zero or the level is not finite. Supply a nonzero signal or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double pressures[3] = {0.01, -0.02, 0.01};
double out = {0};
int32_t status = rm_acoustics_peak_level(pressures, 3, 0.00002, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
60.000000
```

**Method:** It computes 20 log10 of the largest absolute pressure divided by the reference.

### daily_exposure_level

**In plain words:** Combines noise levels and their durations into one daily exposure level.

**Call:**

```c-declaration
int32_t rm_acoustics_daily_exposure_level(const double *levels, size_t levels_len, const double *durations, size_t durations_len, double reference_duration, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_daily_exposure_level_f32(const float *levels, size_t levels_len, const float *durations, size_t durations_len, float reference_duration, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `const double *` | dB | levels | Finite; nonempty. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `levels_len` | `size_t` | elements | Number of levels elements | Must fit the supplied storage; see the buffer rules above. |
| `durations` | `const double *` | s | durations | Finite and at least 0; same nonzero length as levels. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `durations_len` | `size_t` | elements | Number of durations elements | Must fit the supplied storage; see the buffer rules above. |
| `reference_duration` | `double` | s | reference duration | Finite and greater than 0. |
| `out` | `double *` | dB | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the daily exposure level result in dB to `out`. The output type is `double *`.

**Errors:** `invalid_input`: levels or durations is empty, their lengths differ, a level is not finite, a duration is negative or not finite, or reference_duration is not finite and positive. Supply matching lists and valid durations. `no_value`: all durations are zero or the result is not finite. Supply positive exposure or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double levels[3] = {85.0, 88.0, 91.0};
double durations[3] = {3600.0, 7200.0, 3600.0};
double out = {0};
int32_t status = rm_acoustics_daily_exposure_level(levels, 3, durations, 3, 28800.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
85.497797
```

**Method:** It sums duration-weighted sound energies and divides by the reference duration.

### noise_dose

**In plain words:** Tells you the noise dose as a percent of a limit that you supply.

**Call:**

```c-declaration
int32_t rm_acoustics_noise_dose(const double *levels, size_t levels_len, const double *durations, size_t durations_len, double criterion_level, double criterion_duration, double exchange_rate, double threshold, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_noise_dose_f32(const float *levels, size_t levels_len, const float *durations, size_t durations_len, float criterion_level, float criterion_duration, float exchange_rate, float threshold, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `const double *` | dB | levels | Finite; nonempty. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `levels_len` | `size_t` | elements | Number of levels elements | Must fit the supplied storage; see the buffer rules above. |
| `durations` | `const double *` | s | durations | Finite and at least 0; same nonzero length as levels. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `durations_len` | `size_t` | elements | Number of durations elements | Must fit the supplied storage; see the buffer rules above. |
| `criterion_level` | `double` | dB | criterion level | Finite; negative values are allowed. |
| `criterion_duration` | `double` | s | criterion duration | Finite and greater than 0. |
| `exchange_rate` | `double` | dB | exchange rate | Finite and greater than 0. |
| `threshold` | `double` | dB | threshold | Finite; negative values are allowed. |
| `out` | `double *` | % | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the noise dose result in % to `out`. The output type is `double *`.

**Errors:** `invalid_input`: levels and durations are empty or unequal, levels or criterion_level or threshold is not finite, durations are negative or not finite, or criterion_duration or exchange_rate is not finite and positive. Correct the named input. `no_value`: no level reaches the threshold, selected durations give zero dose, or the result is not finite. Supply a nonzero selected exposure or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double levels[3] = {85.0, 88.0, 91.0};
double durations[3] = {3600.0, 7200.0, 3600.0};
double out = {0};
int32_t status = rm_acoustics_noise_dose(levels, 3, durations, 3, 85.0, 28800.0, 3.0, 80.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
112.500000
```

**Method:** It sums duration divided by allowed duration for levels at or above the threshold.

### allowed_duration

**In plain words:** Tells you the allowed time at a noise level for a rule that you supply.

**Call:**

```c-declaration
int32_t rm_acoustics_allowed_duration(double level, double criterion_level, double criterion_duration, double exchange_rate, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_allowed_duration_f32(float level, float criterion_level, float criterion_duration, float exchange_rate, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `double` | dB | level | Finite; negative values are allowed. |
| `criterion_level` | `double` | dB | criterion level | Finite; negative values are allowed. |
| `criterion_duration` | `double` | s | criterion duration | Finite and greater than 0. |
| `exchange_rate` | `double` | dB | exchange rate | Finite and greater than 0. |
| `out` | `double *` | duration unit | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the allowed duration result in duration unit to `out`. The output type is `double *`.

**Errors:** `invalid_input`: level or criterion_level is not finite, or criterion_duration or exchange_rate is not finite and positive. Correct the named input. `no_value`: duration is zero or not finite. Use less extreme levels or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_allowed_duration(60.0, 85.0, 28800.0, 3.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
9289145.916665
```

**Method:** It computes criterion_duration times 2 to the power of minus the level excess divided by the exchange rate.

### dose_to_twa

**In plain words:** Turns a percent noise dose into a time-weighted average level for your rule.

**Call:**

```c-declaration
int32_t rm_acoustics_dose_to_twa(double dose, double criterion_level, double exchange_rate, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_dose_to_twa_f32(float dose, float criterion_level, float exchange_rate, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dose` | `double` | % | dose | Finite and at least 0. |
| `criterion_level` | `double` | dB | criterion level | Finite; negative values are allowed. |
| `exchange_rate` | `double` | dB | exchange rate | Finite and greater than 0. |
| `out` | `double *` | dB | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the dose to twa result in dB to `out`. The output type is `double *`.

**Errors:** `invalid_input`: dose is negative or not finite, criterion_level is not finite, or exchange_rate is not finite and positive. Correct the named input. `no_value`: dose is zero or the level is not finite. Supply positive dose or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_dose_to_twa(100.0, 85.0, 3.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
85.000000
```

**Method:** It adds exchange_rate times log2(dose / 100) to criterion_level.

### sabine_absorption_area

**In plain words:** Tells you the absorption area needed for a target Sabine reverberation time.

**Call:**

```c-declaration
int32_t rm_acoustics_sabine_absorption_area(double volume, double reverberation_time, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_absorption_area_f32(float volume, float reverberation_time, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | volume | Finite and greater than 0. |
| `reverberation_time` | `double` | s | reverberation time | Finite and greater than 0. |
| `speed` | `double` | m/s | speed | Finite and greater than 0. |
| `attenuation` | `double` | 1/m | attenuation | Finite and at least 0. |
| `out` | `double *` | m^2 | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the sabine absorption area result in m^2 to `out`. The output type is `double *`.

**Errors:** `invalid_input`: volume, reverberation_time or speed is not finite and positive, or attenuation is negative or not finite. Correct the named input. `no_value`: air absorption alone exceeds the target decay, or the result is not finite. Choose a shorter target time or a representable model. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_sabine_absorption_area(150.0, 0.8, 343.0, 0.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
30.208842
```

**Method:** It solves the Sabine formula for surface absorption area after air absorption.

### eyring_mean_coefficient

**In plain words:** Tells you the mean absorption needed for a target Eyring reverberation time.

**Call:**

```c-declaration
int32_t rm_acoustics_eyring_mean_coefficient(double volume, double surface_area, double reverberation_time, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_mean_coefficient_f32(float volume, float surface_area, float reverberation_time, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | volume | Finite and greater than 0. |
| `surface_area` | `double` | m^2 | surface area | Finite and greater than 0. |
| `reverberation_time` | `double` | s | reverberation time | Finite and greater than 0. |
| `speed` | `double` | m/s | speed | Finite and greater than 0. |
| `attenuation` | `double` | 1/m | attenuation | Finite and at least 0. |
| `out` | `double *` | 1 | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the eyring mean coefficient result in 1 to `out`. The output type is `double *`.

**Errors:** `invalid_input`: volume, surface_area, reverberation_time or speed is not finite and positive, or attenuation is negative or not finite. Correct the named input. `no_value`: air absorption alone exceeds the target decay, or the result is not finite. Choose a shorter target time or a representable model. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_eyring_mean_coefficient(150.0, 200.0, 0.8, 343.0, 0.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.140190
```

**Method:** It solves the Eyring formula for the mean coefficient after air absorption.

### room_constant

**In plain words:** Tells you a room absorption measure for direct and reflected sound calculations.

**Call:**

```c-declaration
int32_t rm_acoustics_room_constant(double absorption_area, double mean_coefficient, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_room_constant_f32(float absorption_area, float mean_coefficient, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `absorption_area` | `double` | m^2 | absorption area | Finite and at least 0. |
| `mean_coefficient` | `double` | 1 | mean coefficient | Finite; 0 <= value < 1. |
| `out` | `double *` | m^2 | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the room constant result in m^2 to `out`. The output type is `double *`.

**Errors:** `invalid_input`: absorption_area is not finite and positive, or mean_coefficient is not finite or is outside [0, 1). Supply a positive area and a coefficient below 1. `no_value`: the result overflows. Use a less extreme model or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_room_constant(30.0, 0.15, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
35.294118
```

**Method:** It divides absorption area by one minus the mean coefficient.

### critical_distance

**In plain words:** Tells you where direct sound and reflected sound have equal energy.

**Call:**

```c-declaration
int32_t rm_acoustics_critical_distance(double directivity, double room_constant, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_distance_f32(float directivity, float room_constant, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `directivity` | `double` | 1 | directivity | Finite and greater than 0. |
| `room_constant` | `double` | m^2 | room constant | Finite and greater than 0. |
| `out` | `double *` | m | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the critical distance result in m to `out`. The output type is `double *`.

**Errors:** `invalid_input`: directivity or room_constant is not finite and positive. Correct the named input. `no_value`: the result is not finite. Use less extreme inputs or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_critical_distance(2.0, 35.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
1.180087
```

**Method:** It computes sqrt(directivity times room_constant divided by 16 pi).

### direct_reverberant_level

**In plain words:** Tells you the sound level at a distance from a source inside a room.

**Call:**

```c-declaration
int32_t rm_acoustics_direct_reverberant_level(double power_level, double directivity, double distance, double room_constant, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_direct_reverberant_level_f32(float power_level, float directivity, float distance, float room_constant, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power_level` | `double` | dB | power level | Finite and greater than 0. |
| `directivity` | `double` | 1 | directivity | Finite and greater than 0. |
| `distance` | `double` | m | distance | Finite and greater than 0. |
| `room_constant` | `double` | m^2 | room constant | Finite and greater than 0. |
| `out` | `double *` | dB | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the direct reverberant level result in dB to `out`. The output type is `double *`.

**Errors:** `invalid_input`: any input, including power_level, is not finite and positive. Correct the named input. `no_value`: the result is not finite. Use less extreme inputs or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_direct_reverberant_level(90.0, 2.0, 2.0, 35.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
81.877306
```

**Method:** It uses the Hopkins-Stryker formula to add direct and reflected sound energy.

### schroeder_frequency

**In plain words:** Estimates the frequency above which many room resonances overlap.

**Call:**

```c-declaration
int32_t rm_acoustics_schroeder_frequency(double reverberation_time, double volume, double speed, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_schroeder_frequency_f32(float reverberation_time, float volume, float speed, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `reverberation_time` | `double` | s | reverberation time | Finite and greater than 0. |
| `volume` | `double` | m^3 | volume | Finite and greater than 0. |
| `speed` | `double` | m/s | speed | Finite and greater than 0. |
| `out` | `double *` | Hz | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the schroeder frequency result in Hz to `out`. The output type is `double *`.

**Errors:** `invalid_input`: reverberation_time, volume or speed is not finite and positive. Correct the named input. `no_value`: the frequency is not finite. Use less extreme inputs or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_schroeder_frequency(0.8, 150.0, 343.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
152.863115
```

**Method:** It computes sqrt(speed cubed times reverberation_time divided by 4 ln(10) times volume).

### rectangular_mode_frequency

**In plain words:** Tells you one resonance frequency of a rectangular room.

**Call:**

```c-declaration
int32_t rm_acoustics_rectangular_mode_frequency(const double *lengths, size_t lengths_len, const uint32_t *orders, size_t orders_len, double speed, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_rectangular_mode_frequency_f32(const float *lengths, size_t lengths_len, const uint32_t *orders, size_t orders_len, float speed, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lengths` | `const double *` | m | lengths | Exactly three finite positive lengths. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `lengths_len` | `size_t` | elements | Number of lengths elements | Must fit the supplied storage; see the buffer rules above. |
| `orders` | `const uint32_t *` | 1 | orders | Exactly three unsigned orders; not all zero. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `orders_len` | `size_t` | elements | Number of orders elements | Must fit the supplied storage; see the buffer rules above. |
| `speed` | `double` | m/s | speed | Finite and greater than 0. |
| `out` | `double *` | Hz | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the rectangular mode frequency result in Hz to `out`. The output type is `double *`.

**Errors:** `invalid_input`: lengths or orders does not have exactly three elements, a length is not finite and positive, or speed is not finite and positive. Supply three valid dimensions and orders. `no_value`: all orders are zero or the result is not finite. Supply a nonzero order or use a representable model. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double lengths[3] = {5.0, 4.0, 3.0};
uint32_t orders[3] = {1, 0, 0};
double out = {0};
int32_t status = rm_acoustics_rectangular_mode_frequency(lengths, 3, orders, 3, 343.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
34.300000
```

**Method:** It uses the rectangular-room mode formula with three lengths and three orders.

### mode_count

**In plain words:** Estimates how many room resonances lie below a frequency.

**Call:**

```c-declaration
int32_t rm_acoustics_mode_count(double volume, double area, double edge_length, double frequency, double speed, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mode_count_f32(float volume, float area, float edge_length, float frequency, float speed, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | volume | Finite and greater than 0. |
| `area` | `double` | m^2 | area | Finite and greater than 0. |
| `edge_length` | `double` | m | edge length | Finite and greater than 0. |
| `frequency` | `double` | Hz | frequency | Finite and at least 0. |
| `speed` | `double` | m/s | speed | Finite and greater than 0. |
| `out` | `double *` | 1 | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the mode count result in 1 to `out`. The output type is `double *`.

**Errors:** `invalid_input`: volume, area, edge_length or speed is not finite and positive, or frequency is negative or not finite. Correct the named geometry or frequency. `no_value`: the count is not finite. Use a less extreme frequency or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_mode_count(150.0, 200.0, 48.0, 1000.0, 343.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
16922.966483
```

**Method:** It uses the Weyl volume, surface and edge terms.

### modal_density

**In plain words:** Estimates how many room resonances there are for each hertz.

**Call:**

```c-declaration
int32_t rm_acoustics_modal_density(double volume, double area, double edge_length, double frequency, double speed, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_modal_density_f32(float volume, float area, float edge_length, float frequency, float speed, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | volume | Finite and greater than 0. |
| `area` | `double` | m^2 | area | Finite and greater than 0. |
| `edge_length` | `double` | m | edge length | Finite and greater than 0. |
| `frequency` | `double` | Hz | frequency | Finite and at least 0. |
| `speed` | `double` | m/s | speed | Finite and greater than 0. |
| `out` | `double *` | 1/Hz | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the modal density result in 1/Hz to `out`. The output type is `double *`.

**Errors:** `invalid_input`: volume, area, edge_length or speed is not finite and positive, or frequency is negative or not finite. Correct the named geometry or frequency. `no_value`: the density is not finite. Use a less extreme frequency or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_modal_density(150.0, 200.0, 48.0, 1000.0, 343.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
49.398759
```

**Method:** It differentiates the Weyl mode-count formula with respect to frequency.

### mean_free_path

**In plain words:** Tells you the average distance that sound travels between wall reflections.

**Call:**

```c-declaration
int32_t rm_acoustics_mean_free_path(double volume, double area, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mean_free_path_f32(float volume, float area, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | volume | Finite and greater than 0. |
| `area` | `double` | m^2 | area | Finite and greater than 0. |
| `out` | `double *` | m | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the mean free path result in m to `out`. The output type is `double *`.

**Errors:** `invalid_input`: volume or area is not finite and positive. Correct the named input. `no_value`: the path is not finite. Use less extreme geometry or double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double out = {0};
int32_t status = rm_acoustics_mean_free_path(150.0, 200.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
3.000000
```

**Method:** It divides four times the volume by the surface area.

### fitzroy_reverberation_time

**In plain words:** Estimates reverberation time when absorption differs along the three room directions.

**Call:**

```c-declaration
int32_t rm_acoustics_fitzroy_reverberation_time(double volume, const double *areas, size_t areas_len, const double *coefficients, size_t coefficients_len, double speed, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_fitzroy_reverberation_time_f32(float volume, const float *areas, size_t areas_len, const float *coefficients, size_t coefficients_len, float speed, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | m^3 | volume | Finite and greater than 0. |
| `areas` | `const double *` | 1 | areas | Exactly three finite positive wall-pair areas. Nonnull; caller-owned. |
| `areas_len` | `size_t` | elements | Number of areas elements | Must fit the supplied storage; see the buffer rules above. |
| `coefficients` | `const double *` | 1 | coefficients | Exactly three finite coefficients in (0, 1]. Nonnull; caller-owned. |
| `coefficients_len` | `size_t` | elements | Number of coefficients elements | Must fit the supplied storage; see the buffer rules above. |
| `speed` | `double` | m/s | speed | Finite and greater than 0. |
| `out` | `double *` | s | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the fitzroy reverberation time result in s to `out`. The output type is `double *`.

**Errors:** `invalid_input`: volume or speed is not finite and positive, either array does not have three entries, a wall-pair area is not finite and positive, or a coefficient is not finite or is outside (0, 1]. Correct the named input. `no_value`: the time is not finite. Use a representable room model. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double areas[3] = {60.0, 80.0, 60.0};
double coefficients[3] = {0.1, 0.2, 0.3};
double out = {0};
int32_t status = rm_acoustics_fitzroy_reverberation_time(150.0, areas, 3, coefficients, 3, 343.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.662303
```

**Method:** It uses the Fitzroy formula with the wall-pair areas and their absorption coefficients.

### weighting_filter

**In plain words:** Makes a filter that applies A, C or Z frequency weighting to sampled sound.

**Call:**

```c-declaration
int32_t rm_acoustics_weighting_filter(int32_t weighting, double sample_rate, double *sos, size_t sos_len, size_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_weighting_filter_f32(int32_t weighting, float sample_rate, float *sos, size_t sos_len, size_t *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `int32_t` | code | weighting | A = 0, C = 1, Z = 2. |
| `sample_rate` | `double` | Hz | sample rate | Finite and greater than 2000 Hz for A or C; finite and positive for Z. |
| `sos` | `double *` | 1 | sos | Writable caller-owned rows: 3 for A, 2 for C, 0 for Z. Nonnull. |
| `sos_len` | `size_t` | rows | Number of six-coefficient rows | Must fit the supplied storage. |
| `out` | `size_t *` | section count | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes weighting coefficients to `sos` and their section count to `out`. The output type is `size_t *`. `out` gives the row count. Each SOS row holds `[b0, b1, b2, 1, a1, a2]`; rows after the written ones stay unchanged.

**Errors:** `invalid_input`: weighting is not 0, 1 or 2, sample_rate is not finite and positive, A or C has a rate at most 2000 Hz, or sos has too few rows. Supply 3 rows for A or 2 for C. Z needs no rows. `no_value`: the design cannot be represented; change the rate or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double sos[18] = {0};
size_t out = {0};
int32_t status = rm_acoustics_weighting_filter(RM_ACOUSTICS_WEIGHTING_A, 48000.0, sos, 3, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu sections; first b0 %.6f\n", out, sos[0]);
```

```text
3 sections; first b0 1.258439
```

**Method:** The poles are p_i = exp(-2 pi F_i / fs). The low sections use numerator
[1, -2, 1] (two for A, one for C). The last numerator is fitted at 0 Hz,
0.32 m and 0.45 m, with m = min(fs, 48000). Gain matches the curve at 1000 Hz.
Z gives no filtering.

From 10 Hz to the smaller of 20 kHz and 0.45 fs, the sampled maximum absolute
error against the A or C curve is shown below, rounded to 0.001 dB. These are
`f64` measurements from `tests/weighting_documentation.rs::measured_curve_error_table`
using 20001 logarithmically spaced frequencies per rate and curve.

| Sample rate (Hz) | A error (dB) | C error (dB) |
| --- | --- | --- |
| 8000 | 0.069 | 0.081 |
| 16000 | 0.130 | 0.131 |
| 22050 | 0.156 | 0.156 |
| 32000 | 0.181 | 0.181 |
| 44100 | 0.196 | 0.196 |
| 48000 | 0.199 | 0.199 |
| 96000 | <0.001 | <0.001 |
| 192000 | <0.001 | <0.001 |

Tests bound the error by 0.21 dB at the listed rates through 48000 Hz and by
0.001 dB at 96000 and 192000 Hz. Between 0.45 fs and Nyquist, a separate sweep
of 1000 frequencies below Nyquist stays within 0.75 dB at the listed rates
of 32000 Hz and less. The filter is not claimed to meet a class of IEC 61672-1.


### sos_response_db

**In plain words:** Tells you how much a filter changes a level at one frequency.

**Call:**

```c-declaration
int32_t rm_acoustics_sos_response_db(const double *sos, size_t sos_len, double frequency, double sample_rate, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sos_response_db_f32(const float *sos, size_t sos_len, float frequency, float sample_rate, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sos` | `const double *` | 1 | sos | Rows of [b0,b1,b2,1,a1,a2]; finite; stable poles. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `sos_len` | `size_t` | rows | Number of six-coefficient rows | Must fit the supplied storage. |
| `frequency` | `double` | Hz | frequency | Finite and greater than 0. |
| `sample_rate` | `double` | Hz | sample rate | Finite and greater than 0. |
| `out` | `double *` | dB | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the filter response in dB to `out`. The output type is `double *`.

**Errors:** `invalid_input`: a section is not finite, normalized or stable, the rate or frequency is not finite and positive, or frequency is at least half the rate. Correct the sections or frequency. `no_value`: the response is zero or not finite; choose a frequency with a finite nonzero response. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double sos[6] = {1.0, 0.0, 0.0, 1.0, -0.5, 0.0};
double out = {0};
int32_t status = rm_acoustics_sos_response_db(sos, 1, 1000.0, 48000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
5.874468
```

**Method:** It multiplies the complex responses of the second-order sections.

### sos_filter

**In plain words:** Runs sound samples through a filter and keeps the state for the next block.

**Call:**

```c-declaration
int32_t rm_acoustics_sos_filter(const double *sos, size_t sos_len, double *state, size_t state_len, const double *input, size_t input_len, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sos_filter_f32(const float *sos, size_t sos_len, float *state, size_t state_len, const float *input, size_t input_len, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sos` | `const double *` | 1 | sos | Rows of [b0,b1,b2,1,a1,a2]; finite; stable poles. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `sos_len` | `size_t` | rows | Number of six-coefficient rows | Must fit the supplied storage. |
| `state` | `double *` | sample unit | state | At least one row of two finite values per section. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `state_len` | `size_t` | rows | Number of two-value rows | Must fit the supplied storage. |
| `input` | `const double *` | sample unit | input | Finite samples. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `input_len` | `size_t` | elements | Number of input elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | sample unit | Caller-owned result storage | Required; at least input_len writable values; no overlap. |
| `out_len` | `size_t` | elements | Number of out elements | At least input_len. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes filtered samples to `out`, in the same unit as `input`. The output type is `double *`. Writes input_len samples and updates state; extra output slots stay unchanged.

**Errors:** `invalid_input`: a section is invalid, state is too short or not finite, input is not finite, or out is too short. Correct the sections, state or storage. `no_value`: the filter calculation overflows; reduce the input or use double precision. Earlier output and state may already have changed. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double sos[6] = {1.0, 0.0, 0.0, 1.0, -0.5, 0.0};
double state[2] = {0.0, 0.0};
double input[3] = {1.0, 0.0, 0.0};
double out[3] = {0};
int32_t status = rm_acoustics_sos_filter(sos, 1, state, 1, input, 3, out, 3, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f %.6f %.6f\n", out[0], out[1], out[2]);
```

```text
1.000000 0.500000 0.250000
```

**Method:** It uses transposed direct form II for each second-order section.

### weighted_band_levels

**In plain words:** Adds A, C or Z weighting to each band of a measured spectrum.

**Call:**

```c-declaration
int32_t rm_acoustics_weighted_band_levels(int32_t weighting, uint32_t fraction, int32_t first_index, const double *band_levels, size_t band_levels_len, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_weighted_band_levels_f32(int32_t weighting, uint32_t fraction, int32_t first_index, const float *band_levels, size_t band_levels_len, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `int32_t` | code | weighting | A = 0, C = 1, Z = 2. |
| `fraction` | `uint32_t` | 1 | fraction | 1 to UINT32_MAX. |
| `first_index` | `int32_t` | 1 | first index | INT32_MIN to INT32_MAX; following indices must fit. |
| `band_levels` | `const double *` | dB | band levels | Finite; nonempty; ascending band index. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `band_levels_len` | `size_t` | elements | Number of band_levels elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | dB | Caller-owned result storage | Required; at least band_levels_len writable values; no overlap. |
| `out_len` | `size_t` | elements | Number of out elements | At least band_levels_len. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes each corrected band level to `out`, in dB. The output type is `double *`.

**Errors:** `invalid_input`: weighting is unknown, fraction is zero, band_levels is empty or not finite, or out is too short. Correct the code, band or storage. `no_value`: an index, centre frequency or result cannot be represented; reduce the band range or use double precision. Earlier output may already have changed. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double band_levels[3] = {60.0, 65.0, 70.0};
double out[3] = {0};
int32_t status = rm_acoustics_weighted_band_levels(RM_ACOUSTICS_WEIGHTING_A, 3, 0, band_levels, 3, out, 3, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f %.6f %.6f\n", out[0], out[1], out[2]);
```

```text
60.000344 65.591508 70.981043
```

**Method:** It adds the weighting at each exact centre frequency to its band level.

### weighted_total_level

**In plain words:** Combines frequency-weighted band levels into one sound level.

**Call:**

```c-declaration
int32_t rm_acoustics_weighted_total_level(int32_t weighting, uint32_t fraction, int32_t first_index, const double *band_levels, size_t band_levels_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_weighted_total_level_f32(int32_t weighting, uint32_t fraction, int32_t first_index, const float *band_levels, size_t band_levels_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `int32_t` | code | weighting | A = 0, C = 1, Z = 2. |
| `fraction` | `uint32_t` | 1 | fraction | 1 to UINT32_MAX. |
| `first_index` | `int32_t` | 1 | first index | INT32_MIN to INT32_MAX; following indices must fit. |
| `band_levels` | `const double *` | dB | band levels | Finite; nonempty; ascending band index. Nonnull, aligned and valid for the stated length; caller keeps ownership. |
| `band_levels_len` | `size_t` | elements | Number of band_levels elements | Must fit the supplied storage; see the buffer rules above. |
| `out` | `double *` | dB | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. Writes the combined weighted level to `out`, in dB. The output type is `double *`.

**Errors:** `invalid_input`: weighting is unknown, fraction is zero, or band_levels is empty or not finite. Supply valid bands and a known weighting code. `no_value`: an index, centre frequency or total cannot be represented; reduce the band range or use double precision. `null_pointer`: a required pointer is NULL; supply valid storage. `panic` or `unknown_error`: an internal failure; report it with the version. See [Errors](#errors) for status codes and detail fields.

**Example:**

```c
double band_levels[3] = {60.0, 65.0, 70.0};
double out = {0};
int32_t status = rm_acoustics_weighted_total_level(RM_ACOUSTICS_WEIGHTING_A, 3, 0, band_levels, 3, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
72.344715
```

**Method:** It sums the weighted band energies relative to the largest level.

These calls work on a recording: band levels, A, C and Z levels, Fast and Slow level against time, a calibration factor, and programme loudness in LUFS (ITU-R BS.1770-6; the library is not certified for any standard). The caller gives all work memory (`sos`, `state`, `out`, `segments`); nothing is allocated. Call `rm_acoustics_recording_band_levels`, `rm_acoustics_recording_total_level`, `rm_acoustics_recording_level_series` or `rm_acoustics_programme_loudness` first; the other calls are the step and stream forms. Layout codes: mono 0, stereo 1, 5.1 2 (`RM_ACOUSTICS_LAYOUT_*`; order L, R, C, LFE, Ls, Rs). Several channels are passed planar: channel `c` is `samples[c * frames .. (c + 1) * frames]`. The stateful `LoudnessMeter` of Rust has no C call; use `rm_acoustics_segment_powers` with caller-owned `state` for the stream form.

### highest_band_index

**In plain words:** Highest octave-fraction band index that the sample rate can give.

**Call:**

```c-declaration
int32_t rm_acoustics_highest_band_index(uint32_t fraction, double sample_rate, int32_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_highest_band_index_f32(uint32_t fraction, float sample_rate, int32_t *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | see call | fraction | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `int32_t *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
int32_t out = 0;
int32_t status = rm_acoustics_highest_band_index(1, 48000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%d\n", (int)out);
```

```text
4
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### calibration_factor

**In plain words:** Calibration factor from samples to pascal, from the known RMS in pascal.

**Call:**

```c-declaration
int32_t rm_acoustics_calibration_factor(const double *samples, size_t samples_len, double known_rms, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_calibration_factor_f32(const float *samples, size_t samples_len, float known_rms, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `known_rms` | `double` | see call | known rms | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double samples[4] = {1.0, -1.0, 1.0, -1.0};
double out = 0.0;
int32_t status = rm_acoustics_calibration_factor(samples, 4, 2.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
2.000000
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### calibration_level_u

**In plain words:** Calibration factor uncertainty in dB, first order.

**Call:**

```c-declaration
int32_t rm_acoustics_calibration_level_u(double calibration, double calibration_u, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_calibration_level_u_f32(float calibration, float calibration_u, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `calibration` | `double` | see call | calibration | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `calibration_u` | `double` | see call | calibration u | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double out = 0.0;
int32_t status = rm_acoustics_calibration_level_u(2.0, 0.1, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.434294
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### band_bank_design

**In plain words:** Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count.

**Call:**

```c-declaration
int32_t rm_acoustics_band_bank_design(uint32_t fraction, int32_t first_index, uint32_t order, double sample_rate, double *sos, size_t sos_len, size_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_bank_design_f32(uint32_t fraction, int32_t first_index, uint32_t order, float sample_rate, float *sos, size_t sos_len, size_t *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | see call | fraction | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `first_index` | `int32_t` | see call | first index | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `order` | `uint32_t` | see call | order | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos` | `double *` | see call | sos | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos_len` | `size_t` | see call | sos len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `size_t *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double sos[12] = {0};
size_t rows = 0;
int32_t status = rm_acoustics_band_bank_design(1, 0, 2, 48000.0, sos, 2, &rows, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu %.6f\n", rows, sos[0]);
```

```text
1 0.001995
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### band_bank_accumulate

**In plain words:** Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands.

**Call:**

```c-declaration
int32_t rm_acoustics_band_bank_accumulate(uint32_t order, const double *sos, size_t sos_len, double *state, size_t state_len, const double *samples, size_t samples_len, double calibration, double *energy, size_t energy_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_bank_accumulate_f32(uint32_t order, const float *sos, size_t sos_len, float *state, size_t state_len, const float *samples, size_t samples_len, float calibration, float *energy, size_t energy_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `uint32_t` | see call | order | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos` | `const double *` | see call | sos | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos_len` | `size_t` | see call | sos len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state` | `double *` | see call | state | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state_len` | `size_t` | see call | state len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `calibration` | `double` | see call | calibration | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `energy` | `double *` | see call | energy | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `energy_len` | `size_t` | see call | energy len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double sos[12] = {0};
double state[4] = {0};
double energy[1] = {0};
size_t rows = 0;
static double x[480];
for (size_t i = 0; i < 480; i++) x[i] = 0.5 * sin(6.283185307179586 * 1000.0 * (double)i / 48000.0);
int32_t status = rm_acoustics_band_bank_design(1, 0, 2, 48000.0, sos, 2, &rows, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
status = rm_acoustics_band_bank_accumulate(2, sos, 2, state, 2, x, 480, 1.0, energy, 1, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", energy[0]);
```

```text
55.208279
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### band_bank_levels

**In plain words:** Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`.

**Call:**

```c-declaration
int32_t rm_acoustics_band_bank_levels(const double *energy, size_t energy_len, size_t count, double reference, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_bank_levels_f32(const float *energy, size_t energy_len, size_t count, float reference, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `energy` | `const double *` | see call | energy | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `energy_len` | `size_t` | see call | energy len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `count` | `size_t` | see call | count | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `reference` | `double` | see call | reference | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double energy[1] = {0.1};
double out[1] = {0};
int32_t status = rm_acoustics_band_bank_levels(energy, 1, 480, 2e-5, out, 1, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out[0]);
```

```text
57.166988
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### recording_band_levels

**In plain words:** Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands.

**Call:**

```c-declaration
int32_t rm_acoustics_recording_band_levels(uint32_t fraction, int32_t first_index, uint32_t order, const double *samples, size_t samples_len, double sample_rate, double calibration, double reference, double *sos, size_t sos_len, double *state, size_t state_len, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_recording_band_levels_f32(uint32_t fraction, int32_t first_index, uint32_t order, const float *samples, size_t samples_len, float sample_rate, float calibration, float reference, float *sos, size_t sos_len, float *state, size_t state_len, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | see call | fraction | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `first_index` | `int32_t` | see call | first index | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `order` | `uint32_t` | see call | order | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `calibration` | `double` | see call | calibration | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `reference` | `double` | see call | reference | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos` | `double *` | see call | sos | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos_len` | `size_t` | see call | sos len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state` | `double *` | see call | state | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state_len` | `size_t` | see call | state len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double sos[12] = {0};
double state[4] = {0};
double out[1] = {0};
static double x[480];
for (size_t i = 0; i < 480; i++) x[i] = 0.5 * sin(6.283185307179586 * 1000.0 * (double)i / 48000.0);
int32_t status = rm_acoustics_recording_band_levels(1, 0, 2, x, 480, 48000.0, 1.0, 2e-5, sos, 2, state, 2, out, 1, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out[0]);
```

```text
84.587030
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### weighted_energy_accumulate

**In plain words:** Add the weighted energy of a part of a recording; rows as in the SOS filter.

**Call:**

```c-declaration
int32_t rm_acoustics_weighted_energy_accumulate(const double *sos, size_t sos_len, double *state, size_t state_len, const double *samples, size_t samples_len, double calibration, double *energy, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_weighted_energy_accumulate_f32(const float *sos, size_t sos_len, float *state, size_t state_len, const float *samples, size_t samples_len, float calibration, float *energy, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sos` | `const double *` | see call | sos | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos_len` | `size_t` | see call | sos len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state` | `double *` | see call | state | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state_len` | `size_t` | see call | state len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `calibration` | `double` | see call | calibration | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `energy` | `double *` | see call | energy | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double sos[24] = {0};
double state[8] = {0};
double energy = 0.0;
size_t rows = 0;
static double x[480];
for (size_t i = 0; i < 480; i++) x[i] = 0.5 * sin(6.283185307179586 * 1000.0 * (double)i / 48000.0);
int32_t status = rm_acoustics_weighting_filter(RM_ACOUSTICS_WEIGHTING_A, 48000.0, sos, 4, &rows, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
status = rm_acoustics_weighted_energy_accumulate(sos, rows, state, rows, x, 480, 1.0, &energy, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", energy);
```

```text
58.328246
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### recording_total_level

**In plain words:** Weighted total level of a recording in dB.

**Call:**

```c-declaration
int32_t rm_acoustics_recording_total_level(int32_t weighting, const double *samples, size_t samples_len, double sample_rate, double calibration, double reference, double *sos, size_t sos_len, double *state, size_t state_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_recording_total_level_f32(int32_t weighting, const float *samples, size_t samples_len, float sample_rate, float calibration, float reference, float *sos, size_t sos_len, float *state, size_t state_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `int32_t` | see call | weighting | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `calibration` | `double` | see call | calibration | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `reference` | `double` | see call | reference | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos` | `double *` | see call | sos | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos_len` | `size_t` | see call | sos len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state` | `double *` | see call | state | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state_len` | `size_t` | see call | state len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double sos[24] = {0};
double state[8] = {0};
double out = 0.0;
static double x[480];
for (size_t i = 0; i < 480; i++) x[i] = 0.5 * sin(6.283185307179586 * 1000.0 * (double)i / 48000.0);
int32_t status = rm_acoustics_recording_total_level(RM_ACOUSTICS_WEIGHTING_A, x, 480, 48000.0, 1.0, 2e-5, sos, 4, state, 4, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
84.825777
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### recording_level_series

**In plain words:** Time-weighted level series of a recording in dB; writes `out_len` slots.

**Call:**

```c-declaration
int32_t rm_acoustics_recording_level_series(int32_t weighting, const double *samples, size_t samples_len, double sample_rate, double calibration, double reference, double time_constant, double *sos, size_t sos_len, double *state, size_t state_len, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_recording_level_series_f32(int32_t weighting, const float *samples, size_t samples_len, float sample_rate, float calibration, float reference, float time_constant, float *sos, size_t sos_len, float *state, size_t state_len, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `int32_t` | see call | weighting | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `calibration` | `double` | see call | calibration | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `reference` | `double` | see call | reference | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `time_constant` | `double` | see call | time constant | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos` | `double *` | see call | sos | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sos_len` | `size_t` | see call | sos len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state` | `double *` | see call | state | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state_len` | `size_t` | see call | state len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double sos[24] = {0};
double state[8] = {0};
static double out[480];
static double x[480];
for (size_t i = 0; i < 480; i++) x[i] = 0.5 * sin(6.283185307179586 * 1000.0 * (double)i / 48000.0);
int32_t status = rm_acoustics_recording_level_series(RM_ACOUSTICS_WEIGHTING_A, x, 480, 48000.0, 1.0, 2e-5, 0.125, sos, 4, state, 4, out, 480, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out[479]);
```

```text
73.686263
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### channel_weights

**In plain words:** Channel weights of a layout; out receives the written count.

**Call:**

```c-declaration
int32_t rm_acoustics_channel_weights(int32_t layout, double *weights, size_t weights_len, size_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_channel_weights_f32(int32_t layout, float *weights, size_t weights_len, size_t *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `int32_t` | see call | layout | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `weights` | `double *` | see call | weights | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `weights_len` | `size_t` | see call | weights len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `size_t *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double weights[6] = {0};
size_t count = 0;
int32_t status = rm_acoustics_channel_weights(RM_ACOUSTICS_LAYOUT_SURROUND51, weights, 6, &count, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu %.2f\n", count, weights[4]);
```

```text
6 1.41
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### k_weighting_design

**In plain words:** K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve.

**Call:**

```c-declaration
int32_t rm_acoustics_k_weighting_design(double sample_rate, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_k_weighting_design_f32(float sample_rate, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double rows[12] = {0};
int32_t status = rm_acoustics_k_weighting_design(48000.0, rows, 12, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", rows[0]);
```

```text
1.535125
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### segment_length

**In plain words:** Samples in one 100 ms segment.

**Call:**

```c-declaration
int32_t rm_acoustics_segment_length(double sample_rate, size_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_segment_length_f32(float sample_rate, size_t *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `size_t *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
size_t out = 0;
int32_t status = rm_acoustics_segment_length(48000.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu\n", out);
```

```text
4800
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### segment_powers

**In plain words:** Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count.

**Call:**

```c-declaration
int32_t rm_acoustics_segment_powers(const double *samples, size_t samples_len, size_t frames, size_t channel_count, const double *weights, size_t weights_len, double sample_rate, double *state, size_t state_len, double *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_segment_powers_f32(const float *samples, size_t samples_len, size_t frames, size_t channel_count, const float *weights, size_t weights_len, float sample_rate, float *state, size_t state_len, float *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `frames` | `size_t` | see call | frames | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `channel_count` | `size_t` | see call | channel count | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `weights` | `const double *` | see call | weights | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `weights_len` | `size_t` | see call | weights len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state` | `double *` | see call | state | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `state_len` | `size_t` | see call | state len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `written` | `size_t *` | see call | written | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double weights[2] = {1.0, 1.0};
double state[8] = {0};
double out[4] = {0};
size_t written = 0;
static double x[19200];
for (size_t i = 0; i < 19200; i++) x[i] = 0.1 * sin(6.283185307179586 * 997.0 * (double)i / 48000.0);
int32_t status = rm_acoustics_segment_powers(x, 19200, 9600, 2, weights, 2, 48000.0, state, 2, out, 4, &written, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu %.6f\n", written, out[0]);
```

```text
2 0.011720
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### loudness_from_power

**In plain words:** Loudness in LUFS from a weighted power.

**Call:**

```c-declaration
int32_t rm_acoustics_loudness_from_power(double power, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_loudness_from_power_f32(float power, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` | see call | power | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double out = 0.0;
int32_t status = rm_acoustics_loudness_from_power(1.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
-0.691000
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### loudness_from_power_u

**In plain words:** Loudness uncertainty in LU from a power and its uncertainty.

**Call:**

```c-declaration
int32_t rm_acoustics_loudness_from_power_u(double power, double power_u, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_loudness_from_power_u_f32(float power, float power_u, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` | see call | power | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `power_u` | `double` | see call | power u | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double out = 0.0;
int32_t status = rm_acoustics_loudness_from_power_u(1.0, 0.1, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
0.434294
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### windowed_loudness

**In plain words:** Loudness of sliding windows of segments in LUFS; `written` receives the count.

**Call:**

```c-declaration
int32_t rm_acoustics_windowed_loudness(const double *segments, size_t segments_len, size_t window, double *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_windowed_loudness_f32(const float *segments, size_t segments_len, size_t window, float *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | `const double *` | see call | segments | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `segments_len` | `size_t` | see call | segments len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `window` | `size_t` | see call | window | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `written` | `size_t *` | see call | written | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double segments[40];
for (size_t i = 0; i < 40; i++) segments[i] = 0.01;
double out[40] = {0};
size_t written = 0;
int32_t status = rm_acoustics_windowed_loudness(segments, 40, 4, out, 40, &written, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu %.6f\n", written, out[0]);
```

```text
37 -20.691000
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### momentary_loudness_series

**In plain words:** Momentary loudness series in LUFS; `written` receives the count.

**Call:**

```c-declaration
int32_t rm_acoustics_momentary_loudness_series(const double *segments, size_t segments_len, double *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_momentary_loudness_series_f32(const float *segments, size_t segments_len, float *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | `const double *` | see call | segments | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `segments_len` | `size_t` | see call | segments len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `written` | `size_t *` | see call | written | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double segments[40];
for (size_t i = 0; i < 40; i++) segments[i] = 0.01;
double out[40] = {0};
size_t written = 0;
int32_t status = rm_acoustics_momentary_loudness_series(segments, 40, out, 40, &written, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu %.6f\n", written, out[0]);
```

```text
37 -20.691000
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### short_term_loudness_series

**In plain words:** Short-term loudness series in LUFS; `written` receives the count.

**Call:**

```c-declaration
int32_t rm_acoustics_short_term_loudness_series(const double *segments, size_t segments_len, double *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_short_term_loudness_series_f32(const float *segments, size_t segments_len, float *out, size_t out_len, size_t *written, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | `const double *` | see call | segments | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `segments_len` | `size_t` | see call | segments len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out_len` | `size_t` | see call | out len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `written` | `size_t *` | see call | written | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double segments[40];
for (size_t i = 0; i < 40; i++) segments[i] = 0.01;
double out[40] = {0};
size_t written = 0;
int32_t status = rm_acoustics_short_term_loudness_series(segments, 40, out, 40, &written, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%zu %.6f\n", written, out[0]);
```

```text
11 -20.691000
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### integrated_loudness

**In plain words:** Gated integrated loudness in LUFS.

**Call:**

```c-declaration
int32_t rm_acoustics_integrated_loudness(const double *segments, size_t segments_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_integrated_loudness_f32(const float *segments, size_t segments_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `segments` | `const double *` | see call | segments | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `segments_len` | `size_t` | see call | segments len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double segments[40];
double out = 0.0;
for (size_t i = 0; i < 40; i++) segments[i] = 0.01;
int32_t status = rm_acoustics_integrated_loudness(segments, 40, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
-20.691000
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### level_sum_and_distance

**In plain words:** Gives the level of several sources together, and the level of all of them at another distance, in one call. You need it when you know the level of each source at one distance and want the level somewhere else.

**Call:**

```c-declaration
int32_t rm_acoustics_level_sum_and_distance(const double *levels, size_t levels_len, double reference_distance, double distance, rm_acoustics_level_at_distance *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_level_sum_and_distance_f32(const float *levels, size_t levels_len, float reference_distance, float distance, rm_acoustics_level_at_distance_f32 *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `const double *` | dB | the level of each source, each one measured alone at `reference_distance`. A measured level goes in as a plain number; its standard deviation goes to the sum with the weight 10^(L_i/10) / sum of 10^(L_j/10). | At least one finite value. Required, not NULL. |
| `levels_len` | `size_t` | 1 | the number of levels | 1 or more. |
| `reference_distance` | `double` | m | the distance of the measurement | Finite and above 0. |
| `distance` | `double` | m | the distance where you want the level | Finite and above 0. |
| `out` | `rm_acoustics_level_at_distance *` | see Result | Caller-owned result storage | Required, writable and aligned; no overlap with other arguments. |
| `detail` | `rm_acoustics_error_detail *` | 1 | Caller-owned error detail | NULL allowed; otherwise writable, aligned and separate from other arguments. |

**Result:** `int32_t` status; 0 means success. A record with the fields `level_sum` (all sources together at the reference distance, dB), `attenuation` (the fall of the level to `distance`, dB; below 0 when `distance` is shorter), `level` (all sources together at `distance`, dB), `loudest` (the index of the largest level, from 0; the first one when several are equal, `size_t`) and `above_loudest` (how much `level_sum` is above the largest level, dB). No field is optional.

**Errors:** `levels` is empty or holds a value that is not finite, `reference_distance` or `distance` is 0, below 0 or not finite (invalid input, with the argument name in `detail`). It also fails when a result is not finite (no value). `null_pointer`: `levels` or `out` is NULL; supply valid storage. `panic` or `unknown_error`: report it as a defect.

**Example:**

```c
double levels[3] = {85.0, 88.0, 80.0};
rm_acoustics_level_at_distance out = {0};
int32_t status = rm_acoustics_level_sum_and_distance(levels, 3, 1.0, 10.0, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f %.6f %.6f %d %.6f\n", out.level_sum, out.attenuation, out.level, (int)out.loudest, out.above_loudest);
```

```text
90.200235 20.000000 70.200235 1 2.200235
```

**Method:** The energy of incoherent sources adds, so `level_sum` is the energy sum of the levels. A point source in a free field spreads over a sphere, so the level falls by 10 log10 of the square of `distance / reference_distance`. It is not right near a large source, in a room, over a reflecting ground, or for equal tones that are coherent.

### programme_loudness

**In plain words:** Programme loudness in LUFS of planar channels; `segments_len` slots of work memory.

**Call:**

```c-declaration
int32_t rm_acoustics_programme_loudness(int32_t layout, const double *samples, size_t samples_len, size_t frames, double sample_rate, double *segments, size_t segments_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_programme_loudness_f32(int32_t layout, const float *samples, size_t samples_len, size_t frames, float sample_rate, float *segments, size_t segments_len, float *out, rm_acoustics_error_detail *detail);
```

The `_f32` call uses `float` for numeric inputs and buffers. Other types and rules stay the same.

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | `int32_t` | see call | layout | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples` | `const double *` | see call | samples | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `samples_len` | `size_t` | see call | samples len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `frames` | `size_t` | see call | frames | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `sample_rate` | `double` | see call | sample rate | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `segments` | `double *` | see call | segments | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `segments_len` | `size_t` | see call | segments len | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `out` | `double *` | see call | out | Nonnull and valid for the stated length when a pointer; finite when a number. |
| `detail` | `rm_acoustics_error_detail *` | see call | detail | Nonnull and valid for the stated length when a pointer; finite when a number. |

**Result:** `int32_t` status; 0 means success. The results are written to the caller's `out` storage.

**Errors:** `invalid_input`: a code is unknown, a length is wrong or a value is outside its range; the status names the argument by position. `null_pointer`: a required pointer is NULL.

**Example:**

```c
double segments[16] = {0};
double out = 0.0;
static double x[48000];
for (size_t i = 0; i < 48000; i++) x[i] = 0.1 * sin(6.283185307179586 * 997.0 * (double)i / 48000.0);
int32_t status = rm_acoustics_programme_loudness(RM_ACOUSTICS_LAYOUT_MONO, x, 48000, 48000, 48000.0, segments, 16, &out, NULL);
if (status != RM_ACOUSTICS_OK) { printf("error %d\n", (int)status); return 1; }
printf("%.6f\n", out);
```

```text
-23.010204
```

**Method:** It calls the Rust function of the same name; the Rust notes in `docs/expansion/` give the method.

### error_kind

**In plain words:** Gets the error kind from a returned status code.

**Call:**

```c-declaration
int32_t rm_acoustics_error_kind(int32_t code);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | 1 | Returned status code | Any int32_t value; only the low eight bits select the kind. |

**Result:** `int32_t`: the low eight bits of `code`, without a unit.

**Errors:** None. These calls do not take an error-detail pointer.

**Example:**

```c
printf("%d\n", (int)rm_acoustics_error_kind(513));
```

```text
1
```

**Method:** It takes the low eight bits of the code.

### error_kind_name

**In plain words:** Gives a short name for the error kind in a status code.

**Call:**

```c-declaration
const char *rm_acoustics_error_kind_name(int32_t code);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | 1 | Returned status code | Any int32_t value; only the low eight bits select the kind. |

**Result:** `const char *`: static, nul-terminated kind name, or `unknown`. Do not modify or free it.

**Errors:** None. These calls do not take an error-detail pointer.

**Example:**

```c
printf("%s\n", rm_acoustics_error_kind_name(513));
```

```text
invalid_input
```

**Method:** It maps the extracted kind to static text.

### version

**In plain words:** Gives the version of the core library.

**Call:**

```c-declaration
const char *rm_acoustics_version(void);
```

**Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | `void` | 1 | No input | No limits |

**Result:** `const char *`: static, nul-terminated core version text. Do not modify or free it.

**Errors:** None. These calls do not take an error-detail pointer.

**Example:**

```c
printf("%s\n", rm_acoustics_version());
```

```text
0.1.2
```

**Method:** It returns the static core version string.

<a id="stateless-codes-and-error-details"></a>

## Errors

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

## Number types

`double` is the 64-bit binary floating-point type. The `_f32` ending takes and gives
`float`. For example, `rm_acoustics_wavelength_f32(340.0f, 1000.0f, &out, NULL)` gives
`0.34f`. Use a `float out` for this call.

The `_ratio` ending takes `rm_ratio { int64_t num; int64_t den; }` for each real
input. The denominator must be nonzero. Exact forms return a reduced `rm_ratio`;
a numerator or denominator outside `int64_t` gives an error. Rounded forms return
the plain result type, usually `double`, and round a fractional input once to
`double`. An integer that `double` cannot hold exactly gives an error.

For example, with `rm_ratio out`,
`rm_acoustics_wavelength_ratio((rm_ratio){340, 1}, (rm_ratio){1000, 1}, &out, NULL)`
gives `{17, 50}`. With `double out`,
`rm_acoustics_db_from_power_ratio_ratio((rm_ratio){100, 1}, &out, NULL)` gives `20`.

The `_i64` ending accepts `int64_t` for each real input and returns the same type
as `_ratio`. For example, with `rm_ratio out`,
`rm_acoustics_wavelength_i64(340, 1000, &out, NULL)` gives `{17, 50}`.
This form is necessary because C converts `int64_t` to `double` without a message,
even above 2^53. An `int32_t` enters `_i64` without loss. The integer 2^53 + 1 is
preserved by exact forms and rejected by rounded forms, including when it is
passed as a ratio with denominator 1.

All forms use the existing status codes and optional detail struct. A scalar
output changes only on success. No call allocates storage. Counts and enum codes
retain their existing types. Existing `f32` calls remain available for lists and
records. Integer and ratio list forms need conversion scratch space that their
present C signatures do not carry. The [complete C availability list](c-number-forms.tsv)
is generated from [the shared index](number-forms.tsv). Its reasons also cover
functions with no present C binding. The excluded functions are:

- `exact_centre_frequency`, `band_edges`: no real parameter.
- `band_filter`, `clarity`, `definition`, `centre_time`, `db_sum`, `db_mean`, `equivalent_level`, `exposure_level`, `max_time_weighted_level`, `peak_level`, `daily_exposure_level`, `noise_dose`, `k_weighting_design`, `integrated_loudness`, `calibration_factor`, `band_bank_design`, `weighted_energy_accumulate`, `recording_total_level`, `absorption_area`, `mean_absorption_coefficient`, `millington_reverberation_time`, `rectangular_mode_frequency`, `fitzroy_reverberation_time`, `weighting_filter`, `sos_response_db`, `weighted_total_level`, `level_sum_and_distance`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `batch_kernel`, `speed_of_sound_air_batch`, `air_density_batch`, `characteristic_impedance_air_batch`, `wavelength_batch`, `force_scalar_for_current_thread`: the present C binding has no plain function.
- `schroeder_decay`, `exponential_mean_squares`, `segment_powers`, `windowed_loudness`, `momentary_loudness_series`, `short_term_loudness_series`, `band_bank_accumulate`, `band_bank_levels`, `recording_band_levels`, `recording_level_series`, `sos_filter`, `weighted_band_levels`: uncertain: to do; ratio: generated test has unused mutable f32 output storage and fails warning-as-error compilation.
- `decay_time`: ratio: withdrawn; no clear free source; uncertain: withdrawn.
- `decay_time_between`, `exceedance_level`, `programme_loudness`: uncertain: list input, use Monte Carlo of the caller; ratio: generated test has unused mutable f32 output storage and fails warning-as-error compilation.
- `channel_weights`: no real number.


## Accuracy

The C calls return the same bits as the matching core calls.
The 35 release functions were compared with 60-digit mpmath calculations.
Independent checks use numpy or the Python acoustics package where available.
The largest reported scaled error is 33.236 for float and 14.563 for double,
both for band edges. These are multiples of the number type rounding size
times the comparison scale, not absolute errors in Hz.
The band-edge limits are 256 and 64 on that scale.
These results describe the tested inputs, not every possible input.
See the [numerical report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json).
The library does not certify a meter or a room model against a standard.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-acoustics/releases).
Each archive has the C99 header, the shared library, the static library and the licence files.

The archive name is `ricemath-acoustics-capi-<version>-<target>.tar.gz`.
On Windows the archive name ends in `.zip`.
An archive for a fixed processor level is named `ricemath-acoustics-capi-<version>-<target>-<level>`.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| normal (recommended) | `x86_64-unknown-linux-gnu` | baseline | Runs on every x86-64 processor. |
| normal (recommended) | `aarch64-unknown-linux-gnu` | baseline | |
| normal (recommended) | `x86_64-apple-darwin` | baseline | |
| normal (recommended) | `aarch64-apple-darwin` | baseline | |
| normal (recommended) | `x86_64-pc-windows-msvc` | baseline | |
| normal (recommended) | `aarch64-pc-windows-msvc` | baseline | Windows on ARM64. |
| level | `x86_64-unknown-linux-gnu` | `x86-64-v3` | Needs AVX2 and FMA hardware. |
| level | `x86_64-unknown-linux-gnu` | `x86-64-v4` | Needs AVX-512 hardware. |
| level | `x86_64-pc-windows-msvc` | `x86-64-v3` | Needs AVX2 and FMA hardware. |
| level | `x86_64-pc-windows-msvc` | `x86-64-v4` | Needs AVX-512 hardware. |

Use the normal archive unless you know your processor level.
The level archives are built with no fused multiply-add, so they give the same result bits as the normal archive.
A level archive is replayed against the test results of the baseline build, and the result bits must be equal.
When the build machine has no AVX-512, the `x86-64-v4` archive is built and not run.
The release text then has a line `<target> <level>: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows `x86-64-v3 (supported, searched)` or `x86-64-v4 (supported, searched)` for each level that the processor has.
A program stops on a processor below the level of its archive.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each release has a `SHA256SUMS.txt` file.
Download it into the same folder as the archive.
Then run `sha256sum -c SHA256SUMS.txt`.

## Numbers with an uncertainty

The optional header `ricemath_acoustics_uncertain.h` is in the same archive as the plain header.
Include it to use measured numbers. It includes the plain header, which is unchanged.
A plain program needs only `ricemath_acoustics.h`.

A measured number is a value with a standard deviation (`rm_measured`).
The standard deviation has the same unit as the value. For a temperature it is a temperature
difference in kelvin. A standard deviation of 0 means an exact input.
It must be finite and not negative.

Each function has a plain call and a measured call. The measured call adds `_u`
(`_f32_u` for float). The inputs keep their order and units. Each input is an `rm_measured`.
The output is an `rm_measured_out`: `value`, `std_dev` and `note`.

| Plain call | Measured call |
|---|---|
| `rm_acoustics_speed_of_sound_air(293.15, &out, &detail)` | `rm_acoustics_speed_of_sound_air_u(t, &measured, &detail)` |
| `out` is a `double` | `measured` is an `rm_measured_out`; `t` is `{293.15, 0.5}` |

With exact inputs the measured `value` equals the plain result bit for bit.

**Always read `note`, also when the status is 0.** A call that has a note returns status 0.
`note` is 0 when there is nothing to report. Otherwise `note = kind + 256 * (position + 1)`,
where `position` is the zero-based C parameter position of the input.
Kind 1 is `near_limit`: the result is complete, but the two-standard-deviation interval of
that input leaves its valid range, or the nominal point is near a seam.
Kind 2 is `unavailable`: `value` and `std_dev` of that output are NaN.
`rm_acoustics_note_text(note)` returns static text for the kind. Do not free it.

When a function has several outputs and one of them cannot be found (a jump of that output),
the status is 0 and only that output has the note `unavailable`. When every output is
unavailable, the status is 18 (`all_unavailable`) and no output memory is written.

An error returns a non-zero status and leaves all output memory unchanged.
Besides the plain kinds, these kinds are new:

| Kind | Constant | Meaning |
|---|---|---|
| 16 | `RM_ACOUSTICS_BAD_STD_DEV` | A standard deviation is negative, infinite or NaN. The position names it. |
| 17 | `RM_ACOUSTICS_BAD_CORRELATION` | The correlation matrix is not valid. |
| 18 | `RM_ACOUSTICS_ALL_UNAVAILABLE` | Every output is unavailable. |

A nominal value outside its range is an error of the plain kind `invalid_input`.

The example calls both forms with an ordinary input, an exact input, an input that is near a
limit, and a bad standard deviation. It checks the status and reads the note for each.

```c
#include "ricemath_acoustics_uncertain.h"
#include <inttypes.h>
#include <stdio.h>

/* Call the measured form, check the status, then read the note even when the status is 0. */
static int show(const char *label, double temperature, double std_dev) {
    rm_measured t;
    rm_measured_out out = {0, 0, 0};
    double plain = 0;
    int32_t status;
    t.value = temperature;
    t.std_dev = std_dev;
    if (rm_acoustics_speed_of_sound_air(temperature, &plain, NULL) != 0) { return 1; }
    status = rm_acoustics_speed_of_sound_air_u(t, &out, NULL);
    if (status != 0) {
        printf("%s: status=%" PRId32 " kind=%" PRId32 "\n", label, status,
               rm_acoustics_error_kind(status));
        return 0;
    }
    printf("%s: plain=%.6f value=%.6f std_dev=%.6f note=%" PRId32 " (%s)\n", label, plain,
           out.value, out.std_dev, out.note, rm_acoustics_note_text(out.note));
    return 0;
}

int main(void) {
    if (show("ordinary", 293.15, 0.5) != 0) { return 1; }
    if (show("exact", 293.15, 0.0) != 0) { return 1; }
    if (show("warning", 1.0, 0.6) != 0) { return 1; }
    if (show("bad std_dev", 293.15, -1.0) != 0) { return 1; }
    return 0;
}
```

```text
ordinary: plain=343.236166 value=343.236166 std_dev=0.292714 note=0 (nothing to report)
exact: plain=343.236166 value=343.236166 std_dev=0.000000 note=0 (nothing to report)
warning: plain=20.046940 value=20.046940 std_dev=6.014082 note=257 (near_limit)
bad std_dev: status=272 kind=16
```

### Linked inputs

The lower-level `_propagate` call takes arrays instead of structs. Use it when inputs are
linked (correlated). `values` and `std_devs` have one number for each input, in the order of
the plain call. `correlation` is a row-major square matrix with one row and one column for each input.
Pass NULL for `correlation` to mean no link between inputs.
`out_grad` is a row-major array of partial derivatives with one row for each output and one
column for each input. Pass NULL for `out_grad` if you do not need it.
The detail pointer can also be NULL. An invalid matrix returns status 17 and changes nothing.
The `_f32_propagate` calls use `float` arrays.

```c
#include "ricemath_acoustics_uncertain.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    /* temperature (K) and pressure (Pa), with their standard deviations */
    const double values[2] = {293.15, 101325.0};
    const double std_devs[2] = {0.5, 100.0};
    /* row-major 2 by 2 correlation matrix; NULL would mean no correlation */
    const double correlation[4] = {1.0, 0.5, 0.5, 1.0};
    double gradient[2] = {0, 0}; /* row-major: one row per output, one column per input */
    rm_measured_out out = {0, 0, 0};
    int32_t status = rm_acoustics_air_density_propagate(values, std_devs, correlation, &out,
                                                        gradient, NULL);
    if (status != 0) { return 1; }
    printf("air_density: value=%.6f std_dev=%.6f note=%" PRId32 "\n", out.value, out.std_dev,
           out.note);
    printf("gradient: %.6f %.6f\n", gradient[0], gradient[1]);
    return out.note == 0 ? 0 : 1;
}
```

```text
air_density: value=1.204089 std_dev=0.001786 note=0
gradient: -0.004107 0.000012
```

## Release notes

### Unreleased

The C library provides double and float calls, a C header and caller-owned error details.
Build it from a checkout. There is no C package in a registry.
See the [full release notes](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).
Include the library version, your input values and the error detail.

### Core measured forms outside the C ABI

- `centre_time_u`: not exported, the C form comes with its own task.
- `equivalent_level_u`: not exported, the C form comes with its own task.
- `exposure_level_u`: not exported, the C form comes with its own task.
- `daily_exposure_level_u`: not exported, the C form comes with its own task.
- `calibration_factor_u`: not exported, the C form comes with its own task.
- `rectangular_mode_frequency_u`: not exported, the C form comes with its own task.
- `fitzroy_reverberation_time_u`: not exported, the C form comes with its own task.

## Technical notes

`python3 -I tools/gen_capi.py` generates the header
[`capi/include/ricemath_acoustics.h`](https://github.com/ricemath/ricemath-acoustics/blob/main/capi/include/ricemath_acoustics.h).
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


The C layer has no formulas of its own. The core allocates nothing.
Unsafe code is confined to the C boundary.
The [specifications](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/) give the formulas and input rules.

The [C99 example](https://github.com/ricemath/ricemath-acoustics/blob/main/capi/examples/example.c)
uses only the C standard library and the public header.
Build it with an Install command in place of `prog.c`.
The gate compares its double and float output with this block:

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


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
