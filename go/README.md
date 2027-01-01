# acoustics, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/acoustics.svg)](https://pkg.go.dev/ricemath.com/acoustics)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

This page is for the Go package `ricemath.com/acoustics`. It has 63 functions. Each function works with `float32` and `float64`.

## Install

Install the module from the module proxy: `go get ricemath.com/acoustics@v0.1.2`. To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-acoustics
cd ricemath-acoustics/go
go test ./...
```

To use the module in your own program, add a workspace file next to your `go.mod`. Use the path of your checkout:

```sh
go work init .
go work use /path/to/ricemath-acoustics/go
```

Then add `require ricemath.com/acoustics v0.0.0` to your `go.mod`.

- **Go version:** 1.24 or later.
- **Platforms:** any platform that Go supports. The package is pure Go. It needs no cgo, no C compiler and no other module. The tests also build it for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- **Import line:** `import acoustics "ricemath.com/acoustics"`

## Quick start

This program gets a result:

```go
package main

import (
	"fmt"

	acoustics "ricemath.com/acoustics"
)

func main() {
	speed, err := acoustics.SpeedOfSoundAir(293.15) // temperature in kelvin
	if err != nil {
		panic(err)
	}
	fmt.Printf("Sound speed: %.6g m/s\n", speed)
}
```

```text
Sound speed: 343.236 m/s
```

This program shows an error. A temperature below zero kelvin is not possible:

```go
package main

import (
	"errors"
	"fmt"

	acoustics "ricemath.com/acoustics"
)

