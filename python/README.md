# pyrmathacoustics

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

Use `pyrmathacoustics` to do acoustics math in Python. You do not need to know Rust.

## Install

```sh
pip install pyrmathacoustics
```

- The package needs Python 3.11 or later.
- The wheels are for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no other package to install.

Then import the package:

```python
import pyrmathacoustics as ra
```

For the build from source, read the [Python document](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python.md).

## Quick start

This program adds two sound sources of 90 dB. Then it finds the speed of sound, a one-third-octave band and a reverberation time.

```python
import pyrmathacoustics as ra

total = ra.db_sum([90.0, 90.0])
speed = ra.speed_of_sound_air(293.15)
band = ra.band_edges(3, 0)
time = ra.sabine_reverberation_time(100.0, 20.0, speed, 0.0)

print(f"total level: {total:.2f} dB")
print(f"speed of sound: {speed:.2f} m/s")
print(f"band: {band.lower:.1f} to {band.upper:.1f} Hz")
print(f"reverberation time: {time:.3f} s")
```

This prints:

```text
total level: 93.01 dB
speed of sound: 343.24 m/s
band: 891.3 to 1122.0 Hz
reverberation time: 0.805 s
```

This program gives an error. The temperature is below 0 kelvin, so the call fails.

```python
import pyrmathacoustics as ra

try:
    ra.speed_of_sound_air(-5.0)
except ra.InvalidInputError as error:
    print("error:", error.name, "-", error.reason)
```

This prints:

```text
error: temperature - must be finite and greater than 0
```

## Functions

Every function works with Python numbers. Most functions also have an `_f32` form for 32-bit floats. All units are SI. Click a name to go to its section.

- Decibel arithmetic: [`db_from_power_ratio`](#db_from_power_ratio), [`db_from_amplitude_ratio`](#db_from_amplitude_ratio), [`power_ratio_from_db`](#power_ratio_from_db), [`amplitude_ratio_from_db`](#amplitude_ratio_from_db), [`db_sum`](#db_sum), [`db_mean`](#db_mean), [`db_difference`](#db_difference)
- Air: [`speed_of_sound_air`](#speed_of_sound_air), [`air_density`](#air_density), [`characteristic_impedance_air`](#characteristic_impedance_air), [`wavelength`](#wavelength), [`molar_mass_humid_air`](#molar_mass_humid_air), [`heat_capacity_ratio_humid_air`](#heat_capacity_ratio_humid_air), [`speed_of_sound_humid_air`](#speed_of_sound_humid_air), [`humid_air_density`](#humid_air_density)
- Frequency bands and filters: [`exact_centre_frequency`](#exact_centre_frequency), [`band_edges`](#band_edges), [`band_index`](#band_index), [`band_filter`](#band_filter), [`sos_response_db`](#sos_response_db), [`sos_filter`](#sos_filter)
- Frequency weightings: [`a_weighting`](#a_weighting), [`c_weighting`](#c_weighting), [`frequency_weighting`](#frequency_weighting), [`weighting_filter`](#weighting_filter), [`weighted_band_levels`](#weighted_band_levels), [`weighted_total_level`](#weighted_total_level)
- Sound levels: [`equivalent_level`](#equivalent_level), [`exposure_level`](#exposure_level), [`exposure_level_from_leq`](#exposure_level_from_leq), [`exceedance_level`](#exceedance_level), [`exponential_mean_squares`](#exponential_mean_squares), [`max_time_weighted_level`](#max_time_weighted_level), [`peak_level`](#peak_level)
- Noise exposure: [`daily_exposure_level`](#daily_exposure_level), [`noise_dose`](#noise_dose), [`allowed_duration`](#allowed_duration), [`dose_to_twa`](#dose_to_twa)
- Decay of a room impulse response: [`schroeder_decay`](#schroeder_decay), [`decay_time`](#decay_time), [`decay_time_between`](#decay_time_between), [`clarity`](#clarity), [`definition`](#definition), [`centre_time`](#centre_time)
- Room absorption and reverberation: [`absorption_area`](#absorption_area), [`mean_absorption_coefficient`](#mean_absorption_coefficient), [`sabine_reverberation_time`](#sabine_reverberation_time), [`eyring_reverberation_time`](#eyring_reverberation_time), [`millington_reverberation_time`](#millington_reverberation_time), [`fitzroy_reverberation_time`](#fitzroy_reverberation_time), [`sabine_absorption_area`](#sabine_absorption_area), [`eyring_mean_coefficient`](#eyring_mean_coefficient)
- Room sound field and modes: [`room_constant`](#room_constant), [`critical_distance`](#critical_distance), [`direct_reverberant_level`](#direct_reverberant_level), [`schroeder_frequency`](#schroeder_frequency), [`rectangular_mode_frequency`](#rectangular_mode_frequency), [`mode_count`](#mode_count), [`modal_density`](#modal_density), [`mean_free_path`](#mean_free_path)
- Wall sound insulation: [`mass_law_normal`](#mass_law_normal), [`mass_law_diffuse`](#mass_law_diffuse), [`critical_frequency`](#critical_frequency)

### `db_from_power_ratio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:** `def db_from_power_ratio(ratio: float) -> float`. The form `db_from_power_ratio_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | `float` | none | Power divided by the reference power. | No unit. Finite and 0 or more. 0 gives no value. |

**Result:** the level in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the ratio is negative or not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the ratio is 0. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.db_from_power_ratio(100.0), 6))
```

This prints:

```text
20.0
```

**Method:** It computes 10 times the base-10 logarithm of the ratio.

### `db_from_amplitude_ratio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:** `def db_from_amplitude_ratio(ratio: float) -> float`. The form `db_from_amplitude_ratio_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | `float` | none | Amplitude divided by the reference amplitude. | No unit. Finite and 0 or more. 0 gives no value. |

**Result:** the level in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the ratio is negative or not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the ratio is 0. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.db_from_amplitude_ratio(10.0), 6))
```

This prints:

```text
20.0
```

**Method:** It computes 20 times the base-10 logarithm of the ratio.

### `power_ratio_from_db`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:** `def power_ratio_from_db(level: float) -> float`. The form `power_ratio_from_db_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | none | A level in dB. | Finite. A negative level is allowed. |

**Result:** the power ratio, no unit.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the level is not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the ratio is too large for the float type. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.power_ratio_from_db(30.0), 6))
```

This prints:

```text
1000.0
```

**Method:** It computes 10 to the power of the level divided by 10.

### `amplitude_ratio_from_db`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:** `def amplitude_ratio_from_db(level: float) -> float`. The form `amplitude_ratio_from_db_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | none | A level in dB. | Finite. A negative level is allowed. |

**Result:** the amplitude ratio, no unit.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the level is not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the ratio is too large for the float type. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.amplitude_ratio_from_db(20.0), 6))
```

This prints:

```text
10.0
```

**Method:** It computes 10 to the power of the level divided by 20.

### `db_sum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:** `def db_sum(levels: Sequence[float]) -> float`. The form `db_sum_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | none | A list of levels in dB with the same reference. | At least one value. Each value is finite. A negative level is allowed. |

**Result:** the total level in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the list is empty or has a value that is not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.db_sum([90.0, 90.0]), 6))
```

This prints:

```text
93.0103
```

**Method:** It adds the energies of the levels and turns the sum back into dB.

### `db_mean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:** `def db_mean(levels: Sequence[float]) -> float`. The form `db_mean_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | none | A list of levels in dB with the same reference. | At least one value. Each value is finite. |

**Result:** the mean level in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the list is empty or has a value that is not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.db_mean([60.0, 70.0, 80.0]), 6))
```

This prints:

```text
75.682017
```

**Method:** It takes the mean of the energies of the levels and turns it back into dB.

### `db_difference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:** `def db_difference(total: float, background: float) -> float`. The form `db_difference_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `total` | `float` | none | The level of source and background together, in dB. | Finite. |
| `background` | `float` | none | The level of the background alone, in dB. | Finite. It must be lower than `total`. |

**Result:** the level of the source alone, in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: `total` is not greater than `background`. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.db_difference(70.0, 60.0), 6))
```

This prints:

```text
69.542425
```

**Method:** It subtracts the energy of the background from the energy of the total.

## Reverberation from a measured decay

### `speed_of_sound_air`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:** `def speed_of_sound_air(temperature: float) -> float`. The form `speed_of_sound_air_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | Air temperature in kelvin (K). | Finite and greater than 0. Add 273.15 to a Celsius value. |

**Result:** speed of sound in metres per second (m/s).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the temperature is not a finite number or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.speed_of_sound_air(293.15), 6))
```

This prints:

```text
343.236166
```

**Method:** It uses the ideal-gas rule for dry air.

### `air_density`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:** `def air_density(temperature: float, pressure: float) -> float`. The form `air_density_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | Air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `float` | Pa | Absolute air pressure in pascal (Pa). | Finite and greater than 0. Do not use gauge pressure. |

