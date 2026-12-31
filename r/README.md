# acoustics, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

This page is for the R package `ricemathacoustics`. It calls the C library of this project.

## Install

The package is not on CRAN. Build it from a copy of the repository.
You need R, a C compiler and Rust (`cargo`).

```sh
git clone https://github.com/ricemath/ricemath-acoustics
cd ricemath-acoustics
cargo build --release -p ricemath-acoustics-capi
export RICEMATH_ACOUSTICS_ROOT="$PWD"
R CMD INSTALL r
```

`RICEMATH_ACOUSTICS_ROOT` tells the installer where the C library is. Use it only while you install.

## Example

```r
library(ricemathacoustics)

speed <- speed_of_sound_air(293.15)  # temperature in kelvin
time <- sabine_reverberation_time(volume = 100, absorption_area = 11,
                                  speed = speed, attenuation = 0)
cat(sprintf("Sound speed: %.6g m/s\n", speed))
cat(sprintf("Reverberation time: %.3g s\n", time))
```

```text
Sound speed: 343.236 m/s
Reverberation time: 1.46 s
```

## How to read an error

A wrong input gives an R error. Your R session does not stop.
The error has the class `ricemath_acoustics_error` and these fields:

- `kind`: `invalid_input` (an input is wrong) or `no_value` (there is no finite result).
- `parameter`: the name of the wrong input, when there is one.
- `reason`: what the input must be, when the library says it.

```r
result <- tryCatch(speed_of_sound_air(-5),
                   ricemath_acoustics_error = function(e) e)
cat(result$kind, result$parameter, "-", result$reason, "\n")
```

```text
invalid_input temperature - must be finite and greater than 0
```

## Good to know

- Give lists of numbers as R vectors. Give filter sections (`sos`) as a matrix with 6 columns, and filter `state` as a matrix with 2 columns.
- `weighting` is `"A"`, `"C"` or `"Z"`. `range` is `"EarlyDecay"`, `"T20"` or `"T30"`.
- Every function also takes `single = TRUE`. It then calculates in single precision.
- `version()` gives the version of the C library.

## Air

### speed_of_sound_air

```r
speed_of_sound_air(temperature)
```

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value.

**Result:** speed of sound in metres per second (m/s).

**It fails when:** the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### air_density

```r
air_density(temperature, pressure)
```

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure.

**Result:** density in kilograms per cubic metre (kg/m^3).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### characteristic_impedance_air

```r
characteristic_impedance_air(temperature, pressure)
```

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0.

**Result:** impedance in rayl (Pa s/m).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### wavelength

```r
wavelength(speed, frequency)
```

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**Inputs:**
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**It fails when:** the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

## Frequency bands

### exact_centre_frequency

```r
exact_centre_frequency(fraction, index)
```

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**Inputs:**
- `fraction`: the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more.
- `index`: the band number. Any whole number. Band 0 is at or near 1000 Hz.

**Result:** the exact centre frequency in Hz.

**It fails when:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).

### band_edges

```r
band_edges(fraction, index)
```

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `index`: the band number. Any whole number.

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**It fails when:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).

### band_index

```r
band_index(fraction, frequency)
```

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `frequency`: the frequency in Hz. Finite and greater than 0.

**Result:** the band number, a whole number.

**It fails when:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).

## Decibel arithmetic

### db_from_power_ratio

```r
db_from_power_ratio(ratio)
```

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**Inputs:**
- `ratio`: power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

### db_from_amplitude_ratio

```r
db_from_amplitude_ratio(ratio)
```

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**Inputs:**
- `ratio`: amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

### power_ratio_from_db

```r
power_ratio_from_db(level)
```

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the power ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

### amplitude_ratio_from_db

```r
amplitude_ratio_from_db(level)
```

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the amplitude ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

### db_sum

```r
db_sum(levels)
```

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed.

**Result:** the total level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

### db_mean

```r
db_mean(levels)
```

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite.

**Result:** the mean level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

### db_difference

```r
db_difference(total, background)
```

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**Inputs:**
- `total`: the level of source and background together, in dB. Finite.
- `background`: the level of the background alone, in dB. Finite. It must be lower than `total`.

**Result:** the level of the source alone, in dB.

**It fails when:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).

## Reverberation from a measured decay

### schroeder_decay

```r
schroeder_decay(impulse)
```

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound.

**Result:** the curve, a vector as long as `impulse`, in dB. It starts at 0 dB and does not rise.

**It fails when:** `impulse` is empty or has a value that is not finite (invalid input). It also fails when all samples are 0 (no value).

### decay_time

**Withdrawn:** this function is withdrawn. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md). The binding stays.

```r
decay_time(impulse, sample_rate, range)
```

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB).

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).

### decay_time_between

