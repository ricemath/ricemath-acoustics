# Ada package Ricemath_Acoustics

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

## In plain words

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.
This is a native Ada 2022 port of the Rust crate ricemath-acoustics. It needs no C library.

## Install

The crate is not in the Alire index yet. Use a copy of this repository. Then point Alire at the folder `ada/` of the copy:

```sh
alr with ricemath_acoustics --use=/path/to/ricemath-acoustics/ada
```

You can also use the project file `ada/ricemath_acoustics.gpr` with `gprbuild`, without Alire. Add `with "ricemath_acoustics.gpr";` to your own project file. Put the folder `ada/` of the copy on the project path (`GPR_PROJECT_PATH`).
The crate needs an Ada 2022 compiler (GNAT). It has no other dependency.

## Use

Each unit is a generic package. Instantiate it with the float type that you want, `Float` or `Long_Float`.
Use `Long_Float` for the best accuracy.

```ada
with Ricemath_Acoustics;
with Ricemath_Acoustics.Air;

package Air is new Ricemath_Acoustics.Air (Long_Float);
```

A function does not raise an exception for a bad input. It returns a `Result` record.
Look at the `Kind` field first. `Ok` means that `Value` holds the answer.
`Invalid_Input` or `No_Value` means that `Err` holds the error.
`Ricemath_Acoustics.Display (Err)` gives the text of the error.
A procedure with a `Status` or `Err` parameter fills an output array that you supply, and it returns the error in that parameter.
In the declarations below, `Pkg` stands for your instance of the generic package of the section.
Parameter names are the Rust names in capital letters with underscores. The text under Inputs uses the Rust names.

## Units

- **Air:** K, Pa, vapour mole fraction; results in m/s, kg/m^3, kg/mol, rayl or m.
- **Bands:** Hz; the fraction is an unsigned 32-bit number and the index a signed 32-bit number.
- **Db:** Levels in dB; power and amplitude ratios have no unit.
- **Levels:** Pressures and the reference in matching units; levels in dB; sample rate in Hz; time constant in s.
- **Room:** m^3, m^2, m/s; coefficients have no unit; times in s; frequencies in Hz.
- **Partition:** kg/m^2, Hz, rayl, rad; critical frequency in Hz.
- **Weighting:** Hz, dB; the second-order sections have no unit.

## Functions

Not in this language: clarity, definition, centre_time, decay_time, decay_time_between.

## Air

### Speed_Of_Sound_Air

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

```ada
function Speed_Of_Sound_Air (Temperature : Real) return Result;
R : constant Pkg.Result := Pkg.Speed_Of_Sound_Air (293.15);
```

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value.

**Result:** speed of sound in metres per second (m/s).

**It fails when:** the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### Air_Density

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

```ada
function Air_Density (Temperature, Pressure : Real) return Result;
R : constant Pkg.Result := Pkg.Air_Density (293.15, 101325.0);
```

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure.

**Result:** density in kilograms per cubic metre (kg/m^3).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### Molar_Mass_Humid_Air

**What it does:** M = M_air + x (M_water - M_air), x the vapour mole fraction in [0, 1]; result kg/mol. Errors: Invalid_Input "vapour_fraction"; No_Value.

```ada
function Molar_Mass_Humid_Air (Vapour_Fraction : Real) return Result;
R : constant Pkg.Result := Pkg.Molar_Mass_Humid_Air (0.01);
```

### Heat_Capacity_Ratio_Humid_Air

**What it does:** gamma = 1 + 2 / (5 + x), dimensionless; x is the vapour mole fraction. Errors: Invalid_Input "vapour_fraction"; No_Value.

```ada
function Heat_Capacity_Ratio_Humid_Air (Vapour_Fraction : Real) return Result;
R : constant Pkg.Result := Pkg.Heat_Capacity_Ratio_Humid_Air (0.01);
```

### Speed_Of_Sound_Humid_Air

**What it does:** c = sqrt (gamma R T / M) for humid air, kelvin, result in m/s. Errors: Invalid_Input "temperature", then "vapour_fraction"; No_Value.

```ada
function Speed_Of_Sound_Humid_Air (Temperature, Vapour_Fraction : Real) return Result;
R : constant Pkg.Result := Pkg.Speed_Of_Sound_Humid_Air (293.15, 0.01);
```

### Humid_Air_Density

**What it does:** rho = p M / (R T) for humid air, kelvin and pascal, result in kg/m^3. Errors: Invalid_Input "temperature", "pressure", "vapour_fraction"; No_Value.

```ada
function Humid_Air_Density (Temperature, Pressure, Vapour_Fraction : Real) return Result;
R : constant Pkg.Result := Pkg.Humid_Air_Density (293.15, 101325.0, 0.01);
```

### Characteristic_Impedance_Air

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

```ada
function Characteristic_Impedance_Air (Temperature, Pressure : Real) return Result;
R : constant Pkg.Result := Pkg.Characteristic_Impedance_Air (293.15, 101325.0);
```

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0.

**Result:** impedance in rayl (Pa s/m).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### Wavelength

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

```ada
function Wavelength (Speed, Frequency : Real) return Result;
R : constant Pkg.Result := Pkg.Wavelength (343.0, 1000.0);
```

**Inputs:**
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**It fails when:** the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

## Bands

### Exact_Centre_Frequency

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

```ada
function Exact_Centre_Frequency (Fraction : Fraction_Type; Index : Index_Type) return Result;
R : constant Pkg.Result := Pkg.Exact_Centre_Frequency (3, 0);
```

**Inputs:**
- `fraction`: the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more.
- `index`: the band number. Any whole number. Band 0 is at or near 1000 Hz.