**Result:** density in kilograms per cubic metre (kg/m^3).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the temperature or the pressure is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.air_density(293.15, 101325.0), 6))
```

This prints:

```text
1.204089
```

**Method:** It uses the ideal-gas rule for dry air.

### `characteristic_impedance_air`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:** `def characteristic_impedance_air(temperature: float, pressure: float) -> float`. The form `characteristic_impedance_air_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | Air temperature in kelvin (K). | Finite and greater than 0. |
| `pressure` | `float` | Pa | Absolute air pressure in pascal (Pa). | Finite and greater than 0. |

**Result:** impedance in rayl (Pa s/m).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the temperature or the pressure is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.characteristic_impedance_air(293.15, 101325.0), 6))
```

This prints:

```text
413.286868
```

**Method:** It multiplies the air density by the speed of sound.

### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:** `def wavelength(speed: float, frequency: float) -> float`. The form `wavelength_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | `float` | none | Speed of sound in m/s. | Finite and greater than 0. |
| `frequency` | `float` | Hz | Frequency in Hz. | Finite and greater than 0. |

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the speed or the frequency is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.wavelength(343.0, 1000.0), 6))
```

This prints:

```text
0.343
```

**Method:** It divides the speed by the frequency.

## Frequency bands

### `molar_mass_humid_air`

- **In plain words:** Tells you the mass of one mole of humid air. You need it for the density and the sound speed of humid air.
- **Call:** `def molar_mass_humid_air(vapour_fraction: float) -> float`. The form `molar_mass_humid_air_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapour_fraction` | `float` | none | Share of water vapour in the air, as a mole fraction. | From 0 to 1. 0 is dry air. |

**Result:** the molar mass in kilograms per mole (kg/mol).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the vapour fraction is not finite or is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.molar_mass_humid_air(0.01), 6))
```

This prints:

```text
0.028855
```

**Method:** It uses the ideal-gas mixture of dry air and water vapour.

### `heat_capacity_ratio_humid_air`

- **In plain words:** Tells you the ratio of the two heat capacities of humid air. You need it to find how fast sound moves in humid air.
- **Call:** `def heat_capacity_ratio_humid_air(vapour_fraction: float) -> float`. The form `heat_capacity_ratio_humid_air_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapour_fraction` | `float` | none | Share of water vapour in the air, as a mole fraction. | From 0 to 1. 0 is dry air. |

**Result:** the heat capacity ratio, a number without a unit.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the vapour fraction is not finite or is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.heat_capacity_ratio_humid_air(0.01), 6))
```

This prints:

```text
1.399202
```

**Method:** It uses the ideal-gas mixture of dry air and water vapour.

### `speed_of_sound_humid_air`

- **In plain words:** Tells you how fast sound moves through humid air. Use it when the water in the air matters.
- **Call:** `def speed_of_sound_humid_air(temperature: float, vapour_fraction: float) -> float`. The form `speed_of_sound_humid_air_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | Air temperature. | Finite and greater than 0. Add 273.15 to a Celsius value. |
| `vapour_fraction` | `float` | none | Share of water vapour in the air, as a mole fraction. | From 0 to 1. 0 is dry air. |

**Result:** speed of sound in metres per second (m/s).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the temperature is not finite or is 0 or less, or the vapour fraction is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.speed_of_sound_humid_air(293.15, 0.01), 6))
```

This prints:

```text
343.788694
```

**Method:** It uses the ideal-gas mixture of dry air and water vapour.

### `humid_air_density`

- **In plain words:** Tells you how heavy a cubic metre of humid air is. Use it when the water in the air matters.
- **Call:** `def humid_air_density(temperature: float, pressure: float, vapour_fraction: float) -> float`. The form `humid_air_density_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | Air temperature. | Finite and greater than 0. |
| `pressure` | `float` | Pa | Absolute air pressure. | Finite and greater than 0. Do not use gauge pressure. |
| `vapour_fraction` | `float` | none | Share of water vapour in the air, as a mole fraction. | From 0 to 1. |

**Result:** density in kilograms per cubic metre (kg/m^3).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the temperature or the pressure is not finite or is 0 or less, or the vapour fraction is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.humid_air_density(293.15, 101325.0, 0.01), 6))
```

This prints:

```text
1.199537
```

**Method:** It uses the ideal-gas mixture of dry air and water vapour.

### `exact_centre_frequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:** `def exact_centre_frequency(fraction: int, index: int) -> float`. The form `exact_centre_frequency_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | The band size as a part of an octave. | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
| `index` | `int` | none | The band number. | Any whole number. Band 0 is at or near 1000 Hz. |

**Result:** the exact centre frequency in Hz.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `fraction` is 0. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the frequency is not finite or is too small for the float type. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.exact_centre_frequency(3, 3), 6))
```

This prints:

```text
1995.262315
```