```r
decay_time_between(impulse, sample_rate, start_db, end_db)
```

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `start_db`: the level where the fit starts, in dB. Finite and 0 or less.
- `end_db`: the level where the fit ends, in dB. Finite and lower than `start_db`.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value).

## Sound levels over time

### equivalent_level

```r
equivalent_level(pressures, reference)
```

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**Inputs:**
- `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the level (Leq) in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

### exposure_level

```r
exposure_level(pressures, sample_rate, reference)
```

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**Inputs:**
- `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the sound exposure level (SEL) in dB.

**It fails when:** `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

### exposure_level_from_leq

```r
exposure_level_from_leq(leq, duration)
```

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**Inputs:**
- `leq`: the average level in dB. Finite.
- `duration`: the time of the event in seconds. Finite and greater than 0.

**Result:** the sound exposure level in dB.

**It fails when:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### exceedance_level

```r
exceedance_level(levels, percent)
```

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**Inputs:**
- `levels`: a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first.
- `percent`: the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1.

**Result:** the level in dB.

**It fails when:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.

## Wall sound insulation

### mass_law_normal

```r
mass_law_normal(surface_mass, frequency, impedance)
```

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).

### mass_law_diffuse

```r
mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)
```

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.
- `limit_angle`: the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).

### critical_frequency

```r
critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)
```

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

**Inputs:**
- `speed`: speed of sound in the air, in m/s. Finite and greater than 0.
- `thickness`: plate thickness in metres (not millimetres). Finite and greater than 0.
- `young_modulus`: stiffness of the material in pascal (Pa). Finite and greater than 0.
- `density`: density of the material in kg/m^3. Finite and greater than 0.
- `poisson_ratio`: how much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1.

**Result:** the critical frequency in Hz.

**It fails when:** an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).

## Room absorption and reverberation time

### absorption_area

```r
absorption_area(areas, coefficients)
```

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**Inputs:**
- `areas`: the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent.

**Result:** the absorption area in the same unit as the areas (for example m^2).

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).

### mean_absorption_coefficient

```r
mean_absorption_coefficient(areas, coefficients)
```

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**Inputs:**
- `areas`: the area of each surface, in one unit. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.

**Result:** the mean coefficient, from 0 to 1, no unit.

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).

### sabine_reverberation_time

```r
sabine_reverberation_time(volume, absorption_area, speed, attenuation)
```

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `absorption_area`: absorption area in m^2. Finite and 0 or more.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

### eyring_reverberation_time

```r
eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)
```

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `surface_area`: total area of all room surfaces in m^2. Finite and greater than 0.
- `mean_coefficient`: mean absorption coefficient. Finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**It fails when:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

### millington_reverberation_time

```r
millington_reverberation_time(volume, areas, coefficients, speed, attenuation)
```

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `areas`: the area of each surface in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).

## Clarity and definition

### clarity

```r
clarity(impulse, sample_rate, early_time)
```

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds (not milliseconds). Finite and greater than 0.

**Result:** the clarity in dB.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).

### definition

```r
definition(impulse, sample_rate, early_time)
```

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds. Finite and greater than 0.

**Result:** a fraction from 0 to 1. It is not a percent.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

### centre_time

```r
centre_time(impulse, sample_rate)
```

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.

**Result:** the centre time in seconds.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

## Frequency weighting

### a_weighting

```r
a_weighting(frequency)
```

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### c_weighting

```r
c_weighting(frequency)
```

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### frequency_weighting

```r
frequency_weighting(weighting, frequency)
```

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

**Inputs:**
- `weighting`: `A`, `C` or `Z`.
- `frequency`: frequency in Hz. Finite and greater than 0. This is also true for Z.

**Result:** the correction in dB. For Z it is exactly 0.

**It fails when:** the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).

## More functions

SI units are used: metres, kilograms, seconds, hertz, pascal, kelvin and radians. Levels are in dB.

### molar_mass_humid_air

```r
molar_mass_humid_air(vapour_fraction)
```

Humid-air molar mass in kg/mol.

### heat_capacity_ratio_humid_air

```r
heat_capacity_ratio_humid_air(vapour_fraction)
```

Humid-air heat capacity ratio.

### speed_of_sound_humid_air

```r
speed_of_sound_humid_air(temperature, vapour_fraction)
```

Humid-air speed in m/s at temperature in K.

### humid_air_density

```r
humid_air_density(temperature, pressure, vapour_fraction)
```

Humid-air density in kg/m^3 at temperature in K and pressure in Pa.

### band_filter

```r
band_filter(fraction, index, order, sample_rate)
```

Butterworth band-pass filter for one band. The result is a matrix of sections with 6 columns.

### exponential_mean_squares

```r
exponential_mean_squares(pressures, sample_rate, time_constant)
```

Exponential mean squares, one for each pressure. The time constant is in seconds.

### max_time_weighted_level

```r
max_time_weighted_level(pressures, sample_rate, time_constant, reference)
```

Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.

### peak_level

```r
peak_level(pressures, reference)
```

Peak pressure level in dB.

### daily_exposure_level

```r
daily_exposure_level(levels, durations, reference_duration)
```

Daily exposure in dB; durations share one time unit.

### noise_dose

```r
noise_dose(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold)
```

Noise dose in percent; durations share one time unit.

### allowed_duration

```r
allowed_duration(level, criterion_level, criterion_duration, exchange_rate)
```

Allowed duration.

### dose_to_twa

```r
dose_to_twa(dose, criterion_level, exchange_rate)
```

Dose to twa.

### sabine_absorption_area

```r
sabine_absorption_area(volume, reverberation_time, speed, attenuation)
```

Sabine absorption area in square metres.

### eyring_mean_coefficient

```r
eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation)
```

Eyring mean absorption coefficient, dimensionless.

### room_constant

```r
room_constant(absorption_area, mean_coefficient)
```

Room constant in square metres.

### critical_distance

```r
critical_distance(directivity, room_constant)
```

Critical distance in metres.

### direct_reverberant_level

```r
direct_reverberant_level(power_level, directivity, distance, room_constant)
```

Direct and reverberant sound level in dB.

### schroeder_frequency

```r
schroeder_frequency(reverberation_time, volume, speed)
```

Schroeder frequency in Hz.

### rectangular_mode_frequency

```r
rectangular_mode_frequency(lengths, orders, speed)
```

Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.

### mode_count

```r
mode_count(volume, area, edge_length, frequency, speed)
```

Cumulative room mode count, dimensionless.

### modal_density

```r
modal_density(volume, area, edge_length, frequency, speed)
```

Modal density; SI units.

### mean_free_path

```r
mean_free_path(volume, area)
```

Mean free path; SI units.

### fitzroy_reverberation_time

```r
fitzroy_reverberation_time(volume, areas, coefficients, speed)
```

Fitzroy time in seconds; areas and coefficients each require exactly three elements.

### weighting_filter

```r
weighting_filter(weighting, sample_rate)
```

Weighting filter. The result is a matrix of sections with 6 columns.

### sos_response_db

```r
sos_response_db(sos, frequency, sample_rate)
```

Response of a filter at one frequency, in dB.

### sos_filter

```r
sos_filter(sos, state, input)
```

Filters a signal. The result is a list: `out` is the filtered signal and `state` is the new filter state.

### weighted_band_levels

```r
weighted_band_levels(weighting, fraction, first_index, band_levels)
```

Weighted band levels in dB, one for each band.

### weighted_total_level

```r
weighted_total_level(weighting, fraction, first_index, band_levels)
```

Weighted total level in dB.

## Numbers with a known spread

A measured number often has a spread, for example a temperature of 20 degrees plus or minus 0.5.
You can pass such a number to a function. Give an object of class `uncertain` that has `nominal` and `std_dev` accessors.
The call then gives a result that carries the spread of the answer.
The two calls below show both forms side by side. Plain calls do not change.

```r
library(ricemathacoustics)

