# ricemath-acoustics, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

This page is for people who call the library from C. The C library has the same functions in two number types: `double` (names without a suffix) and `float` (names that end in `_f32`). The header `ricemath_acoustics.h` also works in C++.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout of [the repository](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md).

Supported:

- A C99 compiler (`cc`, `gcc` or `clang`), or a C++11 compiler for C++.
- Rust 1.85 or newer, to build the library.
- Linux for the commands below. A microcontroller build is possible (see Technical notes).

Build the static and shared libraries from the root of the checkout:

```sh
cargo build --release -p ricemath-acoustics-capi
```

Include the header in your program. The header file is `capi/include/ricemath_acoustics.h`.

```c
#include "ricemath_acoustics.h"
```

On Linux, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and give its place when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_acoustics_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

This complete program gets a result. It adds two sound levels of 90 dB.

```c
#include "ricemath_acoustics.h"
#include <stdio.h>

int main(void) {
    const double levels[] = {90, 90};
    double total = 0;
    if (rm_acoustics_db_sum(levels, 2, &total, NULL) != 0) { return 1; }
    printf("db_sum: %.9g\n", total);
    return 0;
}
```

```text
db_sum: 93.0103
```

This complete program shows an error. The pressure is below 0, so the function returns a status code that is not 0. The detail struct names the bad input.

```c
#include "ricemath_acoustics.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    double density = 0;
    rm_acoustics_error_detail d;
    int32_t code = rm_acoustics_air_density(300, -1, &density, &d);
    if (code != 0) {
        printf("code=%" PRId32 " kind=%s field=%s\n", code, rm_acoustics_error_kind_name(code), d.field);
        return 0;
    }
    printf("density: %.9g\n", density);
    return 0;
}
```

```text
code=513 kind=invalid_input field=pressure
```

The examples in the function sections are not complete programs. Put each one inside `main`, after `#include "ricemath_acoustics.h"`, `#include <math.h>` and `#include <stdio.h>`.

## Words to know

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

## Functions

Each function returns a status code. It writes its result through the pointer `out`. The index links to the section of each function.