**Method:** It uses the base-10 octave ratio from 1000 Hz.

### `band_edges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:** `def band_edges(fraction: int, index: int) -> Band`. The form `band_edges_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | The band size as a part of an octave. | A whole number of 1 or more. |
| `index` | `int` | none | The band number. | Any whole number. |

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

`Band` is a frozen object with three fields, all in Hz: `lower` (the lower edge), `centre` (the exact centre frequency) and `upper` (the upper edge).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `fraction` is 0. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: one value is not finite or is too small for the float type. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

band = ra.band_edges(3, 0)
print(round(band.lower, 3), round(band.centre, 3), round(band.upper, 3))
```

This prints:

```text
891.251 1000.0 1122.018
```

**Method:** It puts the edges half a band below and above the exact centre frequency.

### `band_index`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:** `def band_index(fraction: int, frequency: float) -> int`. The form `band_index_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | The band size as a part of an octave. | A whole number of 1 or more. |
| `frequency` | `float` | Hz | The frequency in Hz. | Finite and greater than 0. |

**Result:** the band number, a whole number.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `fraction` is 0, or the frequency is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the band number does not fit in a 32-bit whole number or an edge is not usable. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.band_index(3, 1000.0), 6))
```

This prints:

```text
0
```

**Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

## Decibel arithmetic

### `band_filter`

- **In plain words:** Designs a filter that lets only one frequency band pass. You can then filter a signal in that band.
- **Call:** `def band_filter(fraction: int, index: int, order: int, sample_rate: float, sos: array[float]) -> int`. The form `band_filter_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | Bands in one octave: 1 for octave, 3 for one-third octave. | Greater than 0. |
| `index` | `int` | none | Band number; 0 is the band at 1000 Hz. | A whole number. |
| `order` | `int` | none | Filter order: more sections cut the unwanted frequencies more. | From 1 to 4. |
| `sample_rate` | `float` | Hz | Samples each second of the signal to filter. | Finite and more than twice the upper edge of the band. |
| `sos` | `array[float]` | none | A writable `array('d')` that receives the filter, 6 numbers for each section. | At least `6 * order` values. |

**Result:** `int`: the number of sections written to `sos` (the same as `order`). Each section is 6 numbers: `b0, b1, b2, 1, a1, a2`.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `fraction` is 0, `order` is not 1 to 4, `sample_rate` is not finite, is 0 or less, or is too low for the band, or `sos` is too short. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the filter cannot be shown in the float type. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
sos = array('d', [0.0] * 24)

print((ra.band_filter(3, 0, 4, 48000.0, sos), round(sos[0], 6)))
```

This prints:

```text
(4, 0.0)
```

**Method:** It uses a bilinear transform of a Butterworth low-pass filter, with the band edges pre-warped.

### `sos_response_db`

- **In plain words:** Tells you how much a filter makes a frequency louder or quieter, in decibels. Use it to check a filter.
- **Call:** `def sos_response_db(sos: Sequence[float], frequency: float, sample_rate: float) -> float`. The form `sos_response_db_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | `Sequence[float]` | none | The filter sections, 6 numbers for each section (`b0, b1, b2, 1, a1, a2`). | A length that is a multiple of 6. An empty list gives 0 dB. |
| `frequency` | `float` | Hz | The frequency to test. | Finite, greater than 0 and below half of `sample_rate`. |
| `sample_rate` | `float` | Hz | Samples each second of the filter. | Finite and greater than 0. |

**Result:** the gain in decibels (dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the sections are not valid, or the frequency or the sample rate is not finite or is 0 or less, or the frequency is not below half of the sample rate. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the gain is 0 or is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
sos = array('d', [0.0] * 18)
count = ra.weighting_filter(0, 48000.0, sos)

print(round(ra.sos_response_db(sos[:count * 6], 1000.0, 48000.0), 6))
```

This prints:

```text
0.000344
```

**Method:** It multiplies the responses of the sections at the frequency.

### `sos_filter`

- **In plain words:** Filters a block of samples with a filter made of sections. You can call it again for the next block.
- **Call:** `def sos_filter(sos: Sequence[float], state: array[float], input: Sequence[float], out: array[float]) -> array[float]`. The form `sos_filter_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | `Sequence[float]` | none | The filter sections, 6 numbers for each section. | A length that is a multiple of 6. An empty list copies the input. |
| `state` | `array[float]` | none | A writable `array('d')` with 2 numbers for each section; the call updates it. | Start with zeros. Each value is finite. |
| `input` | `Sequence[float]` | none | The samples to filter. | Each value is finite. |
| `out` | `array[float]` | none | A writable `array('d')` that receives the result. | At least as long as `input`. |

**Result:** `array('d')`: the `out` array that you gave.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the sections are not valid, `state` is too short or not finite, `input` is not finite, or `out` is too short. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: a value overflows (`out` and `state` can be partly written). Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
sos = array('d', [0.0] * 18)
count = ra.weighting_filter(0, 48000.0, sos)
state = array('d', [0.0] * (2 * count))
out = array('d', [0.0] * 3)

print([round(v, 6) for v in list(ra.sos_filter(sos[:count * 6], state, [1.0, 0.0, 0.0], out))])
```

This prints:

```text
[0.234192, 0.494859, 0.266492]
```

**Method:** It uses second-order sections in transposed direct form II.

### `a_weighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:** `def a_weighting(frequency: float) -> float`. The form `a_weighting_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | `float` | Hz | Frequency in Hz (not radians for each second). | Finite and greater than 0. |

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the frequency is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.a_weighting(100.0), 6))
```

This prints:

```text
-19.142432
```

**Method:** It uses the standard A curve with four fixed pole frequencies.

### `c_weighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:** `def c_weighting(frequency: float) -> float`. The form `c_weighting_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | `float` | Hz | Frequency in Hz (not radians for each second). | Finite and greater than 0. |

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the frequency is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.c_weighting(100.0), 6))
```

This prints:

```text
-0.299538
```

**Method:** It uses the standard C curve with two fixed pole frequencies.

### `frequency_weighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:** `def frequency_weighting(weighting: int, frequency: float) -> float`. The form `frequency_weighting_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | `A`, `C` or `Z`. | None. |
| `frequency` | `float` | Hz | Frequency in Hz. | Finite and greater than 0. This is also true for Z. |

**Result:** the correction in dB. For Z it is exactly 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the frequency is not finite or is 0 or less, also for Z. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: for A and C, the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.frequency_weighting(0, 1000.0), 6))
```

This prints:

```text
0.000344
```

**Method:** It calls the A function, the C function or returns 0 for Z.

---

### `weighting_filter`