**Result:** the exact centre frequency in Hz.

**It fails when:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).

### Band_Edges

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

```ada
function Band_Edges (Fraction : Fraction_Type; Index : Index_Type) return Result;
R : constant Pkg.Result := Pkg.Band_Edges (3, 0);
```

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `index`: the band number. Any whole number.

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**It fails when:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).

### Band_Index

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

```ada
function Band_Index (Fraction : Fraction_Type; Frequency : Real) return Result;
R : constant Pkg.Result := Pkg.Band_Index (3, 1000.0);
```

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `frequency`: the frequency in Hz. Finite and greater than 0.

**Result:** the band number, a whole number.

**It fails when:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).

## Db

### Db_From_Power_Ratio

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

```ada
function Db_From_Power_Ratio (Ratio : Real) return Result;
R : constant Pkg.Result := Pkg.Db_From_Power_Ratio (2.0);
```

**Inputs:**
- `ratio`: power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

### Db_From_Amplitude_Ratio

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

```ada
function Db_From_Amplitude_Ratio (Ratio : Real) return Result;
R : constant Pkg.Result := Pkg.Db_From_Amplitude_Ratio (2.0);
```

**Inputs:**
- `ratio`: amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

### Power_Ratio_From_Db

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

```ada
function Power_Ratio_From_Db (Level : Real) return Result;
R : constant Pkg.Result := Pkg.Power_Ratio_From_Db (60.0);
```

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the power ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

### Amplitude_Ratio_From_Db

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

```ada
function Amplitude_Ratio_From_Db (Level : Real) return Result;
R : constant Pkg.Result := Pkg.Amplitude_Ratio_From_Db (60.0);
```

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the amplitude ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

### Db_Sum

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

```ada
function Db_Sum (Levels : Vector) return Result;
R : constant Pkg.Result := Pkg.Db_Sum ([60.0, 63.0]);
```

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed.

**Result:** the total level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

### Db_Mean

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

```ada
function Db_Mean (Levels : Vector) return Result;
R : constant Pkg.Result := Pkg.Db_Mean ([60.0, 63.0]);
```

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite.

**Result:** the mean level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

### Db_Difference

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

```ada
function Db_Difference (Total, Background : Real) return Result;
R : constant Pkg.Result := Pkg.Db_Difference (63.0, 60.0);
```

**Inputs:**
- `total`: the level of source and background together, in dB. Finite.
- `background`: the level of the background alone, in dB. Finite. It must be lower than `total`.

**Result:** the level of the source alone, in dB.

**It fails when:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).

## Decay

### Schroeder_Decay

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

```ada
procedure Schroeder_Decay (Impulse : Vector; Output : in out Vector; Status : out Error);
Pkg.Schroeder_Decay ([1.0, 0.5, 0.25, 0.125], Output, Status);
```

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound.
- `out`: an empty list for the result. It must be as long as `impulse` or longer.

**Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

**It fails when:** `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value).

### Decay_Time_Between

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

```ada
procedure Decay_Time_Between (Impulse : Vector; Sample_Rate, Start_Db, End_Db : Real; Scratch : in out Vector; Value : out Real; Status : out Error);
Pkg.Decay_Time_Between ([4.0, 2.0, 1.0], 48_000.0, 0.0, -10.0, Scratch, Value, Status);
```

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: in Hz. Finite and greater than 0.
- `start_db`: the top of the range, in dB. Finite and at most 0.
- `end_db`: the end of the range, in dB. Finite and less than `start_db`.
- `scratch`: a list that receives the decay curve. As long as `impulse` or longer.

**Result:** `value` is the time in seconds (`-60 / slope` of the least-squares line over the range). For the example `value` is 2.0056180075262722E-4 s (6 / (log10 (21/5) * 48000)).

**It fails when:** an input is not valid, in the order of the list (invalid input), or all samples are 0, the curve does not reach `end_db`, fewer than 2 samples are in the range, or the slope is not negative (no value). In that case `value` is 0.

### Decay_Time

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

Withdrawn: this function gives an error and no value. See docs/WITHDRAWN.md.

```ada
procedure Decay_Time (Impulse : Vector; Sample_Rate : Real; Kind : Decay_Range; Scratch : in out Vector; Value : out Real; Status : out Error);
```

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: in Hz. Finite and greater than 0.
- `kind`: `Early_Decay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB).
- `scratch`: as for `Decay_Time_Between`.

**Result:** `value` is the time in seconds.

**It fails when:** the same cases as `Decay_Time_Between`.

### Clarity

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

```ada
procedure Clarity (Impulse : Vector; Sample_Rate, Early_Time : Real; Value : out Real; Status : out Error);
Pkg.Clarity (H, 1_000.0, 0.05, Value, Status);  --  H: 1.0 at 0 and at 100, else 0: Value = 0.0
```

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: in Hz. Finite and greater than 0.
- `early_time`: in seconds. Finite and greater than 0. Use 0.05 for C50 and D50, 0.08 for C80.


**Result:** `value` is `10 log10 (early / late)`, in dB.

**It fails when:** an input is not valid (invalid input), or all samples are 0, or the early or the late energy is 0 (no value).

### Definition

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

```ada
procedure Definition (Impulse : Vector; Sample_Rate, Early_Time : Real; Value : out Real; Status : out Error);
Pkg.Definition (H, 1_000.0, 0.05, Value, Status);  --  H as above: Value = 0.5
```

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: in Hz. Finite and greater than 0.
- `early_time`: in seconds. Finite and greater than 0. Use 0.05 for C50 and D50, 0.08 for C80.


