# Acoustics for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

This library does sound math for Java programs. It calculates sound levels, air properties,
frequency bands, room echoes, filters and sound loss through a wall. It takes numbers and arrays.
It does not read audio files. The package is `com.ricemath.acoustics`.

## Install

Use JDK 22 or later and a C library built for the same platform as your Java runtime.
There are no Java dependencies. Build from the [Java source directory](https://github.com/ricemath/ricemath-acoustics/tree/main/java):

```sh
cargo build --release -p ricemath-acoustics-capi
mkdir -p target/java
javac --release 22 -d target/java java/src/main/java/com/ricemath/acoustics/*.java
jar --create --file target/acoustics.jar -C target/java com/ricemath/acoustics
```

Put `target/acoustics.jar` on your class path. Enable native access when you run Java.
On Linux the C library file is `libricemath_acoustics_capi.so`. On macOS it is
`libricemath_acoustics_capi.dylib`. On Windows it is `ricemath_acoustics_capi.dll`.
The C library and Java runtime must use the same architecture.

The loader tries these locations in order:

1. The file in the system property `ricemath.acoustics.lib`.
2. The file in the environment variable `RICEMATH_ACOUSTICS_LIB`.
3. A library resource in the jar, under `com/ricemath/acoustics/native/<platform>/`,
   then `com/ricemath/acoustics/native/`. The platform is the lowercase OS name with
   spaces and punctuation removed, followed by `-` and `os.arch`, such as `linux-amd64`.
4. The directories in `java.library.path`.

The source-built jar above needs a separate C library. A jar that carries a native library
extracts it to a temporary file for loading.
If loading fails, the error names the expected library file and the property to set.

## Quick start

Save this complete program as `Example.java`:

```java
import com.ricemath.acoustics.Acoustics;
import com.ricemath.acoustics.AcousticsException;

public class Example {
    public static void main(String[] args) {
        System.out.printf(java.util.Locale.ROOT, "Sound speed: %.6g m/s%n",
                Acoustics.speedOfSoundAir(293.15));
        try {
            Acoustics.speedOfSoundAir(-5.0);
        } catch (AcousticsException error) {
            System.out.println(error.kind + ": " + error.field + ": " + error.reason);
        }
    }
}
```

Compile and run it on Linux:

```sh
javac --release 22 -cp target/acoustics.jar Example.java
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" \
  -cp target/acoustics.jar:. Example
```

Output:

```text
Sound speed: 343.236 m/s
INVALID_INPUT: temperature: must be finite and greater than 0
```

## Errors and arrays

`AcousticsException` is unchecked. Its `kind` is an enum: `INVALID_INPUT`, `NO_VALUE`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. Its `field` names the input, and `reason`
explains the failure. The `code` is the original C error detail code; methods never return
status numbers. The `set` mask says which extra fields are present: 1 for `expected`,
2 for `found`, 4 for `index`, 8 for `expectedValue`, and 16 for `foundValue`.
Unsigned count and index fields use the raw bits of a Java `long`.

Methods use `double`, with overloads for `float`. `bandEdgesF32` and
`exactCentreFrequencyF32` have explicit names because their inputs are integers in both
precisions. `Band` and `BandF32` are records with `lower`, `centre` and `upper` in Hz.
C unsigned integer inputs use the raw bits of Java `int` values.
Weighting codes are A=0, C=1, Z=2. Decay range codes are EarlyDecay=0, T20=1, T30=2.

Slices are Java arrays. Lengths come from the arrays. `out`, `scratch`, `state` and
filter-design `sos` arrays are caller-owned. SOS arrays are flat rows of six coefficients;
state arrays are rows of two values. Their lengths must be multiples of six and two.
Filter design returns the number of sections written. Array-output methods return `out`.
`exceedanceLevel` sorts its `levels` array. Mutable arrays are copied back even on a native
error; scratch may have changed. Output tails beyond the written values are preserved.
Null arrays throw `NullPointerException` before the native call.

Each call uses a confined arena and releases all argument memory when it returns.
Calls on separate arrays are safe from multiple threads. Do not change an array while a
call uses it. The loaded library stays available for the Java class loader lifetime.

## Functions

The signatures below use double precision. Replace `double` with `float` for the
single precision overload, except for the two explicitly named methods above.
Scratch buffers for decay time need at least as many values as the impulse array.
No C functions are excluded. The current C header declares no callbacks.

### dbFromPowerRatio

`double dbFromPowerRatio(double ratio)`

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**Inputs:**
- `ratio`: power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Method:** It computes 10 times the base-10 logarithm of the ratio.

### dbFromAmplitudeRatio

`double dbFromAmplitudeRatio(double ratio)`

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**Inputs:**
- `ratio`: amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Method:** It computes 20 times the base-10 logarithm of the ratio.

### powerRatioFromDb

`double powerRatioFromDb(double level)`

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the power ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Method:** It computes 10 to the power of the level divided by 10.

### amplitudeRatioFromDb

`double amplitudeRatioFromDb(double level)`

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the amplitude ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Method:** It computes 10 to the power of the level divided by 20.

### dbSum

`double dbSum(double[] levels)`

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed.

**Result:** the total level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It adds the energies of the levels and turns the sum back into dB.

### dbMean

`double dbMean(double[] levels)`

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite.

**Result:** the mean level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It takes the mean of the energies of the levels and turns it back into dB.

### dbDifference

`double dbDifference(double total, double background)`

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**Inputs:**
- `total`: the level of source and background together, in dB. Finite.
- `background`: the level of the background alone, in dB. Finite. It must be lower than `total`.

**Result:** the level of the source alone, in dB.

**It fails when:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).