func main() {
	_, err := acoustics.SpeedOfSoundAir(-5.0) // a temperature below zero kelvin
	var invalid *acoustics.InvalidInputError
	switch {
	case errors.As(err, &invalid):
		fmt.Println("invalid input:", invalid.Name, "-", invalid.Reason)
	case errors.Is(err, acoustics.ErrNoValue):
		fmt.Println("no value")
	}
}
```

```text
invalid input: temperature - must be finite and greater than 0
```

The examples in the function sections below are fragments. Each one runs inside `func main()` with the imports `fmt` and `acoustics "ricemath.com/acoustics"`.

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
- **Definition:** the part of the sound energy that comes early, as a fraction from 0 to 1.
- **Centre time:** the average arrival time of the sound energy.
- **Transmission loss:** how many dB a wall removes from the sound that goes through it.
- **Mass law:** the rule that a heavier wall stops more sound.
- **Critical frequency:** the frequency where a thin plate lets more sound through than the mass law says.
- **Impedance:** how much the air resists the movement of sound. Its unit is the rayl.

## Functions

`Float` is the set of supported number types. `Band[T]` holds the lower, centre and upper frequency of a band in Hz. `Weighting` selects a frequency weighting: `WeightingA`, `WeightingC` or `WeightingZ`. `DecayRange` selects a decay fit: `DecayRangeEarlyDecay`, `DecayRangeT20` or `DecayRangeT30`. `Version` is the version of the library.

| Group | Function | What it does |
|---|---|---|
| Air | [`SpeedOfSoundAir`](#speedofsoundair) | Tells you how fast sound moves through dry air at a given temperature. |
| Air | [`AirDensity`](#airdensity) | Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. |
| Air | [`CharacteristicImpedanceAir`](#characteristicimpedanceair) | Tells you how much the air resists a sound wave. |
| Air | [`Wavelength`](#wavelength) | Tells you how long one sound wave is, when you know the speed of sound and the frequency. |
| Frequency bands | [`ExactCentreFrequency`](#exactcentrefrequency) | Tells you the exact middle frequency of one band, for example one third-octave band. |
| Frequency bands | [`BandEdges`](#bandedges) | Tells you the lowest frequency, the middle frequency and the highest frequency of one band. |
| Frequency bands | [`BandIndex`](#bandindex) | Tells you which band a frequency is in. |
| Decibel arithmetic | [`DbFromPowerRatio`](#dbfrompowerratio) | Turns a power ratio into decibels. |
| Decibel arithmetic | [`DbFromAmplitudeRatio`](#dbfromamplituderatio) | Turns a pressure ratio or a voltage ratio into decibels. |
| Decibel arithmetic | [`PowerRatioFromDb`](#powerratiofromdb) | Turns decibels back into a power ratio. |
| Decibel arithmetic | [`AmplitudeRatioFromDb`](#amplituderatiofromdb) | Turns decibels back into a pressure ratio or a voltage ratio. |
| Decibel arithmetic | [`DbSum`](#dbsum) | Tells you the total level of several sounds that play at the same time. |
| Decibel arithmetic | [`DbMean`](#dbmean) | Tells you the average level of several sounds of equal length. |
| Decibel arithmetic | [`DbDifference`](#dbdifference) | Tells you the level of a sound source when you know the total level and the level of the background noise. |
| Reverberation from a measured decay | [`SchroederDecay`](#schroederdecay) | Turns the response of a room into a decay curve. |
| Reverberation from a measured decay | [`DecayTime`](#decaytime) | Tells you the reverberation time of a room from its measured impulse response. |
| Reverberation from a measured decay | [`DecayTimeBetween`](#decaytimebetween) | Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. |
| Sound levels over time | [`EquivalentLevel`](#equivalentlevel) | Tells you the steady level that has the same energy as a sound that changes. |
| Sound levels over time | [`ExposureLevel`](#exposurelevel) | Tells you the total sound energy of an event. |
| Sound levels over time | [`ExposureLevelFromLeq`](#exposurelevelfromleq) | Turns a known average level and a duration into the exposure level. |
| Sound levels over time | [`ExceedanceLevel`](#exceedancelevel) | Tells you the level that a sound is louder than for a chosen percent of the time. |
| Wall sound insulation | [`MassLawNormal`](#masslawnormal) | Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. |
| Wall sound insulation | [`MassLawDiffuse`](#masslawdiffuse) | Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. |
| Wall sound insulation | [`CriticalFrequency`](#criticalfrequency) | Tells you the frequency where a plate, such as glass or a board, lets much more sound through. |
| Room absorption and reverberation time | [`AbsorptionArea`](#absorptionarea) | Tells you how much sound all the surfaces of a room take in, as one number. |
| Room absorption and reverberation time | [`MeanAbsorptionCoefficient`](#meanabsorptioncoefficient) | Tells you the average absorption of a room, when large surfaces count more than small ones. |
| Room absorption and reverberation time | [`SabineReverberationTime`](#sabinereverberationtime) | Tells you how long sound rings in a room, when you know the room volume and its absorption area. |
| Room absorption and reverberation time | [`EyringReverberationTime`](#eyringreverberationtime) | Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. |
| Room absorption and reverberation time | [`MillingtonReverberationTime`](#millingtonreverberationtime) | Tells you how long sound rings in a room, with the absorption of each surface counted on its own. |
| Clarity and definition | [`Clarity`](#clarity) | Tells you how clear a room sounds. |
| Clarity and definition | [`Definition`](#definition) | Tells you what part of the sound energy comes early. |
| Clarity and definition | [`CentreTime`](#centretime) | Tells you the average time at which the sound energy arrives. |
| Frequency weighting | [`AWeighting`](#aweighting) | Tells you the correction that makes a level match how a person hears at one frequency. |
| Frequency weighting | [`CWeighting`](#cweighting) | Tells you the correction for the C weighting at one frequency. |
| Frequency weighting | [`FrequencyWeighting`](#frequencyweighting) | Gives you the A, C or Z correction, and you choose which one when you call it. |

### `SpeedOfSoundAir`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

- **Call:** `func SpeedOfSoundAir[T Float](t T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | air temperature in kelvin (K) | Finite and greater than 0. Add 273.15 to a Celsius value. |

- **Result:** `T` and an `error`. The value is speed of sound in metres per second (m/s).

- **Errors:**

  It fails when the temperature is not a finite number or is 0 or less (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.SpeedOfSoundAir(293.15)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  343.236 <nil>
  ```

- **Method:** It uses the ideal-gas rule for dry air.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `AirDensity`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

- **Call:** `func AirDensity[T Float](t, p T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | air temperature in kelvin (K) | Finite and greater than 0. |
  | `p` | `T` | Pa | absolute air pressure in pascal (Pa) | Finite and greater than 0. Do not use gauge pressure. |

- **Result:** `T` and an `error`. The value is density in kilograms per cubic metre (kg/m^3).

- **Errors:**

  It fails when the temperature or the pressure is not finite or is 0 or less (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.AirDensity(293.15, 101325.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  1.20409 <nil>
  ```

- **Method:** It uses the ideal-gas rule for dry air.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `CharacteristicImpedanceAir`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

- **Call:** `func CharacteristicImpedanceAir[T Float](t, p T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `T` | K | air temperature in kelvin (K) | Finite and greater than 0. |
  | `p` | `T` | Pa | absolute air pressure in pascal (Pa) | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is impedance in rayl (Pa s/m).

- **Errors:**

  It fails when the temperature or the pressure is not finite or is 0 or less (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.CharacteristicImpedanceAir(293.15, 101325.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  413.287 <nil>
  ```

- **Method:** It multiplies the air density by the speed of sound.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `Wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

- **Call:** `func Wavelength[T Float](c, f T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `T` | m/s | speed of sound in m/s | Finite and greater than 0. |
  | `f` | `T` | Hz | frequency in Hz | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is wavelength in metres (m) when the inputs are in m/s and Hz.

- **Errors:**

  It fails when the speed or the frequency is not finite or is 0 or less (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.Wavelength(343.0, 1000.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.343 <nil>
  ```

- **Method:** It divides the speed by the frequency.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `ExactCentreFrequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

- **Call:** `func ExactCentreFrequency[T Float](fraction uint32, index int32) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | `uint32` | none | the band size as a part of an octave | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
  | `index` | `int32` | none | the band number | Any whole number. Band 0 is at or near 1000 Hz. |

- **Result:** `T` and an `error`. The value is the exact centre frequency in Hz.

- **Errors:**

  It fails when `fraction` is 0 (`ErrInvalidInput`). It also fails when the frequency is not finite or is too small for the float type (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.ExactCentreFrequency[float64](3, 1)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  1258.93 <nil>
  ```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `BandEdges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

- **Call:** `func BandEdges[T Float](fraction uint32, index int32) (Band[T], error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | `uint32` | none | the band size as a part of an octave | A whole number of 1 or more. |
  | `index` | `int32` | none | the band number | Any whole number. |

- **Result:** `Band[T]` and an `error`. The value is a band with three values in Hz: `Lower`, `Centre` and `Upper`.

- **Errors:**

  It fails when `fraction` is 0 (`ErrInvalidInput`). It also fails when one value is not finite or is too small for the float type (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  band, err := acoustics.BandEdges[float64](3, 0)
  fmt.Printf("%.6g %.6g %.6g %v\n", band.Lower, band.Centre, band.Upper, err)
  ```

  ```text
  891.251 1000 1122.02 <nil>
  ```

- **Method:** It puts the edges half a band below and above the exact centre frequency.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `BandIndex`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

- **Call:** `func BandIndex[T Float](fraction uint32, frequency T) (int32, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fraction` | `uint32` | none | the band size as a part of an octave | A whole number of 1 or more. |
  | `frequency` | `T` | Hz | the frequency in Hz | Finite and greater than 0. |

- **Result:** `int32` and an `error`. The value is the band number, a whole number.

- **Errors:**

  It fails when `fraction` is 0, or the frequency is not finite or is 0 or less (`ErrInvalidInput`). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.BandIndex[float64](3, 1000.0)
  fmt.Printf("%d %v\n", result, err)
  ```

  ```text
  0 <nil>
  ```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `DbFromPowerRatio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

- **Call:** `func DbFromPowerRatio[T Float](ratio T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | `T` | none | power divided by the reference power | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** `T` and an `error`. The value is the level in dB.

- **Errors:**

  It fails when the ratio is negative or not finite (`ErrInvalidInput`). It also fails when the ratio is 0 (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.DbFromPowerRatio(2.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  3.0103 <nil>
  ```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `DbFromAmplitudeRatio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

- **Call:** `func DbFromAmplitudeRatio[T Float](ratio T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | `T` | none | amplitude divided by the reference amplitude | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** `T` and an `error`. The value is the level in dB.

- **Errors:**

  It fails when the ratio is negative or not finite (`ErrInvalidInput`). It also fails when the ratio is 0 (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.DbFromAmplitudeRatio(2.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  6.0206 <nil>
  ```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `PowerRatioFromDb`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

- **Call:** `func PowerRatioFromDb[T Float](level T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | `T` | dB | a level in dB | Finite. A negative level is allowed. |

- **Result:** `T` and an `error`. The value is the power ratio, no unit.

- **Errors:**

  It fails when the level is not finite (`ErrInvalidInput`). It also fails when the ratio is too large for the float type (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.PowerRatioFromDb(3.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  1.99526 <nil>
  ```

- **Method:** It computes 10 to the power of the level divided by 10.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `AmplitudeRatioFromDb`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

- **Call:** `func AmplitudeRatioFromDb[T Float](level T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | `T` | dB | a level in dB | Finite. A negative level is allowed. |

- **Result:** `T` and an `error`. The value is the amplitude ratio, no unit.

- **Errors:**

  It fails when the level is not finite (`ErrInvalidInput`). It also fails when the ratio is too large for the float type (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.AmplitudeRatioFromDb(6.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  1.99526 <nil>
  ```

- **Method:** It computes 10 to the power of the level divided by 20.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `DbSum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

- **Call:** `func DbSum[T Float](levels []T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | `[]T` | dB | a list of levels in dB with the same reference | At least one value. Each value is finite. A negative level is allowed. |

- **Result:** `T` and an `error`. The value is the total level in dB.

- **Errors:**

  It fails when the list is empty or has a value that is not finite (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.DbSum([]float64{60, 60})
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  63.0103 <nil>
  ```

- **Method:** It adds the energies of the levels and turns the sum back into dB.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `DbMean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

- **Call:** `func DbMean[T Float](levels []T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | `[]T` | dB | a list of levels in dB with the same reference | At least one value. Each value is finite. |

- **Result:** `T` and an `error`. The value is the mean level in dB.

- **Errors:**

  It fails when the list is empty or has a value that is not finite (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.DbMean([]float64{60, 70})
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  67.4036 <nil>
  ```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `DbDifference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

- **Call:** `func DbDifference[T Float](total, background T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total` | `T` | dB | the level of source and background together, in dB | Finite. |
  | `background` | `T` | dB | the level of the background alone, in dB | Finite. It must be lower than `total`. |

- **Result:** `T` and an `error`. The value is the level of the source alone, in dB.

- **Errors:**

  It fails when an input is not finite (`ErrInvalidInput`). It also fails when `total` is not greater than `background` (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.DbDifference(63.0, 60.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  59.9794 <nil>
  ```

- **Method:** It subtracts the energy of the background from the energy of the total.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `SchroederDecay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

- **Call:** `func SchroederDecay[T Float](impulse, out []T) error`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `impulse` | `[]T` | none | the impulse response, a list of samples | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
  | `out` | `[]T` | none | an empty list for the result | It must be as long as `impulse` or longer. |

- **Result:** an `error` only. The value is nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

- **Errors:**

  It fails when `impulse` is empty or has a value that is not finite, or `out` is too short (`ErrInvalidInput`). It also fails when all samples are 0 (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  impulse := []float64{1, 0.5, 0.25, 0.125}
  out := make([]float64, len(impulse))
  err := acoustics.SchroederDecay(impulse, out)
  fmt.Printf("%.4g %v\n", out, err)
  ```

  ```text
  [0 -6.072 -12.3 -19.29] <nil>
  ```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `DecayTime`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

- **Call:** `func DecayTime[T Float](impulse []T, sampleRate T, decayRange DecayRange, scratch []T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `impulse` | `[]T` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
  | `sampleRate` | `T` | Hz | samples each second, in Hz | Finite and greater than 0. |
  | `decayRange` | `DecayRange` | none | `DecayRangeEarlyDecay` (0 to -10 dB), `DecayRangeT20` (-5 to -25 dB) or `DecayRangeT30` (-5 to -35 dB) | — |
  | `scratch` | `[]T` | none | a working list | It must be as long as `impulse` or longer. |

- **Result:** `T` and an `error`. The value is the reverberation time in seconds.

- **Errors:**

  It fails when `impulse` is empty or not finite, `sampleRate` is not finite or is 0 or less, or `scratch` is too short (`ErrInvalidInput`). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  impulse := make([]float64, 96000)
  v := 1.0
  for i := range impulse {
  	impulse[i] = v
  	v *= 0.99985
  }
  scratch := make([]float64, len(impulse))
  result, err := acoustics.DecayTime(impulse, 48000.0, acoustics.DecayRangeT20, scratch)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.959338 <nil>
  ```

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `DecayTimeBetween`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

- **Call:** `func DecayTimeBetween[T Float](impulse []T, sampleRate, startDB, endDB T, scratch []T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `impulse` | `[]T` | none | the impulse response, a list of samples | At least one value. Each value is finite. |
  | `sampleRate` | `T` | Hz | samples each second, in Hz | Finite and greater than 0. |
  | `startDB` | `T` | dB | the level where the fit starts, in dB | Finite and 0 or less. |
  | `endDB` | `T` | dB | the level where the fit ends, in dB | Finite and lower than `startDB`. |
  | `scratch` | `[]T` | none | a working list | It must be as long as `impulse` or longer. |

- **Result:** `T` and an `error`. The value is the reverberation time in seconds.

- **Errors:**

  It fails when `impulse` is empty or not finite, `sampleRate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `startDB` is above 0, or `endDB` is not below `startDB` (`ErrInvalidInput`). It also fails when all samples are 0, the curve does not reach `endDB`, fewer than two samples are in the range, or the slope does not fall (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  impulse := make([]float64, 96000)
  v := 1.0
  for i := range impulse {
  	impulse[i] = v
  	v *= 0.99985
  }
  scratch := make([]float64, len(impulse))
  result, err := acoustics.DecayTimeBetween(impulse, 48000.0, -5.0, -25.0, scratch)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.959338 <nil>
  ```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `EquivalentLevel`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

- **Call:** `func EquivalentLevel[T Float](pressures []T, reference T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pressures` | `[]T` | same as reference | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa) | At least one value. Each value is finite. A negative sample is allowed. |
  | `reference` | `T` | same for all | the reference pressure, in the same unit | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is the level (Leq) in dB.

- **Errors:**

  It fails when `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (`ErrInvalidInput`). It also fails when all samples are 0 (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  pressures := []float64{0.1, -0.2, 0.3, -0.1}
  result, err := acoustics.EquivalentLevel(pressures, 2e-5)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  79.7197 <nil>
  ```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `ExposureLevel`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

- **Call:** `func ExposureLevel[T Float](pressures []T, sampleRate, reference T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pressures` | `[]T` | same as reference | sound pressure samples, in the same unit as `reference` (for example Pa) | At least one value. Each value is finite. |
  | `sampleRate` | `T` | Hz | samples each second, in Hz | Finite and greater than 0. |
  | `reference` | `T` | same for all | the reference pressure, in the same unit | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is the sound exposure level (SEL) in dB.

- **Errors:**

  It fails when `pressures` is empty or not finite, or `sampleRate` or `reference` is not finite or is 0 or less (`ErrInvalidInput`). It also fails when all samples are 0 (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  pressures := []float64{0.1, -0.2, 0.3, -0.1}
  result, err := acoustics.ExposureLevel(pressures, 48000.0, 2e-5)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  38.9279 <nil>
  ```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `ExposureLevelFromLeq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

- **Call:** `func ExposureLevelFromLeq[T Float](leq, duration T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leq` | `T` | dB | the average level in dB | Finite. |
  | `duration` | `T` | s | the time of the event in seconds | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is the sound exposure level in dB.

- **Errors:**

  It fails when `leq` is not finite, or `duration` is not finite or is 0 or less (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.ExposureLevelFromLeq(60.0, 10.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  70 <nil>
  ```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `ExceedanceLevel`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

- **Call:** `func ExceedanceLevel[T Float](levels []T, percent T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `levels` | `[]T` | dB | a list of measured levels in dB | At least one value. Each value is finite. The function sorts this list in place, largest first. |
  | `percent` | `T` | percent | the percent of time, from 0 to 100 | Finite. Give 10 for 10 percent, not 0.1. |

- **Result:** `T` and an `error`. The value is the level in dB.

- **Errors:**

  It fails when `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (`ErrInvalidInput`). The list is not changed in that case. Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.ExceedanceLevel([]float64{50, 60, 55, 70, 65}, 10.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  70 <nil>
  ```

- **Method:** It sorts the levels and picks the one at the nearest rank.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `MassLawNormal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

- **Call:** `func MassLawNormal[T Float](surfaceMass, frequency, impedance T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surfaceMass` | `T` | kg/m^2 | mass of the wall for each square metre, in kg/m^2 | Finite and greater than 0. |
  | `frequency` | `T` | Hz | frequency in Hz | Finite and greater than 0. |
  | `impedance` | `T` | rayl | impedance of the air in rayl | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is transmission loss in dB.

- **Errors:**

  It fails when an input is not finite or is 0 or less (`ErrInvalidInput`). It also fails when an inner value or the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.MassLawNormal(10.0, 1000.0, 413.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  37.6247 <nil>
  ```

- **Method:** It uses the mass law for a limp wall at normal incidence.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `MassLawDiffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

- **Call:** `func MassLawDiffuse[T Float](surfaceMass, frequency, impedance, limitAngle T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surfaceMass` | `T` | kg/m^2 | mass of the wall for each square metre, in kg/m^2 | Finite and greater than 0. |
  | `frequency` | `T` | Hz | frequency in Hz | Finite and greater than 0. |
  | `impedance` | `T` | rayl | impedance of the air in rayl | Finite and greater than 0. |
  | `limitAngle` | `T` | rad | the largest angle of the sound to the wall, in radians (not degrees) | Finite, greater than 0 and at most pi/2. |

- **Result:** `T` and an `error`. The value is transmission loss in dB.

- **Errors:**

  It fails when an input is not finite or is 0 or less, or the angle is above pi/2 (`ErrInvalidInput`). It also fails when an inner value or the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.MassLawDiffuse(10.0, 1000.0, 413.0, 1.3)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  33.0937 <nil>
  ```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `CriticalFrequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

- **Call:** `func CriticalFrequency[T Float](speed, thickness, youngModulus, density, poissonRatio T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `speed` | `T` | m/s | speed of sound in the air, in m/s | Finite and greater than 0. |
  | `thickness` | `T` | m | plate thickness in metres (not millimetres) | Finite and greater than 0. |
  | `youngModulus` | `T` | Pa | stiffness of the material in pascal (Pa) | Finite and greater than 0. |
  | `density` | `T` | kg/m^3 | density of the material in kg/m^3 | Finite and greater than 0. |
  | `poissonRatio` | `T` | none | how much the material gets thinner when you stretch it | No unit. Finite, from 0 up to but not including 1. |

- **Result:** `T` and an `error`. The value is the critical frequency in Hz.

- **Errors:**

  It fails when an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.CriticalFrequency(343.0, 0.01, 7e10, 2700.0, 0.33)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  1202.53 <nil>
  ```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `AbsorptionArea`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

- **Call:** `func AbsorptionArea[T Float](areas, coefficients []T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `areas` | `[]T` | m^2 | the area of each surface, for example in m^2 | At least one value. Each value is finite and 0 or more. |
  | `coefficients` | `[]T` | none | the absorption coefficient of each surface | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

- **Result:** `T` and an `error`. The value is the absorption area in the same unit as the areas (for example m^2).

- **Errors:**

  It fails when a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (`ErrInvalidInput`). It also fails when the sum is not finite (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.AbsorptionArea([]float64{50, 30}, []float64{0.1, 0.3})
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  14 <nil>
  ```

- **Method:** It multiplies each area by its coefficient and adds the results.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `MeanAbsorptionCoefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

- **Call:** `func MeanAbsorptionCoefficient[T Float](areas, coefficients []T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `areas` | `[]T` | same for all | the area of each surface, in one unit | At least one value. Each value is finite and 0 or more. |
  | `coefficients` | `[]T` | none | the absorption coefficient of each surface | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** `T` and an `error`. The value is the mean coefficient, from 0 to 1, no unit.

- **Errors:**

  It fails when a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (`ErrInvalidInput`). It also fails when the total area is 0 or the result is not finite (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.MeanAbsorptionCoefficient([]float64{50, 30}, []float64{0.1, 0.3})
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.175 <nil>
  ```

- **Method:** It divides the absorption area by the total area.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `SabineReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

- **Call:** `func SabineReverberationTime[T Float](volume, absorptionArea, speed, attenuation T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | `T` | m^3 | room volume in m^3 | Finite and greater than 0. |
  | `absorptionArea` | `T` | m^2 | absorption area in m^2 | Finite and 0 or more. |
  | `speed` | `T` | m/s | speed of sound in m/s | Finite and greater than 0. |
  | `attenuation` | `T` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `T` and an `error`. The value is reverberation time in seconds.

- **Errors:**

  It fails when an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (`ErrInvalidInput`). It also fails when there is no absorption at all or the result is not finite (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.SabineReverberationTime(200.0, 20.0, 343.0, 0.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  1.61114 <nil>
  ```

- **Method:** It uses the Sabine formula.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `EyringReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

- **Call:** `func EyringReverberationTime[T Float](volume, surfaceArea, meanCoefficient, speed, attenuation T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | `T` | m^3 | room volume in m^3 | Finite and greater than 0. |
  | `surfaceArea` | `T` | m^2 | total area of all room surfaces in m^2 | Finite and greater than 0. |
  | `meanCoefficient` | `T` | none | mean absorption coefficient | Finite and from 0 to 1. |
  | `speed` | `T` | m/s | speed of sound in m/s | Finite and greater than 0. |
  | `attenuation` | `T` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `T` and an `error`. The value is reverberation time in seconds. A coefficient of 1 gives 0.

- **Errors:**

  It fails when an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (`ErrInvalidInput`). It also fails when there is no absorption at all or the result is not finite (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.EyringReverberationTime(200.0, 160.0, 0.2, 343.0, 0.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.902523 <nil>
  ```

- **Method:** It uses the Eyring formula.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `MillingtonReverberationTime`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

- **Call:** `func MillingtonReverberationTime[T Float](volume T, areas, coefficients []T, speed, attenuation T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `volume` | `T` | m^3 | room volume in m^3 | Finite and greater than 0. |
  | `areas` | `[]T` | m^2 | the area of each surface in m^2 | At least one value. Each value is finite and 0 or more. |
  | `coefficients` | `[]T` | none | the absorption coefficient of each surface | Same length as `areas`. Each value is finite and from 0 to 1. |
  | `speed` | `T` | m/s | speed of sound in m/s | Finite and greater than 0. |
  | `attenuation` | `T` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `T` and an `error`. The value is reverberation time in seconds.

- **Errors:**

  It fails when an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (`ErrInvalidInput`). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.MillingtonReverberationTime(200.0, []float64{50, 30}, []float64{0.1, 0.3}, 343.0, 0.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  2.01792 <nil>
  ```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `Clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

- **Call:** `func Clarity[T Float](impulse []T, sampleRate, earlyTime T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `impulse` | `[]T` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
  | `sampleRate` | `T` | Hz | samples each second, in Hz | Finite and greater than 0. |
  | `earlyTime` | `T` | s | the end of the early part, in seconds (not milliseconds) | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is the clarity in dB.

- **Errors:**

  It fails when `impulse` is empty or not finite, or `sampleRate` or `earlyTime` is not finite or is 0 or less (`ErrInvalidInput`). It also fails when all samples are 0, or the early or late part has no energy (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  impulse := make([]float64, 96000)
  v := 1.0
  for i := range impulse {
  	impulse[i] = v
  	v *= 0.99985
  }
  result, err := acoustics.Clarity(impulse, 48000.0, 0.08)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  3.35416 <nil>
  ```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `Definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

- **Call:** `func Definition[T Float](impulse []T, sampleRate, earlyTime T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `impulse` | `[]T` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
  | `sampleRate` | `T` | Hz | samples each second, in Hz | Finite and greater than 0. |
  | `earlyTime` | `T` | s | the end of the early part, in seconds | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is a fraction from 0 to 1. It is not a percent.

- **Errors:**

  It fails when `impulse` is empty or not finite, or `sampleRate` or `earlyTime` is not finite or is 0 or less (`ErrInvalidInput`). It also fails when all samples are 0 (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  impulse := make([]float64, 96000)
  v := 1.0
  for i := range impulse {
  	impulse[i] = v
  	v *= 0.99985
  }
  result, err := acoustics.Definition(impulse, 48000.0, 0.05)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.513274 <nil>
  ```

- **Method:** It divides the early energy by the total energy.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `CentreTime`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

- **Call:** `func CentreTime[T Float](impulse []T, sampleRate T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `impulse` | `[]T` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
  | `sampleRate` | `T` | Hz | samples each second, in Hz | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is the centre time in seconds.

- **Errors:**

  It fails when `impulse` is empty or not finite, or `sampleRate` is not finite or is 0 or less (`ErrInvalidInput`). It also fails when all samples are 0 (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  impulse := make([]float64, 96000)
  v := 1.0
  for i := range impulse {
  	impulse[i] = v
  	v *= 0.99985
  }
  result, err := acoustics.CentreTime(impulse, 48000.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.0694288 <nil>
  ```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `AWeighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

- **Call:** `func AWeighting[T Float](frequency T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frequency` | `T` | Hz | frequency in Hz (not radians for each second) | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

- **Errors:**

  It fails when the frequency is not finite or is 0 or less (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.AWeighting(1000.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  0.000344464 <nil>
  ```

- **Method:** It uses the standard A curve with four fixed pole frequencies.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `CWeighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

- **Call:** `func CWeighting[T Float](frequency T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `frequency` | `T` | Hz | frequency in Hz (not radians for each second) | Finite and greater than 0. |

- **Result:** `T` and an `error`. The value is the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

- **Errors:**

  It fails when the frequency is not finite or is 0 or less (`ErrInvalidInput`). It also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.CWeighting(1000.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  9.81433e-05 <nil>
  ```

- **Method:** It uses the standard C curve with two fixed pole frequencies.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

### `FrequencyWeighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

- **Call:** `func FrequencyWeighting[T Float](weighting Weighting, frequency T) (T, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `weighting` | `Weighting` | none | `A`, `C` or `Z` | — |
  | `frequency` | `T` | Hz | frequency in Hz | Finite and greater than 0. This is also true for Z. |

- **Result:** `T` and an `error`. The value is the correction in dB. For Z it is exactly 0.

- **Errors:**

  It fails when the frequency is not finite or is 0 or less, also for Z (`ErrInvalidInput`). For A and C it also fails when the result is not a finite number (`ErrNoValue`). Correct the input that the limits above name.

- **Example:**

  ```go
  result, err := acoustics.FrequencyWeighting(acoustics.WeightingA, 100.0)
  fmt.Printf("%.6g %v\n", result, err)
  ```

  ```text
  -19.1424 <nil>
  ```

- **Method:** It calls the A function, the C function or returns 0 for Z.

- **Single precision:** use `float32` values, or give `[float32]` in the call. The inputs and the result are then `float32`.

## More functions

These functions are also in the Go package. Each one works as the sections above: it checks its inputs and returns an `error` last. These functions have no full section on this page yet. Their calls are:

- `func MolarMassHumidAir[T Float](v T) (T, error)`
- `func HeatCapacityRatioHumidAir[T Float](v T) (T, error)`
- `func SpeedOfSoundHumidAir[T Float](t, v T) (T, error)`
- `func HumidAirDensity[T Float](t, p, v T) (T, error)`
- `func BandFilter[T Float](fraction uint32, index int32, order uint32, sampleRate T, sos [][6]T) (int, error)`
- `func ExponentialMeanSquares[T Float](pressures []T, sampleRate, timeConstant T, out []T) error`
- `func MaxTimeWeightedLevel[T Float](pressures []T, sampleRate, timeConstant, reference T) (T, error)`
- `func PeakLevel[T Float](pressures []T, reference T) (T, error)`
- `func DailyExposureLevel[T Float](levels, durations []T, referenceDuration T) (T, error)`
- `func NoiseDose[T Float](levels, durations []T, criterionLevel, criterionDuration, exchangeRate, threshold T) (T, error)`
- `func AllowedDuration[T Float](level, criterionLevel, criterionDuration, exchangeRate T) (T, error)`
- `func DoseToTwa[T Float](dose, criterionLevel, exchangeRate T) (T, error)`
- `func SabineAbsorptionArea[T Float](volume, reverberationTime, speed, attenuation T) (T, error)`
- `func EyringMeanCoefficient[T Float](volume, surfaceArea, reverberationTime, speed, attenuation T) (T, error)`
- `func RoomConstant[T Float](absorptionArea, meanCoefficient T) (T, error)`
- `func CriticalDistance[T Float](directivity, roomConstant T) (T, error)`
- `func DirectReverberantLevel[T Float](powerLevel, directivity, distance, roomConstant T) (T, error)`
- `func SchroederFrequency[T Float](reverberationTime, volume, speed T) (T, error)`
- `func RectangularModeFrequency[T Float](lengths [3]T, orders [3]uint32, speed T) (T, error)`
- `func ModeCount[T Float](volume, area, edgeLength, frequency, speed T) (T, error)`
- `func ModalDensity[T Float](volume, area, edgeLength, frequency, speed T) (T, error)`
- `func MeanFreePath[T Float](volume, area T) (T, error)`
- `func FitzroyReverberationTime[T Float](volume T, areas, coefficients [3]T, speed T) (T, error)`
- `func WeightingFilter[T Float](weighting Weighting, sampleRate T, sos [][6]T) (int, error)`
- `func SosResponseDb[T Float](sos [][6]T, frequency, sampleRate T) (T, error)`
- `func SosFilter[T Float](sos [][6]T, state [][2]T, input, output []T) error`
- `func WeightedBandLevels[T Float](weighting Weighting, fraction uint32, firstIndex int32, bandLevels, output []T) error`
- `func WeightedTotalLevel[T Float](weighting Weighting, fraction uint32, firstIndex int32, bandLevels []T) (T, error)`
- `func RecordingTotalLevel[T Float](weighting Weighting, samples []T, setup Setup[T], sos [][6]T, state [][2]T) (T, error)`, `RecordingBandLevels`, `RecordingLevelSeries`, `ProgrammeLoudness`, `IntegratedLoudness` and the other recording and loudness functions listed in docs/go.md

## Errors

Check the error before you use a result. A function that can fail returns an `error` as its last value.

- `ErrInvalidInput`: an input is not finite or is out of its range. Test it with `errors.Is(err, acoustics.ErrInvalidInput)`. Use `errors.As` to get a `*acoustics.InvalidInputError` with the fields `Name` (the input) and `Reason`.
- `ErrNoValue`: the inputs are valid, but the result is not a finite number. Test it with `errors.Is(err, acoustics.ErrNoValue)`. Use `errors.As` to get a `*acoustics.NoValueError` with the field `Reason`.

The messages are `invalid input {name}: {reason}` and `no value: {reason}`.

## Number types

- `Float` allows `float32`, `float64` and defined types with those underlying types.
- All number inputs and the result of one call have the same type `T`. Go finds `T` from the arguments. A bare number such as `293.15` is a `float64`. Give `[float32]` in the call, or typed values, for single precision.
- Band numbers and orders use whole-number types: `fraction` and `order` are `uint32`, `index` and `firstIndex` are `int32`, and `BandIndex` returns an `int32`.
- A list input is a slice, for example `[]float64`. A fixed list of three values is an array, for example `[3]float64`.
- Go does float32 work in float64 and then rounds. The result is within the tested bound but need not match other languages in the last bits.

## Accuracy

The tests compare each function with reference results from a high-precision calculation (60 digits) and, for some functions, with independent numpy values. They also check that errors are reported in the same cases as in the Rust library.

A result passes when `|result - reference| <= k * eps * scale`. Here `eps` is 2^-23 for float32 and 2^-52 for float64. The value of `k` and the scale come with each tested row, so the largest allowed error is a few `eps` times the size of the value. Every tested row stays inside this bound. These bounds describe the tested rows, not all inputs. The `math` functions of Go differ from the algorithms that Rust uses, so results can differ in the last bits. Products that feed a sum are rounded before the add, so the result does not change with the computer type.

## Forms with uncertainty that are not in this language yet

| Rust name | Reason |
|---|---|
| `centre_time_u` | Not exported: the Go measured form requires its own binding task. |
| `equivalent_level_u` | Not exported: the Go measured form requires its own binding task. |
| `exposure_level_u` | Not exported: the Go measured form requires its own binding task. |
| `daily_exposure_level_u` | Not exported: the Go measured form requires its own binding task. |
| `calibration_factor_u` | Not exported: the Go measured form requires its own binding task. |
| `rectangular_mode_frequency_u` | Not exported: the Go measured form requires its own binding task. |
| `fitzroy_reverberation_time_u` | Not exported: the Go measured form requires its own binding task. |

## Release notes

- **0.1.2:** the first Go release. It has the 63 functions of the library in these groups: Air, Bands, Db, Levels, Room, Decay, Clarity, Partition and Weighting. It has the types `Float`, `Band`, `Weighting` and `DecayRange`, and the errors `ErrInvalidInput` and `ErrNoValue`. The Go module is not on a module proxy today, and the tag form is `go/v0.1.2`.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/go/CHANGELOG.md). Version v0 makes no promise of a stable API.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues). More documents: [pkg.go.dev](https://pkg.go.dev/ricemath.com/acoustics) and [docs/go.md](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/go.md).

## Technical notes

- The package is a port to Go of the Rust crate `ricemath-acoustics`. The names map one to one from the Rust names, for example `speed_of_sound_air` becomes `SpeedOfSoundAir`.
- The Go tests replay the generated tables of the repository and check the oracle bounds, error categories, error fields and properties. `TestEveryRustFunctionHasAGoFunction` checks all 63 mappings.
- A separate `cgo` package calls the C library for comparison tests. The main package does not use it.
- The gate runs `go build`, `go vet`, format checks, `staticcheck`, and the tests with and without the race detector. See [docs/go.md](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/go.md) for the full list.
- The tests `TestDocsReadme...` in `go/docs_test.go` run every example of this page and compare the printed result.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### LevelSumAndDistance

`func LevelSumAndDistance[T Float](levels []T, referenceDistance, distance T) (LevelAtDistance[T], error)`

Adds incoherent source levels in dB and applies free-field spreading between positive finite
distances in metres. The result holds `LevelSum`, `Attenuation`, `Level`, `Loudest`
(the zero-based first largest source index), and `AboveLoudest`, all levels in dB.
Empty or nonfinite levels and nonpositive or nonfinite distances give `ErrInvalidInput`;
a nonfinite result gives `ErrNoValue`. Inputs are checked in argument order and preserved.
The replay test reads `tests/data/whole_task.tsv` in a repository checkout.