**Result:** `value` is `early / (early + late)`, a fraction from 0 to 1, no unit.

**It fails when:** an input is not valid (invalid input), or all samples are 0 (no value).

### Centre_Time

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

```ada
procedure Centre_Time (Impulse : Vector; Sample_Rate : Real; Value : out Real; Status : out Error);
Pkg.Centre_Time (H, 1_000.0, Value, Status);  --  H as above: Value = 0.05 s
```

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: in Hz. Finite and greater than 0.


**Result:** `value` is the energy-weighted mean time, in seconds.

**It fails when:** an input is not valid (invalid input), or all samples are 0 (no value).

### Band_Filter

**In plain words:** Designs a band-pass filter for one octave or fractional-octave band. Use it to cut one band out of a sampled signal.

```ada
procedure Band_Filter (Fraction : Fraction_Type; Index : Index_Type; Order : Unsigned_32; Sample_Rate : Real; Sos : in out Sections; Count : out Natural; Err : out Error);
Pkg.Band_Filter (3, 0, 2, 48_000.0, Sos, Count, Err);
```

**Inputs:**
- `fraction`: 1 for octave bands, 3 for third-octave bands. At least 1.
- `index`: the band number, 0 for the band at 1000 Hz.
- `order`: the order of the filter, 1 to 4.
- `sample_rate`: in Hz. More than twice the upper edge of the band.
- `sos`: a list of sections for the result. At least `order` sections.

**Result:** `count` is `order`. The first `count` sections of `sos` hold `[b0, b1, b2, 1, a1, a2]`. The gain is in section 1 only. The response is about -3.01 dB at both band edges (checked with `Sos_Response_Db`).

**It fails when:** `fraction` is 0, `order` is not 1 to 4, `sample_rate` is not above twice the upper band edge, or `sos` is too short (invalid input). It also fails when an edge or a coefficient is not finite (no value).

## Levels

### Equivalent_Level

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

```ada
function Equivalent_Level (Pressures : Vector; Reference : Real) return Result;
R : constant Pkg.Result := Pkg.Equivalent_Level ([0.02, 0.04, 0.03], 0.00002);
```

**Inputs:**
- `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the level (Leq) in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

### Exposure_Level

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

```ada
function Exposure_Level (Pressures : Vector; Sample_Rate, Reference : Real) return Result;
R : constant Pkg.Result := Pkg.Exposure_Level ([0.02, 0.04, 0.03], 48000.0, 0.00002);
```

**Inputs:**
- `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the sound exposure level (SEL) in dB.