- [`air_density`](#air_density): Density (kg/m³)
- [`characteristic_impedance_air`](#characteristic_impedance_air): Impedance (Pa s/m)
- [`speed_of_sound_air`](#speed_of_sound_air): Speed (m/s)
- [`wavelength`](#wavelength): Wavelength (m)
- [`band_edges`](#band_edges): Lower, centre, upper (Hz)
- [`band_index`](#band_index): Index (1)
- [`exact_centre_frequency`](#exact_centre_frequency): Centre (Hz)
- [`centre_time`](#centre_time): Centre time (s)
- [`clarity`](#clarity): Clarity (dB)
- [`definition`](#definition): Early energy fraction (1)
- [`amplitude_ratio_from_db`](#amplitude_ratio_from_db): Amplitude ratio (1)
- [`db_difference`](#db_difference): Source level (dB)
- [`db_from_amplitude_ratio`](#db_from_amplitude_ratio): Level (dB)
- [`db_from_power_ratio`](#db_from_power_ratio): Level (dB)
- [`db_mean`](#db_mean): Energy mean (dB)
- [`db_sum`](#db_sum): Energy sum (dB)
- [`power_ratio_from_db`](#power_ratio_from_db): Power ratio (1)
- [`decay_time`](#decay_time): Time (s)
- [`decay_time_between`](#decay_time_between): Time (s)
- [`schroeder_decay`](#schroeder_decay): Writes decay (dB)
- [`equivalent_level`](#equivalent_level): Leq (dB re reference)
- [`exceedance_level`](#exceedance_level): Ln (dB)
- [`exposure_level`](#exposure_level): SEL (dB re reference² × 1 s)
- [`exposure_level_from_leq`](#exposure_level_from_leq): SEL (dB re reference² × 1 s)
- [`critical_frequency`](#critical_frequency): Frequency (Hz)
- [`mass_law_diffuse`](#mass_law_diffuse): Loss (dB)
- [`mass_law_normal`](#mass_law_normal): Loss (dB)
- [`absorption_area`](#absorption_area): Area (m²)
- [`eyring_reverberation_time`](#eyring_reverberation_time): Time (s)
- [`mean_absorption_coefficient`](#mean_absorption_coefficient): Mean coefficient (1)
- [`millington_reverberation_time`](#millington_reverberation_time): Time (s)
- [`sabine_reverberation_time`](#sabine_reverberation_time): Time (s)
- [`a_weighting`](#a_weighting): Correction (dB)
- [`c_weighting`](#c_weighting): Correction (dB)
- [`frequency_weighting`](#frequency_weighting): Correction (dB)

### `air_density`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:**

```c
int32_t rm_acoustics_air_density(double temperature, double pressure, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_air_density_f32(float temperature, float pressure, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | Air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `double` | Pa | Absolute air pressure in pascal (Pa). | Finite and greater than 0. Do not use gauge pressure. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** density in kilograms per cubic metre (kg/m^3). The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The temperature or the pressure is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_air_density(293.15, 101325, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
1.20408893
```

- **Method:** It uses the ideal-gas rule for dry air.

### `characteristic_impedance_air`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:**

```c
int32_t rm_acoustics_characteristic_impedance_air(double temperature, double pressure, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_characteristic_impedance_air_f32(float temperature, float pressure, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | Air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `double` | Pa | Absolute air pressure in pascal (Pa). | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** impedance in rayl (Pa s/m). The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The temperature or the pressure is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_characteristic_impedance_air(293.15, 101325, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
413.286868
```

- **Method:** It multiplies the air density by the speed of sound.

### `speed_of_sound_air`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:**

```c
int32_t rm_acoustics_speed_of_sound_air(double temperature, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_air_f32(float temperature, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `temperature` | `double` | K | Air temperature in kelvin (K). | Finite and greater than 0. Add 273.15 to a Celsius value. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** speed of sound in metres per second (m/s). The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The temperature is not a finite number or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_speed_of_sound_air(293.15, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
343.236166
```

- **Method:** It uses the ideal-gas rule for dry air.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:**

```c
int32_t rm_acoustics_wavelength(double speed, double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_wavelength_f32(float speed, float frequency, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `double` | m/s | Speed of sound in m/s. | Finite and greater than 0. |
| `frequency` | `double` | Hz | Frequency in Hz. | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** wavelength in metres (m) when the inputs are in m/s and Hz. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The speed or the frequency is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_wavelength(343, 1000, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.343
```

- **Method:** It divides the speed by the frequency.

### `band_edges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:**

```c
int32_t rm_acoustics_band_edges(uint32_t fraction, int32_t index, rm_acoustics_band *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_edges_f32(uint32_t fraction, int32_t index, rm_acoustics_band_f32 *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | none | The band size as a part of an octave. | A whole number of 1 or more. |
| `index` | `int32_t` | none | The band number. | Any whole number. |
| `out` | `rm_acoustics_band *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** The function writes a `rm_acoustics_band` struct to `out`. Its fields are `lower`, `centre` and `upper`, in Hz, in this order. On error `out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `fraction` is 0. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): One value is not finite or is too small for the float type. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    rm_acoustics_band out;
    if (rm_acoustics_band_edges(3, 4, &out, NULL) != 0) { return 1; }
    printf("%.9g %.9g %.9g\n", out.lower, out.centre, out.upper);
```

```text
2238.72114 2511.88643 2818.38293
```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

### `band_index`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:**

```c
int32_t rm_acoustics_band_index(uint32_t fraction, double frequency, int32_t *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_band_index_f32(uint32_t fraction, float frequency, int32_t *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | none | The band size as a part of an octave. | A whole number of 1 or more. |
| `frequency` | `double` | Hz | The frequency in Hz. | Finite and greater than 0. |
| `out` | `int32_t *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the band number, a whole number. The function writes it to `*out` (`int32_t`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `fraction` is 0, or the frequency is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The band number does not fit in a 32-bit whole number or an edge is not usable. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    int32_t out;
    if (rm_acoustics_band_index(3, 1000, &out, NULL) != 0) { return 1; }
    printf("%d\n", out);
```

```text
0
```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### `exact_centre_frequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:**

```c
int32_t rm_acoustics_exact_centre_frequency(uint32_t fraction, int32_t index, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exact_centre_frequency_f32(uint32_t fraction, int32_t index, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fraction` | `uint32_t` | none | The band size as a part of an octave. | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
| `index` | `int32_t` | none | The band number. | Any whole number. Band 0 is at or near 1000 Hz. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the exact centre frequency in Hz. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `fraction` is 0. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The frequency is not finite or is too small for the float type. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_exact_centre_frequency(3, 4, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
2511.88643
```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

### `centre_time`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:**

```c
int32_t rm_acoustics_centre_time(const double *impulse, size_t impulse_len, double sample_rate, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_centre_time_f32(const float *impulse, size_t impulse_len, float sample_rate, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `impulse_len` | `size_t` | elements | Number of elements of `impulse`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `sample_rate` | `double` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the centre time in seconds. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double impulse[600];
    size_t i;
    for (i = 0; i < 600; i++) {
        impulse[i] = exp(-(double)i / 40.0) * (i % 2 == 0 ? 1.0 : -1.0);
    }
    double out;
    if (rm_acoustics_centre_time(impulse, 600, 1000, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.0195041665
```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:**

```c
int32_t rm_acoustics_clarity(const double *impulse, size_t impulse_len, double sample_rate, double early_time, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_clarity_f32(const float *impulse, size_t impulse_len, float sample_rate, float early_time, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `impulse_len` | `size_t` | elements | Number of elements of `impulse`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `sample_rate` | `double` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `double` | seconds | The end of the early part, in seconds (not milliseconds). | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the clarity in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0, or the early or late part has no energy. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double impulse[600];
    size_t i;
    for (i = 0; i < 600; i++) {
        impulse[i] = exp(-(double)i / 40.0) * (i % 2 == 0 ? 1.0 : -1.0);
    }
    double out;
    if (rm_acoustics_clarity(impulse, 600, 1000, 0.08, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
17.291498
```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:**

```c
int32_t rm_acoustics_definition(const double *impulse, size_t impulse_len, double sample_rate, double early_time, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_definition_f32(const float *impulse, size_t impulse_len, float sample_rate, float early_time, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `impulse_len` | `size_t` | elements | Number of elements of `impulse`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `sample_rate` | `double` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `double` | seconds | The end of the early part, in seconds. | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** a fraction from 0 to 1. It is not a percent. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double impulse[600];
    size_t i;
    for (i = 0; i < 600; i++) {
        impulse[i] = exp(-(double)i / 40.0) * (i % 2 == 0 ? 1.0 : -1.0);
    }
    double out;
    if (rm_acoustics_definition(impulse, 600, 1000, 0.05, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.917915001
```

- **Method:** It divides the early energy by the total energy.

### `amplitude_ratio_from_db`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:**

```c
int32_t rm_acoustics_amplitude_ratio_from_db(double level, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_amplitude_ratio_from_db_f32(float level, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `double` | dB | A level in dB. | Finite. A negative level is allowed. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the amplitude ratio, no unit. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The level is not finite. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The ratio is too large for the float type. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_amplitude_ratio_from_db(6, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
1.99526231
```

- **Method:** It computes 10 to the power of the level divided by 20.

### `db_difference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:**

```c
int32_t rm_acoustics_db_difference(double total, double background, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_difference_f32(float total, float background, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total` | `double` | dB | The level of source and background together, in dB. | Finite. |
| `background` | `double` | dB | The level of the background alone, in dB. | Finite. It must be lower than `total`. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the level of the source alone, in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): An input is not finite. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): `total` is not greater than `background`. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_db_difference(70, 64, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
68.7437242
```

- **Method:** It subtracts the energy of the background from the energy of the total.

### `db_from_amplitude_ratio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:**

```c
int32_t rm_acoustics_db_from_amplitude_ratio(double ratio, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_amplitude_ratio_f32(float ratio, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `double` | none | Amplitude divided by the reference amplitude. | No unit. Finite and 0 or more. 0 gives no value. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the level in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The ratio is negative or not finite. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The ratio is 0. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_db_from_amplitude_ratio(10, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
20
```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

### `db_from_power_ratio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:**

```c
int32_t rm_acoustics_db_from_power_ratio(double ratio, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_power_ratio_f32(float ratio, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `double` | none | Power divided by the reference power. | No unit. Finite and 0 or more. 0 gives no value. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the level in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The ratio is negative or not finite. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The ratio is 0. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_db_from_power_ratio(100, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
20
```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

### `db_mean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:**

```c
int32_t rm_acoustics_db_mean(const double *levels, size_t levels_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_mean_f32(const float *levels, size_t levels_len, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `const double *` | dB with the same reference | A list of levels in dB with the same reference. | At least one value. Each value is finite. |
| `levels_len` | `size_t` | elements | Number of elements of `levels`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the mean level in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The list is empty or has a value that is not finite. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    const double levels[] = {60, 63, 57};
    double out;
    if (rm_acoustics_db_mean(levels, 3, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
60.6650601
```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `db_sum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:**

```c
int32_t rm_acoustics_db_sum(const double *levels, size_t levels_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_sum_f32(const float *levels, size_t levels_len, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `const double *` | dB with the same reference | A list of levels in dB with the same reference. | At least one value. Each value is finite. A negative level is allowed. |
| `levels_len` | `size_t` | elements | Number of elements of `levels`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the total level in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The list is empty or has a value that is not finite. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    const double levels[] = {60, 63, 57};
    double out;
    if (rm_acoustics_db_sum(levels, 3, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
65.4362727
```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

### `power_ratio_from_db`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:**

```c
int32_t rm_acoustics_power_ratio_from_db(double level, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_power_ratio_from_db_f32(float level, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `level` | `double` | dB | A level in dB. | Finite. A negative level is allowed. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the power ratio, no unit. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The level is not finite. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The ratio is too large for the float type. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_power_ratio_from_db(3, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
1.99526231
```

- **Method:** It computes 10 to the power of the level divided by 10.

### `decay_time`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:**

```c
int32_t rm_acoustics_decay_time(const double *impulse, size_t impulse_len, double sample_rate, int32_t range, double *scratch, size_t scratch_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_decay_time_f32(const float *impulse, size_t impulse_len, float sample_rate, int32_t range, float *scratch, size_t scratch_len, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `impulse_len` | `size_t` | elements | Number of elements of `impulse`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `sample_rate` | `double` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `range` | `int32_t` | 0 to -10 dB | `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB). | none |
| `scratch` | `double *` | none | A working list. | It must be as long as `impulse` or longer. |
| `scratch_len` | `size_t` | elements | Number of elements of `scratch`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the reverberation time in seconds. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double impulse[600], scratch[600];
    size_t i;
    for (i = 0; i < 600; i++) {
        impulse[i] = exp(-(double)i / 40.0) * (i % 2 == 0 ? 1.0 : -1.0);
    }
    double out;
    if (rm_acoustics_decay_time(impulse, 600, 1000, RM_ACOUSTICS_DECAY_RANGE_T20, scratch, 600, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.276310211
```

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `decay_time_between`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:**

```c
int32_t rm_acoustics_decay_time_between(const double *impulse, size_t impulse_len, double sample_rate, double start_db, double end_db, double *scratch, size_t scratch_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_decay_time_between_f32(const float *impulse, size_t impulse_len, float sample_rate, float start_db, float end_db, float *scratch, size_t scratch_len, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | none | The impulse response, a list of samples. | At least one value. Each value is finite. |
| `impulse_len` | `size_t` | elements | Number of elements of `impulse`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `sample_rate` | `double` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `start_db` | `double` | dB | The level where the fit starts, in dB. | Finite and 0 or less. |
| `end_db` | `double` | dB | The level where the fit ends, in dB. | Finite and lower than `start_db`. |
| `scratch` | `double *` | none | A working list. | It must be as long as `impulse` or longer. |
| `scratch_len` | `size_t` | elements | Number of elements of `scratch`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the reverberation time in seconds. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db`. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double impulse[600], scratch[600];
    size_t i;
    for (i = 0; i < 600; i++) {
        impulse[i] = exp(-(double)i / 40.0) * (i % 2 == 0 ? 1.0 : -1.0);
    }
    double out;
    if (rm_acoustics_decay_time_between(impulse, 600, 1000, -5, -25, scratch, 600, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.276310211
```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### `schroeder_decay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:**

```c
int32_t rm_acoustics_schroeder_decay(const double *impulse, size_t impulse_len, double *out, size_t out_len, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_schroeder_decay_f32(const float *impulse, size_t impulse_len, float *out, size_t out_len, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `impulse` | `const double *` | none | The impulse response, a list of samples. | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
| `impulse_len` | `size_t` | elements | Number of elements of `impulse`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `out_len` | `size_t` | elements | Number of elements of `out`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise. The function returns only a status code. On success `out` holds `impulse_len` values.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `impulse` is empty or has a value that is not finite, or `out` is too short. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double impulse[600], curve[600];
    size_t i;
    for (i = 0; i < 600; i++) {
        impulse[i] = exp(-(double)i / 40.0) * (i % 2 == 0 ? 1.0 : -1.0);
    }
    if (rm_acoustics_schroeder_decay(impulse, 600, curve, 600, NULL) != 0) { return 1; }
    printf("%.6g %.6g %.6g\n", curve[0], curve[100], curve[300]);
```

```text
0 -21.7147 -65.1442
```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `equivalent_level`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:**

```c
int32_t rm_acoustics_equivalent_level(const double *pressures, size_t pressures_len, double reference, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_equivalent_level_f32(const float *pressures, size_t pressures_len, float reference, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `const double *` | time | Sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. A negative sample is allowed. |
| `pressures_len` | `size_t` | elements | Number of elements of `pressures`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `reference` | `double` | the same unit | The reference pressure, in the same unit. | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the level (Leq) in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `pressures` is empty or not finite, or `reference` is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    const double pressures[] = {0.02, -0.05, 0.1, -0.03};
    double out;
    if (rm_acoustics_equivalent_level(pressures, 4, 0.00002, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
69.357591
```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exceedance_level`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:**

```c
int32_t rm_acoustics_exceedance_level(double *levels, size_t levels_len, double percent, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exceedance_level_f32(float *levels, size_t levels_len, float percent, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `double *` | dB | A list of measured levels in dB. | At least one value. Each value is finite. The function sorts this list in place, largest first. |
| `levels_len` | `size_t` | elements | Number of elements of `levels`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `percent` | `double` | none | The percent of time, from 0 to 100. | Finite. Give 10 for 10 percent, not 0.1. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the level in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double levels[] = {55, 62, 48, 70, 58};
    double out;
    if (rm_acoustics_exceedance_level(levels, 5, 10, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
70
```

- **Method:** It sorts the levels and picks the one at the nearest rank.

### `exposure_level`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:**

```c
int32_t rm_acoustics_exposure_level(const double *pressures, size_t pressures_len, double sample_rate, double reference, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exposure_level_f32(const float *pressures, size_t pressures_len, float sample_rate, float reference, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pressures` | `const double *` | none | Sound pressure samples, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. |
| `pressures_len` | `size_t` | elements | Number of elements of `pressures`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `sample_rate` | `double` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `reference` | `double` | the same unit | The reference pressure, in the same unit. | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the sound exposure level (SEL) in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): All samples are 0. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    const double pressures[] = {0.02, -0.05, 0.1, -0.03};
    double out;
    if (rm_acoustics_exposure_level(pressures, 4, 4, 0.00002, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
69.357591
```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposure_level_from_leq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:**

```c
int32_t rm_acoustics_exposure_level_from_leq(double leq, double duration, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exposure_level_from_leq_f32(float leq, float duration, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `leq` | `double` | dB | The average level in dB. | Finite. |
| `duration` | `double` | seconds | The time of the event in seconds. | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the sound exposure level in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): `leq` is not finite, or `duration` is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_exposure_level_from_leq(75, 3600, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
110.563025
```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `critical_frequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:**

```c
int32_t rm_acoustics_critical_frequency(double speed, double thickness, double young_modulus, double density, double poisson_ratio, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_frequency_f32(float speed, float thickness, float young_modulus, float density, float poisson_ratio, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `speed` | `double` | the air | Speed of sound in the air, in m/s. | Finite and greater than 0. |
| `thickness` | `double` | metres | Plate thickness in metres (not millimetres). | Finite and greater than 0. |
| `young_modulus` | `double` | Pa | Stiffness of the material in pascal (Pa). | Finite and greater than 0. |
| `density` | `double` | none | Density of the material in kg/m^3. | Finite and greater than 0. |
| `poisson_ratio` | `double` | none | How much the material gets thinner when you stretch it. | No unit. Finite, from 0 up to but not including 1. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the critical frequency in Hz. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): An input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_critical_frequency(343, 0.012, 3.0e9, 1200, 0.3, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
3261.13247
```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### `mass_law_diffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:**

```c
int32_t rm_acoustics_mass_law_diffuse(double surface_mass, double frequency, double impedance, double limit_angle, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_diffuse_f32(float surface_mass, float frequency, float impedance, float limit_angle, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `double` | none | Mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | `double` | Hz | Frequency in Hz. | Finite and greater than 0. |
| `impedance` | `double` | rayl | Impedance of the air in rayl. | Finite and greater than 0. |
| `limit_angle` | `double` | not degrees | The largest angle of the sound to the wall, in radians (not degrees). | Finite, greater than 0 and at most pi/2. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** transmission loss in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): An input is not finite or is 0 or less, or the angle is above pi/2. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): An inner value or the result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_mass_law_diffuse(10, 500, 413, 1.3, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
27.0841123
```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `mass_law_normal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:**

```c
int32_t rm_acoustics_mass_law_normal(double surface_mass, double frequency, double impedance, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_normal_f32(float surface_mass, float frequency, float impedance, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_mass` | `double` | none | Mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | `double` | Hz | Frequency in Hz. | Finite and greater than 0. |
| `impedance` | `double` | rayl | Impedance of the air in rayl. | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** transmission loss in dB. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): An input is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): An inner value or the result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_mass_law_normal(10, 500, 413, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
31.6063977
```

- **Method:** It uses the mass law for a limp wall at normal incidence.

### `absorption_area`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:**

```c
int32_t rm_acoustics_absorption_area(const double *areas, size_t areas_len, const double *coefficients, size_t coefficients_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_absorption_area_f32(const float *areas, size_t areas_len, const float *coefficients, size_t coefficients_len, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `const double *` | none | The area of each surface, for example in m^2. | At least one value. Each value is finite and 0 or more. |
| `areas_len` | `size_t` | elements | Number of elements of `areas`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `coefficients` | `const double *` | none | The absorption coefficient of each surface. | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |
| `coefficients_len` | `size_t` | elements | Number of elements of `coefficients`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the absorption area in the same unit as the areas (for example m^2). The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): A list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The sum is not finite. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    const double areas[] = {30, 20};
    const double coefficients[] = {0.1, 0.6};
    double out;
    if (rm_acoustics_absorption_area(areas, 2, coefficients, 2, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
15
```

- **Method:** It multiplies each area by its coefficient and adds the results.

### `eyring_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:**

```c
int32_t rm_acoustics_eyring_reverberation_time(double volume, double surface_area, double mean_coefficient, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_reverberation_time_f32(float volume, float surface_area, float mean_coefficient, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | none | Room volume in m^3. | Finite and greater than 0. |
| `surface_area` | `double` | none | Total area of all room surfaces in m^2. | Finite and greater than 0. |
| `mean_coefficient` | `double` | none | Mean absorption coefficient. | Finite and from 0 to 1. |
| `speed` | `double` | m/s | Speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `double` | none | How much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** reverberation time in seconds. A coefficient of 1 gives 0. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): An input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): There is no absorption at all or the result is not finite. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_eyring_reverberation_time(150, 190, 0.2, 343, 0, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.570014795
```

- **Method:** It uses the Eyring formula.

### `mean_absorption_coefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:**

```c
int32_t rm_acoustics_mean_absorption_coefficient(const double *areas, size_t areas_len, const double *coefficients, size_t coefficients_len, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mean_absorption_coefficient_f32(const float *areas, size_t areas_len, const float *coefficients, size_t coefficients_len, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `areas` | `const double *` | one unit | The area of each surface, in one unit. | At least one value. Each value is finite and 0 or more. |
| `areas_len` | `size_t` | elements | Number of elements of `areas`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `coefficients` | `const double *` | none | The absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |
| `coefficients_len` | `size_t` | elements | Number of elements of `coefficients`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the mean coefficient, from 0 to 1, no unit. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): A list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The total area is 0 or the result is not finite. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    const double areas[] = {30, 20};
    const double coefficients[] = {0.1, 0.6};
    double out;
    if (rm_acoustics_mean_absorption_coefficient(areas, 2, coefficients, 2, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.3
```

- **Method:** It divides the absorption area by the total area.

### `millington_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:**

```c
int32_t rm_acoustics_millington_reverberation_time(double volume, const double *areas, size_t areas_len, const double *coefficients, size_t coefficients_len, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_millington_reverberation_time_f32(float volume, const float *areas, size_t areas_len, const float *coefficients, size_t coefficients_len, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | none | Room volume in m^3. | Finite and greater than 0. |
| `areas` | `const double *` | none | The area of each surface in m^2. | At least one value. Each value is finite and 0 or more. |
| `areas_len` | `size_t` | elements | Number of elements of `areas`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `coefficients` | `const double *` | none | The absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |
| `coefficients_len` | `size_t` | elements | Number of elements of `coefficients`. It counts elements, not bytes. | Not 0. Must match the real size. |
| `speed` | `double` | m/s | Speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `double` | none | How much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** reverberation time in seconds. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): An input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): There is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    const double areas[] = {30, 20};
    const double coefficients[] = {0.1, 0.6};
    double out;
    if (rm_acoustics_millington_reverberation_time(150, areas, 2, coefficients, 2, 343, 0, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
1.12474938
```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### `sabine_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:**

```c
int32_t rm_acoustics_sabine_reverberation_time(double volume, double absorption_area, double speed, double attenuation, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_reverberation_time_f32(float volume, float absorption_area, float speed, float attenuation, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `double` | none | Room volume in m^3. | Finite and greater than 0. |
| `absorption_area` | `double` | none | Absorption area in m^2. | Finite and 0 or more. |
| `speed` | `double` | m/s | Speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `double` | none | How much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** reverberation time in seconds. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): An input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): There is no absorption at all or the result is not finite. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_sabine_reverberation_time(150, 25, 343, 0, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.966682954
```

- **Method:** It uses the Sabine formula.

### `a_weighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:**

```c
int32_t rm_acoustics_a_weighting(double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_a_weighting_f32(float frequency, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `double` | Hz | Frequency in Hz (not radians for each second). | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The frequency is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_a_weighting(100, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
-19.1424324
```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

### `c_weighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:**

```c
int32_t rm_acoustics_c_weighting(double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_c_weighting_f32(float frequency, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frequency` | `double` | Hz | Frequency in Hz (not radians for each second). | Finite and greater than 0. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The frequency is not finite or is 0 or less. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): The result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_c_weighting(100, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
-0.299537699
```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequency_weighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:**

```c
int32_t rm_acoustics_frequency_weighting(int32_t weighting, double frequency, double *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_frequency_weighting_f32(int32_t weighting, float frequency, float *out, rm_acoustics_error_detail *detail);
```

  The `_f32` function has the same inputs and result with `float` in the place of `double`.
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weighting` | `int32_t` | none | `A`, `C` or `Z`. | none |
| `frequency` | `double` | Hz | Frequency in Hz. | Finite and greater than 0. This is also true for Z. |
| `out` | `double *` | see Result | Where the result is written. | Not null. Must not overlap an input. |
| `detail` | `rm_acoustics_error_detail *` | none | Optional place for the error details. | May be null. |

- **Result:** the correction in dB. For Z it is exactly 0. The function writes it to `*out` (`double`) and returns 0. On error `*out` stays unchanged.
- **Errors:**

- `RM_ACOUSTICS_INVALID_INPUT` (1): The frequency is not finite or is 0 or less, also for Z. Read `detail->field` and the position in the code, then correct that input.
- `RM_ACOUSTICS_NO_VALUE` (2): For A and C it also fails when the result is not a finite number. No result exists for these inputs. Change the inputs.
- `RM_ACOUSTICS_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer. The error names the first null pointer.
- `RM_ACOUSTICS_PANIC` (4): the library had an internal error. This should not happen. Report it.

- **Example:** put this code inside `main`. It prints the result.

```c
    double out;
    if (rm_acoustics_frequency_weighting(RM_ACOUSTICS_WEIGHTING_A, 1000, &out, NULL) != 0) { return 1; }
    printf("%.9g\n", out);
```

```text
0.000344464333
```

- **Method:** It calls the A function, the C function or returns 0 for Z.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## More functions

The C library has more functions. They have the same call pattern: inputs first, then `out`, then the optional `detail`. Both precisions exist (`_f32` for `float`). Units are SI. This table lists their parameters.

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

### Pointers, buffers and ownership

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

## Accuracy

The library was compared with a slow, exact calculation (mpmath, with 60 digits) and, for some functions, with the Python package numpy. The comparison has 1,072 rows for `double` and 1,063 rows for `float`. It covers 35 functions of the Rust core. The C functions give the same bits as the Rust functions. A test replays the comparison rows through the C functions.

A row passes when |result − exact value| ≤ k × eps × scale. The largest error was 33.236 in units of eps × scale (the function `band_edges`, `f32`). The bound k of that row was 256. These checks describe the test data. They do not guarantee the accuracy for every input. The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json) gives the numbers for each function.

## Release notes

Newest first. Only changes that a user of the C library can see.

- C library: 35 functions in `f64` and `f32`, a header file, and error codes with details. Build it from a checkout. It is in no package registry.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-acoustics/issues).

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

The library has no formula of its own: each result has the bits of the Rust result.
The core allocates nothing; `unsafe` is confined to the C boundary. Input rules and formulas are in [the specifications](https://github.com/ricemath/ricemath-acoustics/blob/main/spec/).

### Parameter tables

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

### Program of the gate

[`capi/examples/example.c`](https://github.com/ricemath/ricemath-acoustics/blob/main/capi/examples/example.c) is a C99 program using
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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
