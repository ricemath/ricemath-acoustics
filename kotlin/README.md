# Acoustics for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

This library does sound math for Kotlin programs. It calculates sound levels, air properties,
frequency bands, room echoes, filters and sound loss through a wall. It takes numbers and arrays.
It does not read audio files. The package is `com.ricemath.acoustics.kotlin`.

The package is for the desktop and server JVM, Java 22 or later. It is not for Android.
It is a thin layer over the [Java package](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md).
It does no calculation of its own: each function calls the Java method, which calls the C library.
Use named arguments, for example `wavelength(speed = 343.0, frequency = 1000.0)`.

## Install

Gradle (Kotlin DSL):

```kotlin
implementation("com.ricemath:ricemath-acoustics:0.1.2")
```

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-acoustics</artifactId>
  <version>0.1.2</version>
</dependency>
```

If the registry does not have this version, build it from the source folder. You need Java 22 or later (`javac`), `kotlinc`, and the C library for your system. From the root of the repository:

```sh
cargo build --release -p ricemath-acoustics-capi
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/acoustics/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin Example.kt
```

## Example

Save this complete program as `Example.kt`, and run it with the `kotlin-stdlib.jar` of your
Kotlin install on the class path:

```kotlin
import com.ricemath.acoustics.kotlin.AcousticsException
import com.ricemath.acoustics.kotlin.measured
import com.ricemath.acoustics.kotlin.speedOfSoundAir
import com.ricemath.acoustics.kotlin.wavelength