**It fails when:** `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

### Exposure_Level_From_Leq

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

```ada
function Exposure_Level_From_Leq (Leq, Duration : Real) return Result;
R : constant Pkg.Result := Pkg.Exposure_Level_From_Leq (70.0, 60.0);
```

**Inputs:**
- `leq`: the average level in dB. Finite.
- `duration`: the time of the event in seconds. Finite and greater than 0.

**Result:** the sound exposure level in dB.

**It fails when:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### Exceedance_Level

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

```ada
function Exceedance_Level (Values : in out Vector; Percent : Real) return Result;
R : constant Pkg.Result := Pkg.Exceedance_Level ([60.0, 70.0, 65.0], 10.0);
```

**Inputs:**
- `levels`: a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first.
- `percent`: the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1.

**Result:** the level in dB.

**It fails when:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.

### Exponential_Mean_Squares

**What it does:** y(i) = y(i-1) + g (p(i)**2 - y(i-1)), g = -expm1(-1/(rate tc)); Pa**2, rate in Hz, tc in s. Invalid_Input: pressures, sample_rate, time_constant, out (shorter); No_Value: nonfinite y.

```ada
procedure Exponential_Mean_Squares (Pressures : Vector; Sample_Rate, Time_Constant : Real; Output : in out Vector; Status : out Error);
Pkg.Exponential_Mean_Squares ([0.02, 0.04, 0.03], 48000.0, 0.125, Output, Status);
```

### Max_Time_Weighted_Level

**What it does:** 20 log10(max|p|/ref) + 10 log10(max y), dB; same time-weighting as above. Invalid_Input in order: pressures, sample_rate, time_constant, reference; No_Value: zeros.

```ada
function Max_Time_Weighted_Level (Pressures : Vector; Sample_Rate, Time_Constant, Reference : Real) return Result;
R : constant Pkg.Result := Pkg.Max_Time_Weighted_Level ([0.02, 0.04, 0.03], 48000.0, 0.125, 0.00002);
```

### Peak_Level

**What it does:** 20 log10(max|p|/ref), dB. Invalid_Input: pressures, reference; No_Value: all zero.

```ada
function Peak_Level (Pressures : Vector; Reference : Real) return Result;
R : constant Pkg.Result := Pkg.Peak_Level ([0.02, 0.04, 0.03], 0.00002);
```

### Daily_Exposure_Level

**What it does:** 10 log10(sum(t 10**(L/10))/t_ref), dB; durations and reference in one unit. Invalid_Input: levels, durations (empty, mismatch, negative), reference_duration.

```ada
function Daily_Exposure_Level (Values, Durations : Vector; Reference_Duration : Real) return Result;
R : constant Pkg.Result := Pkg.Daily_Exposure_Level ([60.0, 70.0, 65.0], [1.0, 2.0, 1.0], 8.0);
```

### Noise_Dose

**What it does:** 100 sum(t/T) with T = Tc 2**((Lc-L)/q), only L >= threshold; percent. q = exchange rate in dB. Invalid_Input: levels, durations, criterion_level, criterion_duration, exchange_rate, threshold.

```ada
function Noise_Dose (Values, Durations : Vector; Criterion_Level, Criterion_Duration, Exchange_Rate, Threshold : Real) return Result;
R : constant Pkg.Result := Pkg.Noise_Dose ([60.0, 70.0, 65.0], [1.0, 2.0, 1.0], 85.0, 8.0, 3.0, 80.0);
```

### Allowed_Duration

**What it does:** Tc 2**((Lc-L)/q), same unit as the criterion duration. Invalid_Input: level, criterion_level, criterion_duration, exchange_rate; No_Value: result.

```ada
function Allowed_Duration (Level, Criterion_Level, Criterion_Duration, Exchange_Rate : Real) return Result;
R : constant Pkg.Result := Pkg.Allowed_Duration (60.0, 85.0, 8.0, 3.0);
```

### Dose_To_Twa

**What it does:** Lc + q (log10(dose) - 2)/log10(2), dB; dose in percent. Invalid_Input: dose (negative), criterion_level, exchange_rate; No_Value: dose 0.

```ada
function Dose_To_Twa (Dose, Criterion_Level, Exchange_Rate : Real) return Result;
R : constant Pkg.Result := Pkg.Dose_To_Twa (100.0, 85.0, 3.0);
```

## Partition

### Mass_Law_Normal

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

```ada
function Mass_Law_Normal (Surface_Mass, Frequency, Impedance : Real) return Result;
R : constant Pkg.Result := Pkg.Mass_Law_Normal (10.0, 1000.0, 413.0);
```

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).

### Mass_Law_Diffuse

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

```ada
function Mass_Law_Diffuse (Surface_Mass, Frequency, Impedance, Limit_Angle : Real) return Result;
R : constant Pkg.Result := Pkg.Mass_Law_Diffuse (10.0, 1000.0, 413.0, 1.3);
```

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.
- `limit_angle`: the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).

### Critical_Frequency

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

```ada
function Critical_Frequency (Speed, Thickness, Young_Modulus, Density, Poisson_Ratio : Real) return Result;
R : constant Pkg.Result := Pkg.Critical_Frequency (343.0, 0.01, 7.0E10, 2700.0, 0.33);
```

**Inputs:**
- `speed`: speed of sound in the air, in m/s. Finite and greater than 0.
- `thickness`: plate thickness in metres (not millimetres). Finite and greater than 0.
- `young_modulus`: stiffness of the material in pascal (Pa). Finite and greater than 0.
- `density`: density of the material in kg/m^3. Finite and greater than 0.
- `poisson_ratio`: how much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1.

**Result:** the critical frequency in Hz.

**It fails when:** an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).

## Room

### Absorption_Area

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

```ada
function Absorption_Area (Areas, Coefficients : Vector) return Result;
R : constant Pkg.Result := Pkg.Absorption_Area ([20.0, 20.0], [0.1, 0.3]);
```

**Inputs:**
- `areas`: the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent.

**Result:** the absorption area in the same unit as the areas (for example m^2).

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).

### Mean_Absorption_Coefficient

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

```ada
function Mean_Absorption_Coefficient (Areas, Coefficients : Vector) return Result;
R : constant Pkg.Result := Pkg.Mean_Absorption_Coefficient ([20.0, 20.0], [0.1, 0.3]);
```

**Inputs:**
- `areas`: the area of each surface, in one unit. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.

**Result:** the mean coefficient, from 0 to 1, no unit.

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).

### Sabine_Reverberation_Time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

```ada
function Sabine_Reverberation_Time (Volume, Absorption_Area, Speed, Attenuation : Real) return Result;
R : constant Pkg.Result := Pkg.Sabine_Reverberation_Time (200.0, 40.0, 343.0, 0.0);
```

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `absorption_area`: absorption area in m^2. Finite and 0 or more.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

### Eyring_Reverberation_Time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

```ada
function Eyring_Reverberation_Time (Volume, Surface_Area, Mean_Coefficient, Speed, Attenuation : Real) return Result;
R : constant Pkg.Result := Pkg.Eyring_Reverberation_Time (200.0, 220.0, 0.2, 343.0, 0.0);
```

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `surface_area`: total area of all room surfaces in m^2. Finite and greater than 0.
- `mean_coefficient`: mean absorption coefficient. Finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**It fails when:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

### Sabine_Absorption_Area

**What it does:** A = K V / (c T) - 4 m V; m2 for m3, s, m/s and 1/m. Invalid_Input in order: volume, reverberation_time, speed, attenuation. No_Value: air absorption alone exceeds the target (A < 0), nonfinite.

```ada
function Sabine_Absorption_Area (Volume, Reverberation_Time, Speed, Attenuation : Real) return Result;
R : constant Pkg.Result := Pkg.Sabine_Absorption_Area (200.0, 0.5, 343.0, 0.0);
```

### Eyring_Mean_Coefficient

**What it does:** alpha = -expm1(-(K V / (c T) - 4 m V) / S); no unit. Invalid_Input in order: volume, surface_area, reverberation_time, speed, attenuation. No_Value: air absorption alone exceeds the target, nonfinite.

```ada
function Eyring_Mean_Coefficient (Volume, Surface_Area, Reverberation_Time, Speed, Attenuation : Real) return Result;
R : constant Pkg.Result := Pkg.Eyring_Mean_Coefficient (200.0, 220.0, 0.5, 343.0, 0.0);
```

### Millington_Reverberation_Time

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

```ada
function Millington_Reverberation_Time (Volume : Real; Areas, Coefficients : Vector; Speed, Attenuation : Real) return Result;
R : constant Pkg.Result := Pkg.Millington_Reverberation_Time (200.0, [20.0, 20.0], [0.1, 0.3], 343.0, 0.0);
```

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `areas`: the area of each surface in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).

### Room_Constant

**What it does:** R = A / (1 - alpha); m2. Invalid_Input in order: absorption_area (above 0), mean_coefficient ([0, 1] and below 1). No_Value: nonfinite result.

```ada
function Room_Constant (Absorption_Area, Mean_Coefficient : Real) return Result;
R : constant Pkg.Result := Pkg.Room_Constant (40.0, 0.2);
```

### Critical_Distance

**What it does:** d = sqrt(Q) / (4 sqrt(pi)) sqrt(R); m. Invalid_Input in order: directivity, room_constant (above 0). No_Value: nonfinite result.

```ada
function Critical_Distance (Directivity, Room_Constant : Real) return Result;
R : constant Pkg.Result := Pkg.Critical_Distance (1.0, 40.0);
```

### Direct_Reverberant_Level

**What it does:** L = Lw + 10 / ln 10 ln(Q / (4 pi r2) + 4 / R), dB, summed in the log domain. Invalid_Input in order: power_level, directivity, distance, room_constant (each above 0). No_Value: nonfinite result.

```ada
function Direct_Reverberant_Level (Power_Level, Directivity, Distance, Room_Constant : Real) return Result;
R : constant Pkg.Result := Pkg.Direct_Reverberant_Level (90.0, 1.0, 2.0, 40.0);
```

### Schroeder_Frequency

**What it does:** f = c sqrt(c T / V) / (2 sqrt(ln 10)); Hz for s, m3 and m/s. Falls back to the log domain on overflow. Invalid_Input in order: reverberation_time, volume, speed (above 0). No_Value: nonfinite or zero result.

```ada
function Schroeder_Frequency (Reverberation_Time, Volume, Speed : Real) return Result;
R : constant Pkg.Result := Pkg.Schroeder_Frequency (0.5, 200.0, 343.0);
```

### Rectangular_Mode_Frequency

**What it does:** f = (c / 2) sqrt(sum (n_i / L_i)**2), scaled by the largest term; Hz. Invalid_Input in order: lengths (above 0), speed. No_Value: all orders 0.

```ada
function Rectangular_Mode_Frequency (Lengths : Triple; Order : Orders; Speed : Real) return Result;
R : constant Pkg.Result := Pkg.Rectangular_Mode_Frequency ([5.0, 4.0, 3.0], [1, 0, 0], 343.0);
```

### Mode_Count

**What it does:** N = q ((4/3 pi V q + pi S / 4) q + L / 8), q = f / c; no unit. Invalid_Input in order: volume, area, edge_length (above 0), frequency (at least 0), speed (above 0). No_Value: nonfinite result.

```ada
function Mode_Count (Volume, Area, Edge_Length, Frequency, Speed : Real) return Result;
R : constant Pkg.Result := Pkg.Mode_Count (200.0, 220.0, 60.0, 1000.0, 343.0);
```

### Modal_Density

**What it does:** dN/df = ((4 pi V q + pi S / 2) q + L / 8) / c; s per Hz. Same errors.

```ada
function Modal_Density (Volume, Area, Edge_Length, Frequency, Speed : Real) return Result;
R : constant Pkg.Result := Pkg.Modal_Density (200.0, 220.0, 60.0, 1000.0, 343.0);
```

### Mean_Free_Path

**What it does:** 4 V / S, m. Invalid_Input in order: volume, area (above 0).

```ada
function Mean_Free_Path (Volume, Area : Real) return Result;
R : constant Pkg.Result := Pkg.Mean_Free_Path (200.0, 220.0);
```

### Fitzroy_Reverberation_Time

**What it does:** T = (24 ln 10 / c) (V / S) sum (S_i / S) / -ln(1 - alpha_i); seconds. Terms with alpha = 1 are skipped. Invalid_Input in order: volume, areas, coefficients (above 0 and at most 1), speed. No_Value: nonfinite.

```ada
function Fitzroy_Reverberation_Time (Volume : Real; Areas, Coefficients : Triple; Speed : Real) return Result;
R : constant Pkg.Result := Pkg.Fitzroy_Reverberation_Time (200.0, [20.0, 20.0], [0.1, 0.3], 343.0);
```

## Weighting

### A_Weighting

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

```ada
function A_Weighting (Frequency : Real) return Result;
R : constant Pkg.Result := Pkg.A_Weighting (1000.0);
```

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### C_Weighting

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

```ada
function C_Weighting (Frequency : Real) return Result;
R : constant Pkg.Result := Pkg.C_Weighting (1000.0);
```

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

### Frequency_Weighting

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

```ada
function Frequency_Weighting (Kind : Weighting; Frequency : Real) return Result;
R : constant Pkg.Result := Pkg.Frequency_Weighting (A, 1000.0);
```

**Inputs:**
- `weighting`: `A`, `C` or `Z`.
- `frequency`: frequency in Hz. Finite and greater than 0. This is also true for Z.

**Result:** the correction in dB. For Z it is exactly 0.

**It fails when:** the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).

### Weighting_Filter

**What it does:** Matched-pole sections [b0,b1,b2,1,a1,a2] from the poles, rate in Hz, normalised at 1 kHz. Count = 3 (A), 2 (C), 0 (Z); only that prefix of Sos is written. Invalid_Input in order: sample_rate (above 0), sample_rate (above 2000), sos (too short). No_Value: unrepresentable design.

```ada
procedure Weighting_Filter (Kind : Weighting; Sample_Rate : Real; Sos : in out Sections; Count : out Natural; Err : out Error);
Pkg.Weighting_Filter (A, 48000.0, Sos, Count, Err);
```

**Method:** The poles are p_i = exp(-2 pi F_i / fs). The low sections use numerator
[1, -2, 1] (two for A, one for C). The last numerator is fitted at 0 Hz,
0.32 m and 0.45 m, with m = min(fs, 48000). Gain matches the curve at 1000 Hz.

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

### Sos_Response_Db

**What it does:** 10 sum (log10 |B|^2 - log10 |A|^2) over sections at Frequency; dB, Hz. Invalid_Input in order: sos (nonfinite, a0 /= 1), frequency, sample_rate, frequency (at or above Nyquist). No_Value: zero or nonfinite response.

```ada
function Sos_Response_Db (Sos : Sections; Frequency, Sample_Rate : Real) return Result;
R : constant Pkg.Result := Pkg.Sos_Response_Db (Sos, 1000.0, 48000.0);
```

### Sos_Filter

**What it does:** Transposed direct form II over Input, state kept across calls. Invalid_Input in order: sos, state (short or nonfinite), input, out (short). No_Value: overflow; earlier output and state stay written.

```ada
procedure Sos_Filter (Sos : Sections; State : in out States; Input : Vector; Out_Data : in out Vector; Err : out Error);
Pkg.Sos_Filter (Sos, State, Input, Out_Data, Err);
```

### Weighted_Band_Levels

**What it does:** Out(i) = Band_Levels(i) + weighting at the exact centre of band First_Index + i. Invalid_Input in order: fraction, band_levels, out. No_Value: centre or result.

```ada
procedure Weighted_Band_Levels (Kind : Weighting; Fraction : Band_Math.Fraction_Type; First_Index : Band_Math.Index_Type; Band_Levels : Vector; Out_Data : in out Vector; Err : out Error);
Pkg.Weighted_Band_Levels (A, 3, 0, Band_Levels, Out_Data, Err);
```

### Weighted_Total_Level

**What it does:** max + 10 log10 (sum 10^((level - max)/10)) of the weighted levels; dB. Invalid_Input in order: fraction, band_levels. No_Value: centre or result.

```ada
function Weighted_Total_Level (Kind : Weighting; Fraction : Band_Math.Fraction_Type; First_Index : Band_Math.Index_Type; Band_Levels : Vector) return Result;
R : constant Pkg.Result := Pkg.Weighted_Total_Level (A, 3, 0, Band_Levels);
```

## Example

The program `ada/examples/acoustics_example.adb` uses the main functions and one error case.
A test keeps the code and the output below equal to the program.

<!-- code of ada/examples/acoustics_example.adb -->

```ada
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Acoustics;
with Ricemath_Acoustics.Air;
with Ricemath_Acoustics.Db;
with Ricemath_Acoustics.Room;

