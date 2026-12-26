# Acoustics for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

## What it does

RiceMath.Acoustics gives C#, F# and Visual Basic programs the sound functions of the ricemath-acoustics library: decibel sums, speed of sound, band filters, room echo times, wall insulation and more. The assembly calls the C library `ricemath_acoustics_capi`. It targets `net10.0` and needs no other package.

## Install

The package is not on NuGet yet. Until then, build it from the source. Run these commands in a copy of this repository, on Linux:

```sh
cargo build --release -p ricemath-acoustics-capi
dotnet build csharp/src/RiceMath.Acoustics.csproj
dotnet add reference csharp/src/RiceMath.Acoustics.csproj
export RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so"
```

Run `dotnet add reference` in the folder of your own project, and write the path of `csharp/src/RiceMath.Acoustics.csproj` in full. The environment variable `RICEMATH_ACOUSTICS_LIB` names the C library file. On macOS the file is `libricemath_acoustics_capi.dylib`. On Windows it is `ricemath_acoustics_capi.dll`.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Acoustics
```

The package holds the C library. You install no other library. It has no package dependency and targets `net10.0`.

The package has the C library for these platforms, in `runtimes/<rid>/native/`:

| Platform | Folder | File |
| --- | --- | --- |
| Linux x64 | `linux-x64` | `libricemath_acoustics_capi.so` |
| Linux arm64 | `linux-arm64` | `libricemath_acoustics_capi.so` |
| macOS x64 | `osx-x64` | `libricemath_acoustics_capi.dylib` |
| macOS arm64 | `osx-arm64` | `libricemath_acoustics_capi.dylib` |
| Windows x64 | `win-x64` | `ricemath_acoustics_capi.dll` |

Windows arm64 (`win-arm64`) is not built: the release workflows have no runner for it. On that platform, build the C library yourself and set `RICEMATH_ACOUSTICS_LIB`.

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_ACOUSTICS_LIB`.
2. The library of the package, in `runtimes/<rid>/native/` next to the assembly.
3. The system search path.

When none works, the error names `RICEMATH_ACOUSTICS_LIB` and the expected file name (`libricemath_acoustics_capi.so` on Linux, `libricemath_acoustics_capi.dylib` on macOS, `ricemath_acoustics_capi.dll` on Windows).

## Quick start

A complete C# program:

```csharp
using System;
using RiceMath.Acoustics;

double speed = Acoustics.SpeedOfSoundAir(293.15);
Console.WriteLine($"Sound speed: {speed:G6} m/s");
try
{
    Acoustics.SpeedOfSoundAir(-5.0);
}
catch (AcousticsException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}: {error.Reason}");
}
```

Output:

```text
Sound speed: 343.236 m/s
InvalidInput: temperature: must be finite and greater than 0
```

The same call in F#:

```fsharp
open RiceMath.Acoustics

printfn "Sound speed: %g m/s" (Acoustics.SpeedOfSoundAir(293.15))
```

The same call in Visual Basic:

```vb
Imports System
Imports RiceMath.Acoustics

Module Example
    Sub Main()
        Console.WriteLine("Sound speed: " & Acoustics.SpeedOfSoundAir(293.15).ToString("G6") & " m/s")
    End Sub
End Module
```

## Errors and slices

A call that the C library rejects throws `AcousticsException`. The process goes on. `Kind` is an `AcousticsErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. `Field` names the input and `Reason` explains the failure. `DetailCode` is the code of the C error detail. `ParameterPosition`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are null when the library gives no value. A status code of the C library never comes back as a number.

Each function has a `double` method, and a `float` method where the C library has both. A `readonly record struct` holds a result with several fields. A slice is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`; an output slice is a `Span`. Calls are safe from several threads.

## Example of the recording and loudness calls

This program gets the calibration factor of a recording and the loudness of a power. Both are in the list of functions below.

```csharp
using System;
using RiceMath.Acoustics;

double factor = Acoustics.CalibrationFactor(new double[] { 0.5, -0.5, 0.5, -0.5 }, 1.0);
double loudness = Acoustics.LoudnessFromPower(1.0);
Console.WriteLine($"Calibration factor: {factor:G6}");
Console.WriteLine($"Loudness: {loudness:G6}");
```

Output:

```text
Calibration factor: 2
Loudness: -0.691
```

## Functions

The signatures use the double form; the float form has the same name.
Every function of the C header has a method, except two that have no method of their own. `rm_acoustics_error_kind` and `rm_acoustics_error_kind_name` turn a status code into an error kind and its name. The library calls them for you and puts the result in `AcousticsException.Kind`, because a status code never comes back as a number. The header has no callback.

### DbFromPowerRatio

`double DbFromPowerRatio(double ratio)`
**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**Inputs:**
- `ratio`: power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Method:** It computes 10 times the base-10 logarithm of the ratio.

### DbFromAmplitudeRatio

`double DbFromAmplitudeRatio(double ratio)`
**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**Inputs:**
- `ratio`: amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Method:** It computes 20 times the base-10 logarithm of the ratio.

### PowerRatioFromDb

`double PowerRatioFromDb(double level)`
**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the power ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Method:** It computes 10 to the power of the level divided by 10.

### AmplitudeRatioFromDb

`double AmplitudeRatioFromDb(double level)`
**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the amplitude ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Method:** It computes 10 to the power of the level divided by 20.

### DbSum

`double DbSum(ReadOnlySpan<double> levels)`
**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed.

**Result:** the total level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It adds the energies of the levels and turns the sum back into dB.

### DbMean

`double DbMean(ReadOnlySpan<double> levels)`
**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite.

**Result:** the mean level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It takes the mean of the energies of the levels and turns it back into dB.

### DbDifference

`double DbDifference(double total, double background)`
**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**Inputs:**
- `total`: the level of source and background together, in dB. Finite.
- `background`: the level of the background alone, in dB. Finite. It must be lower than `total`.

**Result:** the level of the source alone, in dB.

**It fails when:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).

**Method:** It subtracts the energy of the background from the energy of the total.

### SpeedOfSoundAir

`double SpeedOfSoundAir(double temperature)`
**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value.

**Result:** speed of sound in metres per second (m/s).

**It fails when:** the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the ideal-gas rule for dry air.

### AirDensity

`double AirDensity(double temperature, double pressure)`
**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure.