fun main() {
    val speed = speedOfSoundAir(temperature = 293.15)
    println("speed of sound: ${"%.3f".format(speed)} m/s")
    val result = speedOfSoundAir(measured(293.15, 0.5))
    println("with an uncertainty: ${"%.3f".format(result.value())} +/- ${"%.3f".format(result.stdDev())} m/s")
    println("notes: ${result.warnings()}")
    println("wavelength at 1000 Hz: ${"%.4f".format(wavelength(speed = speed, frequency = 1000.0))} m")
    try {
        wavelength(speed = speed, frequency = -1.0)
    } catch (e: AcousticsException) {
        println("error kind ${e.kind} at ${e.field}")
    }
}
```

Output:

```text
speed of sound: 343.236 m/s
with an uncertainty: 343.236 +/- 0.293 m/s
notes: []
wavelength at 1000 Hz: 0.3432 m
error kind INVALID_INPUT at frequency
```

## How to read an error

A function throws `AcousticsException` when the library rejects an input. It is not checked.
`kind` tells the type: `INVALID_INPUT` (an input is out of range), `NO_VALUE` (there is no result
for this input), `BAD_STD_DEV` or `BAD_CORRELATION` (an uncertainty input is wrong). `field` is the
name of the input, and `reason` is a short text. The process does not stop: catch the error and go on.

## How to read a result with a standard deviation

Give a `measured(value, stdDev)` to a function to get a `MeasuredResult`. Use `value()` for the
number and `stdDev()` for the standard deviation, in the unit of the result. `gradient()` gives
the change of the result for a change of each input. `warnings()` is a list of notes. A note
`near_limit: <input>` means that the result is complete, but the interval of two standard
deviations of that input leaves its valid range. If the result is not available, `value()` throws an
error with the kind `NO_VALUE`.

## Functions

Each function also has a `Float` form, and each function that takes numbers with units also has a
`Measured` form that gives a `MeasuredResult`. Both forms share one line below. Units are SI:
temperature in kelvin (K), pressure in pascal (Pa), frequency in hertz (Hz), length in metres (m).

<!-- functions-table:start -->
| Function | Inputs | Result | What it does |
| --- | --- | --- | --- |
| `speedOfSoundAir` | `temperature`: air temperature in kelvin (K) | speed of sound in metres per second (m/s) | Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays. |
| `airDensity` | `temperature`: air temperature in kelvin (K)<br>`pressure`: absolute air pressure in pascal (Pa) | density in kilograms per cubic metre (kg/m^3) | Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models. |
| `characteristicImpedanceAir` | `temperature`: air temperature in kelvin (K)<br>`pressure`: absolute air pressure in pascal (Pa) | impedance in rayl (Pa s/m) | Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device. |
| `wavelength` | `speed`: speed of sound in m/s<br>`frequency`: frequency in Hz | wavelength in metres (m) when the inputs are in m/s and Hz | Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start. |
| `exactCentreFrequency` | `fraction`: the band size as a part of an octave<br>`index`: the band number | the exact centre frequency in Hz | Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum. |
| `bandEdges` | `fraction`: the band size as a part of an octave<br>`index`: the band number | a band with three values in Hz: `lower`, `centre` and `upper` | Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers. |
| `bandIndex` | `fraction`: the band size as a part of an octave<br>`frequency`: the frequency in Hz | the band number, a whole number | Tells you which band a frequency is in. You need it to sort measured frequencies into bands. |
| `dbFromPowerRatio` | `ratio`: power divided by the reference power | the level in dB | Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier. |
| `dbFromAmplitudeRatio` | `ratio`: amplitude divided by the reference amplitude | the level in dB | Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level. |
| `powerRatioFromDb` | `level`: a level in dB. Finite | the power ratio, no unit | Turns decibels back into a power ratio. You need it when you must work with real power values again. |
| `amplitudeRatioFromDb` | `level`: a level in dB. Finite | the amplitude ratio, no unit | Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level. |
| `dbSum` | `levels`: a list of levels in dB with the same reference | the total level in dB | Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB. |
| `dbMean` | `levels`: a list of levels in dB with the same reference | the mean level in dB | Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers. |
| `dbDifference` | `total`: the level of source and background together, in dB. Finite<br>`background`: the level of the background alone, in dB. Finite | the level of the source alone, in dB | Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement. |
| `schroederDecay` | `impulse`: the impulse response, a list of samples<br>`out`: an empty list for the result | nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise | Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room. |
| `decayTime` (withdrawn, see [docs/WITHDRAWN.md](../docs/WITHDRAWN.md)) | `impulse`: the impulse response, a list of samples<br>`sampleRate`: samples each second, in Hz<br>`range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB)<br>`scratch`: a working list | the reverberation time in seconds | Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30. |
| `decayTimeBetween` | `impulse`: the impulse response, a list of samples<br>`sampleRate`: samples each second, in Hz<br>`startDb`: the level where the fit starts, in dB. Finite and 0 or less<br>`endDb`: the level where the fit ends, in dB. Finite and lower than `start_db`<br>`scratch`: a working list | the reverberation time in seconds | Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit. |
| `equivalentLevel` | `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa)<br>`reference`: the reference pressure, in the same unit | the level (Leq) in dB | Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour. |
| `exposureLevel` | `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa)<br>`sampleRate`: samples each second, in Hz<br>`reference`: the reference pressure, in the same unit | the sound exposure level (SEL) in dB | Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one. |
| `exposureLevelFromLeq` | `leq`: the average level in dB. Finite<br>`duration`: the time of the event in seconds | the sound exposure level in dB | Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples. |
| `exceedanceLevel` | `levels`: a list of measured levels in dB. At least one value<br>`percent`: the percent of time, from 0 to 100. Finite | the level in dB | Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise. |
| `massLawNormal` | `surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0<br>`frequency`: frequency in Hz<br>`impedance`: impedance of the air in rayl | transmission loss in dB | Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number. |
| `massLawDiffuse` | `surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0<br>`frequency`: frequency in Hz<br>`impedance`: impedance of the air in rayl<br>`limitAngle`: the largest angle of the sound to the wall, in radians (not degrees) | transmission loss in dB | Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. |
| `criticalFrequency` | `speed`: speed of sound in the air, in m/s<br>`thickness`: plate thickness in metres (not millimetres)<br>`youngModulus`: stiffness of the material in pascal (Pa)<br>`density`: density of the material in kg/m^3. Finite and greater than 0<br>`poissonRatio`: how much the material gets thinner when you stretch it | the critical frequency in Hz | Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall. |
| `absorptionArea` | `areas`: the area of each surface, for example in m^2. At least one value<br>`coefficients`: the absorption coefficient of each surface | the absorption area in the same unit as the areas (for example m^2) | Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time. |
| `meanAbsorptionCoefficient` | `areas`: the area of each surface, in one unit<br>`coefficients`: the absorption coefficient of each surface | the mean coefficient, from 0 to 1, no unit | Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time. |
| `sabineReverberationTime` | `volume`: room volume in m^3. Finite and greater than 0<br>`absorptionArea`: absorption area in m^2. Finite and 0 or more<br>`speed`: speed of sound in m/s<br>`attenuation`: how much the air takes in, in 1/m | reverberation time in seconds | Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption. |
| `eyringReverberationTime` | `volume`: room volume in m^3. Finite and greater than 0<br>`surfaceArea`: total area of all room surfaces in m^2. Finite and greater than 0<br>`meanCoefficient`: mean absorption coefficient<br>`speed`: speed of sound in m/s<br>`attenuation`: how much the air takes in, in 1/m | reverberation time in seconds. A coefficient of 1 gives 0 | Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption. |
| `millingtonReverberationTime` | `volume`: room volume in m^3. Finite and greater than 0<br>`areas`: the area of each surface in m^2. At least one value<br>`coefficients`: the absorption coefficient of each surface<br>`speed`: speed of sound in m/s<br>`attenuation`: how much the air takes in, in 1/m | reverberation time in seconds | Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different. |
| `clarity` | `impulse`: the impulse response, a list of samples<br>`sampleRate`: samples each second, in Hz<br>`earlyTime`: the end of the early part, in seconds (not milliseconds) | the clarity in dB | Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80). |
| `definition` | `impulse`: the impulse response, a list of samples<br>`sampleRate`: samples each second, in Hz<br>`earlyTime`: the end of the early part, in seconds | a fraction from 0 to 1. It is not a percent | Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50. |
| `centreTime` | `impulse`: the impulse response, a list of samples<br>`sampleRate`: samples each second, in Hz | the centre time in seconds | Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time. |
| `aWeighting` | `frequency`: frequency in Hz (not radians for each second) | the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0 | Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street. |
| `cWeighting` | `frequency`: frequency in Hz (not radians for each second) | the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0 | Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise. |
| `frequencyWeighting` | `weighting`: `A`, `C` or `Z`<br>`frequency`: frequency in Hz | the correction in dB. For Z it is exactly 0 | Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings. |
| `levelSumAndDistance` | `levels`: sound pressure levels in dB, each one measured alone at `reference_distance`. At least one value<br>`referenceDistance`: distance of the measurement, in m<br>`distance`: distance where you want the level, in m | a record with `level_sum` (dB at the reference distance), `attenuation` (dB; below 0 when `distance` is shorter than `reference_distance`), `level` (dB at the distance), `loudest` (index of the largest level, the first if equal) and `above_loudest` (dB) | Tells you how loud several machines are together, at a place farther away or closer than where you measured them. One call gives the whole answer in one record. |
| `highestBandIndex` | `fraction`: the band size as a part of an octave (1 is an octave)<br>`sampleRate`: samples per second, in hertz | the highest band number whose upper edge is below half the sample rate. Band 0 is at 1000 Hz | Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give. |
| `calibrationFactor` | `samples`: the recording of the calibrator<br>`knownRms`: its rms pressure in pascal | the factor `c` so that `c` times a sample is in pascal | Tells you the factor that turns your samples into pascal, from a recording of a calibrator. |
| `calibrationLevelU` | `calibration`: the factor<br>`calibrationU`: its standard uncertainty, 0 or more | the standard uncertainty in dB, `20 / ln 10 * u / c` (first order) | Tells you how many decibels of uncertainty a calibration factor adds to every level. |
| `bandBankDesign` | `firstIndex`: the first band<br>`order`: 1 to 4 sections for each band<br>`sos`: room for `bands * order` sections | the number of bands that fit in `sos` | Designs the band filters of consecutive bands for a sample rate. |
| `bandBankAccumulate` |  | nothing. `energy` has the sums of squares in pascal squared. Any split into parts gives the same bits as one call | Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts. |
| `bandBankLevels` | `energy`: from `band_bank_accumulate`<br>`count`: the number of samples<br>`reference`: reference pressure in pascal | one level in dB for each band, in `out` | Turns the band energies of a recording into levels in decibels. |
| `recordingBandLevels` |  | the equivalent level of each band in dB, in `out` | Tells you the level of each octave or fractional-octave band of a recording, in one call. |
| `weightedEnergyAccumulate` | `sos`: the weighting sections, or none for Z. `state`, `samples`, `calibration`, and `energy` (zero at the start) | nothing. `energy` grows by the sum of squares in pascal squared, in sample order | Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level. |
| `recordingTotalLevel` |  | the equivalent level in dB | Tells you the total A, C or Z level of a recording, in one call. |
| `recordingLevelSeries` |  | one level in dB for each sample, in `out`. Silence at the start gives negative infinity | Tells you the level against time of a recording, with A, C or Z weighting and Fast or Slow time weighting. |
| `programmeLoudness` | `channels`: one slice of samples for each channel, in the order of the layout<br>`layout`: `Layout::Mono`, `Stereo` or `Surround51`<br>`sampleRate`: samples per second<br>`segments`: your work memory, at least one value for each 100 ms of the programme | the loudness in LKFS | Tells you the gated integrated loudness of a programme in LKFS, from its channels and the sample rate. |
| `channelWeights` |  | the number of channels, and the weights in `weights` | Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel. |
| `kWeightingDesign` | `sampleRate`: samples per second | two sections `[b0, b1, b2, 1, a1, a2]` | Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate. |
| `segmentLength` | `sampleRate`: samples per second, 5 Hz to 2e9 Hz | the number of samples (the rate times 0.1, rounded) | Tells you how many samples are in a segment of 100 ms. |
| `segmentPowers` |  | the number of segments, and their powers in `out` | Tells you the weighted mean power of each 100 ms segment of the filtered channels. |
| `loudnessFromPower` | `power`: the weighted sum of the mean squares of the filtered channels | the loudness in LKFS | Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`. |
| `loudnessFromPowerU` |  | the uncertainty in LKFS | Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power. |
| `windowedLoudness` |  | the number of values, and the loudness of each window in `out` (negative infinity for silence) | Tells you the loudness of each window of successive segments. |
| `momentaryLoudnessSeries` |  | the number of values, and the loudness in `out` | Tells you the momentary loudness (the last 400 ms) at each segment. |
| `shortTermLoudnessSeries` |  | the number of values, and the loudness in `out` | Tells you the short-term loudness (the last 3 s) at each segment. |
| `integratedLoudness` | `segments`: the powers from `segment_powers` | the loudness in LKFS | Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out. |
<!-- functions-table:end -->

The functions for arrays, filters, recordings and loudness have the same names as in the
[Java package](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md#functions).

## Source

The source is in the folder [kotlin](https://github.com/ricemath/ricemath-acoustics/tree/main/kotlin).
The wrapper files are made by `tools/gen_kotlin.py` from the Java sources: do not edit them.

## Release notes

0.1.2: Kotlin layer over the Java package, with named arguments and results with field names.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