procedure Acoustics_Example is
   use Ricemath_Acoustics;

   package Air is new Ricemath_Acoustics.Air (Long_Float);
   package Db is new Ricemath_Acoustics.Db (Long_Float);
   package Room is new Ricemath_Acoustics.Room (Long_Float);

   procedure Show (Label : String; Value : Long_Float; Unit : String) is
   begin
      Ada.Text_IO.Put (Label & ": ");
      Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 2, Exp => 0);
      Ada.Text_IO.Put_Line (" " & Unit);
   end Show;

   Speed  : constant Air.Result := Air.Speed_Of_Sound_Air (293.15);
   Levels : constant Db.Vector := [60.0, 63.0, 57.0];
   Total  : constant Db.Result := Db.Db_Sum (Levels);
   Time   : constant Room.Result :=
     Room.Sabine_Reverberation_Time (200.0, 40.0, 343.0, 0.0);
   Bad    : constant Db.Result := Db.Db_From_Power_Ratio (0.0);
begin
   if Speed.Kind = Ok then
      Show ("Sound speed", Speed.Value, "m/s");
   end if;
   if Total.Kind = Ok then
      Show ("Total level", Total.Value, "dB");
   end if;
   if Time.Kind = Ok then
      Show ("Reverberation time", Time.Value, "s");
   end if;
   if Bad.Kind /= Ok then
      Ada.Text_IO.Put_Line ("Error: " & Display (Bad.Err));
   end if;