- **In plain words:** Designs the A or C frequency-weighting filter for your sample rate. Z gives no sections.
- **Call:** `def weighting_filter(weighting: int, sample_rate: float, sos: array[float]) -> int`. The form `weighting_filter_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | `0` for A, `1` for C, `2` for Z. | One of these 3 codes. |
| `sample_rate` | `float` | Hz | Samples each second of the signal to filter. | Finite and greater than 2000 for A and C. Z takes any value above 0. |
| `sos` | `array[float]` | none | A writable `array('d')` that receives the filter, 6 numbers for each section. | At least 18 values for A and 12 for C. |

**Result:** `int`: the number of sections written to `sos`: 3 for A, 2 for C and 0 for Z.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the code is not known, the sample rate is not valid, or `sos` is too short. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the filter cannot be shown in the float type. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
sos = array('d', [0.0] * 18)

print((ra.weighting_filter(0, 48000.0, sos), round(sos[0], 6)))
```

This prints:

```text
(3, 0.234192)
```

**Method:** It uses a bilinear transform of the weighting poles, with no pre-warping.

### `weighted_band_levels`

- **In plain words:** Adds the A, C or Z weighting to the level of each band of a spectrum. You get the weighted level of each band.
- **Call:** `def weighted_band_levels(weighting: int, fraction: int, first_index: int, band_levels: Sequence[float], out: array[float]) -> array[float]`. The form `weighted_band_levels_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | `0` for A, `1` for C, `2` for Z. | One of these 3 codes. |
| `fraction` | `int` | none | Bands in one octave: 1 for octave, 3 for one-third octave. | Greater than 0. |
| `first_index` | `int` | none | Band number of the first level; 0 is the band at 1000 Hz. | A whole number. |
| `band_levels` | `Sequence[float]` | dB | The level of each band, in rising band order. | Each value is finite. |
| `out` | `array[float]` | dB | A writable `array('d')` that receives the weighted levels. | At least as long as `band_levels`. |

**Result:** `array('d')`: the `out` array that you gave.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the code or `fraction` is not valid, a level is not finite, or `out` is too short. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: a centre frequency or a result cannot be shown in the float type. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
out = array('d', [0.0] * 3)

print([round(v, 6) for v in list(ra.weighted_band_levels(0, 1, 0, [60.0, 60.0, 60.0], out))])
```

This prints:

```text
[60.000344, 61.200286, 60.970222]
```

**Method:** It adds the weighting at the exact centre frequency of each band.

### `weighted_total_level`

- **In plain words:** Joins the weighted levels of all bands of a spectrum into one level, in decibels.
- **Call:** `def weighted_total_level(weighting: int, fraction: int, first_index: int, band_levels: Sequence[float]) -> float`. The form `weighted_total_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | `0` for A, `1` for C, `2` for Z. | One of these 3 codes. |
| `fraction` | `int` | none | Bands in one octave: 1 for octave, 3 for one-third octave. | Greater than 0. |
| `first_index` | `int` | none | Band number of the first level; 0 is the band at 1000 Hz. | A whole number. |
| `band_levels` | `Sequence[float]` | dB | The level of each band, in rising band order. | Each value is finite. |

**Result:** the total weighted level in decibels (dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the code or `fraction` is not valid, or a level is not finite. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: a centre frequency cannot be shown in the float type, or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.weighted_total_level(0, 1, 0, [60.0, 60.0, 60.0]), 6))
```

This prints:

```text
65.525156
```

**Method:** It weights each band, then adds the band energies.

### `equivalent_level`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:** `def equivalent_level(pressures: Sequence[float], reference: float) -> float`. The form `equivalent_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | none | Sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. A negative sample is allowed. |
| `reference` | `float` | none | The reference pressure, in the same unit. | Finite and greater than 0. |

**Result:** the level (Leq) in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `pressures` is empty or not finite, or `reference` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.equivalent_level([0.02, -0.02, 0.02, -0.02], 2e-5), 6))
```

This prints:

```text
60.0
```

**Method:** It takes the mean of the squared pressures and compares it to the squared reference.

### `exposure_level`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:** `def exposure_level(pressures: Sequence[float], sample_rate: float, reference: float) -> float`. The form `exposure_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | none | Sound pressure samples, in the same unit as `reference` (for example Pa). | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `reference` | `float` | none | The reference pressure, in the same unit. | Finite and greater than 0. |

**Result:** the sound exposure level (SEL) in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.exposure_level([0.02, -0.02, 0.02, -0.02], 4.0, 2e-5), 6))
```

This prints:

```text
60.0
```

**Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

### `exposure_level_from_leq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:** `def exposure_level_from_leq(leq: float, duration: float) -> float`. The form `exposure_level_from_leq_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `leq` | `float` | none | The average level in dB. | Finite. |
| `duration` | `float` | none | The time of the event in seconds. | Finite and greater than 0. |

**Result:** the sound exposure level in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `leq` is not finite, or `duration` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.exposure_level_from_leq(60.0, 100.0), 6))
```

This prints:

```text
80.0
```

**Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

### `exceedance_level`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:** `def exceedance_level(levels: Sequence[float], percent: float) -> float`. The form `exceedance_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | none | A list of measured levels in dB. | At least one value. Each value is finite. The function sorts this list in place, largest first. |
| `percent` | `float` | none | The percent of time, from 0 to 100. | Finite. Give 10 for 10 percent, not 0.1. |

**Result:** the level in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100. Fix: give inputs inside the limits of the table.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.exceedance_level([50.0, 60.0, 70.0, 80.0, 90.0], 10.0), 6))
```

This prints:

```text
90.0
```

**Method:** It sorts the levels and picks the one at the nearest rank.

## Wall sound insulation

### `exponential_mean_squares`

- **In plain words:** Tracks how the loudness of a sound signal changes over time with a Fast or a Slow time weighting.
- **Call:** `def exponential_mean_squares(pressures: Sequence[float], sample_rate: float, time_constant: float, out: array[float]) -> array[float]`. The form `exponential_mean_squares_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | The sound pressure samples. | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | Samples each second. | Finite and greater than 0. |
| `time_constant` | `float` | s | The time weighting: 0.125 for Fast, 1.0 for Slow. | Finite and greater than 0. |
| `out` | `array[float]` | Pa^2 | A writable `array('d')` that receives the mean squares. | At least as long as `pressures`. |

**Result:** `array('d')`: the `out` array that you gave. It holds one mean square (Pa^2) for each sample.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `pressures` is empty or not finite, `sample_rate` or `time_constant` is not finite or is 0 or less, or `out` is too short. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: a value is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
out = array('d', [0.0] * 4)

print([round(v, 6) for v in list(ra.exponential_mean_squares([1.0, 1.0, 1.0, 1.0], 8.0, 1.0, out))])
```

This prints:

```text
[0.117503, 0.221199, 0.312711, 0.393469]
```

**Method:** It uses a first-order exponential average of the squared pressure.

### `max_time_weighted_level`

- **In plain words:** Gives the highest level of a sound signal with a Fast or a Slow time weighting (Lmax).
- **Call:** `def max_time_weighted_level(pressures: Sequence[float], sample_rate: float, time_constant: float, reference: float) -> float`. The form `max_time_weighted_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | The sound pressure samples. | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | Samples each second. | Finite and greater than 0. |
| `time_constant` | `float` | s | The time weighting: 0.125 for Fast, 1.0 for Slow. | Finite and greater than 0. |
| `reference` | `float` | Pa | The reference pressure; use 2e-5 for air. | Finite and greater than 0. |