**Result:** density in kilograms per cubic metre (kg/m^3).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the ideal-gas rule for dry air.

### CharacteristicImpedanceAir

`double CharacteristicImpedanceAir(double temperature, double pressure)`
**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0.

**Result:** impedance in rayl (Pa s/m).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It multiplies the air density by the speed of sound.

### Wavelength

`double Wavelength(double speed, double frequency)`
**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**Inputs:**
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**It fails when:** the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It divides the speed by the frequency.

### MassLawNormal

`double MassLawNormal(double surfaceMass, double frequency, double impedance)`
**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**Inputs:**
- `surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Method:** It uses the mass law for a limp wall at normal incidence.

### MassLawDiffuse

`double MassLawDiffuse(double surfaceMass, double frequency, double impedance, double limitAngle)`
**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**Inputs:**
- `surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.
- `limitAngle`: the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### CriticalFrequency

`double CriticalFrequency(double speed, double thickness, double youngModulus, double density, double poissonRatio)`
**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

**Inputs:**
- `speed`: speed of sound in the air, in m/s. Finite and greater than 0.
- `thickness`: plate thickness in metres (not millimetres). Finite and greater than 0.
- `youngModulus`: stiffness of the material in pascal (Pa). Finite and greater than 0.
- `density`: density of the material in kg/m^3. Finite and greater than 0.
- `poissonRatio`: how much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1.

**Result:** the critical frequency in Hz.

**It fails when:** an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

### ExactCentreFrequency

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double ExactCentreFrequency(uint fraction, int index)`
**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**Inputs:**
- `fraction`: the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more.
- `index`: the band number. Any whole number. Band 0 is at or near 1000 Hz.

**Result:** the exact centre frequency in Hz.

**It fails when:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).

**Method:** It uses the base-10 octave ratio from 1000 Hz.

### BandEdges

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`Band BandEdges(uint fraction, int index)`
**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `index`: the band number. Any whole number.

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**It fails when:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).

**Method:** It puts the edges half a band below and above the exact centre frequency.

### BandIndex

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`int BandIndex(uint fraction, double frequency)`
**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `frequency`: the frequency in Hz. Finite and greater than 0.

**Result:** the band number, a whole number.

**It fails when:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).

**Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### AWeighting

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double AWeighting(double frequency)`
**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the standard A curve with four fixed pole frequencies.

### CWeighting

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double CWeighting(double frequency)`
**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the standard C curve with two fixed pole frequencies.

### FrequencyWeighting

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double FrequencyWeighting(Weighting weighting, double frequency)`
**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

**Inputs:**
- `weighting`: `A`, `C` or `Z`.
- `frequency`: frequency in Hz. Finite and greater than 0. This is also true for Z.

**Result:** the correction in dB. For Z it is exactly 0.

**It fails when:** the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).

**Method:** It calls the A function, the C function or returns 0 for Z.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### EquivalentLevel

`double EquivalentLevel(ReadOnlySpan<double> pressures, double reference)`
**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**Inputs:**
- `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the level (Leq) in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### ExposureLevel

`double ExposureLevel(ReadOnlySpan<double> pressures, double sampleRate, double reference)`
**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**Inputs:**
- `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the sound exposure level (SEL) in dB.

**It fails when:** `pressures` is empty or not finite, or `sampleRate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### ExposureLevelFromLeq

`double ExposureLevelFromLeq(double leq, double duration)`
**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**Inputs:**
- `leq`: the average level in dB. Finite.
- `duration`: the time of the event in seconds. Finite and greater than 0.

**Result:** the sound exposure level in dB.

**It fails when:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### ExceedanceLevel

`double ExceedanceLevel(Span<double> levels, double percent)`
**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**Inputs:**
- `levels`: a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first.
- `percent`: the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1.

**Result:** the level in dB.

**It fails when:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.

**Method:** It sorts the levels and picks the one at the nearest rank.

### AbsorptionArea

`double AbsorptionArea(ReadOnlySpan<double> areas, ReadOnlySpan<double> coefficients)`
**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**Inputs:**
- `areas`: the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent.

**Result:** the absorption area in the same unit as the areas (for example m^2).

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).

**Method:** It multiplies each area by its coefficient and adds the results.

### MeanAbsorptionCoefficient

`double MeanAbsorptionCoefficient(ReadOnlySpan<double> areas, ReadOnlySpan<double> coefficients)`
**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**Inputs:**
- `areas`: the area of each surface, in one unit. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.

**Result:** the mean coefficient, from 0 to 1, no unit.

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).

**Method:** It divides the absorption area by the total area.

### SabineReverberationTime

`double SabineReverberationTime(double volume, double absorptionArea, double speed, double attenuation)`
**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `absorptionArea`: absorption area in m^2. Finite and 0 or more.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Method:** It uses the Sabine formula.

### EyringReverberationTime

`double EyringReverberationTime(double volume, double surfaceArea, double meanCoefficient, double speed, double attenuation)`
**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `surfaceArea`: total area of all room surfaces in m^2. Finite and greater than 0.
- `meanCoefficient`: mean absorption coefficient. Finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**It fails when:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Method:** It uses the Eyring formula.

### MillingtonReverberationTime

`double MillingtonReverberationTime(double volume, ReadOnlySpan<double> areas, ReadOnlySpan<double> coefficients, double speed, double attenuation)`
**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `areas`: the area of each surface in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).

**Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### SchroederDecay

`void SchroederDecay(ReadOnlySpan<double> impulse, Span<double> output)`
**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound.
- `out`: an empty list for the result. It must be as long as `impulse` or longer.

**Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

**It fails when:** `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value).

**Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### DecayTime

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double DecayTime(ReadOnlySpan<double> impulse, double sampleRate, DecayRange range, Span<double> scratch)`
**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB).
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sampleRate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).

**Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### DecayTimeBetween

`double DecayTimeBetween(ReadOnlySpan<double> impulse, double sampleRate, double startDb, double endDb, Span<double> scratch)`
**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `startDb`: the level where the fit starts, in dB. Finite and 0 or less.
- `endDb`: the level where the fit ends, in dB. Finite and lower than `startDb`.
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sampleRate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `startDb` is above 0, or `endDb` is not below `startDb` (invalid input). It also fails when all samples are 0, the curve does not reach `endDb`, fewer than two samples are in the range, or the slope does not fall (no value).

**Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### Clarity

`double Clarity(ReadOnlySpan<double> impulse, double sampleRate, double earlyTime)`
**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `earlyTime`: the end of the early part, in seconds (not milliseconds). Finite and greater than 0.

**Result:** the clarity in dB.

**It fails when:** `impulse` is empty or not finite, or `sampleRate` or `earlyTime` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).

**Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### Definition

`double Definition(ReadOnlySpan<double> impulse, double sampleRate, double earlyTime)`
**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `earlyTime`: the end of the early part, in seconds. Finite and greater than 0.

**Result:** a fraction from 0 to 1. It is not a percent.

**It fails when:** `impulse` is empty or not finite, or `sampleRate` or `earlyTime` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It divides the early energy by the total energy.

### CentreTime

`double CentreTime(ReadOnlySpan<double> impulse, double sampleRate)`
**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.

**Result:** the centre time in seconds.

**It fails when:** `impulse` is empty or not finite, or `sampleRate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It weights each sample time by the sample energy and divides by the total energy.

### MolarMassHumidAir

`double MolarMassHumidAir(double vapourFraction)`
**Inputs:**

- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Molar mass in kg/mol.

### HeatCapacityRatioHumidAir

`double HeatCapacityRatioHumidAir(double vapourFraction)`
**Inputs:**

- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Dimensionless heat capacity ratio.

### SpeedOfSoundHumidAir

`double SpeedOfSoundHumidAir(double temperature, double vapourFraction)`
**Inputs:**

- `temperature`: absolute temperature in K.
- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Sound speed in m/s.

### HumidAirDensity

`double HumidAirDensity(double temperature, double pressure, double vapourFraction)`
**Inputs:**

- `temperature`: absolute temperature in K.
- `pressure`: absolute pressure in Pa.
- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Density in kg/m³.

### BandFilter

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`int BandFilter(uint fraction, int index, uint order, double sampleRate, Span<double> sos)`
**Inputs:**

- `fraction`: positive integer bands per octave.
- `index`: signed band index relative to 1000 Hz.
- `order`: positive integer filter order.
- `sampleRate`: sample rate in Hz.
- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.

**Result:** Number of Butterworth band-pass sections written to `sos`.

### ExponentialMeanSquares

`void ExponentialMeanSquares(ReadOnlySpan<double> pressures, double sampleRate, double timeConstant, Span<double> output)`
**Inputs:**

- `pressures`: pressure samples in Pa.
- `sampleRate`: sample rate in Hz.
- `timeConstant`: positive averaging time constant in s.
- `out`: caller-owned output buffer, at least as long as the input sample or band array.

**Result:** The `out` array of exponentially averaged squared pressures in Pa², one value per pressure sample.

### MaxTimeWeightedLevel

`double MaxTimeWeightedLevel(ReadOnlySpan<double> pressures, double sampleRate, double timeConstant, double reference)`
**Inputs:**

- `pressures`: pressure samples in Pa.
- `sampleRate`: sample rate in Hz.
- `timeConstant`: positive averaging time constant in s.
- `reference`: positive reference pressure in Pa.

**Result:** Largest exponentially time-weighted level in dB relative to `reference`.

### PeakLevel

`double PeakLevel(ReadOnlySpan<double> pressures, double reference)`
**Inputs:**

- `pressures`: pressure samples in Pa.
- `reference`: positive reference pressure in Pa.

**Result:** Peak pressure level in dB relative to `reference`.

### DailyExposureLevel

`double DailyExposureLevel(ReadOnlySpan<double> levels, ReadOnlySpan<double> durations, double referenceDuration)`
**Inputs:**

- `levels`: sound levels in dB.
- `durations`: durations in a common time unit.
- `referenceDuration`: positive reference duration in that time unit.

**Result:** Exposure level in dB, normalized to `referenceDuration`.

### NoiseDose

`double NoiseDose(ReadOnlySpan<double> levels, ReadOnlySpan<double> durations, double criterionLevel, double criterionDuration, double exchangeRate, double threshold)`
**Inputs:**

- `levels`: sound levels in dB.
- `durations`: durations in a common time unit.
- `criterionLevel`: criterion sound level in dB.
- `criterionDuration`: positive criterion duration in the chosen time unit.
- `exchangeRate`: positive change in level in dB that halves the allowed duration.
- `threshold`: sound level threshold in dB.

**Result:** Noise dose in percent; 100 means the criterion exposure. Levels below threshold do not contribute.

### AllowedDuration

`double AllowedDuration(double level, double criterionLevel, double criterionDuration, double exchangeRate)`
**Inputs:**

- `level`: sound level in dB.
- `criterionLevel`: criterion sound level in dB.
- `criterionDuration`: positive criterion duration in the chosen time unit.
- `exchangeRate`: positive change in level in dB that halves the allowed duration.

**Result:** Allowed time in the same unit as `criterionDuration`.

### DoseToTwa

`double DoseToTwa(double dose, double criterionLevel, double exchangeRate)`
**Inputs:**

- `dose`: noise dose in percent.
- `criterionLevel`: criterion sound level in dB.
- `exchangeRate`: positive change in level in dB that halves the allowed duration.

**Result:** Time-weighted average level in dB.

### SabineAbsorptionArea

`double SabineAbsorptionArea(double volume, double reverberationTime, double speed, double attenuation)`
**Inputs:**

- `volume`: room volume in m³.
- `reverberationTime`: reverberation time in s.
- `speed`: sound speed in m/s.
- `attenuation`: air energy attenuation coefficient in 1/m.

**Result:** Required Sabine absorption area in m².

### EyringMeanCoefficient

`double EyringMeanCoefficient(double volume, double surfaceArea, double reverberationTime, double speed, double attenuation)`
**Inputs:**

- `volume`: room volume in m³.
- `surfaceArea`: surface area in m².
- `reverberationTime`: reverberation time in s.
- `speed`: sound speed in m/s.
- `attenuation`: air energy attenuation coefficient in 1/m.

**Result:** Required Eyring mean absorption coefficient, dimensionless.

### RoomConstant

`double RoomConstant(double absorptionArea, double meanCoefficient)`
**Inputs:**

- `absorptionArea`: equivalent absorption area in m².
- `meanCoefficient`: mean absorption coefficient, dimensionless.

**Result:** Room constant in m².

### CriticalDistance