end Acoustics_Example;
```

<!-- expected output of ada/examples/acoustics_example.adb -->

```text
Sound speed: 343.24 m/s
Total level: 65.44 dB
Reverberation time: 0.81 s
Error: no value: the result is not a finite value of the type
```

## Uncertainty

The plain calls above do not change. This section adds a second form of the air functions for numbers with a standard deviation. The plain call and the measured call have the same name, so the compiler picks the form from the argument types.

```ada
Plain : constant Pkg.Result := Pkg.Speed_Of_Sound_Air (293.15);
T     : constant Pkg.Measured := Pkg.Measure (293.15, 0.5);
M     : constant Pkg.Measured_Result := Pkg.Speed_Of_Sound_Air (T);
--  M.Value has the same bits as Plain.Value; M.Std_Dev is the uncertainty.
--  M.Gradient (1) is the partial derivative; M.Note.Kind is Near_Limit or No_Note.
Ada.Text_IO.Put_Line (Pkg.Image (M));
```

Give one `Measured` for each real input, in the order of the plain call. Add a correlation matrix as the last argument when the inputs are not independent. Without it the correlation is the identity. An input with `Exact` has standard deviation 0. The `Value` has the same bits as the plain result, and the plain call does not change.

**Measured calls of the Db, Room, Partition, Levels and Weighting_Curves functions.** Each function below has the plain call and the call with an uncertainty. `Pkg` is the instance of the package of the function; `U` stands for `Pkg.Measure (value, std_dev)`, here with a standard deviation of 1 % of the value plus 0.01. Both forms return the same value bits. `Pkg.Exact (0.0)` is an exact input.

Package Db:

```ada
R1 : constant Pkg.Result := Pkg.Db_From_Power_Ratio (2.0);                 -- plain
M1 : constant Pkg.Measured_Result := Pkg.Db_From_Power_Ratio (U (2.0));    -- with an uncertainty
R2 : constant Pkg.Result := Pkg.Db_From_Amplitude_Ratio (2.0);
M2 : constant Pkg.Measured_Result := Pkg.Db_From_Amplitude_Ratio (U (2.0));
R3 : constant Pkg.Result := Pkg.Power_Ratio_From_Db (3.0);
M3 : constant Pkg.Measured_Result := Pkg.Power_Ratio_From_Db (U (3.0));
R4 : constant Pkg.Result := Pkg.Amplitude_Ratio_From_Db (6.0);
M4 : constant Pkg.Measured_Result := Pkg.Amplitude_Ratio_From_Db (U (6.0));
R5 : constant Pkg.Result := Pkg.Db_Difference (70.0, 60.0);
M5 : constant Pkg.Measured_Result := Pkg.Db_Difference (U (70.0), U (60.0));
```

Package Room:

```ada
R1  : constant Pkg.Result := Pkg.Sabine_Absorption_Area (100.0, 0.8, 343.0, 0.0);
M1  : constant Pkg.Measured_Result :=
  Pkg.Sabine_Absorption_Area (U (100.0), U (0.8), U (343.0), Pkg.Exact (0.0));