**Result:** the maximum time-weighted level in decibels (dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `pressures` is empty or not finite, or `sample_rate`, `time_constant` or `reference` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0 or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.max_time_weighted_level([1.0] * 8, 8.0, 1.0, 1.0), 6))
```

This prints:

```text
-1.992001
```

**Method:** It takes 10 log10 of the largest exponential mean square, divided by the reference squared.

### `peak_level`

- **In plain words:** Gives the level of the highest instant pressure in a signal (Lpeak). It uses no weighting.
- **Call:** `def peak_level(pressures: Sequence[float], reference: float) -> float`. The form `peak_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | The sound pressure samples. | At least one value. Each value is finite. |
| `reference` | `float` | Pa | The reference pressure; use 2e-5 for air. | Finite and greater than 0. |

**Result:** the peak level in decibels (dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `pressures` is empty or not finite, or `reference` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0 or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.peak_level([0.5, -10.0], 1.0), 6))
```

This prints:

```text
20.0
```

**Method:** It takes 20 log10 of the largest absolute pressure, divided by the reference.

### `daily_exposure_level`

- **In plain words:** Joins many periods of noise, each with its level and its length, into one exposure level.
- **Call:** `def daily_exposure_level(levels: Sequence[float], durations: Sequence[float], reference_duration: float) -> float`. The form `daily_exposure_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | The level of each period. | At least one value. Each value is finite. |
| `durations` | `Sequence[float]` | same unit as `reference_duration` | The length of each period. | As long as `levels`. Not negative. |
| `reference_duration` | `float` | same unit as `durations` | The length that the result refers to, for example 8 hours. | Finite and greater than 0. |

**Result:** the exposure level in decibels (dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: a list is empty, the lists have different lengths, or an input is not valid. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the total exposure is 0 or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.daily_exposure_level([85.0, 90.0], [4.0, 1.0], 8.0), 6))
```

This prints:

```text
84.519612
```

**Method:** It takes 10 log10 of the sum of duration times 10^(level/10), divided by the reference duration.

### `noise_dose`

- **In plain words:** Tells you what share of the allowed noise exposure you used, in percent. 100 percent is the limit.
- **Call:** `def noise_dose(levels: Sequence[float], durations: Sequence[float], criterion_level: float, criterion_duration: float, exchange_rate: float, threshold: float) -> float`. The form `noise_dose_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | The level of each period. | At least one value. Each value is finite. |
| `durations` | `Sequence[float]` | same unit as `criterion_duration` | The length of each period. | As long as `levels`. Not negative. |
| `criterion_level` | `float` | dB | The level that is allowed for the criterion duration, for example 85. | Finite. |
| `criterion_duration` | `float` | same unit as `durations` | The allowed time at the criterion level, for example 8 hours. | Finite and greater than 0. |
| `exchange_rate` | `float` | dB | The level increase that halves the allowed time, for example 3. | Finite and greater than 0. |
| `threshold` | `float` | dB | Periods below this level do not count. | Finite. |

**Result:** the dose in percent.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: a list is empty, the lists have different lengths, or an input is not valid. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: no period is at or above the threshold, the dose is 0, or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.noise_dose([85.0, 88.0], [4.0, 2.0], 85.0, 8.0, 3.0, 80.0), 6))
```

This prints:

```text
100.0
```

**Method:** It adds duration divided by allowed duration for each period, times 100.

### `allowed_duration`

- **In plain words:** Tells you how long a person can stay in a noise of one level before the dose reaches 100 percent.
- **Call:** `def allowed_duration(level: float, criterion_level: float, criterion_duration: float, exchange_rate: float) -> float`. The form `allowed_duration_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | dB | The noise level. | Finite. |
| `criterion_level` | `float` | dB | The level that is allowed for the criterion duration, for example 85. | Finite. |
| `criterion_duration` | `float` | any time unit | The allowed time at the criterion level, for example 8 hours. | Finite and greater than 0. |
| `exchange_rate` | `float` | dB | The level increase that halves the allowed time, for example 3. | Finite and greater than 0. |

**Result:** the allowed time, in the unit of `criterion_duration`.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the level is not finite, or the criterion duration or the exchange rate is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is 0 or is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.allowed_duration(88.0, 85.0, 8.0, 3.0), 6))
```

This prints:

```text
4.0
```

**Method:** It halves the criterion duration for each exchange rate of level above the criterion level.

### `dose_to_twa`

- **In plain words:** Turns a noise dose into the equal steady level for the criterion time (the time-weighted average).
- **Call:** `def dose_to_twa(dose: float, criterion_level: float, exchange_rate: float) -> float`. The form `dose_to_twa_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dose` | `float` | percent | The noise dose. | Finite and greater than 0. |
| `criterion_level` | `float` | dB | The level that gives a dose of 100 percent. | Finite. |
| `exchange_rate` | `float` | dB | The level increase that halves the allowed time, for example 3. | Finite and greater than 0. |

**Result:** the time-weighted average level in decibels (dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the dose is negative or an input is not finite, or the exchange rate is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the dose is 0 or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.dose_to_twa(100.0, 85.0, 3.0), 6))
```

This prints:

```text
85.0
```

**Method:** It adds exchange rate times log2 of dose divided by 100 to the criterion level.

### `schroeder_decay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:** `def schroeder_decay(impulse: Sequence[float], out: array[float]) -> array[float]`. The form `schroeder_decay_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | The impulse response, a list of samples. | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
| `out` | `array[float]` | none | An empty list for the result. | It must be as long as `impulse` or longer. |

**Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `impulse` is empty or has a value that is not finite, or `out` is too short. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
impulse = [0.5, 0.25, 0.125, 0.0625]
out = array('d', [0.0]) * len(impulse)

print([round(v, 6) for v in list(ra.schroeder_decay(impulse, out))])
```

This prints:

```text
[0.0, -6.071996, -12.304489, -19.294189]
```

**Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

### `decay_time`

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:** `def decay_time(impulse: Sequence[float], sample_rate: float, range: int, scratch: array[float]) -> float`. The form `decay_time_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `range` | `int` | dB | `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB). | None. |
| `scratch` | `array[float]` | none | A working list. | It must be as long as `impulse` or longer. |

**Result:** `float`: the reverberation time in seconds.

`DecayRange` is an integer enum. `DecayRange.EARLY_DECAY` is 0 (0 to -10 dB), `DecayRange.T20` is 1 (-5 to -25 dB) and `DecayRange.T30` is 2 (-5 to -35 dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
impulse = [0.98 ** n for n in range(1000)]
scratch = array('d', [0.0]) * len(impulse)

print(round(ra.decay_time(impulse, 1000.0, ra.DecayRange.T20, scratch), 6))
```