# The measured number: a nominal value and its standard deviation (kelvin).
nominal <- function(x) x$nominal
std_dev <- function(x) x$std_dev
Ops.uncertain <- function(e1, e2) {
  a <- if (inherits(e1, "uncertain")) e1$nominal else e1
  b <- if (inherits(e2, "uncertain")) e2$nominal else e2
  get(.Generic)(a, b)
}
measured_temperature <- structure(list(nominal = 293.15, std_dev = 0.5), class = "uncertain")

plain <- speed_of_sound_air(293.15)
spread <- speed_of_sound_air(measured_temperature)  # class "uncertain"
```

```text
plain:  343.236 (a number, as before)
spread: 343.236 with a std_dev of the answer
```

A call with plain numbers does not use the uncertainty code.
If a number is close to a limit, the call gives a warning that names the input.
If the answer jumps at that point, the call gives an error of class `ricemath_acoustics_error`.

## Recording and programme loudness

Each call also accepts `single = TRUE` for single precision. Errors use the same
condition class described above. Vectors and matrices passed as state remain unchanged;
use the returned state for the next block.

### highest_band_index

```r
highest_band_index(fraction, sample_rate)
```

Returns the highest band index whose upper edge is below half the sample rate. Give a positive octave fraction and sample rate in Hz.

### calibration_factor

```r
calibration_factor(samples, known_rms)
```

Returns the factor from recorded samples to pascals. Give a nonempty finite sample vector and the known positive RMS pressure in pascals.

### band_bank_design

```r
band_bank_design(fraction, first_index, order, sample_rate, band_count)
```

Returns a matrix with six columns and `band_count * order` rows. Give the octave fraction, first band index, filter order (1 to 4), sample rate in Hz and positive band count. Bands above the sample rate limit raise an error.

### band_bank_accumulate

```r
band_bank_accumulate(order, sos, state, samples, calibration, energy)
```

Adds a sample block to the band energies. Give the order, six-column filter matrix, two-column state matrix, finite samples, positive calibration factor and one energy per band. Returns a list with `energy` and `state`. Start both at zero; pass both returned values into the next call.

### band_bank_levels

```r
band_bank_levels(energy, count, reference)
```

Returns band levels in dB from the energy vector, positive sample count and positive reference pressure. Count all samples processed by the accumulator.

### recording_band_levels

```r
recording_band_levels(fraction, first_index, order, samples, sample_rate, calibration, reference, band_count)
```

Returns one level in dB per band. Give the octave fraction, first band index, order (1 to 4), sample vector, sample rate in Hz, calibration factor, reference pressure and positive band count. Work buffers are made by the call.

### weighted_energy_accumulate

```r
weighted_energy_accumulate(sos, state, samples, calibration, energy)
```

Adds a sample block to a weighted energy sum. Give a six-column filter matrix, two-column state matrix, samples, positive calibration factor and one initial energy. Returns `energy` and `state`; pass these into the next call. Empty filter and state matrices give Z weighting.

### recording_total_level

```r
recording_total_level(weighting, samples, sample_rate, calibration, reference)
```

Returns the weighted level of a recording in dB. Give weighting `"A"`, `"C"` or `"Z"`, samples, positive sample rate, calibration factor and reference pressure. Work buffers are made by the call.

### recording_level_series

```r
recording_level_series(weighting, samples, sample_rate, calibration, reference, time_constant)
```

Returns a time-weighted level for every sample in dB. Give weighting, samples, positive sample rate, calibration factor, reference pressure and time constant in seconds. Work buffers are made by the call.

### channel_weights

```r
channel_weights(layout)
```

Returns the channel weights for layout 0 (mono), 1 (stereo) or 2 (5.1 surround). The surround order is left, right, centre, low frequency, left surround, right surround.

### k_weighting_design

```r
k_weighting_design(sample_rate)
```

Returns the K-weighting filter as a two-row, six-column matrix. Give a positive sample rate in Hz suitable for the filter.

### segment_length

```r
segment_length(sample_rate)
```

Returns the number of samples in a 100 ms segment for a positive sample rate in Hz. The rounded length must be at least one.

### segment_powers

```r
segment_powers(samples, frames, channel_count, weights, sample_rate, state)
```

Returns a list with `out` (the completed segment powers) and `state` (four columns, one row per channel). Give a planar sample vector, frames per channel, channel count, channel weights, sample rate and initial state. Each channel occupies `frames` consecutive samples. Start state at zero. Blocks must contain complete segments; a trailing partial segment is discarded.

### loudness_from_power

```r
loudness_from_power(power)
```

Returns loudness in LUFS from a finite nonnegative weighted power. Zero power raises a `no_value` error.

### loudness_from_power_u

```r
loudness_from_power_u(power, power_u)
```

Returns the first-order standard uncertainty in LU from a positive weighted power and its nonnegative standard uncertainty `power_u`. Both inputs are plain numbers.

### windowed_loudness

```r
windowed_loudness(segments, window)
```

Returns loudness in LUFS for sliding windows of 100 ms segment powers. Give finite nonnegative powers and a positive integer window length. Only complete windows are returned.

### momentary_loudness_series

```r
momentary_loudness_series(segments)
```

Returns momentary loudness in LUFS from complete windows of four 100 ms segment powers.

### short_term_loudness_series

```r
short_term_loudness_series(segments)
```

Returns short-term loudness in LUFS from complete windows of thirty 100 ms segment powers.

### integrated_loudness

```r
integrated_loudness(segments)
```

Returns gated integrated loudness in LUFS from finite nonnegative 100 ms segment powers. It raises an error if no window survives the gate.

### programme_loudness

```r
programme_loudness(layout, samples, frames, sample_rate)
```

Returns programme loudness in LUFS. Give layout 0 (mono), 1 (stereo) or 2 (5.1 surround), a planar sample vector, frames per channel and sample rate in Hz. Each channel occupies `frames` consecutive samples. Work buffers are made by the call.

### level_sum_and_distance

```r
level_sum_and_distance(levels, reference_distance, distance)
```

Returns a named vector with `level_sum`, `attenuation`, `level`, `loudest` and `above_loudest`. Give finite source levels in dB and positive reference and target distances in the same unit. `loudest` is the zero-based index of the first loudest source.

## Release notes

- 0.1.1: the first version of the R package.

## Source

The source of this package is in <https://github.com/ricemath/ricemath-acoustics/tree/main/r>.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
