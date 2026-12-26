# Acoustics for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

This library does sound math for PHP programs. It calculates sound levels, air properties,
frequency bands, room echoes, filters and sound loss through a wall. It takes numbers and lists of numbers.
It does not read audio files. The package is `ricemath/acoustics`. The namespace is `RiceMath\Acoustics`.

## Install

Use PHP 8.2 or later with the `ffi` extension. There are no other PHP packages to install.

You must build the C library, then copy the `php/` folder from the [source folder](https://github.com/ricemath/ricemath-acoustics/tree/main/php) of this repository into your project.
Use a Composer path repository. This is the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/acoustics": "*"}
}
```

Then run `composer update`. Without Composer, use `require 'php/src/autoload.php';`.

Build the C library with `cargo build --release -p ricemath-acoustics-capi`. On Linux the file is
`libricemath_acoustics_capi.so`. On macOS it is `libricemath_acoustics_capi.dylib`. On Windows it is
`ricemath_acoustics_capi.dll`. The package looks for the file in this order:

1. The path in the environment variable `RICEMATH_ACOUSTICS_LIB`.
2. The folder `php/lib/`.
3. The system search path of your operating system.

When no place has the file, the exception names each place that the package tried.
The C library and PHP must use the same architecture.

## FFI settings

The package uses the `ffi` extension. In a script that you run from the command line, start PHP with
`php -d ffi.enable=1 script.php`.

For a web server, the setting `ffi.enable` is `preload` by default: FFI works only in a preloaded file.
You have two choices. Set `ffi.enable=1` in `php.ini` (this lets every script use FFI), or keep
`ffi.enable=preload` and set `opcache.preload` to a file that loads the package, for example
`php/src/autoload.php`. Then restart the web server. Use `ffi.enable=1` only on a server that you trust.

## Quick start

This program is the file `php/examples/example.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\Acoustics\Acoustics;
use RiceMath\Acoustics\AcousticsException;
use RiceMath\Acoustics\Measured;

// Two sources of 60 dB together.
printf("Sum of 60 dB and 60 dB: %.3f dB\n", Acoustics::dbSum([60.0, 60.0]));

// Air density, with a standard deviation for the inputs.
$density = Acoustics::airDensityU(new Measured(293.15, 0.5), new Measured(101325.0, 100.0));
printf("Air density: %.4f kg/m^3, standard deviation %.4f, note %d\n", $density->value, $density->stdDev, $density->note);

// An input that the library rejects.
try {
    Acoustics::dbSum([]);
} catch (AcousticsException $error) {
    printf("Error: %s, field %s, input %d\n", $error->kind->name, $error->field, $error->position);
}
```

Output:

```text
Sum of 60 dB and 60 dB: 63.010 dB
Air density: 1.2041 kg/m^3, standard deviation 0.0024, note 0
Error: InvalidInput, field levels, input 0
```

## Errors

When the library rejects an input, the call throws `RiceMath\Acoustics\AcousticsException`. The process goes on.
The exception has these fields:

- `kind`: an `ErrorKind` value: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation` or `AllUnavailable`.
- `field`: the name of the input that the library rejects.
- `reason`: the reason, in words.
- `position`: the zero-based position of the input in the C call, or -1.
- `getCode()`: the full code of the C library (kind + 256 * (position + 1)).
- `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`: the other fields of the C error detail. A bit of `set` marks a valid field: 1 `expected`, 2 `found`, 4 `index`, 8 `expectedValue`, 16 `foundValue`.

## Results with a standard deviation

A function with the ending `U` takes `Measured` inputs (a value and a standard deviation, `new Measured(293.15, 0.5)`)
and gives a `MeasuredResult` with `value`, `stdDev` and `note`. A function with the ending `Propagate` takes lists of values and
standard deviations and gives the same result and the list `grad` of partial derivatives.
Always read `note`, also when the call does not fail. A `note` of 0 means nothing to report.
`noteKind()` is 1 when the result is complete but an input is near a limit, and 2 when the result is not available
(the value and the standard deviation are NaN). `noteInput()` is the position of the input that the note names.
`noteText()` gives the note in words.

## Functions