This prints:

```text
0.341922
```

**Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

### `decay_time_between`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:** `def decay_time_between(impulse: Sequence[float], sample_rate: float, start_db: float, end_db: float, scratch: array[float]) -> float`. The form `decay_time_between_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | The impulse response, a list of samples. | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `start_db` | `float` | none | The level where the fit starts, in dB. | Finite and 0 or less. |
| `end_db` | `float` | none | The level where the fit ends, in dB. | Finite and lower than `start_db`. |
| `scratch` | `array[float]` | none | A working list. | It must be as long as `impulse` or longer. |

**Result:** the reverberation time in seconds.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db`. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
impulse = [0.98 ** n for n in range(1000)]
scratch = array('d', [0.0]) * len(impulse)

print(round(ra.decay_time_between(impulse, 1000.0, -5.0, -25.0, scratch), 6))
```

This prints:

```text
0.341922
```

**Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

## Sound levels over time

### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:** `def clarity(impulse: Sequence[float], sample_rate: float, early_time: float) -> float`. The form `clarity_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `float` | none | The end of the early part, in seconds (not milliseconds). | Finite and greater than 0. |

**Result:** the clarity in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0, or the early or late part has no energy. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
impulse = [0.98 ** n for n in range(1000)]

print(round(ra.clarity(impulse, 1000.0, 0.05), 6))
```

This prints:

```text
8.156021
```

**Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:** `def definition(impulse: Sequence[float], sample_rate: float, early_time: float) -> float`. The form `definition_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | Samples each second, in Hz. | Finite and greater than 0. |
| `early_time` | `float` | none | The end of the early part, in seconds. | Finite and greater than 0. |

**Result:** a fraction from 0 to 1. It is not a percent.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
impulse = [0.98 ** n for n in range(1000)]

print(round(ra.definition(impulse, 1000.0, 0.05), 6))
```

This prints:

```text
0.86738
```

**Method:** It divides the early energy by the total energy.

### `centre_time`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:** `def centre_time(impulse: Sequence[float], sample_rate: float) -> float`. The form `centre_time_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | The impulse response, a list of samples. | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | Samples each second, in Hz. | Finite and greater than 0. |

**Result:** the centre time in seconds.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all samples are 0. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra
from array import array
impulse = [0.98 ** n for n in range(1000)]

print(round(ra.centre_time(impulse, 1000.0), 6))
```

This prints:

```text
0.024253
```

**Method:** It weights each sample time by the sample energy and divides by the total energy.

## Frequency weighting

### `absorption_area`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:** `def absorption_area(areas: Sequence[float], coefficients: Sequence[float]) -> float`. The form `absorption_area_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `areas` | `Sequence[float]` | none | The area of each surface, for example in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `Sequence[float]` | none | The absorption coefficient of each surface. | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

**Result:** the absorption area in the same unit as the areas (for example m^2).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the sum is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.absorption_area([50.0, 30.0], [0.1, 0.5]), 6))
```

This prints:

```text
20.0
```

**Method:** It multiplies each area by its coefficient and adds the results.

### `mean_absorption_coefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:** `def mean_absorption_coefficient(areas: Sequence[float], coefficients: Sequence[float]) -> float`. The form `mean_absorption_coefficient_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `areas` | `Sequence[float]` | none | The area of each surface, in one unit. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `Sequence[float]` | none | The absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |

**Result:** the mean coefficient, from 0 to 1, no unit.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the total area is 0 or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.mean_absorption_coefficient([50.0, 30.0], [0.1, 0.5]), 6))
```

This prints:

```text
0.25
```

**Method:** It divides the absorption area by the total area.

### `sabine_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:** `def sabine_reverberation_time(volume: float, absorption_area: float, speed: float, attenuation: float) -> float`. The form `sabine_reverberation_time_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | none | Room volume in m^3. | Finite and greater than 0. |
| `absorption_area` | `float` | none | Absorption area in m^2. | Finite and 0 or more. |
| `speed` | `float` | none | Speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `float` | none | How much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

**Result:** reverberation time in seconds.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: there is no absorption at all or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.sabine_reverberation_time(100.0, 20.0, 343.0, 0.0), 6))
```

This prints:

```text
0.805569
```

**Method:** It uses the Sabine formula.

### `eyring_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:** `def eyring_reverberation_time(volume: float, surface_area: float, mean_coefficient: float, speed: float, attenuation: float) -> float`. The form `eyring_reverberation_time_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | none | Room volume in m^3. | Finite and greater than 0. |
| `surface_area` | `float` | none | Total area of all room surfaces in m^2. | Finite and greater than 0. |
| `mean_coefficient` | `float` | none | Mean absorption coefficient. | Finite and from 0 to 1. |
| `speed` | `float` | none | Speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `float` | none | How much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: there is no absorption at all or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.eyring_reverberation_time(100.0, 130.0, 0.2, 343.0, 0.0), 6))
```

This prints:

```text
0.555399
```

**Method:** It uses the Eyring formula.

### `millington_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:** `def millington_reverberation_time(volume: float, areas: Sequence[float], coefficients: Sequence[float], speed: float, attenuation: float) -> float`. The form `millington_reverberation_time_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | none | Room volume in m^3. | Finite and greater than 0. |
| `areas` | `Sequence[float]` | none | The area of each surface in m^2. | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `Sequence[float]` | none | The absorption coefficient of each surface. | Same length as `areas`. Each value is finite and from 0 to 1. |
| `speed` | `float` | none | Speed of sound in m/s. | Finite and greater than 0. |
| `attenuation` | `float` | none | How much the air takes in, in 1/m. | Finite and 0 or more. Give 0 to ignore the air. |

**Result:** reverberation time in seconds.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.millington_reverberation_time(100.0, [50.0, 80.0], [0.1, 0.3], 343.0, 0.0), 6))
```

This prints:

```text
0.47664
```

**Method:** It uses the Millington formula, which adds one logarithm term for each surface.

## Clarity and definition

### `fitzroy_reverberation_time`

- **In plain words:** Gives the reverberation time of a box-shaped room whose wall pairs absorb different amounts.
- **Call:** `def fitzroy_reverberation_time(volume: float, areas: Sequence[float], coefficients: Sequence[float], speed: float) -> float`. The form `fitzroy_reverberation_time_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | The room volume. | Finite and greater than 0. |
| `areas` | `Sequence[float]` | m^2 | The area of each pair of walls, one for each axis. | Three values, each greater than 0. |
| `coefficients` | `Sequence[float]` | none | The mean absorption coefficient of each pair of walls. | Three values, each from 0 (not included) to 1. |
| `speed` | `float` | m/s | The speed of sound. | Finite and greater than 0. |

