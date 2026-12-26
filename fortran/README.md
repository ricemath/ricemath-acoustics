# ricemath-acoustics for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

The Fortran binding calls the C library of this package through `iso_c_binding`. Every function is a
subroutine. The result is the argument before `status`. A `status` of 0 means success. Any other value is an
error code, and `error_kind_name(status)` gives its name.

## Plain example

```fortran
program speed
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics
  implicit none
  real(c_double) :: c
  integer(c_int32_t) :: status
  call speed_of_sound_air(293.15_c_double, c, status)
  if (status /= 0) error stop error_kind_name(status)
  print '(f8.3)', c
end program
```

Build the C library first (`cargo build --release -p ricemath-acoustics-capi`). Then compile
`fortran/src/ricemath_acoustics.f90` and link `target/release/libricemath_acoustics_capi.a` with
`-ldl -lpthread -lm`.

## Measured inputs and uncertainty notes

This section is separate from the plain example. Plain calls do not change: they keep their
arguments, types, error messages and result bits. Use the module `ricemath_acoustics_measured` instead
of `ricemath_acoustics` when you want both kinds of call under one name. The module also exports every plain name.

A measured call has the same name as the plain call. Give one `measured(value, std_dev)` for each real input,
in the plain order, then a `measured_result`, then `status`. An optional last argument is the correlation
matrix of the inputs. If you leave it out, the inputs are independent. `exact(value)` is an input with no
uncertainty. Measured calls use double precision.

```fortran
program paired
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics_measured
  implicit none
  real(c_double) :: rho
  type(measured_result) :: r
  integer(c_int32_t) :: status
  ! The plain call, unchanged.
  call air_density(293.15_c_double, 101325.0_c_double, rho, status)
  ! The measured call with the same name.
  call air_density(measured(293.15_c_double, 0.5_c_double), &
      measured(101325.0_c_double, 100.0_c_double), r, status)
  if (status /= 0) error stop error_kind_name(status)
  print '(3(a,f10.5))', 'plain ', rho, '  value ', r%value, '  std_dev ', r%std_dev
  print '(a,2f12.7)', 'gradient ', r%gradient
  if (note_kind(r) /= RA_NOTE_NONE) print '(a)', note_text(r)
end program
```

- `r%value` has the same bits as the plain result. `r%std_dev` is the combined standard deviation.
  `r%gradient` has one partial derivative for each input, also for an exact input.
- Variance is the sum over i and j of `g(i) g(j) u(i) u(j) r(i,j)`. The correlation matrix `r` must be
  square, symmetric, with a unit diagonal and positive semidefinite. Otherwise `error_kind(status)` is `RA_BAD_CORRELATION`.
- A negative, infinite or NaN `std_dev` gives `status` with `error_kind(status) == RA_BAD_STD_DEV` (`error_kind_name` returns `bad_std_dev`).
  A bad nominal input keeps the plain error code.
- `r%note` and `note_text(r)` report a note. `near_limit: <input>` means that the input
  plus or minus two standard deviations leaves its range, or that a seam is near. The call still succeeds.
  `unavailable` means that the output has no usable uncertainty. If every output is unavailable,
  `error_kind(status)` is `RA_ALL_UNAVAILABLE`.

## Example of the level calls

This program adds two levels and then takes a background away.

<!-- source of the level example -->
```fortran
program levels
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics
  implicit none
  real(c_double) :: total, gap
  integer(c_int32_t) :: status
  call db_sum([60.0_c_double, 60.0_c_double], total, status)
  if (status /= 0) error stop error_kind_name(status)
  call db_difference(total, 60.0_c_double, gap, status)
  if (status /= 0) error stop error_kind_name(status)
  print '(a,f7.3)', 'sum ', total
  print '(a,f7.3)', 'difference ', gap
end program
```

It prints:

<!-- expected output of the level example -->
```text
sum  63.010
difference  60.000
```

## Functions

Each function is a subroutine. The call with `_f32` at the end of the name uses single precision. The result is the argument before `status`.

### speed_of_sound_air

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**Call:**

```fortran
call speed_of_sound_air(temperature, out, status)
real(c_double), intent(in) :: temperature
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `speed_of_sound_air_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value.

**Result:** speed of sound in metres per second (m/s).

**It fails when:** the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### air_density

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**Call:**