R2  : constant Pkg.Result := Pkg.Sabine_Reverberation_Time (100.0, 20.0, 343.0, 0.0);
M2  : constant Pkg.Measured_Result :=
  Pkg.Sabine_Reverberation_Time (U (100.0), U (20.0), U (343.0), Pkg.Exact (0.0));
R3  : constant Pkg.Result := Pkg.Eyring_Mean_Coefficient (100.0, 130.0, 0.8, 343.0, 0.0);
M3  : constant Pkg.Measured_Result :=
  Pkg.Eyring_Mean_Coefficient (U (100.0), U (130.0), U (0.8), U (343.0), Pkg.Exact (0.0));
R4  : constant Pkg.Result := Pkg.Eyring_Reverberation_Time (100.0, 130.0, 0.2, 343.0, 0.0);
M4  : constant Pkg.Measured_Result :=
  Pkg.Eyring_Reverberation_Time (U (100.0), U (130.0), U (0.2), U (343.0), Pkg.Exact (0.0));
R5  : constant Pkg.Result := Pkg.Mean_Free_Path (100.0, 130.0);
M5  : constant Pkg.Measured_Result := Pkg.Mean_Free_Path (U (100.0), U (130.0));
R6  : constant Pkg.Result := Pkg.Room_Constant (20.0, 0.2);
M6  : constant Pkg.Measured_Result := Pkg.Room_Constant (U (20.0), U (0.2));
R7  : constant Pkg.Result := Pkg.Schroeder_Frequency (0.8, 100.0, 343.0);
M7  : constant Pkg.Measured_Result := Pkg.Schroeder_Frequency (U (0.8), U (100.0), U (343.0));
R8  : constant Pkg.Result := Pkg.Critical_Distance (2.0, 20.0);
M8  : constant Pkg.Measured_Result := Pkg.Critical_Distance (U (2.0), U (20.0));
R9  : constant Pkg.Result := Pkg.Direct_Reverberant_Level (90.0, 2.0, 3.0, 20.0);
M9  : constant Pkg.Measured_Result :=
  Pkg.Direct_Reverberant_Level (U (90.0), U (2.0), U (3.0), U (20.0));
R10 : constant Pkg.Result := Pkg.Mode_Count (100.0, 130.0, 40.0, 200.0, 343.0);
M10 : constant Pkg.Measured_Result :=
  Pkg.Mode_Count (U (100.0), U (130.0), U (40.0), U (200.0), U (343.0));
R11 : constant Pkg.Result := Pkg.Modal_Density (100.0, 130.0, 40.0, 200.0, 343.0);
M11 : constant Pkg.Measured_Result :=
  Pkg.Modal_Density (U (100.0), U (130.0), U (40.0), U (200.0), U (343.0));
```

Package Partition (the thickness of 0.01 m is near its limit, so `M1.Note.Kind` is `Near_Limit`):

```ada
R1 : constant Pkg.Result := Pkg.Critical_Frequency (343.0, 0.01, 7.0E10, 2700.0, 0.3);
M1 : constant Pkg.Measured_Result :=
  Pkg.Critical_Frequency (U (343.0), U (0.01), U (7.0E10), U (2700.0), U (0.3));
R2 : constant Pkg.Result := Pkg.Mass_Law_Normal (10.0, 500.0, 413.0);
M2 : constant Pkg.Measured_Result := Pkg.Mass_Law_Normal (U (10.0), U (500.0), U (413.0));
R3 : constant Pkg.Result := Pkg.Mass_Law_Diffuse (10.0, 500.0, 413.0, 1.3);
M3 : constant Pkg.Measured_Result :=
  Pkg.Mass_Law_Diffuse (U (10.0), U (500.0), U (413.0), U (1.3));