`double CriticalDistance(double directivity, double roomConstant)`
**Inputs:**

- `directivity`: source directivity factor, dimensionless.
- `roomConstant`: room constant in m².

**Result:** Distance in m where direct and reverberant sound energies are equal.

### DirectReverberantLevel

`double DirectReverberantLevel(double powerLevel, double directivity, double distance, double roomConstant)`
**Inputs:**

- `powerLevel`: source sound power level in dB.
- `directivity`: source directivity factor, dimensionless.
- `distance`: source distance in m.
- `roomConstant`: room constant in m².

**Result:** Combined direct and reverberant sound level in dB.

### SchroederFrequency

`double SchroederFrequency(double reverberationTime, double volume, double speed)`
**Inputs:**

- `reverberationTime`: reverberation time in s.
- `volume`: room volume in m³.
- `speed`: sound speed in m/s.

**Result:** Schroeder frequency in Hz.

### RectangularModeFrequency

`double RectangularModeFrequency(ReadOnlySpan<double> lengths, ReadOnlySpan<uint> orders, double speed)`
**Inputs:**

- `lengths`: three positive room dimensions in m.
- `orders`: three unsigned mode orders, dimensionless.
- `speed`: sound speed in m/s.

**Result:** One rectangular room mode frequency in Hz. Both input arrays require exactly three values.

### ModeCount

`double ModeCount(double volume, double area, double edgeLength, double frequency, double speed)`
**Inputs:**

- `volume`: room volume in m³.
- `area`: total surface area in m².
- `edgeLength`: total room edge length in m.
- `frequency`: frequency in Hz.
- `speed`: sound speed in m/s.

**Result:** Dimensionless cumulative room mode count below the frequency.

### ModalDensity

`double ModalDensity(double volume, double area, double edgeLength, double frequency, double speed)`
**Inputs:**

- `volume`: room volume in m³.
- `area`: total surface area in m².
- `edgeLength`: total room edge length in m.
- `frequency`: frequency in Hz.
- `speed`: sound speed in m/s.

**Result:** Mode density in modes per Hz.

### MeanFreePath

`double MeanFreePath(double volume, double area)`
**Inputs:**

- `volume`: room volume in m³.
- `area`: total surface area in m².

**Result:** Mean distance in m between reflections.

### FitzroyReverberationTime

`double FitzroyReverberationTime(double volume, ReadOnlySpan<double> areas, ReadOnlySpan<double> coefficients, double speed)`
**Inputs:**

- `volume`: room volume in m³.
- `areas`: three surface areas in m².
- `coefficients`: three dimensionless absorption coefficients from 0 to 1.
- `speed`: sound speed in m/s.

**Result:** Fitzroy reverberation time in s. Arrays have one value per pair of opposite surfaces.

### WeightingFilter

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`int WeightingFilter(Weighting weighting, double sampleRate, Span<double> sos)`
**Inputs:**

- `weighting`: weighting code: A=0, C=1, Z=2.
- `sampleRate`: sample rate in Hz.
- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.

**Result:** Number of A, C or Z weighting sections written to `sos`.

### SosResponseDb

`double SosResponseDb(ReadOnlySpan<double> sos, double frequency, double sampleRate)`
**Inputs:**

- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.
- `frequency`: frequency in Hz.
- `sampleRate`: sample rate in Hz.

**Result:** Response of the SOS cascade in dB at the given frequency.

### SosFilter

`void SosFilter(ReadOnlySpan<double> sos, Span<double> state, ReadOnlySpan<double> input, Span<double> output)`
**Inputs:**

- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.
- `state`: mutable filter delays, two per section, in the input amplitude unit.
- `input`: input samples in any consistent amplitude unit.
- `out`: caller-owned output buffer, at least as long as the input sample or band array.

**Result:** The `out` array of filtered samples, one per input. Updates `state`.

### WeightedBandLevels

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`void WeightedBandLevels(Weighting weighting, uint fraction, int firstIndex, ReadOnlySpan<double> bandLevels, Span<double> output)`
**Inputs:**

- `weighting`: weighting code: A=0, C=1, Z=2.
- `fraction`: positive integer bands per octave.
- `firstIndex`: signed index of the first frequency band.
- `bandLevels`: band levels in dB.
- `out`: caller-owned output buffer, at least as long as the input sample or band array.

**Result:** The `out` array of weighted band levels in dB, one per input band.