```fortran
call air_density(temperature, pressure, out, status)
real(c_double), intent(in) :: temperature
real(c_double), intent(in) :: pressure
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `air_density_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure.

**Result:** density in kilograms per cubic metre (kg/m^3).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### characteristic_impedance_air

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**Call:**

```fortran
call characteristic_impedance_air(temperature, pressure, out, status)
real(c_double), intent(in) :: temperature
real(c_double), intent(in) :: pressure
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `characteristic_impedance_air_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0.

**Result:** impedance in rayl (Pa s/m).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### wavelength

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**Call:**

```fortran
call wavelength(speed, frequency, out, status)
real(c_double), intent(in) :: speed
real(c_double), intent(in) :: frequency
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `wavelength_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**It fails when:** the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### exact_centre_frequency

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**Call:**

```fortran
call exact_centre_frequency(fraction, index, out, status)
integer(c_int32_t), intent(in) :: fraction
integer(c_int32_t), intent(in) :: index
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `exact_centre_frequency_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `fraction`: the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more.
- `index`: the band number. Any whole number. Band 0 is at or near 1000 Hz.

**Result:** the exact centre frequency in Hz.

**It fails when:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### band_edges

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**Call:**

```fortran
call band_edges(fraction, index, out, status)
integer(c_int32_t), intent(in) :: fraction
integer(c_int32_t), intent(in) :: index
type(ra_band), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `band_edges_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `index`: the band number. Any whole number.

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**It fails when:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### band_index

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**Call:**

```fortran
call band_index(fraction, frequency, out, status)
integer(c_int32_t), intent(in) :: fraction
real(c_double), intent(in) :: frequency
integer(c_int32_t), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `band_index_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `frequency`: the frequency in Hz. Finite and greater than 0.

**Result:** the band number, a whole number.

**It fails when:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### db_from_power_ratio

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**Call:**

```fortran
call db_from_power_ratio(ratio, out, status)
real(c_double), intent(in) :: ratio
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `db_from_power_ratio_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `ratio`: power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### db_from_amplitude_ratio

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**Call:**

```fortran
call db_from_amplitude_ratio(ratio, out, status)
real(c_double), intent(in) :: ratio
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `db_from_amplitude_ratio_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `ratio`: amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### power_ratio_from_db

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**Call:**

```fortran
call power_ratio_from_db(level, out, status)
real(c_double), intent(in) :: level
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `power_ratio_from_db_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the power ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### amplitude_ratio_from_db

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**Call:**

```fortran
call amplitude_ratio_from_db(level, out, status)
real(c_double), intent(in) :: level
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `amplitude_ratio_from_db_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the amplitude ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### db_sum

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**Call:**

```fortran
call db_sum(levels, out, status)
real(c_double), intent(in) :: levels(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `db_sum_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed.

**Result:** the total level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### db_mean

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**Call:**

```fortran
call db_mean(levels, out, status)
real(c_double), intent(in) :: levels(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `db_mean_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite.

**Result:** the mean level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### db_difference

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**Call:**

```fortran
call db_difference(total, background, out, status)
real(c_double), intent(in) :: total
real(c_double), intent(in) :: background
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `db_difference_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `total`: the level of source and background together, in dB. Finite.
- `background`: the level of the background alone, in dB. Finite. It must be lower than `total`.

**Result:** the level of the source alone, in dB.

**It fails when:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### schroeder_decay

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**Call:**

```fortran
call schroeder_decay(impulse, out, status)
real(c_double), intent(in) :: impulse(:)
real(c_double), intent(out) :: out(:)
integer(c_int32_t), intent(out) :: status
```

The call `schroeder_decay_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound.
- `out`: an empty list for the result. It must be as long as `impulse` or longer.

**Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

**It fails when:** `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### decay_time

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

**Call:**

```fortran
call decay_time(impulse, sample_rate, range, scratch, out, status)
real(c_double), intent(in) :: impulse(:)
real(c_double), intent(in) :: sample_rate
integer(c_int32_t), intent(in) :: range
real(c_double), intent(out) :: scratch(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `decay_time_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB).
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### decay_time_between

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**Call:**

```fortran
call decay_time_between(impulse, sample_rate, start_db, end_db, scratch, out, status)
real(c_double), intent(in) :: impulse(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(in) :: start_db
real(c_double), intent(in) :: end_db
real(c_double), intent(out) :: scratch(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `decay_time_between_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `start_db`: the level where the fit starts, in dB. Finite and 0 or less.
- `end_db`: the level where the fit ends, in dB. Finite and lower than `start_db`.
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### equivalent_level

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**Call:**