Each function is a static method of the class `RiceMath\Acoustics\Acoustics`. The `float` form has the ending `F32`
(for example `Acoustics::dbSumF32`). The `U`, `F32U`, `Propagate` and `F32Propagate` forms of a function share its line.
A list that the C library writes (a buffer) is passed by reference. A function with a list of results takes the
size in `$outLen`. A `$sos` list holds six numbers for each row. A `$state` list holds two numbers for each row.

<!-- functions-table:start -->
| Function | Inputs | Result | What it does |
| --- | --- | --- | --- |
| `Acoustics::speedOfSoundAir` | `$temperature`: air temperature in kelvin (K) | speed of sound in metres per second (m/s) | Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays. |
| `Acoustics::airDensity` | `$temperature`: air temperature in kelvin (K)<br>`$pressure`: absolute air pressure in pascal (Pa) | density in kilograms per cubic metre (kg/m^3) | Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models. |
| `Acoustics::characteristicImpedanceAir` | `$temperature`: air temperature in kelvin (K)<br>`$pressure`: absolute air pressure in pascal (Pa) | impedance in rayl (Pa s/m) | Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device. |
| `Acoustics::wavelength` | `$speed`: speed of sound in m/s<br>`$frequency`: frequency in Hz | wavelength in metres (m) when the inputs are in m/s and Hz | Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start. |
| `Acoustics::exactCentreFrequency` | `$fraction`: the band size as a part of an octave<br>`$index`: the band number | the exact centre frequency in Hz | Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum. |
| `Acoustics::bandEdges` | `$fraction`: the band size as a part of an octave<br>`$index`: the band number | a band with three values in Hz: `lower`, `centre` and `upper` | Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers. |
| `Acoustics::bandIndex` | `$fraction`: the band size as a part of an octave<br>`$frequency`: the frequency in Hz | the band number, a whole number | Tells you which band a frequency is in. You need it to sort measured frequencies into bands. |
| `Acoustics::dbFromPowerRatio` | `$ratio`: power divided by the reference power | the level in dB | Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier. |
| `Acoustics::dbFromAmplitudeRatio` | `$ratio`: amplitude divided by the reference amplitude | the level in dB | Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level. |
| `Acoustics::powerRatioFromDb` | `$level`: a level in dB. Finite | the power ratio, no unit | Turns decibels back into a power ratio. You need it when you must work with real power values again. |
| `Acoustics::amplitudeRatioFromDb` | `$level`: a level in dB. Finite | the amplitude ratio, no unit | Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level. |
| `Acoustics::dbSum` | `$levels`: a list of levels in dB with the same reference | the total level in dB | Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB. |
| `Acoustics::dbMean` | `$levels`: a list of levels in dB with the same reference | the mean level in dB | Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers. |
| `Acoustics::dbDifference` | `$total`: the level of source and background together, in dB. Finite<br>`$background`: the level of the background alone, in dB. Finite | the level of the source alone, in dB | Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement. |
| `Acoustics::schroederDecay` | `$impulse`: the impulse response, a list of samples<br>`$out`: an empty list for the result | nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise | Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room. |
| `Acoustics::decayTime` | `$impulse`: the impulse response, a list of samples<br>`$sampleRate`: samples each second, in Hz<br>`$range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB)<br>`$scratch`: a working list | the reverberation time in seconds | Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30. |
| `Acoustics::decayTimeBetween` | `$impulse`: the impulse response, a list of samples<br>`$sampleRate`: samples each second, in Hz<br>`$startDb`: the level where the fit starts, in dB. Finite and 0 or less<br>`$endDb`: the level where the fit ends, in dB. Finite and lower than `start_db`<br>`$scratch`: a working list | the reverberation time in seconds | Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit. |
| `Acoustics::equivalentLevel` | `$pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa)<br>`$reference`: the reference pressure, in the same unit | the level (Leq) in dB | Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour. |
| `Acoustics::exposureLevel` | `$pressures`: sound pressure samples, in the same unit as `reference` (for example Pa)<br>`$sampleRate`: samples each second, in Hz<br>`$reference`: the reference pressure, in the same unit | the sound exposure level (SEL) in dB | Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one. |
| `Acoustics::exposureLevelFromLeq` | `$leq`: the average level in dB. Finite<br>`$duration`: the time of the event in seconds | the sound exposure level in dB | Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples. |
| `Acoustics::exceedanceLevel` | `$levels`: a list of measured levels in dB. At least one value<br>`$percent`: the percent of time, from 0 to 100. Finite | the level in dB | Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise. |
| `Acoustics::massLawNormal` | `$surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0<br>`$frequency`: frequency in Hz<br>`$impedance`: impedance of the air in rayl | transmission loss in dB | Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number. |
| `Acoustics::massLawDiffuse` | `$surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0<br>`$frequency`: frequency in Hz<br>`$impedance`: impedance of the air in rayl<br>`$limitAngle`: the largest angle of the sound to the wall, in radians (not degrees) | transmission loss in dB | Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. |
| `Acoustics::criticalFrequency` | `$speed`: speed of sound in the air, in m/s<br>`$thickness`: plate thickness in metres (not millimetres)<br>`$youngModulus`: stiffness of the material in pascal (Pa)<br>`$density`: density of the material in kg/m^3. Finite and greater than 0<br>`$poissonRatio`: how much the material gets thinner when you stretch it | the critical frequency in Hz | Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall. |
| `Acoustics::absorptionArea` | `$areas`: the area of each surface, for example in m^2. At least one value<br>`$coefficients`: the absorption coefficient of each surface | the absorption area in the same unit as the areas (for example m^2) | Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time. |
| `Acoustics::meanAbsorptionCoefficient` | `$areas`: the area of each surface, in one unit<br>`$coefficients`: the absorption coefficient of each surface | the mean coefficient, from 0 to 1, no unit | Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time. |
| `Acoustics::sabineReverberationTime` | `$volume`: room volume in m^3. Finite and greater than 0<br>`$absorptionArea`: absorption area in m^2. Finite and 0 or more<br>`$speed`: speed of sound in m/s<br>`$attenuation`: how much the air takes in, in 1/m | reverberation time in seconds | Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption. |
| `Acoustics::eyringReverberationTime` | `$volume`: room volume in m^3. Finite and greater than 0<br>`$surfaceArea`: total area of all room surfaces in m^2. Finite and greater than 0<br>`$meanCoefficient`: mean absorption coefficient<br>`$speed`: speed of sound in m/s<br>`$attenuation`: how much the air takes in, in 1/m | reverberation time in seconds. A coefficient of 1 gives 0 | Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption. |
| `Acoustics::millingtonReverberationTime` | `$volume`: room volume in m^3. Finite and greater than 0<br>`$areas`: the area of each surface in m^2. At least one value<br>`$coefficients`: the absorption coefficient of each surface<br>`$speed`: speed of sound in m/s<br>`$attenuation`: how much the air takes in, in 1/m | reverberation time in seconds | Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different. |
| `Acoustics::clarity` | `$impulse`: the impulse response, a list of samples<br>`$sampleRate`: samples each second, in Hz<br>`$earlyTime`: the end of the early part, in seconds (not milliseconds) | the clarity in dB | Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80). |
| `Acoustics::definition` | `$impulse`: the impulse response, a list of samples<br>`$sampleRate`: samples each second, in Hz<br>`$earlyTime`: the end of the early part, in seconds | a fraction from 0 to 1. It is not a percent | Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50. |
| `Acoustics::centreTime` | `$impulse`: the impulse response, a list of samples<br>`$sampleRate`: samples each second, in Hz | the centre time in seconds | Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time. |
| `Acoustics::aWeighting` | `$frequency`: frequency in Hz (not radians for each second) | the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0 | Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street. |
| `Acoustics::cWeighting` | `$frequency`: frequency in Hz (not radians for each second) | the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0 | Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise. |
| `Acoustics::frequencyWeighting` | `$weighting`: `A`, `C` or `Z`<br>`$frequency`: frequency in Hz | the correction in dB. For Z it is exactly 0 | Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings. |
| `Acoustics::highestBandIndex` | `$fraction`: the band size as a part of an octave (1 is an octave)<br>`$sampleRate`: samples per second, in hertz | the highest band number whose upper edge is below half the sample rate. Band 0 is at 1000 Hz | Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give. |
| `Acoustics::calibrationFactor` | `$samples`: the recording of the calibrator<br>`$knownRms`: its rms pressure in pascal | the factor `c` so that `c` times a sample is in pascal | Tells you the factor that turns your samples into pascal, from a recording of a calibrator. |
| `Acoustics::calibrationLevelU` | `$calibration`: the factor<br>`$calibrationU`: its standard uncertainty, 0 or more | the standard uncertainty in dB, `20 / ln 10 * u / c` (first order) | Tells you how many decibels of uncertainty a calibration factor adds to every level. |
| `Acoustics::bandBankDesign` | `$firstIndex`: the first band<br>`$order`: 1 to 4 sections for each band<br>`$sos`: room for `bands * order` sections | the number of bands that fit in `sos` | Designs the band filters of consecutive bands for a sample rate. |
| `Acoustics::bandBankAccumulate` |  | nothing. `energy` has the sums of squares in pascal squared. Any split into parts gives the same bits as one call | Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts. |
| `Acoustics::bandBankLevels` | `$energy`: from `band_bank_accumulate`<br>`$count`: the number of samples<br>`$reference`: reference pressure in pascal | one level in dB for each band, in `out` | Turns the band energies of a recording into levels in decibels. |
| `Acoustics::recordingBandLevels` |  | the equivalent level of each band in dB, in `out` | Tells you the level of each octave or fractional-octave band of a recording, in one call. |
| `Acoustics::weightedEnergyAccumulate` | `$sos`: the weighting sections, or none for Z. `state`, `samples`, `calibration`, and `energy` (zero at the start) | nothing. `energy` grows by the sum of squares in pascal squared, in sample order | Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level. |
| `Acoustics::recordingTotalLevel` |  | the equivalent level in dB | Tells you the total A, C or Z level of a recording, in one call. |
| `Acoustics::recordingLevelSeries` |  | one level in dB for each sample, in `out`. Silence at the start gives negative infinity | Tells you the level against time of a recording, with A, C or Z weighting and Fast or Slow time weighting. |
| `Acoustics::programmeLoudness` | `$channels`: one slice of samples for each channel, in the order of the layout<br>`$layout`: `Layout::Mono`, `Stereo` or `Surround51`<br>`$sampleRate`: samples per second<br>`$segments`: your work memory, at least one value for each 100 ms of the programme | the loudness in LKFS | Tells you the gated integrated loudness of a programme in LKFS, from its channels and the sample rate. |
| `Acoustics::channelWeights` |  | the number of channels, and the weights in `weights` | Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel. |
| `Acoustics::kWeightingDesign` | `$sampleRate`: samples per second | two sections `[b0, b1, b2, 1, a1, a2]` | Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate. |
| `Acoustics::segmentLength` | `$sampleRate`: samples per second, 5 Hz to 2e9 Hz | the number of samples (the rate times 0.1, rounded) | Tells you how many samples are in a segment of 100 ms. |
| `Acoustics::segmentPowers` |  | the number of segments, and their powers in `out` | Tells you the weighted mean power of each 100 ms segment of the filtered channels. |
| `Acoustics::loudnessFromPower` | `$power`: the weighted sum of the mean squares of the filtered channels | the loudness in LKFS | Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`. |
| `Acoustics::loudnessFromPowerU` |  | the uncertainty in LKFS | Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power. |
| `Acoustics::windowedLoudness` |  | the number of values, and the loudness of each window in `out` (negative infinity for silence) | Tells you the loudness of each window of successive segments. |
| `Acoustics::momentaryLoudnessSeries` |  | the number of values, and the loudness in `out` | Tells you the momentary loudness (the last 400 ms) at each segment. |
| `Acoustics::shortTermLoudnessSeries` |  | the number of values, and the loudness in `out` | Tells you the short-term loudness (the last 3 s) at each segment. |
| `Acoustics::integratedLoudness` | `$segments`: the powers from `segment_powers` | the loudness in LKFS | Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out. |
<!-- functions-table:end -->

## Release notes

Version 0.1.2 is the first release of the PHP package. It has all functions of the C library, with the `F32`, `U` and `Propagate` forms.

The source is in the [PHP source folder](https://github.com/ricemath/ricemath-acoustics/tree/main/php).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