### WeightedTotalLevel

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double WeightedTotalLevel(Weighting weighting, uint fraction, int firstIndex, ReadOnlySpan<double> bandLevels)`
**Inputs:**

- `weighting`: weighting code: A=0, C=1, Z=2.
- `fraction`: positive integer bands per octave.
- `firstIndex`: signed index of the first frequency band.
- `bandLevels`: band levels in dB.

**Result:** Energy sum of weighted band levels in dB.

### HighestBandIndex

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`int HighestBandIndex(uint fraction, double sampleRate)`
**In plain words:** Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give.

**Inputs:** `fraction`: the band size as a part of an octave (1 is an octave). `sample_rate`: samples per second, in hertz.

**Result:** the highest band number whose upper edge is below half the sample rate. Band 0 is at 1000 Hz.

**It fails when:** `fraction` is 0 or `sample_rate` is not positive and finite (invalid input), or no band fits (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### CalibrationFactor

`double CalibrationFactor(ReadOnlySpan<double> samples, double knownRms)`
**In plain words:** Tells you the factor that turns your samples into pascal, from a recording of a calibrator.

**Inputs:** `samples`: the recording of the calibrator. `known_rms`: its rms pressure in pascal.

**Result:** the factor `c` so that `c` times a sample is in pascal.

**It fails when:** `samples` is empty or not finite, `known_rms` is not positive (invalid input), or all samples are zero (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### CalibrationLevelU

`double CalibrationLevelU(double calibration, double calibrationU)`
**In plain words:** Tells you how many decibels of uncertainty a calibration factor adds to every level.

**Inputs:** `calibration`: the factor. `calibration_u`: its standard uncertainty, 0 or more.

**Result:** the standard uncertainty in dB, `20 / ln 10 * u / c` (first order).

**It fails when:** `calibration` is not positive or `calibration_u` is negative (invalid input).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### BandBankDesign

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`int BandBankDesign(uint fraction, int firstIndex, uint order, double sampleRate, Span<double> sos)`
**In plain words:** Designs the band filters of consecutive bands for a sample rate.

**Inputs:** `fraction`, `first_index`: the first band. `order`: 1 to 4 sections for each band. `sample_rate` in hertz. `sos`: room for `bands * order` sections.

**Result:** the number of bands that fit in `sos`.

**It fails when:** `order` is outside 1 to 4, `sos` is too short, or a band is above half the sample rate (invalid input).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### BandBankAccumulate

`void BandBankAccumulate(uint order, ReadOnlySpan<double> sos, Span<double> state, ReadOnlySpan<double> samples, double calibration, Span<double> energy)`
**In plain words:** Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts.

**Inputs:** `order`, `sos` (from `band_bank_design`), `state` (zero at the start, kept between calls), `samples`, `calibration` and `energy` (zero at the start).

**Result:** nothing. `energy` has the sums of squares in pascal squared. Any split into parts gives the same bits as one call.

**It fails when:** `order`, `sos`, `state` or `energy` have a wrong size, or `samples` is not finite (invalid input). A value that overflows gives no value.

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### BandBankLevels

`void BandBankLevels(ReadOnlySpan<double> energy, int count, double reference, Span<double> output)`
**In plain words:** Turns the band energies of a recording into levels in decibels.

**Inputs:** `energy`: from `band_bank_accumulate`. `count`: the number of samples. `reference`: reference pressure in pascal.

**Result:** one level in dB for each band, in `out`.

**It fails when:** `energy` is empty, `count` is 0, `reference` is not positive or `out` is too short (invalid input). A band with no energy gives no value.

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### RecordingBandLevels

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`void RecordingBandLevels(uint fraction, int firstIndex, uint order, ReadOnlySpan<double> samples, double sampleRate, double calibration, double reference, Span<double> sos, Span<double> state, Span<double> output)`
**In plain words:** Tells you the level of each octave or fractional-octave band of a recording, in one call.

**Inputs:** `fraction`, `first_index`, `order` (3 or 4 is usual), `samples`, a `Setup` with `sample_rate`, `calibration` (1 if the samples are in pascal) and `reference` (0.00002 Pa usual), then work memory `sos` and `state` of `bands * order` entries and `out` with one slot for each band.

**Result:** the equivalent level of each band in dB, in `out`.

**It fails when:** an argument is invalid, including a band above half the sample rate (invalid input), or a band has no energy (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### WeightedEnergyAccumulate

`void WeightedEnergyAccumulate(ReadOnlySpan<double> sos, Span<double> state, ReadOnlySpan<double> samples, double calibration, Span<double> energy)`
**In plain words:** Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level.

**Inputs:** `sos`: the weighting sections, or none for Z. `state`, `samples`, `calibration`, and `energy` (zero at the start).

**Result:** nothing. `energy` grows by the sum of squares in pascal squared, in sample order.

**It fails when:** `state` is too short, `samples` is not finite or `calibration` is not positive (invalid input). Overflow gives no value.

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### RecordingTotalLevel

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double RecordingTotalLevel(Weighting weighting, ReadOnlySpan<double> samples, double sampleRate, double calibration, double reference, Span<double> sos, Span<double> state)`
**In plain words:** Tells you the total A, C or Z level of a recording, in one call.

**Inputs:** `weighting`, `samples`, a `Setup`, and work memory `sos` and `state` of at least 3 entries.

**Result:** the equivalent level in dB.