```fortran
call equivalent_level(pressures, reference, out, status)
real(c_double), intent(in) :: pressures(:)
real(c_double), intent(in) :: reference
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `equivalent_level_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the level (Leq) in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### exposure_level

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**Call:**

```fortran
call exposure_level(pressures, sample_rate, reference, out, status)
real(c_double), intent(in) :: pressures(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(in) :: reference
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `exposure_level_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the sound exposure level (SEL) in dB.

**It fails when:** `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### exposure_level_from_leq

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**Call:**

```fortran
call exposure_level_from_leq(leq, duration, out, status)
real(c_double), intent(in) :: leq
real(c_double), intent(in) :: duration
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `exposure_level_from_leq_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `leq`: the average level in dB. Finite.
- `duration`: the time of the event in seconds. Finite and greater than 0.

**Result:** the sound exposure level in dB.

**It fails when:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### exceedance_level

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**Call:**

```fortran
call exceedance_level(levels, percent, out, status)
real(c_double), intent(inout) :: levels(:)
real(c_double), intent(in) :: percent
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `exceedance_level_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `levels`: a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first.
- `percent`: the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1.

**Result:** the level in dB.

**It fails when:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### mass_law_normal

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**Call:**

```fortran
call mass_law_normal(surface_mass, frequency, impedance, out, status)
real(c_double), intent(in) :: surface_mass
real(c_double), intent(in) :: frequency
real(c_double), intent(in) :: impedance
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `mass_law_normal_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### mass_law_diffuse

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**Call:**

```fortran
call mass_law_diffuse(surface_mass, frequency, impedance, limit_angle, out, status)
real(c_double), intent(in) :: surface_mass
real(c_double), intent(in) :: frequency
real(c_double), intent(in) :: impedance
real(c_double), intent(in) :: limit_angle
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `mass_law_diffuse_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.
- `limit_angle`: the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### critical_frequency

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

**Call:**

```fortran
call critical_frequency(speed, thickness, young_modulus, density, poisson_ratio, out, status)
real(c_double), intent(in) :: speed
real(c_double), intent(in) :: thickness
real(c_double), intent(in) :: young_modulus
real(c_double), intent(in) :: density
real(c_double), intent(in) :: poisson_ratio
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `critical_frequency_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `speed`: speed of sound in the air, in m/s. Finite and greater than 0.
- `thickness`: plate thickness in metres (not millimetres). Finite and greater than 0.
- `young_modulus`: stiffness of the material in pascal (Pa). Finite and greater than 0.
- `density`: density of the material in kg/m^3. Finite and greater than 0.
- `poisson_ratio`: how much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1.

**Result:** the critical frequency in Hz.

**It fails when:** an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### absorption_area

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**Call:**

```fortran
call absorption_area(areas, coefficients, out, status)
real(c_double), intent(in) :: areas(:)
real(c_double), intent(in) :: coefficients(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `absorption_area_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `areas`: the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent.

**Result:** the absorption area in the same unit as the areas (for example m^2).

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### mean_absorption_coefficient

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**Call:**

```fortran
call mean_absorption_coefficient(areas, coefficients, out, status)
real(c_double), intent(in) :: areas(:)
real(c_double), intent(in) :: coefficients(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `mean_absorption_coefficient_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `areas`: the area of each surface, in one unit. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.

**Result:** the mean coefficient, from 0 to 1, no unit.

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### sabine_reverberation_time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**Call:**

```fortran
call sabine_reverberation_time(volume, absorption_area, speed, attenuation, out, status)
real(c_double), intent(in) :: volume
real(c_double), intent(in) :: absorption_area
real(c_double), intent(in) :: speed
real(c_double), intent(in) :: attenuation
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `sabine_reverberation_time_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `absorption_area`: absorption area in m^2. Finite and 0 or more.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### eyring_reverberation_time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**Call:**

```fortran
call eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation, out, status)
real(c_double), intent(in) :: volume
real(c_double), intent(in) :: surface_area
real(c_double), intent(in) :: mean_coefficient
real(c_double), intent(in) :: speed
real(c_double), intent(in) :: attenuation
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `eyring_reverberation_time_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `surface_area`: total area of all room surfaces in m^2. Finite and greater than 0.
- `mean_coefficient`: mean absorption coefficient. Finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**It fails when:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### millington_reverberation_time

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**Call:**

```fortran
call millington_reverberation_time(volume, areas, coefficients, speed, attenuation, out, status)
real(c_double), intent(in) :: volume
real(c_double), intent(in) :: areas(:)
real(c_double), intent(in) :: coefficients(:)
real(c_double), intent(in) :: speed
real(c_double), intent(in) :: attenuation
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `millington_reverberation_time_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `areas`: the area of each surface in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### clarity

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**Call:**

```fortran
call clarity(impulse, sample_rate, early_time, out, status)
real(c_double), intent(in) :: impulse(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(in) :: early_time
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `clarity_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds (not milliseconds). Finite and greater than 0.

**Result:** the clarity in dB.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### definition

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**Call:**

```fortran
call definition(impulse, sample_rate, early_time, out, status)
real(c_double), intent(in) :: impulse(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(in) :: early_time
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `definition_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds. Finite and greater than 0.

**Result:** a fraction from 0 to 1. It is not a percent.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### centre_time

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**Call:**

```fortran
call centre_time(impulse, sample_rate, out, status)
real(c_double), intent(in) :: impulse(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `centre_time_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.

**Result:** the centre time in seconds.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### a_weighting

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**Call:**

```fortran
call a_weighting(frequency, out, status)
real(c_double), intent(in) :: frequency
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `a_weighting_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### c_weighting

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**Call:**

```fortran
call c_weighting(frequency, out, status)
real(c_double), intent(in) :: frequency
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `c_weighting_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### frequency_weighting

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

**Call:**

```fortran
call frequency_weighting(weighting, frequency, out, status)
integer(c_int32_t), intent(in) :: weighting
real(c_double), intent(in) :: frequency
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `frequency_weighting_f32` has the same arguments with `real(c_float)`.

**Inputs:**
- `weighting`: `A`, `C` or `Z`.
- `frequency`: frequency in Hz. Finite and greater than 0. This is also true for Z.

**Result:** the correction in dB. For Z it is exactly 0.

**It fails when:** the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

The loudness and recording functions follow. Their reference data are in `tests/data/loudness.tsv` and `tests/data/recording.tsv`; the test `fortran/test/check_loudness.f90` replays them.

### highest_band_index

**In plain words:** Highest octave-fraction band index that the sample rate can give. This is the call of the C library function `rm_acoustics_highest_band_index`.

**Call:**

```fortran
call highest_band_index(fraction, sample_rate, out, status)
integer(c_int32_t), intent(in) :: fraction
real(c_double), intent(in) :: sample_rate
integer(c_int32_t), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `highest_band_index_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### calibration_factor

**In plain words:** Calibration factor from samples to pascal, from the known RMS in pascal. This is the call of the C library function `rm_acoustics_calibration_factor`.

**Call:**

```fortran
call calibration_factor(samples, known_rms, out, status)
real(c_double), intent(in) :: samples(:)
real(c_double), intent(in) :: known_rms
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `calibration_factor_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### calibration_level_u

**In plain words:** Calibration factor uncertainty in dB, first order. This is the call of the C library function `rm_acoustics_calibration_level_u`.

**Call:**

```fortran
call calibration_level_u(calibration, calibration_u, out, status)
real(c_double), intent(in) :: calibration
real(c_double), intent(in) :: calibration_u
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `calibration_level_u_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### band_bank_design

**In plain words:** Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count. This is the call of the C library function `rm_acoustics_band_bank_design`.

**Call:**

```fortran
call band_bank_design(fraction, first_index, order, sample_rate, sos, out, status)
integer(c_int32_t), intent(in) :: fraction
integer(c_int32_t), intent(in) :: first_index
integer(c_int32_t), intent(in) :: order
real(c_double), intent(in) :: sample_rate
real(c_double), intent(inout) :: sos(:)
integer(c_size_t), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `band_bank_design_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### band_bank_accumulate

**In plain words:** Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands. This is the call of the C library function `rm_acoustics_band_bank_accumulate`.

**Call:**

```fortran
call band_bank_accumulate(order, sos, state, samples, calibration, energy, status)
integer(c_int32_t), intent(in) :: order
real(c_double), intent(in) :: sos(:)
real(c_double), intent(inout) :: state(:)
real(c_double), intent(in) :: samples(:)
real(c_double), intent(in) :: calibration
real(c_double), intent(inout) :: energy(:)
integer(c_int32_t), intent(out) :: status
```

The call `band_bank_accumulate_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### band_bank_levels

**In plain words:** Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`. This is the call of the C library function `rm_acoustics_band_bank_levels`.

**Call:**

```fortran
call band_bank_levels(energy, count, reference, out, status)
real(c_double), intent(in) :: energy(:)
integer(c_size_t), intent(in) :: count
real(c_double), intent(in) :: reference
real(c_double), intent(out) :: out(:)
integer(c_int32_t), intent(out) :: status
```

The call `band_bank_levels_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### recording_band_levels

**In plain words:** Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands. This is the call of the C library function `rm_acoustics_recording_band_levels`.

**Call:**

```fortran
call recording_band_levels(fraction, first_index, order, samples, sample_rate, calibration, reference, sos, state, out, status)
integer(c_int32_t), intent(in) :: fraction
integer(c_int32_t), intent(in) :: first_index
integer(c_int32_t), intent(in) :: order
real(c_double), intent(in) :: samples(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(in) :: calibration
real(c_double), intent(in) :: reference
real(c_double), intent(inout) :: sos(:)
real(c_double), intent(inout) :: state(:)
real(c_double), intent(out) :: out(:)
integer(c_int32_t), intent(out) :: status
```

The call `recording_band_levels_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### weighted_energy_accumulate

**In plain words:** Add the weighted energy of a part of a recording; rows as in the SOS filter. This is the call of the C library function `rm_acoustics_weighted_energy_accumulate`.

**Call:**

```fortran
call weighted_energy_accumulate(sos, state, samples, calibration, energy, status)
real(c_double), intent(in) :: sos(:)
real(c_double), intent(inout) :: state(:)
real(c_double), intent(in) :: samples(:)
real(c_double), intent(in) :: calibration
real(c_double), intent(out) :: energy
integer(c_int32_t), intent(out) :: status
```

The call `weighted_energy_accumulate_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### recording_total_level

**In plain words:** Weighted total level of a recording in dB. This is the call of the C library function `rm_acoustics_recording_total_level`.

**Call:**

```fortran
call recording_total_level(weighting, samples, sample_rate, calibration, reference, sos, state, out, status)
integer(c_int32_t), intent(in) :: weighting
real(c_double), intent(in) :: samples(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(in) :: calibration
real(c_double), intent(in) :: reference
real(c_double), intent(inout) :: sos(:)
real(c_double), intent(inout) :: state(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `recording_total_level_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### recording_level_series

**In plain words:** Time-weighted level series of a recording in dB; writes `out_len` slots. This is the call of the C library function `rm_acoustics_recording_level_series`.

**Call:**

```fortran
call recording_level_series(weighting, samples, sample_rate, calibration, reference, time_constant, sos, state, out, status)
integer(c_int32_t), intent(in) :: weighting
real(c_double), intent(in) :: samples(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(in) :: calibration
real(c_double), intent(in) :: reference
real(c_double), intent(in) :: time_constant
real(c_double), intent(inout) :: sos(:)
real(c_double), intent(inout) :: state(:)
real(c_double), intent(out) :: out(:)
integer(c_int32_t), intent(out) :: status
```

The call `recording_level_series_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### programme_loudness

**In plain words:** Programme loudness in LUFS of planar channels; `segments_len` slots of work memory. This is the call of the C library function `rm_acoustics_programme_loudness`.

**Call:**

```fortran
call programme_loudness(layout, samples, frames, sample_rate, segments, out, status)
integer(c_int32_t), intent(in) :: layout
real(c_double), intent(in) :: samples(:)
integer(c_size_t), intent(in) :: frames
real(c_double), intent(in) :: sample_rate
real(c_double), intent(inout) :: segments(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `programme_loudness_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### channel_weights

**In plain words:** Channel weights of a layout; out receives the written count. This is the call of the C library function `rm_acoustics_channel_weights`.

**Call:**

```fortran
call channel_weights(layout, weights, out, status)
integer(c_int32_t), intent(in) :: layout
real(c_double), intent(inout) :: weights(:)
integer(c_size_t), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `channel_weights_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### k_weighting_design

**In plain words:** K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve. This is the call of the C library function `rm_acoustics_k_weighting_design`.

**Call:**

```fortran
call k_weighting_design(sample_rate, out, status)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(out) :: out(:)
integer(c_int32_t), intent(out) :: status
```

The call `k_weighting_design_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### segment_length

**In plain words:** Samples in one 100 ms segment. This is the call of the C library function `rm_acoustics_segment_length`.

**Call:**

```fortran
call segment_length(sample_rate, out, status)
real(c_double), intent(in) :: sample_rate
integer(c_size_t), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `segment_length_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### segment_powers

**In plain words:** Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count. This is the call of the C library function `rm_acoustics_segment_powers`.

**Call:**

```fortran
call segment_powers(samples, frames, channel_count, weights, sample_rate, state, out, written, status)
real(c_double), intent(in) :: samples(:)
integer(c_size_t), intent(in) :: frames
integer(c_size_t), intent(in) :: channel_count
real(c_double), intent(in) :: weights(:)
real(c_double), intent(in) :: sample_rate
real(c_double), intent(inout) :: state(:)
real(c_double), intent(out) :: out(:)
integer(c_size_t), intent(out) :: written
integer(c_int32_t), intent(out) :: status
```

The call `segment_powers_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### loudness_from_power

**In plain words:** Loudness in LUFS from a weighted power. This is the call of the C library function `rm_acoustics_loudness_from_power`.

**Call:**

```fortran
call loudness_from_power(power, out, status)
real(c_double), intent(in) :: power
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `loudness_from_power_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### loudness_from_power_u

**In plain words:** Loudness uncertainty in LU from a power and its uncertainty. This is the call of the C library function `rm_acoustics_loudness_from_power_u`.

**Call:**

```fortran
call loudness_from_power_u(power, power_u, out, status)
real(c_double), intent(in) :: power
real(c_double), intent(in) :: power_u
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `loudness_from_power_u_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### windowed_loudness

**In plain words:** Loudness of sliding windows of segments in LUFS; `written` receives the count. This is the call of the C library function `rm_acoustics_windowed_loudness`.

**Call:**

```fortran
call windowed_loudness(segments, window, out, written, status)
real(c_double), intent(in) :: segments(:)
integer(c_size_t), intent(in) :: window
real(c_double), intent(out) :: out(:)
integer(c_size_t), intent(out) :: written
integer(c_int32_t), intent(out) :: status
```

The call `windowed_loudness_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### momentary_loudness_series

**In plain words:** Momentary loudness series in LUFS; `written` receives the count. This is the call of the C library function `rm_acoustics_momentary_loudness_series`.

**Call:**

```fortran
call momentary_loudness_series(segments, out, written, status)
real(c_double), intent(in) :: segments(:)
real(c_double), intent(out) :: out(:)
integer(c_size_t), intent(out) :: written
integer(c_int32_t), intent(out) :: status
```

The call `momentary_loudness_series_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### short_term_loudness_series

**In plain words:** Short-term loudness series in LUFS; `written` receives the count. This is the call of the C library function `rm_acoustics_short_term_loudness_series`.

**Call:**

```fortran
call short_term_loudness_series(segments, out, written, status)
real(c_double), intent(in) :: segments(:)
real(c_double), intent(out) :: out(:)
integer(c_size_t), intent(out) :: written
integer(c_int32_t), intent(out) :: status
```

The call `short_term_loudness_series_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.

### integrated_loudness

**In plain words:** Gated integrated loudness in LUFS. This is the call of the C library function `rm_acoustics_integrated_loudness`.

**Call:**

```fortran
call integrated_loudness(segments, out, status)
real(c_double), intent(in) :: segments(:)
real(c_double), intent(out) :: out
integer(c_int32_t), intent(out) :: status
```

The call `integrated_loudness_f32` has the same arguments with `real(c_float)`. The lengths of the arrays come from the arrays.

**Result:** the argument before `status`, or the arrays that the call fills. The checks and the numbers are those of the C library.

**It fails when:** an input is not valid, for example a rate or a count that is 0 or less, a value that is not finite, or an array that is too short (invalid input). The caller gets the error code in `status`; the program goes on.

**Status:** 0 means success. Any other value is an error code: `error_kind_name(status)` gives its name.


## Release notes

0.1.1: Fortran module over the C library, with measured inputs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