```

Package Weighting_Curves (`A` is the weighting kind):

```ada
R1 : constant Pkg.Result := Pkg.A_Weighting (1000.0);
M1 : constant Pkg.Measured_Result := Pkg.A_Weighting (U (1000.0));
R2 : constant Pkg.Result := Pkg.C_Weighting (1000.0);
M2 : constant Pkg.Measured_Result := Pkg.C_Weighting (U (1000.0));
R3 : constant Pkg.Result := Pkg.Frequency_Weighting (A, 1000.0);
M3 : constant Pkg.Measured_Result := Pkg.Frequency_Weighting (A, U (1000.0));
```

Package Levels:

```ada
R1 : constant Pkg.Result := Pkg.Allowed_Duration (88.0, 85.0, 8.0, 3.0);
M1 : constant Pkg.Measured_Result :=
  Pkg.Allowed_Duration (U (88.0), U (85.0), U (8.0), U (3.0));
R2 : constant Pkg.Result := Pkg.Dose_To_Twa (100.0, 85.0, 3.0);
M2 : constant Pkg.Measured_Result := Pkg.Dose_To_Twa (U (100.0), U (85.0), U (3.0));
R3 : constant Pkg.Result := Pkg.Exposure_Level_From_Leq (85.0, 8.0);
M3 : constant Pkg.Measured_Result := Pkg.Exposure_Level_From_Leq (U (85.0), U (8.0));
```

Two functions have no Measured form in Ada: `calibration_level` and `loudness_from_power`. The reason is in `docs/uncertainty-scope.md`, and `tools/check_ada_coverage.py` in the gate keeps this list true.

### Measure

**In plain words:** Makes a number with a standard deviation.

```ada
function Measure (Value, Std_Dev : Real) return Measured;
```

**It fails when:** `Std_Dev` is negative, infinite or NaN. It raises `Bad_Std_Dev`, and the message names `std_dev`.

### Exact

**In plain words:** Makes a number that you know exactly, with standard deviation 0.

```ada
function Exact (Value : Real) return Measured;
```

### Image

**In plain words:** Gives the text of a measured result: the value, the standard deviation and the note.

```ada
function Image (M : Measured_Result) return String;
```

**Result:** for example `value +/- std_dev (warning: near_limit: temperature)`. The note is `near_limit` when the input plus or minus 2 standard deviations leaves its range. A plain error keeps its kind and reason.

## Recording levels and programme loudness

`Recording.Recording_Total_Level` gives the level in dB of a recording through the A, C or Z weighting.
`Recording.Recording_Band_Levels` gives the level of each octave or 1/b-octave band. `Recording.Recording_Level_Series`
gives the Fast or Slow level after each sample. `Loudness.Programme_Loudness` gives the integrated loudness in LKFS of a
programme (`Mono`, `Stereo` or `Surround_51`). `Setup` holds the sample rate (Hz), the calibration factor (Pa for each
sample unit) and the reference pressure (Pa). You give the work memory (`Sos`, `State`, the output and the segments);
nothing is allocated for you. An error is a value: `Invalid_Input` names the bad input, `No_Value` means a valid input
with no result (for example a band with no energy). Call the plain function first. The stream forms
(`Band_Bank_Accumulate`, `Weighted_Energy_Accumulate` and the `Loudness.Meter` type with `Process`, `Momentary`,
`Short_Term` and `Integrated`) give the same bits for any split of a recording. The other functions are
`Highest_Band_Index`, `Calibration_Factor`, `Calibration_Level_U`, `Band_Bank_Design`, `Band_Bank_Levels`,
`Channel_Weights`, `K_Weighting_Design`, `Segment_Length`, `Segment_Powers`, `Loudness_From_Power`,
`Loudness_From_Power_U`, `Windowed_Loudness`, `Momentary_Loudness_Series`, `Short_Term_Loudness_Series` and
`Integrated_Loudness`.

At a rate other than 48000 Hz, `K_Weighting_Design` gives the same response as at 48 kHz, with exact poles and a three-point fit of the numerator. The largest error is 0.025 dB at 8000 Hz and 0.24 dB at 4000 Hz. Below 4000 Hz the filter is less exact. Below about 100 Hz it is not usable, because the high-pass is near half the rate.

<!-- recording-example -->
```ada
package R is new Ricemath_Acoustics.Recording (Long_Float);
package L is new Ricemath_Acoustics.Loudness (Long_Float);
Sos : R.Sections (1 .. 3);
St  : R.States (1 .. 3);
Level : constant R.Result :=
  R.Recording_Total_Level (Z, [1 .. 8 => 2.0], (48000.0, 1.0, 1.0), Sos, St);
Loud  : constant L.Result := L.Loudness_From_Power (1.0);
--  Level.Value is 6.0206 dB, Loud.Value is -0.691 LKFS.
```

## Release notes

- 0.1.1: Ada 2022 port of the Rust crate. The functions of the sections above are included, with checked inputs and errors as values.
  The functions that the page lists under Not in this language are not in the Ada port.

## Licence

Licensed under the MIT licence or the Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Db.Level_Sum_And_Distance

`Db.Level_Sum_And_Distance (Levels, Reference_Distance, Distance)` returns
a `Distance_Result`. On success its `Value` holds `Level_Sum`, `Attenuation`,
`Level`, `Above_Loudest` (in dB), and `Loudest` (the zero-based offset of the
first largest source, regardless of the input array lower bound). Distances
are in metres, finite and positive. The source levels must be finite and
nonempty. Invalid inputs are checked in argument order; nonfinite results
give `No_Value`. `Db_Decay_Tests` replays `tests/data/whole_task.tsv`.