**Method:** It subtracts the energy of the background from the energy of the total.

### speedOfSoundAir

`double speedOfSoundAir(double temperature)`

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value.

**Result:** speed of sound in metres per second (m/s).

**It fails when:** the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the ideal-gas rule for dry air.

### airDensity

`double airDensity(double temperature, double pressure)`

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure.

**Result:** density in kilograms per cubic metre (kg/m^3).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the ideal-gas rule for dry air.

### characteristicImpedanceAir

`double characteristicImpedanceAir(double temperature, double pressure)`

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0.

**Result:** impedance in rayl (Pa s/m).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It multiplies the air density by the speed of sound.

### wavelength

`double wavelength(double speed, double frequency)`

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**Inputs:**
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**It fails when:** the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It divides the speed by the frequency.

### massLawNormal

`double massLawNormal(double surfaceMass, double frequency, double impedance)`

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**Inputs:**
- `surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Method:** It uses the mass law for a limp wall at normal incidence.

### massLawDiffuse

`double massLawDiffuse(double surfaceMass, double frequency, double impedance, double limitAngle)`

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**Inputs:**
- `surfaceMass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.
- `limitAngle`: the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### criticalFrequency

`double criticalFrequency(double speed, double thickness, double youngModulus, double density, double poissonRatio)`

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

### exactCentreFrequency

`double exactCentreFrequency(int fraction, int index)`

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**Inputs:**
- `fraction`: the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more.
- `index`: the band number. Any whole number. Band 0 is at or near 1000 Hz.

**Result:** the exact centre frequency in Hz.

**It fails when:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).

**Method:** It uses the base-10 octave ratio from 1000 Hz.

### bandEdges

`Band bandEdges(int fraction, int index)`

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `index`: the band number. Any whole number.

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**It fails when:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).

**Method:** It puts the edges half a band below and above the exact centre frequency.

### bandIndex

`int bandIndex(int fraction, double frequency)`

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `frequency`: the frequency in Hz. Finite and greater than 0.

**Result:** the band number, a whole number.

**It fails when:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).

**Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

### aWeighting

`double aWeighting(double frequency)`

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the standard A curve with four fixed pole frequencies.

### cWeighting

`double cWeighting(double frequency)`

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the standard C curve with two fixed pole frequencies.

### frequencyWeighting

`double frequencyWeighting(int weighting, double frequency)`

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

Humid-air molar mass in kg/mol.

Inputs: `double vapourFraction`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### heatCapacityRatioHumidAir

`double heatCapacityRatioHumidAir(double vapourFraction)`

Humid-air heat capacity ratio.

Inputs: `double vapourFraction`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### speedOfSoundHumidAir

`double speedOfSoundHumidAir(double temperature, double vapourFraction)`

Humid-air speed in m/s at temperature in K.

Inputs: `double temperature`, `double vapourFraction`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### humidAirDensity

`double humidAirDensity(double temperature, double pressure, double vapourFraction)`

Humid-air density in kg/m^3 at temperature in K and pressure in Pa.

Inputs: `double temperature`, `double pressure`, `double vapourFraction`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### bandFilter

`int bandFilter(int fraction, int index, int order, double sampleRate, double[] sos)`

Butterworth band-pass SOS; sos_len counts six-coefficient sections, out receives the written section count.

Inputs: `int fraction`, `int index`, `int order`, `double sampleRate`, `double[] sos`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### exponentialMeanSquares

`double[] exponentialMeanSquares(double[] pressures, double sampleRate, double timeConstant, double[] out)`

Exponential mean squares; writes pressures_len slots, preserves later slots; time constant in seconds.

Inputs: `double[] pressures`, `double sampleRate`, `double timeConstant`, `double[] out`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### maxTimeWeightedLevel

`double maxTimeWeightedLevel(double[] pressures, double sampleRate, double timeConstant, double reference)`

Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.

Inputs: `double[] pressures`, `double sampleRate`, `double timeConstant`, `double reference`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### peakLevel

`double peakLevel(double[] pressures, double reference)`

Peak pressure level in dB.

Inputs: `double[] pressures`, `double reference`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### dailyExposureLevel

`double dailyExposureLevel(double[] levels, double[] durations, double referenceDuration)`