**Result:** the reverberation time in seconds (s).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, the lists do not have 3 values, or a value is out of range. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.fitzroy_reverberation_time(100.0, [40.0, 40.0, 40.0], [0.2, 0.2, 0.2], 343.0), 6))
```

This prints:

```text
0.601682
```

**Method:** It uses the Fitzroy formula.

### `sabine_absorption_area`

- **In plain words:** Gives the absorption area that a room needs to reach a given Sabine reverberation time.
- **Call:** `def sabine_absorption_area(volume: float, reverberation_time: float, speed: float, attenuation: float) -> float`. The form `sabine_absorption_area_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | The room volume. | Finite and greater than 0. |
| `reverberation_time` | `float` | s | The target reverberation time. | Finite and greater than 0. |
| `speed` | `float` | m/s | The speed of sound. | Finite and greater than 0. |
| `attenuation` | `float` | 1/m | The air attenuation; 0 leaves out the air. | Finite and 0 or more. |

**Result:** the absorption area in square metres (m^2).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, the volume, the time or the speed is 0 or less, or the attenuation is negative. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the air alone absorbs more than the target, or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.sabine_absorption_area(100.0, 1.0, 343.0, 0.0), 6))
```

This prints:

```text
16.111383
```

**Method:** It inverts the Sabine formula.

### `eyring_mean_coefficient`

- **In plain words:** Gives the mean absorption coefficient that a room needs to reach a given Eyring reverberation time.
- **Call:** `def eyring_mean_coefficient(volume: float, surface_area: float, reverberation_time: float, speed: float, attenuation: float) -> float`. The form `eyring_mean_coefficient_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | The room volume. | Finite and greater than 0. |
| `surface_area` | `float` | m^2 | The total surface area of the room. | Finite and greater than 0. |
| `reverberation_time` | `float` | s | The target reverberation time. | Finite and greater than 0. |
| `speed` | `float` | m/s | The speed of sound. | Finite and greater than 0. |
| `attenuation` | `float` | 1/m | The air attenuation; 0 leaves out the air. | Finite and 0 or more. |

**Result:** the mean absorption coefficient, a number without a unit.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, the volume, the area, the time or the speed is 0 or less, or the attenuation is negative. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the air alone absorbs more than the target, or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.eyring_mean_coefficient(100.0, 300.0, 1.0, 343.0, 0.0), 6))
```

This prints:

```text
0.052288
```

**Method:** It inverts the Eyring formula.

### `room_constant`

- **In plain words:** Gives the room constant. It shows how much a room absorbs sound in the diffuse field.
- **Call:** `def room_constant(absorption_area: float, mean_coefficient: float) -> float`. The form `room_constant_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `absorption_area` | `float` | m^2 | The total absorption area of the room. | Finite and greater than 0. |
| `mean_coefficient` | `float` | none | The mean absorption coefficient. | From 0 up to, but not including, 1. |

**Result:** the room constant in square metres (m^2).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: the area is not finite or is 0 or less, or the coefficient is outside 0 to 1 (1 is not allowed). Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result overflows. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.room_constant(40.0, 0.5), 6))
```

This prints:

```text
80.0
```

**Method:** It divides the absorption area by 1 minus the mean coefficient.

### `critical_distance`

- **In plain words:** Gives the distance from a sound source where the direct sound and the room sound are equally strong.
- **Call:** `def critical_distance(directivity: float, room_constant: float) -> float`. The form `critical_distance_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `directivity` | `float` | none | How much the source sends sound in one direction (1 for a source that sends sound equally in all directions). | Finite and greater than 0. |
| `room_constant` | `float` | m^2 | The room constant. | Finite and greater than 0. |

**Result:** the critical distance in metres (m).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.critical_distance(2.0, 80.0), 6))
```

This prints:

```text
1.784124
```

**Method:** It uses the square root of directivity times room constant divided by 16 pi.

### `direct_reverberant_level`

- **In plain words:** Gives the sound pressure level in a room at a distance from a source. It adds the direct sound and the room sound.
- **Call:** `def direct_reverberant_level(power_level: float, directivity: float, distance: float, room_constant: float) -> float`. The form `direct_reverberant_level_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power_level` | `float` | dB | The sound power level of the source. | Finite. |
| `directivity` | `float` | none | How much the source sends sound in one direction. | Finite and greater than 0. |
| `distance` | `float` | m | The distance from the source. | Finite and greater than 0. |
| `room_constant` | `float` | m^2 | The room constant. | Finite and greater than 0. |

**Result:** the level in decibels (dB).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, or an input other than `power_level` is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.direct_reverberant_level(90.0, 2.0, 2.0, 80.0), 6))
```

This prints:

```text
79.532219
```

**Method:** It uses the Hopkins-Stryker formula: power level plus 10 log10 of the sum of the direct and the room terms.

### `schroeder_frequency`

- **In plain words:** Gives the frequency above which a room acts as a diffuse sound field.
- **Call:** `def schroeder_frequency(reverberation_time: float, volume: float, speed: float) -> float`. The form `schroeder_frequency_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `reverberation_time` | `float` | s | The reverberation time of the room. | Finite and greater than 0. |
| `volume` | `float` | m^3 | The room volume. | Finite and greater than 0. |
| `speed` | `float` | m/s | The speed of sound. | Finite and greater than 0. |

**Result:** the Schroeder frequency in hertz (Hz).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.schroeder_frequency(1.0, 100.0, 343.0), 6))
```

This prints:

```text
209.31644
```

**Method:** It uses the square root of speed cubed times the reverberation time, divided by 4 ln(10) times the volume.

### `rectangular_mode_frequency`

- **In plain words:** Gives the frequency of one sound mode (a standing wave) of a box-shaped room.
- **Call:** `def rectangular_mode_frequency(lengths: Sequence[float], orders: Sequence[int], speed: float) -> float`. The form `rectangular_mode_frequency_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lengths` | `Sequence[float]` | m | The three lengths of the room. | Three values, each finite and greater than 0. |
| `orders` | `Sequence[int]` | none | The mode number along each length. | Three whole numbers, 0 or more. Not all 0. |
| `speed` | `float` | m/s | The speed of sound. | Finite and greater than 0. |

**Result:** the mode frequency in hertz (Hz).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: a length or the speed is not valid. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: all orders are 0 or the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.rectangular_mode_frequency([5.0, 4.0, 3.0], [1, 0, 0], 340.0), 6))
```

This prints:

```text
34.0
```

**Method:** It uses half the speed times the square root of the sum of (order divided by length) squared.

### `mode_count`

- **In plain words:** Estimates how many sound modes a room has up to a frequency.
- **Call:** `def mode_count(volume: float, area: float, edge_length: float, frequency: float, speed: float) -> float`. The form `mode_count_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | The room volume. | Finite and greater than 0. |
| `area` | `float` | m^2 | The total surface area of the room. | Finite and greater than 0. |
| `edge_length` | `float` | m | The total length of all edges of the room. | Finite and greater than 0. |
| `frequency` | `float` | Hz | The top frequency. | Finite and greater than 0. |
| `speed` | `float` | m/s | The speed of sound. | Finite and greater than 0. |