**It fails when:** an argument is invalid (invalid input), or the recording has no energy (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### RecordingLevelSeries

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`void RecordingLevelSeries(Weighting weighting, ReadOnlySpan<double> samples, double sampleRate, double calibration, double reference, double timeConstant, Span<double> sos, Span<double> state, Span<double> output)`
**In plain words:** Tells you the level against time of a recording, with A, C or Z weighting and Fast or Slow time weighting.

**Inputs:** `weighting`, `samples`, a `Setup`, `time_constant` (0.125 s Fast, 1 s Slow), work memory `sos` and `state`, and `out` with one slot for each sample.

**Result:** one level in dB for each sample, in `out`. Silence at the start gives negative infinity.

**It fails when:** an argument is invalid (invalid input), or a value overflows (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### ProgrammeLoudness

`double ProgrammeLoudness(Layout layout, ReadOnlySpan<double> samples, int frames, double sampleRate, Span<double> segments)`
**In plain words:** Tells you the gated integrated loudness of a programme in LKFS, from its channels and the sample rate.

**Inputs:** `channels`: one slice of samples for each channel, in the order of the layout. `layout`: `Layout::Mono`, `Stereo` or `Surround51`. `sample_rate`: samples per second. `segments`: your work memory, at least one value for each 100 ms of the programme.

**Result:** the loudness in LKFS.

**It fails when:** the number of channels differs from the layout, an input is invalid (invalid input), or the programme is silent, shorter than 400 ms or below the gate (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### ChannelWeights

`int ChannelWeights(Layout layout, Span<double> weights)`
**In plain words:** Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel.

**Inputs:** `layout` and `weights`, the memory that gets the weights (6 values are enough).

**Result:** the number of channels, and the weights in `weights`.

**It fails when:** `weights` is too short (invalid input).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### KWeightingDesign

`void KWeightingDesign(double sampleRate, Span<double> output)`
**In plain words:** Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate.

**Inputs:** `sample_rate`: samples per second. At 48000 Hz the sections are the values of the standard; at another rate they are changed with the inverse bilinear transform and then the bilinear transform (our choice).

**Result:** two sections `[b0, b1, b2, 1, a1, a2]`.

**It fails when:** `sample_rate` is not positive and finite (invalid input).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### SegmentLength

`int SegmentLength(double sampleRate)`
**In plain words:** Tells you how many samples are in a segment of 100 ms.

**Inputs:** `sample_rate`: samples per second, 5 Hz to 2e9 Hz.

**Result:** the number of samples (the rate times 0.1, rounded).

**It fails when:** `sample_rate` is outside the range (invalid input).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### SegmentPowers

`int SegmentPowers(ReadOnlySpan<double> samples, int frames, int channelCount, ReadOnlySpan<double> weights, double sampleRate, Span<double> state, Span<double> output)`
**In plain words:** Tells you the weighted mean power of each 100 ms segment of the filtered channels.

**Inputs:** `channels`, `weights` (one for each channel), `sample_rate`, `state` (the filter memory, start with zeros) and `out`, one slot for each segment.

**Result:** the number of segments, and their powers in `out`.

**It fails when:** an input is invalid (invalid input), or there is less than one segment (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### LoudnessFromPower

`double LoudnessFromPower(double power)`
**In plain words:** Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`.

**Inputs:** `power`: the weighted sum of the mean squares of the filtered channels.

**Result:** the loudness in LKFS.

**It fails when:** `power` is negative or not finite (invalid input), or 0 (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### LoudnessFromPowerU

`double LoudnessFromPowerU(double power, double powerU)`
**In plain words:** Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power.

**Inputs:** `power` and `power_u`, its standard uncertainty (first order).

**Result:** the uncertainty in LKFS.

**It fails when:** `power` is not positive or `power_u` is negative (invalid input).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### WindowedLoudness

`int WindowedLoudness(ReadOnlySpan<double> segments, int window, Span<double> output)`
**In plain words:** Tells you the loudness of each window of successive segments.

**Inputs:** `segments`, `window` (the number of segments) and `out`.

**Result:** the number of values, and the loudness of each window in `out` (negative infinity for silence).

**It fails when:** `window` is 0, a segment is negative, or `out` is too short (invalid input); fewer segments than the window (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### MomentaryLoudnessSeries

`int MomentaryLoudnessSeries(ReadOnlySpan<double> segments, Span<double> output)`
**In plain words:** Tells you the momentary loudness (the last 400 ms) at each segment.

**Inputs:** `segments` from `segment_powers` and `out`.

**Result:** the number of values, and the loudness in `out`.

**It fails when:** as `windowed_loudness`.

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### ShortTermLoudnessSeries

`int ShortTermLoudnessSeries(ReadOnlySpan<double> segments, Span<double> output)`
**In plain words:** Tells you the short-term loudness (the last 3 s) at each segment.

**Inputs:** `segments` from `segment_powers` and `out`.

**Result:** the number of values, and the loudness in `out`.

**It fails when:** as `windowed_loudness`.

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### IntegratedLoudness

`double IntegratedLoudness(ReadOnlySpan<double> segments)`
**In plain words:** Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out.

**Inputs:** `segments`: the powers from `segment_powers`.

**Result:** the loudness in LKFS.

**It fails when:** a segment is negative or not finite (invalid input); fewer than 4 segments or no block above the gate (no value).

**Method:** A `float` overload has the same name. A call that fails throws `AcousticsException`; read `Kind` for the error kind.

### ErrorKind


Decodes a C error code and returns its Kind enum.

### ErrorKindName


Decodes a C error code and returns its native category name.

### Version


Returns the native library version string. Takes no input.

## Uncertainty

Plain calls do not change. Every call shown above keeps its signature, its result and its error
messages, and it needs no extra dependency and does no extra work. This section is for the case
where an input is a measurement with a known standard deviation.

Each method that has a measured form has an overload with the same name. Every real argument is a
`Measured(value, stdDev)`, in the order of the plain call, and the result is a `MeasuredResult` with
`Value`, `StdDev`, `Gradient` and `Warnings`. The plain call and the measured call side by side:

```csharp
using System;
using RiceMath.Acoustics;

double c = Acoustics.SpeedOfSoundAir(293.15);                       // plain call
MeasuredResult m = Acoustics.SpeedOfSoundAir(new Measured(293.15, 0.5)); // measured call
Console.WriteLine($"Plain: {c:G6} m/s");
Console.WriteLine($"Uncertain: {m.Value:G6} +/- {m.StdDev:G3} m/s");

MeasuredResult w = Acoustics.SpeedOfSoundAir(new Measured(1.0, 0.6));
Console.WriteLine("Warning: " + string.Join("; ", w.Warnings));
```

Output:

```text
Plain: 343.236 m/s
Uncertain: 343.236 +/- 0.293 m/s
Warning: near_limit: temperature
```

The value of the measured result has the same bits as the plain result. `Measured.Exact(x)` marks an
input with no uncertainty. A result near an input limit carries the warning `near_limit: <input>`;
it is the full result, not a failure, and `ToString()` shows it. An output that has no valid
standard deviation (a jump at a formula seam) has `IsAvailable` false, and reading its `Value`
throws `AcousticsException` with the reason. A standard deviation that is negative, infinite or NaN
throws `AcousticsException` of kind `BadStdDev`. For inputs that are correlated, call the method
with the ending `Propagate`, for example `Acoustics.WavelengthPropagate(values, stdDevs, correlation)`:
spans in plain-call order and a row-major correlation matrix (empty means independent inputs).

## Release notes

0.1.2: C# bindings for the C library, with `double` and `float` methods, structured errors and spans for slices.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### equivalentLevel

`double equivalentLevel(double[] pressures, double reference)`

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**Inputs:**
- `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the level (Leq) in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### exposureLevel

`double exposureLevel(double[] pressures, double sampleRate, double reference)`

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**Inputs:**
- `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the sound exposure level (SEL) in dB.

**It fails when:** `pressures` is empty or not finite, or `sampleRate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### exposureLevelFromLeq

`double exposureLevelFromLeq(double leq, double duration)`

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**Inputs:**
- `leq`: the average level in dB. Finite.
- `duration`: the time of the event in seconds. Finite and greater than 0.

**Result:** the sound exposure level in dB.

**It fails when:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### exceedanceLevel

`double exceedanceLevel(double[] levels, double percent)`

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**Inputs:**
- `levels`: a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first.
- `percent`: the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1.

**Result:** the level in dB.

**It fails when:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.

**Method:** It sorts the levels and picks the one at the nearest rank.

### absorptionArea

`double absorptionArea(double[] areas, double[] coefficients)`

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**Inputs:**
- `areas`: the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent.

**Result:** the absorption area in the same unit as the areas (for example m^2).

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).

**Method:** It multiplies each area by its coefficient and adds the results.

### meanAbsorptionCoefficient

`double meanAbsorptionCoefficient(double[] areas, double[] coefficients)`

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**Inputs:**
- `areas`: the area of each surface, in one unit. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.

**Result:** the mean coefficient, from 0 to 1, no unit.

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).

**Method:** It divides the absorption area by the total area.

### sabineReverberationTime

`double sabineReverberationTime(double volume, double absorptionArea, double speed, double attenuation)`

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `absorptionArea`: absorption area in m^2. Finite and 0 or more.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Method:** It uses the Sabine formula.

### eyringReverberationTime

`double eyringReverberationTime(double volume, double surfaceArea, double meanCoefficient, double speed, double attenuation)`

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `surfaceArea`: total area of all room surfaces in m^2. Finite and greater than 0.
- `meanCoefficient`: mean absorption coefficient. Finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**It fails when:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Method:** It uses the Eyring formula.

### millingtonReverberationTime

`double millingtonReverberationTime(double volume, double[] areas, double[] coefficients, double speed, double attenuation)`

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `areas`: the area of each surface in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).

**Method:** It uses the Millington formula, which adds one logarithm term for each surface.

### schroederDecay

`double[] schroederDecay(double[] impulse, double[] out)`

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound.
- `out`: an empty list for the result. It must be as long as `impulse` or longer.

**Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

**It fails when:** `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value).

**Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### decayTime

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double decayTime(double[] impulse, double sampleRate, int range, double[] scratch)`

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB).
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sampleRate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).

**Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### decayTimeBetween

`double decayTimeBetween(double[] impulse, double sampleRate, double startDb, double endDb, double[] scratch)`

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `startDb`: the level where the fit starts, in dB. Finite and 0 or less.
- `endDb`: the level where the fit ends, in dB. Finite and lower than `startDb`.
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sampleRate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `startDb` is above 0, or `endDb` is not below `startDb` (invalid input). It also fails when all samples are 0, the curve does not reach `endDb`, fewer than two samples are in the range, or the slope does not fall (no value).

**Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

### clarity

`double clarity(double[] impulse, double sampleRate, double earlyTime)`

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `earlyTime`: the end of the early part, in seconds (not milliseconds). Finite and greater than 0.

**Result:** the clarity in dB.

**It fails when:** `impulse` is empty or not finite, or `sampleRate` or `earlyTime` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).

**Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### definition

`double definition(double[] impulse, double sampleRate, double earlyTime)`

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.
- `earlyTime`: the end of the early part, in seconds. Finite and greater than 0.

**Result:** a fraction from 0 to 1. It is not a percent.

**It fails when:** `impulse` is empty or not finite, or `sampleRate` or `earlyTime` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It divides the early energy by the total energy.

### centreTime

`double centreTime(double[] impulse, double sampleRate)`

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sampleRate`: samples each second, in Hz. Finite and greater than 0.

**Result:** the centre time in seconds.

**It fails when:** `impulse` is empty or not finite, or `sampleRate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It weights each sample time by the sample energy and divides by the total energy.

### molarMassHumidAir

`double molarMassHumidAir(double vapourFraction)`

**Inputs:**

- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Molar mass in kg/mol.

### heatCapacityRatioHumidAir

`double heatCapacityRatioHumidAir(double vapourFraction)`

**Inputs:**

- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Dimensionless heat capacity ratio.

### speedOfSoundHumidAir

`double speedOfSoundHumidAir(double temperature, double vapourFraction)`

**Inputs:**

- `temperature`: absolute temperature in K.
- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Sound speed in m/s.

### humidAirDensity

`double humidAirDensity(double temperature, double pressure, double vapourFraction)`

**Inputs:**

- `temperature`: absolute temperature in K.
- `pressure`: absolute pressure in Pa.
- `vapourFraction`: water-vapour mole fraction, dimensionless, from 0 to 1.

**Result:** Density in kg/m³.

### bandFilter

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`int bandFilter(int fraction, int index, int order, double sampleRate, double[] sos)`

**Inputs:**

- `fraction`: positive integer bands per octave.
- `index`: signed band index relative to 1000 Hz.
- `order`: positive integer filter order.
- `sampleRate`: sample rate in Hz.
- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.

**Result:** Number of Butterworth band-pass sections written to `sos`.

### exponentialMeanSquares

`double[] exponentialMeanSquares(double[] pressures, double sampleRate, double timeConstant, double[] out)`

**Inputs:**

- `pressures`: pressure samples in Pa.
- `sampleRate`: sample rate in Hz.
- `timeConstant`: positive averaging time constant in s.
- `out`: caller-owned output buffer, at least as long as the input sample or band array.

**Result:** The `out` array of exponentially averaged squared pressures in Pa², one value per pressure sample.

### maxTimeWeightedLevel

`double maxTimeWeightedLevel(double[] pressures, double sampleRate, double timeConstant, double reference)`

**Inputs:**

- `pressures`: pressure samples in Pa.
- `sampleRate`: sample rate in Hz.
- `timeConstant`: positive averaging time constant in s.
- `reference`: positive reference pressure in Pa.

**Result:** Largest exponentially time-weighted level in dB relative to `reference`.

### peakLevel

`double peakLevel(double[] pressures, double reference)`

**Inputs:**

- `pressures`: pressure samples in Pa.
- `reference`: positive reference pressure in Pa.

**Result:** Peak pressure level in dB relative to `reference`.

### dailyExposureLevel

`double dailyExposureLevel(double[] levels, double[] durations, double referenceDuration)`

**Inputs:**

- `levels`: sound levels in dB.
- `durations`: durations in a common time unit.
- `referenceDuration`: positive reference duration in that time unit.

**Result:** Exposure level in dB, normalized to `referenceDuration`.

### noiseDose

`double noiseDose(double[] levels, double[] durations, double criterionLevel, double criterionDuration, double exchangeRate, double threshold)`

**Inputs:**

- `levels`: sound levels in dB.
- `durations`: durations in a common time unit.
- `criterionLevel`: criterion sound level in dB.
- `criterionDuration`: positive criterion duration in the chosen time unit.
- `exchangeRate`: positive change in level in dB that halves the allowed duration.
- `threshold`: sound level threshold in dB.

**Result:** Noise dose in percent; 100 means the criterion exposure. Levels below threshold do not contribute.

### allowedDuration

`double allowedDuration(double level, double criterionLevel, double criterionDuration, double exchangeRate)`

**Inputs:**

- `level`: sound level in dB.
- `criterionLevel`: criterion sound level in dB.
- `criterionDuration`: positive criterion duration in the chosen time unit.
- `exchangeRate`: positive change in level in dB that halves the allowed duration.

**Result:** Allowed time in the same unit as `criterionDuration`.

### doseToTwa

`double doseToTwa(double dose, double criterionLevel, double exchangeRate)`