Daily exposure in dB; durations share one time unit.

Inputs: `double[] levels`, `double[] durations`, `double referenceDuration`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### noiseDose

`double noiseDose(double[] levels, double[] durations, double criterionLevel, double criterionDuration, double exchangeRate, double threshold)`

Noise dose in percent; durations share one time unit.

Inputs: `double[] levels`, `double[] durations`, `double criterionLevel`, `double criterionDuration`, `double exchangeRate`, `double threshold`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### allowedDuration

`double allowedDuration(double level, double criterionLevel, double criterionDuration, double exchangeRate)`

Allowed duration.

Inputs: `double level`, `double criterionLevel`, `double criterionDuration`, `double exchangeRate`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### doseToTwa

`double doseToTwa(double dose, double criterionLevel, double exchangeRate)`

Dose to twa.

Inputs: `double dose`, `double criterionLevel`, `double exchangeRate`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### sabineAbsorptionArea

`double sabineAbsorptionArea(double volume, double reverberationTime, double speed, double attenuation)`

Sabine absorption area in square metres.

Inputs: `double volume`, `double reverberationTime`, `double speed`, `double attenuation`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### eyringMeanCoefficient

`double eyringMeanCoefficient(double volume, double surfaceArea, double reverberationTime, double speed, double attenuation)`

Eyring mean absorption coefficient, dimensionless.

Inputs: `double volume`, `double surfaceArea`, `double reverberationTime`, `double speed`, `double attenuation`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### roomConstant

`double roomConstant(double absorptionArea, double meanCoefficient)`

Room constant in square metres.

Inputs: `double absorptionArea`, `double meanCoefficient`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### criticalDistance

`double criticalDistance(double directivity, double roomConstant)`

Critical distance in metres.

Inputs: `double directivity`, `double roomConstant`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### directReverberantLevel

`double directReverberantLevel(double powerLevel, double directivity, double distance, double roomConstant)`

Direct and reverberant sound level in dB.

Inputs: `double powerLevel`, `double directivity`, `double distance`, `double roomConstant`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### schroederFrequency

`double schroederFrequency(double reverberationTime, double volume, double speed)`

Schroeder frequency in Hz.

Inputs: `double reverberationTime`, `double volume`, `double speed`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### rectangularModeFrequency

`double rectangularModeFrequency(double[] lengths, int[] orders, double speed)`

Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.

Inputs: `double[] lengths`, `int[] orders`, `double speed`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### modeCount

`double modeCount(double volume, double area, double edgeLength, double frequency, double speed)`

Cumulative room mode count, dimensionless.

Inputs: `double volume`, `double area`, `double edgeLength`, `double frequency`, `double speed`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### modalDensity

`double modalDensity(double volume, double area, double edgeLength, double frequency, double speed)`

Modal density; SI units.

Inputs: `double volume`, `double area`, `double edgeLength`, `double frequency`, `double speed`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### meanFreePath

`double meanFreePath(double volume, double area)`

Mean free path; SI units.

Inputs: `double volume`, `double area`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### fitzroyReverberationTime

`double fitzroyReverberationTime(double volume, double[] areas, double[] coefficients, double speed)`

Fitzroy time in seconds; areas and coefficients each require exactly three elements.

Inputs: `double volume`, `double[] areas`, `double[] coefficients`, `double speed`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### weightingFilter

`int weightingFilter(int weighting, double sampleRate, double[] sos)`

Weighting SOS; sos_len counts six-scalar rows; out receives the written row count.

Inputs: `int weighting`, `double sampleRate`, `double[] sos`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### sosResponseDb

`double sosResponseDb(double[] sos, double frequency, double sampleRate)`

SOS response in dB; sos_len counts six-scalar rows.

Inputs: `double[] sos`, `double frequency`, `double sampleRate`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### sosFilter

`double[] sosFilter(double[] sos, double[] state, double[] input, double[] out)`

SOS filter; sos_len and state_len count rows of six and two scalars; writes input_len output slots and updates state.

Inputs: `double[] sos`, `double[] state`, `double[] input`, `double[] out`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### weightedBandLevels

`double[] weightedBandLevels(int weighting, int fraction, int firstIndex, double[] bandLevels, double[] out)`

Weighted band levels in dB; writes band_levels_len slots.

Inputs: `int weighting`, `int fraction`, `int firstIndex`, `double[] bandLevels`, `double[] out`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

### weightedTotalLevel

`double weightedTotalLevel(int weighting, int fraction, int firstIndex, double[] bandLevels)`

Weighted total level in dB.

Inputs: `int weighting`, `int fraction`, `int firstIndex`, `double[] bandLevels`. Units are SI: lengths in m, areas in m², volumes in m³, frequencies and sample rates in Hz, times in s, levels in dB, pressures and references in Pa, temperature in K, molar mass in kg/mol. Fractions, coefficients, orders and filter coefficients are dimensionless.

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