**Result:** the estimated number of modes, a number without a unit.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.mode_count(105.0, 142.0, 60.0, 500.0, 343.0), 6))
```

This prints:

```text
1610.325836
```

**Method:** It uses the Weyl formula, with a volume term, a surface term and an edge term.

### `modal_density`

- **In plain words:** Estimates how many sound modes a room has for each hertz, at a frequency.
- **Call:** `def modal_density(volume: float, area: float, edge_length: float, frequency: float, speed: float) -> float`. The form `modal_density_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | The room volume. | Finite and greater than 0. |
| `area` | `float` | m^2 | The total surface area of the room. | Finite and greater than 0. |
| `edge_length` | `float` | m | The total length of all edges of the room. | Finite and greater than 0. |
| `frequency` | `float` | Hz | The frequency. | Finite and greater than 0. |
| `speed` | `float` | m/s | The speed of sound. | Finite and greater than 0. |

**Result:** the number of modes for each hertz (1/Hz).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.modal_density(105.0, 142.0, 60.0, 500.0, 343.0), 6))
```

This prints:

```text
9.144243
```

**Method:** It uses the Weyl formula for the modal density (the slope of the mode count).

### `mean_free_path`

- **In plain words:** Gives the mean distance that a sound ray travels between two wall hits.
- **Call:** `def mean_free_path(volume: float, area: float) -> float`. The form `mean_free_path_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | The room volume. | Finite and greater than 0. |
| `area` | `float` | m^2 | The total surface area of the room. | Finite and greater than 0. |

**Result:** the mean free path in metres (m).

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not finite. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.mean_free_path(100.0, 80.0), 6))
```

This prints:

```text
5.0
```

**Method:** It divides 4 times the volume by the surface area.

### `mass_law_normal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:** `def mass_law_normal(surface_mass: float, frequency: float, impedance: float) -> float`. The form `mass_law_normal_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_mass` | `float` | none | Mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | `float` | Hz | Frequency in Hz. | Finite and greater than 0. |
| `impedance` | `float` | none | Impedance of the air in rayl. | Finite and greater than 0. |

**Result:** transmission loss in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0 or less. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: an inner value or the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.mass_law_normal(10.0, 1000.0, 413.0), 6))
```

This prints:

```text
37.624747
```

**Method:** It uses the mass law for a limp wall at normal incidence.

### `mass_law_diffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:** `def mass_law_diffuse(surface_mass: float, frequency: float, impedance: float, limit_angle: float) -> float`. The form `mass_law_diffuse_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_mass` | `float` | none | Mass of the wall for each square metre, in kg/m^2. | Finite and greater than 0. |
| `frequency` | `float` | Hz | Frequency in Hz. | Finite and greater than 0. |
| `impedance` | `float` | none | Impedance of the air in rayl. | Finite and greater than 0. |
| `limit_angle` | `float` | none | The largest angle of the sound to the wall, in radians (not degrees). | Finite, greater than 0 and at most pi/2. |

**Result:** transmission loss in dB.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0 or less, or the angle is above pi/2. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: an inner value or the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.mass_law_diffuse(10.0, 1000.0, 413.0, 1.3), 6))
```

This prints:

```text
33.093682
```

**Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

### `critical_frequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:** `def critical_frequency(speed: float, thickness: float, young_modulus: float, density: float, poisson_ratio: float) -> float`. The form `critical_frequency_f32` does the same with 32-bit floats.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | `float` | none | Speed of sound in the air, in m/s. | Finite and greater than 0. |
| `thickness` | `float` | none | Plate thickness in metres (not millimetres). | Finite and greater than 0. |
| `young_modulus` | `float` | Pa | Stiffness of the material in pascal (Pa). | Finite and greater than 0. |
| `density` | `float` | none | Density of the material in kg/m^3. | Finite and greater than 0. |
| `poisson_ratio` | `float` | none | How much the material gets thinner when you stretch it. | No unit. Finite, from 0 up to but not including 1. |

**Result:** the critical frequency in Hz.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1. Fix: give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not a finite number. Fix: change the inputs so that the result exists.

**Example:**

```python
import pyrmathacoustics as ra

print(round(ra.critical_frequency(343.0, 0.012, 3.0e9, 800.0, 0.3), 6))
```

This prints:

```text
2662.703511
```

**Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

## Room absorption and reverberation time

## Errors

A failed call raises a subclass of `AcousticsError`. These are the classes:

- `InvalidInputError` (also a `ValueError`): an input is not valid.
- `NoValueError` (also an `ArithmeticError`): the result does not exist for these inputs.
- `NullPointerError` (also a `ValueError`): an input was missing.
- `PanicError` (also a `RuntimeError`): the library stopped on an internal fault.
- `UnknownError`: the error has no other class.

The error object has these attributes: `status` (the error code), `kind`, `kind_name`, `name` (the input that is bad), `reason` (a sentence), `position` (the place in a list, or `None`), `expected`, `found`, `index`, `expected_value` and `found_value`.

```python
import pyrmathacoustics as ra

try:
    ra.db_sum([])
except ra.InvalidInputError as error:
    print(type(error).__name__, error.name, error.kind_name, error.position)
```

This prints:

```text
InvalidInputError levels invalid_input 0
```

A value of a wrong type raises a Python error before the call: for example `ctypes.ArgumentError`.
`LibraryNotFoundError` (an `OSError`) means that the package found no compiled library. Read the [Python document](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python.md) for this case.

## Number types

- A function with no suffix calculates in 64-bit floats. Give it Python numbers.
- A function with the `_f32` suffix calculates in 32-bit floats.
- An input list can be any sequence of numbers, for example a `list` or an `array.array`.
- An output or working list must be writable. Use `array.array("d")` for 64-bit functions and `array.array("f")` for `_f32` functions.

## Accuracy

Each row is one set of inputs. The test compares the result with a value that mpmath calculates with 60 digits. A row passes when its error is below the limit of its function. The error unit is the rounding step of the float type, times the size of the row.

- 64-bit floats: the largest error was 14.563 units (function `band_edges`). The limit of that function is 64.0 units.
- 32-bit floats: the largest error was 33.236 units (function `band_edges`). The limit of that function is 256.0 units.



The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json) lists what was compared.
It covers 35 functions, with 1,072 rows for 64-bit floats and 1,063 rows for 32-bit floats.
This check covers the test rows. It does not guarantee the result for every input.

## Release notes

This list shows what changed for a user of Python, newest first. Read the [full changelog](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

### Python 0.1.1 (2026-12-10)

First release on PyPI as `pyrmathacoustics`.

- All 35 functions, for Python numbers and lists.
- Errors come back as Python exceptions.

## Help

To ask a question or to report a fault, open an issue on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