**Inputs:**

- `dose`: noise dose in percent.
- `criterionLevel`: criterion sound level in dB.
- `exchangeRate`: positive change in level in dB that halves the allowed duration.

**Result:** Time-weighted average level in dB.

### sabineAbsorptionArea

`double sabineAbsorptionArea(double volume, double reverberationTime, double speed, double attenuation)`

**Inputs:**

- `volume`: room volume in m³.
- `reverberationTime`: reverberation time in s.
- `speed`: sound speed in m/s.
- `attenuation`: air energy attenuation coefficient in 1/m.

**Result:** Required Sabine absorption area in m².

### eyringMeanCoefficient

`double eyringMeanCoefficient(double volume, double surfaceArea, double reverberationTime, double speed, double attenuation)`

**Inputs:**

- `volume`: room volume in m³.
- `surfaceArea`: surface area in m².
- `reverberationTime`: reverberation time in s.
- `speed`: sound speed in m/s.
- `attenuation`: air energy attenuation coefficient in 1/m.

**Result:** Required Eyring mean absorption coefficient, dimensionless.

### roomConstant

`double roomConstant(double absorptionArea, double meanCoefficient)`

**Inputs:**

- `absorptionArea`: equivalent absorption area in m².
- `meanCoefficient`: mean absorption coefficient, dimensionless.

**Result:** Room constant in m².

### criticalDistance

`double criticalDistance(double directivity, double roomConstant)`

**Inputs:**

- `directivity`: source directivity factor, dimensionless.
- `roomConstant`: room constant in m².

**Result:** Distance in m where direct and reverberant sound energies are equal.

### directReverberantLevel

`double directReverberantLevel(double powerLevel, double directivity, double distance, double roomConstant)`

**Inputs:**

- `powerLevel`: source sound power level in dB.
- `directivity`: source directivity factor, dimensionless.
- `distance`: source distance in m.
- `roomConstant`: room constant in m².

**Result:** Combined direct and reverberant sound level in dB.

### schroederFrequency

`double schroederFrequency(double reverberationTime, double volume, double speed)`

**Inputs:**

- `reverberationTime`: reverberation time in s.
- `volume`: room volume in m³.
- `speed`: sound speed in m/s.

**Result:** Schroeder frequency in Hz.

### rectangularModeFrequency

`double rectangularModeFrequency(double[] lengths, int[] orders, double speed)`

**Inputs:**

- `lengths`: three positive room dimensions in m.
- `orders`: three unsigned mode orders, dimensionless.
- `speed`: sound speed in m/s.

**Result:** One rectangular room mode frequency in Hz. Both input arrays require exactly three values.

### modeCount

`double modeCount(double volume, double area, double edgeLength, double frequency, double speed)`

**Inputs:**

- `volume`: room volume in m³.
- `area`: total surface area in m².
- `edgeLength`: total room edge length in m.
- `frequency`: frequency in Hz.
- `speed`: sound speed in m/s.

**Result:** Dimensionless cumulative room mode count below the frequency.

### modalDensity

`double modalDensity(double volume, double area, double edgeLength, double frequency, double speed)`

**Inputs:**

- `volume`: room volume in m³.
- `area`: total surface area in m².
- `edgeLength`: total room edge length in m.
- `frequency`: frequency in Hz.
- `speed`: sound speed in m/s.

**Result:** Mode density in modes per Hz.

### meanFreePath

`double meanFreePath(double volume, double area)`

**Inputs:**

- `volume`: room volume in m³.
- `area`: total surface area in m².

**Result:** Mean distance in m between reflections.

### fitzroyReverberationTime

`double fitzroyReverberationTime(double volume, double[] areas, double[] coefficients, double speed)`

**Inputs:**

- `volume`: room volume in m³.
- `areas`: three surface areas in m².
- `coefficients`: three dimensionless absorption coefficients from 0 to 1.
- `speed`: sound speed in m/s.

**Result:** Fitzroy reverberation time in s. Arrays have one value per pair of opposite surfaces.

### weightingFilter

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`int weightingFilter(int weighting, double sampleRate, double[] sos)`

**Inputs:**

- `weighting`: weighting code: A=0, C=1, Z=2.
- `sampleRate`: sample rate in Hz.
- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.

**Result:** Number of A, C or Z weighting sections written to `sos`.

### sosResponseDb

`double sosResponseDb(double[] sos, double frequency, double sampleRate)`

**Inputs:**

- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.
- `frequency`: frequency in Hz.
- `sampleRate`: sample rate in Hz.

**Result:** Response of the SOS cascade in dB at the given frequency.

### sosFilter

`double[] sosFilter(double[] sos, double[] state, double[] input, double[] out)`

**Inputs:**

- `sos`: flat SOS coefficient array, six dimensionless values per section; output buffer for filter design.
- `state`: mutable filter delays, two per section, in the input amplitude unit.
- `input`: input samples in any consistent amplitude unit.
- `out`: caller-owned output buffer, at least as long as the input sample or band array.

**Result:** The `out` array of filtered samples, one per input. Updates `state`.

### weightedBandLevels

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double[] weightedBandLevels(int weighting, int fraction, int firstIndex, double[] bandLevels, double[] out)`

**Inputs:**

- `weighting`: weighting code: A=0, C=1, Z=2.
- `fraction`: positive integer bands per octave.
- `firstIndex`: signed index of the first frequency band.
- `bandLevels`: band levels in dB.
- `out`: caller-owned output buffer, at least as long as the input sample or band array.

**Result:** The `out` array of weighted band levels in dB, one per input band.

### weightedTotalLevel

Withdrawn: this function stays bound but is no longer maintained. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).

`double weightedTotalLevel(int weighting, int fraction, int firstIndex, double[] bandLevels)`

**Inputs:**

- `weighting`: weighting code: A=0, C=1, Z=2.
- `fraction`: positive integer bands per octave.
- `firstIndex`: signed index of the first frequency band.
- `bandLevels`: band levels in dB.

**Result:** Energy sum of weighted band levels in dB.

### errorKind

Decodes a C error code and returns its Kind enum.

### errorKindName

Decodes a C error code and returns its native category name.

### version

Returns the native library version string. Takes no input.

## Release notes

0.1.2: Java 22 bindings for the C library, with double and single precision methods,
structured errors and caller-owned arrays.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
