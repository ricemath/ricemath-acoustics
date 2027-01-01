# pyrmathacoustics

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

Acoustics is the study of sound. This library does the sound math for you.
It turns numbers about sound into answers. Examples are how loud a sound is, how long an echo lasts in a room, and how much sound a wall stops.
People who build rooms, measure noise or write audio software use it. So do students.
For example, you want to know how long sound rings in a classroom. You give the library the room volume and the surface areas with their absorption values. The library tells you the reverberation time in seconds.
The library works with plain numbers. It does not read audio files or draw graphs.
Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

## Install

```sh
pip install pyrmathacoustics
```

The package needs Python 3.11 or later.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux_2_28 and musllinux_1_2).
- macOS x86_64 and arm64.
- Windows AMD64.

A wheel has no dependency. You do not need Rust.
Then add this line to your program: `import pyrmathacoustics as ra`.

For more data, read the [install guide](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python-notes.md). The [Python document](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python.md) also tells how the package works inside.

Packages by platform:

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with Python 3.11 or later | abi3 wheels | on PyPI |
| Any platform that has Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.13t and 3.14t | wheels with the feature `free-threaded` | built, not on PyPI yet |

## Quick start

This program adds two sources of 90 dB.
Then it calculates the speed of sound, a one-third-octave band and a Sabine reverberation time.
It prints:

```python
import pyrmathacoustics as ra
```

```text
```

This program shows an error. A temperature below 0 K has no meaning, so the call raises an exception. The program prints:

```python
import pyrmathacoustics as ra

try:
    ra.speed_of_sound_air(-5.0)
except ra.InvalidInputError as error:
    print("kind:", error.kind_name)
    print("input:", error.name)
    print("reason:", error.reason)
```

```text
kind: invalid_input
input: temperature
reason: must be finite and greater than 0
```

## Functions

Units are SI. Each function also has an `_f32` form, for example `db_sum_f32`, that calculates in 32-bit floats. See [Number types](#number-types).
In the tables, `float` means a Python number. A level of a sound is in dB.

| Function | Group |
| --- | --- |
| [`db_from_power_ratio`](#db_from_power_ratio) | Decibels |
| [`db_from_amplitude_ratio`](#db_from_amplitude_ratio) | Decibels |
| [`power_ratio_from_db`](#power_ratio_from_db) | Decibels |
| [`amplitude_ratio_from_db`](#amplitude_ratio_from_db) | Decibels |
| [`db_sum`](#db_sum) | Decibels |
| [`db_mean`](#db_mean) | Decibels |
| [`db_difference`](#db_difference) | Decibels |
| [`speed_of_sound_air`](#speed_of_sound_air) | Dry air and wavelength |
| [`air_density`](#air_density) | Dry air and wavelength |
| [`characteristic_impedance_air`](#characteristic_impedance_air) | Dry air and wavelength |
| [`wavelength`](#wavelength) | Dry air and wavelength |
| [`molar_mass_humid_air`](#molar_mass_humid_air) | Humid air |
| [`heat_capacity_ratio_humid_air`](#heat_capacity_ratio_humid_air) | Humid air |
| [`speed_of_sound_humid_air`](#speed_of_sound_humid_air) | Humid air |
| [`humid_air_density`](#humid_air_density) | Humid air |
| [`exact_centre_frequency`](#exact_centre_frequency) | Frequency bands and filters |
| [`band_edges`](#band_edges) | Frequency bands and filters |
| [`band_index`](#band_index) | Frequency bands and filters |
| [`band_filter`](#band_filter) | Frequency bands and filters |
| [`sos_filter`](#sos_filter) | Frequency bands and filters |
| [`sos_response_db`](#sos_response_db) | Frequency bands and filters |
| [`a_weighting`](#a_weighting) | Frequency weightings |
| [`c_weighting`](#c_weighting) | Frequency weightings |
| [`frequency_weighting`](#frequency_weighting) | Frequency weightings |
| [`weighting_filter`](#weighting_filter) | Frequency weightings |
| [`weighted_band_levels`](#weighted_band_levels) | Frequency weightings |
| [`weighted_total_level`](#weighted_total_level) | Frequency weightings |
| [`equivalent_level`](#equivalent_level) | Sound levels |
| [`exposure_level`](#exposure_level) | Sound levels |
| [`exposure_level_from_leq`](#exposure_level_from_leq) | Sound levels |
| [`exceedance_level`](#exceedance_level) | Sound levels |
| [`exponential_mean_squares`](#exponential_mean_squares) | Sound levels |
| [`max_time_weighted_level`](#max_time_weighted_level) | Sound levels |
| [`peak_level`](#peak_level) | Sound levels |
| [`highest_band_index`](#highest_band_index) | Recordings and loudness |
| [`calibration_factor`](#calibration_factor) | Recordings and loudness |
| [`calibration_level_u`](#calibration_level_u) | Recordings and loudness |
| [`band_bank_design`](#band_bank_design) | Recordings and loudness |
| [`band_bank_accumulate`](#band_bank_accumulate) | Recordings and loudness |
| [`band_bank_levels`](#band_bank_levels) | Recordings and loudness |
| [`recording_band_levels`](#recording_band_levels) | Recordings and loudness |
| [`weighted_energy_accumulate`](#weighted_energy_accumulate) | Recordings and loudness |
| [`recording_total_level`](#recording_total_level) | Recordings and loudness |
| [`recording_level_series`](#recording_level_series) | Recordings and loudness |
| [`channel_weights`](#channel_weights) | Recordings and loudness |
| [`k_weighting_design`](#k_weighting_design) | Recordings and loudness |
| [`segment_length`](#segment_length) | Recordings and loudness |
| [`segment_powers`](#segment_powers) | Recordings and loudness |
| [`loudness_from_power`](#loudness_from_power) | Recordings and loudness |
| [`loudness_from_power_u`](#loudness_from_power_u) | Recordings and loudness |
| [`windowed_loudness`](#windowed_loudness) | Recordings and loudness |
| [`momentary_loudness_series`](#momentary_loudness_series) | Recordings and loudness |
| [`short_term_loudness_series`](#short_term_loudness_series) | Recordings and loudness |
| [`integrated_loudness`](#integrated_loudness) | Recordings and loudness |
| [`programme_loudness`](#programme_loudness) | Recordings and loudness |
| [`level_sum_and_distance`](#level_sum_and_distance) | Levels and distance |
| [`daily_exposure_level`](#daily_exposure_level) | Noise exposure |
| [`noise_dose`](#noise_dose) | Noise exposure |
| [`allowed_duration`](#allowed_duration) | Noise exposure |
| [`dose_to_twa`](#dose_to_twa) | Noise exposure |
| [`schroeder_decay`](#schroeder_decay) | Room impulse responses |
| [`decay_time`](#decay_time) (withdrawn, see [WITHDRAWN.md](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/WITHDRAWN.md)) | Room impulse responses |
| [`decay_time_between`](#decay_time_between) | Room impulse responses |
| [`clarity`](#clarity) | Room impulse responses |
| [`definition`](#definition) | Room impulse responses |
| [`centre_time`](#centre_time) | Room impulse responses |
| [`absorption_area`](#absorption_area) | Room absorption and reverberation |
| [`mean_absorption_coefficient`](#mean_absorption_coefficient) | Room absorption and reverberation |
| [`sabine_reverberation_time`](#sabine_reverberation_time) | Room absorption and reverberation |
| [`eyring_reverberation_time`](#eyring_reverberation_time) | Room absorption and reverberation |
| [`millington_reverberation_time`](#millington_reverberation_time) | Room absorption and reverberation |
| [`fitzroy_reverberation_time`](#fitzroy_reverberation_time) | Room absorption and reverberation |
| [`sabine_absorption_area`](#sabine_absorption_area) | Room absorption and reverberation |
| [`eyring_mean_coefficient`](#eyring_mean_coefficient) | Room absorption and reverberation |
| [`room_constant`](#room_constant) | Room sound field and modes |
| [`critical_distance`](#critical_distance) | Room sound field and modes |
| [`direct_reverberant_level`](#direct_reverberant_level) | Room sound field and modes |
| [`schroeder_frequency`](#schroeder_frequency) | Room sound field and modes |
| [`rectangular_mode_frequency`](#rectangular_mode_frequency) | Room sound field and modes |
| [`mode_count`](#mode_count) | Room sound field and modes |
| [`modal_density`](#modal_density) | Room sound field and modes |
| [`mean_free_path`](#mean_free_path) | Room sound field and modes |
| [`mass_law_normal`](#mass_law_normal) | Partitions |
| [`mass_law_diffuse`](#mass_law_diffuse) | Partitions |
| [`critical_frequency`](#critical_frequency) | Partitions |

A `Band` result has three fields, all in Hz: `lower`, `centre` and `upper`. `DecayRange` is an enum with the values `EARLY_DECAY` (0), `T20` (1) and `T30` (2).

### `db_from_power_ratio`

- **In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.
- **Call:** `def db_from_power_ratio(ratio: float) -> float`
- **Also:** `db_from_power_ratio_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | `float` | none | power divided by the reference power | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** `float`, the level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the ratio is negative or not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the ratio is 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.db_from_power_ratio(2.0):.3f} dB")
```

```text
3.010 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the ratio.


### `db_from_amplitude_ratio`

- **In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.
- **Call:** `def db_from_amplitude_ratio(ratio: float) -> float`
- **Also:** `db_from_amplitude_ratio_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ratio` | `float` | none | amplitude divided by the reference amplitude | No unit. Finite and 0 or more. 0 gives no value. |

- **Result:** `float`, the level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the ratio is negative or not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the ratio is 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.db_from_amplitude_ratio(2.0):.3f} dB")
```

```text
6.021 dB
```

- **Method:** It computes 20 times the base-10 logarithm of the ratio.


### `power_ratio_from_db`

- **In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.
- **Call:** `def power_ratio_from_db(level: float) -> float`
- **Also:** `power_ratio_from_db_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | dB | a level in dB | Finite. A negative level is allowed. |

- **Result:** `float`, the power ratio, no unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the level is not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the ratio is too large for the float type. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.power_ratio_from_db(3.0):.3f}")
```

```text
1.995
```

- **Method:** It computes 10 to the power of the level divided by 10.


### `amplitude_ratio_from_db`

- **In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.
- **Call:** `def amplitude_ratio_from_db(level: float) -> float`
- **Also:** `amplitude_ratio_from_db_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | dB | a level in dB | Finite. A negative level is allowed. |

- **Result:** `float`, the amplitude ratio, no unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the level is not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the ratio is too large for the float type. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.amplitude_ratio_from_db(6.0):.3f}")
```

```text
1.995
```

- **Method:** It computes 10 to the power of the level divided by 20.


### `db_sum`

- **In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.
- **Call:** `def db_sum(levels: Sequence[float]) -> float`
- **Also:** `db_sum_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | a list of levels in dB with the same reference | At least one value. Each value is finite. A negative level is allowed. |

- **Result:** `float`, the total level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the list is empty or has a value that is not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.db_sum([60.0, 60.0]):.2f} dB")
```

```text
63.01 dB
```

- **Method:** It adds the energies of the levels and turns the sum back into dB.


### `db_mean`

- **In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.
- **Call:** `def db_mean(levels: Sequence[float]) -> float`
- **Also:** `db_mean_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | a list of levels in dB with the same reference | At least one value. Each value is finite. |

- **Result:** `float`, the mean level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the list is empty or has a value that is not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.db_mean([60.0, 70.0]):.2f} dB")
```

```text
67.40 dB
```

- **Method:** It takes the mean of the energies of the levels and turns it back into dB.


### `db_difference`

- **In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.
- **Call:** `def db_difference(total: float, background: float) -> float`
- **Also:** `db_difference_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `total` | `float` | dB | the level of source and background together, in dB | Finite. |
| `background` | `float` | dB | the level of the background alone, in dB | Finite. It must be lower than `total`. |

- **Result:** `float`, the level of the source alone, in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): `total` is not greater than `background`. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.db_difference(70.0, 60.0):.2f} dB")
```

```text
69.54 dB
```

- **Method:** It subtracts the energy of the background from the energy of the total.


### `speed_of_sound_air`

- **In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.
- **Call:** `def speed_of_sound_air(temperature: float) -> float`
- **Also:** `speed_of_sound_air_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | air temperature in kelvin (K) | Finite and greater than 0. Add 273.15 to a Celsius value. |

- **Result:** `float`, speed of sound in metres per second (m/s).
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the temperature is not a finite number or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.speed_of_sound_air(293.15):.2f} m/s")
```

```text
343.24 m/s
```

- **Method:** It uses the ideal-gas rule for dry air.


### `air_density`

- **In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.
- **Call:** `def air_density(temperature: float, pressure: float) -> float`
- **Also:** `air_density_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | air temperature in kelvin (K) | Finite and greater than 0. |
| `pressure` | `float` | Pa | absolute air pressure in pascal (Pa) | Finite and greater than 0. Do not use gauge pressure. |

- **Result:** `float`, density in kilograms per cubic metre (kg/m^3).
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the temperature or the pressure is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.air_density(293.15, 101325.0):.4f} kg/m^3")
```

```text
1.2041 kg/m^3
```

- **Method:** It uses the ideal-gas rule for dry air.


### `characteristic_impedance_air`

- **In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.
- **Call:** `def characteristic_impedance_air(temperature: float, pressure: float) -> float`
- **Also:** `characteristic_impedance_air_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | air temperature in kelvin (K) | Finite and greater than 0. |
| `pressure` | `float` | Pa | absolute air pressure in pascal (Pa) | Finite and greater than 0. |

- **Result:** `float`, impedance in rayl (Pa s/m).
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the temperature or the pressure is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.characteristic_impedance_air(293.15, 101325.0):.1f} rayl")
```

```text
413.3 rayl
```

- **Method:** It multiplies the air density by the speed of sound.


### `wavelength`

- **In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.
- **Call:** `def wavelength(speed: float, frequency: float) -> float`
- **Also:** `wavelength_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |
| `frequency` | `float` | Hz | frequency in Hz | Finite and greater than 0. |

- **Result:** `float`, wavelength in metres (m) when the inputs are in m/s and Hz.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the speed or the frequency is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.wavelength(343.0, 1000.0):.3f} m")
```

```text
0.343 m
```

- **Method:** It divides the speed by the frequency.


### `molar_mass_humid_air`

- **In plain words:** Tells you the mass of one mole of humid air. Humid air is dry air with some water vapour.
- **Call:** `def molar_mass_humid_air(vapour_fraction: float) -> float`
- **Also:** `molar_mass_humid_air_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapour_fraction` | `float` | none | the share of water vapour in the air, as a mole fraction | Finite, from 0 to 1. |

- **Result:** `float`, molar mass in kg/mol.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `vapour_fraction` is not finite or is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.molar_mass_humid_air(0.01):.6f} kg/mol")
```

```text
0.028855 kg/mol
```

- **Method:** It mixes the molar masses of dry air and water vapour in the ratio of the vapour fraction.


### `heat_capacity_ratio_humid_air`

- **In plain words:** Tells you how air heats up when you squeeze it fast, as a number without unit. You need it to find the speed of sound in humid air.
- **Call:** `def heat_capacity_ratio_humid_air(vapour_fraction: float) -> float`
- **Also:** `heat_capacity_ratio_humid_air_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vapour_fraction` | `float` | none | the share of water vapour in the air, as a mole fraction | Finite, from 0 to 1. |

- **Result:** `float`, the heat capacity ratio. It has no unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `vapour_fraction` is not finite or is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.heat_capacity_ratio_humid_air(0.01):.4f}")
```

```text
1.3992
```

- **Method:** It uses the ideal-gas mixture formula gamma = 1 + 2/(5 + h), with h the vapour fraction.


### `speed_of_sound_humid_air`

- **In plain words:** Tells you how fast sound moves through humid air. Water vapour makes the air a little lighter, so sound is a little faster.
- **Call:** `def speed_of_sound_humid_air(temperature: float, vapour_fraction: float) -> float`
- **Also:** `speed_of_sound_humid_air_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | air temperature in kelvin | Finite and greater than 0. |
| `vapour_fraction` | `float` | none | the share of water vapour in the air, as a mole fraction | Finite, from 0 to 1. |

- **Result:** `float`, speed of sound in m/s.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `temperature` is not finite or is 0 or less, or `vapour_fraction` is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.speed_of_sound_humid_air(293.15, 0.01):.2f} m/s")
```

```text
343.79 m/s
```

- **Method:** It treats humid air as an ideal-gas mixture: c = sqrt(gamma R T / M).


### `humid_air_density`

- **In plain words:** Tells you how heavy a cubic metre of humid air is. Humid air is lighter than dry air at the same temperature and pressure.
- **Call:** `def humid_air_density(temperature: float, pressure: float, vapour_fraction: float) -> float`
- **Also:** `humid_air_density_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `temperature` | `float` | K | air temperature in kelvin | Finite and greater than 0. |
| `pressure` | `float` | Pa | absolute air pressure in pascal | Finite and greater than 0. |
| `vapour_fraction` | `float` | none | the share of water vapour in the air, as a mole fraction | Finite, from 0 to 1. |

- **Result:** `float`, density in kg/m^3.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `temperature` or `pressure` is not finite or is 0 or less, or `vapour_fraction` is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.humid_air_density(293.15, 101325.0, 0.01):.4f} kg/m^3")
```

```text
1.1995 kg/m^3
```

- **Method:** It treats humid air as an ideal-gas mixture: rho = p M / (R T).


### `exact_centre_frequency`

- **In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.
- **Call:** `def exact_centre_frequency(fraction: int, index: int) -> float`
- **Also:** `exact_centre_frequency_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | the band size as a part of an octave | 1 is an octave, 3 is a third octave. A whole number of 1 or more. |
| `index` | `int` | none | the band number | Any whole number. Band 0 is at or near 1000 Hz. |

- **Result:** `float`, the exact centre frequency in Hz.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `fraction` is 0. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the frequency is not finite or is too small for the float type. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.exact_centre_frequency(3, 3):.2f} Hz")
```

```text
1995.26 Hz
```

- **Method:** It uses the base-10 octave ratio from 1000 Hz.


### `band_edges`

- **In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.
- **Call:** `def band_edges(fraction: int, index: int) -> Band`
- **Also:** `band_edges_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `index` | `int` | none | the band number | Any whole number. |

- **Result:** a `Band` object with three floats in Hz: `lower`, `centre` and `upper`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `fraction` is 0. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): one value is not finite or is too small for the float type. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

band = ra.band_edges(3, 0)
print(f"{band.lower:.1f} {band.centre:.1f} {band.upper:.1f}")
```

```text
891.3 1000.0 1122.0
```

- **Method:** It puts the edges half a band below and above the exact centre frequency.


### `band_index`

- **In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.
- **Call:** `def band_index(fraction: int, frequency: float) -> int`
- **Also:** `band_index_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `frequency` | `float` | Hz | the frequency in Hz | Finite and greater than 0. |

- **Result:** `int`, the band number.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `fraction` is 0, or the frequency is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the band number does not fit in a 32-bit whole number or an edge is not usable. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(ra.band_index(3, 1000.0))
```

```text
0
```

- **Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.


### `band_filter`

- **In plain words:** Designs a filter that lets one band of frequencies pass and blocks the others. You use it to split a sound signal into bands.
- **Call:** `def band_filter(fraction: int, index: int, order: int, sample_rate: float, sos: array[float]) -> int`
- **Also:** `band_filter_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `index` | `int` | none | the band number | Any whole number. |
| `order` | `int` | none | the filter order, which sets how sharp the band edges are | A whole number from 1 to 4. |
| `sample_rate` | `float` | Hz | samples each second of the signal to filter | Finite and greater than twice the upper band edge. |
| `sos` | `array[float]` | none | an `array.array("d")` that receives the filter, 6 numbers for each section | At least 6 times `order` values. |

- **Result:** `int`, the number of sections written to `sos`. `sos` holds the filter as second-order sections.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits, or `sos` is too short. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): a result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

sos = array("d", [0.0] * 24)
sections = ra.band_filter(3, 0, 2, 48000.0, sos)
print(sections, f"{sos[0]:.6f}")
```

```text
2 0.000223
```

- **Method:** It is a Butterworth band-pass filter, made with the bilinear transform and written as second-order sections.


### `sos_filter`

- **In plain words:** Runs a signal through a filter made of second-order sections. You can call it again with the next part of a long signal, and the filter state carries on.
- **Call:** `def sos_filter(sos: Sequence[float], state: array[float], input: Sequence[float], out: array[float]) -> array[float]`
- **Also:** `sos_filter_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | `Sequence[float]` | none | the filter, 6 numbers for each section | A multiple of 6 values. Each value is finite. |
| `state` | `array[float]` | none | an `array.array("d")` with 2 working values for each section | At least 2 times the number of sections. Start with zeros. |
| `input` | `Sequence[float]` | none | the signal samples | Each value is finite. |
| `out` | `array[float]` | none | an `array.array("d")` that receives the filtered samples | As long as `input` or longer. |

- **Result:** `array.array("d")`, the same object as `out`, with the filtered samples.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): a list is too short or has a value that is not finite. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): a result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

sos = array("d", [0.0] * 12)
ra.band_filter(3, 0, 2, 48000.0, sos)
state = array("d", [0.0] * 4)
out = array("d", [0.0] * 4)
ra.sos_filter(sos, state, [1.0, 0.0, 0.0, 0.0], out)
print([f"{v:.6f}" for v in out])
```

```text
['0.000223', '0.000876', '0.001694', '0.002418']
```

- **Method:** It uses the transposed direct form II of each section, one after the other.


### `sos_response_db`

- **In plain words:** Tells you how much a filter makes a sound louder or quieter at one frequency, in dB.
- **Call:** `def sos_response_db(sos: Sequence[float], frequency: float, sample_rate: float) -> float`
- **Also:** `sos_response_db_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | `Sequence[float]` | none | the filter, 6 numbers for each section | A multiple of 6 values. Each value is finite. |
| `frequency` | `float` | Hz | the frequency to test, in Hz | Greater than 0 and less than half of `sample_rate`. |
| `sample_rate` | `float` | Hz | samples each second of the signal | Finite and greater than 0. |

- **Result:** `float`, the gain in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the gain is 0 or is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

sos = array("d", [0.0] * 12)
ra.band_filter(3, 0, 2, 48000.0, sos)
print(f"{ra.sos_response_db(sos, 1000.0, 48000.0):.3f} dB")
```

```text
0.000 dB
```

- **Method:** It evaluates the transfer function of the sections on the unit circle and adds the gains in dB.


### `a_weighting`

- **In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.
- **Call:** `def a_weighting(frequency: float) -> float`
- **Also:** `a_weighting_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | `float` | Hz | frequency in Hz (not radians for each second) | Finite and greater than 0. |

- **Result:** `float`, the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the frequency is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.a_weighting(1000.0):.3f} dB")
```

```text
0.000 dB
```

- **Method:** It uses the standard A curve with four fixed pole frequencies.


### `c_weighting`

- **In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.
- **Call:** `def c_weighting(frequency: float) -> float`
- **Also:** `c_weighting_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frequency` | `float` | Hz | frequency in Hz (not radians for each second) | Finite and greater than 0. |

- **Result:** `float`, the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the frequency is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.c_weighting(100.0):.3f} dB")
```

```text
-0.300 dB
```

- **Method:** It uses the standard C curve with two fixed pole frequencies.


### `frequency_weighting`

- **In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.
- **Call:** `def frequency_weighting(weighting: int, frequency: float) -> float`
- **Also:** `frequency_weighting_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | the weighting: 0 for A, 1 for C, 2 for Z. | A whole number from 0 to 2. |
| `frequency` | `float` | Hz | frequency in Hz | Finite and greater than 0. This is also true for Z. |

- **Result:** `float`, the correction in dB. For Z it is exactly 0.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): the frequency is not finite or is 0 or less, also for Z. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): For A and C it also fails when the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.frequency_weighting(0, 100.0):.2f} dB")
```

```text
-19.14 dB
```

- **Method:** It calls the A function, the C function or returns 0 for Z.


### `weighting_filter`

- **In plain words:** Designs a filter that applies the A or C weighting to a sound signal. Use it to weight a recording before you measure it.
- **Call:** `def weighting_filter(weighting: int, sample_rate: float, sos: array[float]) -> int`
- **Also:** `weighting_filter_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | the weighting: 0 for A, 1 for C, 2 for Z | A whole number from 0 to 2. |
| `sample_rate` | `float` | Hz | samples each second of the signal | Finite and greater than 2000 for A and C. |
| `sos` | `array[float]` | none | an `array.array("d")` that receives the filter, 6 numbers for each section | At least 18 values for A and 12 for C. |

- **Result:** `int`, the number of sections written to `sos`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits, or `sos` is too short. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): a result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

sos = array("d", [0.0] * 18)
print(ra.weighting_filter(0, 48000.0, sos))
```

```text
3
```

- **Method:** The poles are p_i = exp(-2 pi F_i / fs). The low sections use numerator
[1, -2, 1] (two for A, one for C). The last numerator is fitted at 0 Hz,
0.32 m and 0.45 m, with m = min(fs, 48000). Gain matches the curve at 1000 Hz.
Z gives no filtering.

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



### `weighted_band_levels`

- **In plain words:** Adds the A, C or Z weighting to the level of each band of a spectrum.
- **Call:** `def weighted_band_levels(weighting: int, fraction: int, first_index: int, band_levels: Sequence[float], out: array[float]) -> array[float]`
- **Also:** `weighted_band_levels_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | the weighting: 0 for A, 1 for C, 2 for Z | A whole number from 0 to 2. |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `first_index` | `int` | none | the band number of the first level | Any whole number. |
| `band_levels` | `Sequence[float]` | dB | the band levels, one for each band, in dB | At least one value. Each value is finite. |
| `out` | `array[float]` | none | an `array.array("d")` that receives the weighted levels | As long as `band_levels` or longer. |

- **Result:** `array.array("d")`, the same object as `out`, with the weighted levels in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits, or `out` is too short. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): a result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0] * 3)
ra.weighted_band_levels(0, 3, -3, [60.0, 60.0, 60.0], out)
print([f"{v:.2f}" for v in out])
```

```text
['56.77', '58.10', '59.18']
```

- **Method:** It adds the weighting of the exact centre frequency of each band to the level of the band.


### `weighted_total_level`

- **In plain words:** Gives you one total level from the levels of the bands of a spectrum, after the A, C or Z weighting.
- **Call:** `def weighted_total_level(weighting: int, fraction: int, first_index: int, band_levels: Sequence[float]) -> float`
- **Also:** `weighted_total_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | the weighting: 0 for A, 1 for C, 2 for Z | A whole number from 0 to 2. |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `first_index` | `int` | none | the band number of the first level | Any whole number. |
| `band_levels` | `Sequence[float]` | dB | the band levels, one for each band, in dB | At least one value. Each value is finite. |

- **Result:** `float`, the total weighted level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.weighted_total_level(0, 3, -3, [60.0, 60.0, 60.0]):.2f} dB")
```

```text
62.90 dB
```

- **Method:** It weights each band, then adds the band energies and turns the sum back into dB.


### `equivalent_level`

- **In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.
- **Call:** `def equivalent_level(pressures: Sequence[float], reference: float) -> float`
- **Also:** `equivalent_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa) | At least one value. Each value is finite. A negative sample is allowed. |
| `reference` | `float` | Pa | the reference pressure, in the same unit | Finite and greater than 0. |

- **Result:** `float`, the level (Leq) in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `pressures` is empty or not finite, or `reference` is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.equivalent_level([1.0, -1.0, 1.0, -1.0], 2e-5):.2f} dB")
```

```text
93.98 dB
```

- **Method:** It takes the mean of the squared pressures and compares it to the squared reference.


### `exposure_level`

- **In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.
- **Call:** `def exposure_level(pressures: Sequence[float], sample_rate: float, reference: float) -> float`
- **Also:** `exposure_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | sound pressure samples, in the same unit as `reference` (for example Pa) | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | samples each second, in Hz | Finite and greater than 0. |
| `reference` | `float` | Pa | the reference pressure, in the same unit | Finite and greater than 0. |

- **Result:** `float`, the sound exposure level (SEL) in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.exposure_level([1.0] * 48000, 48000.0, 2e-5):.2f} dB")
```

```text
93.98 dB
```

- **Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.


### `exposure_level_from_leq`

- **In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.
- **Call:** `def exposure_level_from_leq(leq: float, duration: float) -> float`
- **Also:** `exposure_level_from_leq_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `leq` | `float` | dB | the average level in dB | Finite. |
| `duration` | `float` | s | the time of the event in seconds | Finite and greater than 0. |

- **Result:** `float`, the sound exposure level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `leq` is not finite, or `duration` is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.exposure_level_from_leq(90.0, 10.0):.2f} dB")
```

```text
100.00 dB
```

- **Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.


### `exceedance_level`

- **In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.
- **Call:** `def exceedance_level(levels: Sequence[float], percent: float) -> float`
- **Also:** `exceedance_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | a list of measured levels in dB | At least one value. Each value is finite. The function does not change the list. |
| `percent` | `float` | percent | the percent of time, from 0 to 100 | Finite. Give 10 for 10 percent, not 0.1. |

- **Result:** `float`, the level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100. Correct the input so that it follows the limits in the table.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.exceedance_level([50.0, 60.0, 70.0, 80.0, 90.0], 20.0):.1f} dB")
```

```text
90.0 dB
```

- **Method:** It sorts the levels and picks the one at the nearest rank.


### `exponential_mean_squares`

- **In plain words:** Smooths the squared pressure of a signal the way a sound level meter does. The time constant sets how fast the meter reacts: 0.125 s is Fast and 1 s is Slow.
- **Call:** `def exponential_mean_squares(pressures: Sequence[float], sample_rate: float, time_constant: float, out: array[float]) -> array[float]`
- **Also:** `exponential_mean_squares_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | sound pressure samples in Pa | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | samples each second | Finite and greater than 0. |
| `time_constant` | `float` | s | the time constant in seconds | Finite and greater than 0. |
| `out` | `array[float]` | none | an `array.array("d")` that receives the smoothed values in Pa^2 | As long as `pressures` or longer. |

- **Result:** `array.array("d")`, the same object as `out`, with the smoothed mean squares in Pa^2.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits, or `out` is too short. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): a result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0] * 4)
ra.exponential_mean_squares([1.0, 0.0, 0.0, 0.0], 1000.0, 0.125, out)
print([f"{v:.6f}" for v in out])
```

```text
['0.007968', '0.007905', '0.007842', '0.007779']
```

- **Method:** It is an exponential average: y[n] = y[n-1] + g (p[n]^2 - y[n-1]) with g = 1 - exp(-1 / (sample_rate time_constant)).


### `max_time_weighted_level`

- **In plain words:** Gives you the highest level that a sound level meter shows with Fast or Slow time weighting (Lmax).
- **Call:** `def max_time_weighted_level(pressures: Sequence[float], sample_rate: float, time_constant: float, reference: float) -> float`
- **Also:** `max_time_weighted_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | sound pressure samples in Pa | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | samples each second | Finite and greater than 0. |
| `time_constant` | `float` | s | the time constant in seconds (0.125 for Fast, 1 for Slow) | Finite and greater than 0. |
| `reference` | `float` | Pa | the reference pressure in Pa | Finite and greater than 0. |

- **Result:** `float`, the maximum level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the largest mean square is 0 or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.max_time_weighted_level([1.0] * 2000, 1000.0, 0.125, 2e-5):.2f} dB")
```

```text
93.98 dB
```

- **Method:** It finds the largest exponentially smoothed mean square and turns it into a level.


### `peak_level`

- **In plain words:** Gives you the level of the largest peak of a signal (Lpeak). The peak can be much higher than the average level.
- **Call:** `def peak_level(pressures: Sequence[float], reference: float) -> float`
- **Also:** `peak_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pressures` | `Sequence[float]` | Pa | sound pressure samples in Pa | At least one value. Each value is finite. |
| `reference` | `float` | Pa | the reference pressure in Pa | Finite and greater than 0. |

- **Result:** `float`, the peak level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the largest absolute sample is 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.peak_level([0.5, -2.0, 1.0], 2e-5):.2f} dB")
```

```text
100.00 dB
```

- **Method:** It is 20 log10 of the largest absolute pressure divided by the reference.


### `daily_exposure_level`

- **In plain words:** Tells you the noise level of a whole work day as one number, from the levels and the times of the parts of the day.
- **Call:** `def daily_exposure_level(levels: Sequence[float], durations: Sequence[float], reference_duration: float) -> float`
- **Also:** `daily_exposure_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | the level of each time slice, in dB | At least one value. Each value is finite. |
| `durations` | `Sequence[float]` | s | the length of each time slice | Same length as `levels`. Each value is finite and 0 or more. |
| `reference_duration` | `float` | s | the reference time, in the unit of `durations` (for example 8 hours) | Finite and greater than 0. |

- **Result:** `float`, the daily exposure level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits or the lists have different lengths. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all durations are 0 or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.daily_exposure_level([85.0, 90.0], [4.0, 2.0], 8.0):.2f} dB")
```

```text
86.11 dB
```

- **Method:** It adds the energy of each slice, weighted by its time, and divides by the reference time.


### `noise_dose`

- **In plain words:** Tells you how much of the allowed noise exposure a person used up, in percent. 100 percent is the full allowed amount.
- **Call:** `def noise_dose(levels: Sequence[float], durations: Sequence[float], criterion_level: float, criterion_duration: float, exchange_rate: float, threshold: float) -> float`
- **Also:** `noise_dose_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | the level of each time slice, in dB | At least one value. Each value is finite. |
| `durations` | `Sequence[float]` | s | the length of each time slice | Same length as `levels`. Each value is finite and 0 or more. |
| `criterion_level` | `float` | dB | the level that is allowed for the criterion duration, in dB | Finite. |
| `criterion_duration` | `float` | s | the allowed time at the criterion level, in the unit of `durations` | Finite and greater than 0. |
| `exchange_rate` | `float` | dB | the dB change that halves or doubles the allowed time | Finite and greater than 0. |
| `threshold` | `float` | dB | levels below this value do not count, in dB | Finite. |

- **Result:** `float`, the dose in percent.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits or the lists have different lengths. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all durations are 0, no level reaches the threshold or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.noise_dose([85.0, 90.0], [4.0, 2.0], 85.0, 8.0, 3.0, 80.0):.2f} percent")
```

```text
129.37 percent
```

- **Method:** For each slice it divides the time by the allowed time at that level, adds the parts and multiplies by 100.


### `allowed_duration`

- **In plain words:** Tells you how long a person may stay at one noise level.
- **Call:** `def allowed_duration(level: float, criterion_level: float, criterion_duration: float, exchange_rate: float) -> float`
- **Also:** `allowed_duration_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `level` | `float` | dB | the noise level in dB | Finite. |
| `criterion_level` | `float` | dB | the level that is allowed for the criterion duration, in dB | Finite. |
| `criterion_duration` | `float` | s | the allowed time at the criterion level, in the unit of `durations` | Finite and greater than 0. |
| `exchange_rate` | `float` | dB | the dB change that halves or doubles the allowed time | Finite and greater than 0. |

- **Result:** `float`, the allowed time in the unit of `criterion_duration`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite or is 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.allowed_duration(94.0, 85.0, 8.0, 3.0):.2f} hours")
```

```text
1.00 hours
```

- **Method:** It uses T = criterion_duration 2^(-(level - criterion_level) / exchange_rate).


### `dose_to_twa`

- **In plain words:** Turns a noise dose into the steady level for a full work day (the time-weighted average).
- **Call:** `def dose_to_twa(dose: float, criterion_level: float, exchange_rate: float) -> float`
- **Also:** `dose_to_twa_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dose` | `float` | percent | the noise dose in percent | Finite and 0 or more. |
| `criterion_level` | `float` | dB | the level that is allowed for the criterion duration, in dB | Finite. |
| `exchange_rate` | `float` | dB | the dB change that halves or doubles the allowed time | Finite and greater than 0. |

- **Result:** `float`, the time-weighted average level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the dose is 0 or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.dose_to_twa(100.0, 85.0, 3.0):.2f} dB")
```

```text
85.00 dB
```

- **Method:** It uses TWA = criterion_level + exchange_rate log2(dose / 100).


### `schroeder_decay`

- **In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.
- **Call:** `def schroeder_decay(impulse: Sequence[float], out: array[float]) -> array[float]`
- **Also:** `schroeder_decay_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | the impulse response, a list of samples | At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. |
| `out` | `array[float]` | none | an `array.array("d")` that receives the curve. | As long as `impulse` or longer. |

- **Result:** `array.array("d")`, the same object as `out`. It holds the curve in dB. The curve starts at 0 dB and does not rise.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `impulse` is empty or has a value that is not finite, or `out` is too short. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

impulse = [0.9**n for n in range(50)]
curve = ra.schroeder_decay(impulse, array("d", [0.0] * 50))
print(f"{curve[0]:.1f} {curve[10]:.1f} {curve[40]:.1f}")
```

```text
0.0 -9.2 -37.2
```

- **Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).


### `decay_time`

- **Withdrawn:** this function is withdrawn and has no example. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.
- **Call:** `def decay_time(impulse: Sequence[float], sample_rate: float, range: int, scratch: array[float]) -> float`
- **Also:** `decay_time_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | samples each second, in Hz | Finite and greater than 0. |
| `range` | `int` | none | the part of the decay curve to use: `DecayRange.EARLY_DECAY` (0 to -10 dB), `DecayRange.T20` (-5 to -25 dB) or `DecayRange.T30` (-5 to -35 dB). | Use the enum or its whole number 0, 1 or 2. |
| `scratch` | `array[float]` | none | a working `array.array("d")`. | As long as `impulse` or longer. |

- **Result:** `float`, the reverberation time in seconds.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall. The result does not exist for these inputs. Use other values.

- **Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.


### `decay_time_between`

- **In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.
- **Call:** `def decay_time_between(impulse: Sequence[float], sample_rate: float, start_db: float, end_db: float, scratch: array[float]) -> float`
- **Also:** `decay_time_between_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | the impulse response, a list of samples | At least one value. Each value is finite. |
| `sample_rate` | `float` | Hz | samples each second, in Hz | Finite and greater than 0. |
| `start_db` | `float` | dB | the level where the fit starts, in dB | Finite and 0 or less. |
| `end_db` | `float` | dB | the level where the fit ends, in dB | Finite and lower than `start_db`. |
| `scratch` | `array[float]` | none | a working `array.array("d")`. | As long as `impulse` or longer. |

- **Result:** `float`, the reverberation time in seconds.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db`. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

impulse = [0.99**n for n in range(1000)]
scratch = array("d", [0.0] * 1000)
time = ra.decay_time_between(impulse, 1000.0, -5.0, -25.0, scratch)
print(f"{time:.3f} s")
```

```text
0.687 s
```

- **Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.


### `clarity`

- **In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).
- **Call:** `def clarity(impulse: Sequence[float], sample_rate: float, early_time: float) -> float`
- **Also:** `clarity_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | samples each second, in Hz | Finite and greater than 0. |
| `early_time` | `float` | s | the end of the early part, in seconds (not milliseconds) | Finite and greater than 0. |

- **Result:** `float`, the clarity in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0, or the early or late part has no energy. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

impulse = [0.99**n for n in range(1000)]
print(f"{ra.clarity(impulse, 1000.0, 0.05):.2f} dB")
```

```text
2.39 dB
```

- **Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.


### `definition`

- **In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.
- **Call:** `def definition(impulse: Sequence[float], sample_rate: float, early_time: float) -> float`
- **Also:** `definition_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | samples each second, in Hz | Finite and greater than 0. |
| `early_time` | `float` | s | the end of the early part, in seconds | Finite and greater than 0. |

- **Result:** `float`, a fraction from 0 to 1. It is not a percent.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

impulse = [0.99**n for n in range(1000)]
print(f"{ra.definition(impulse, 1000.0, 0.05):.3f}")
```

```text
0.634
```

- **Method:** It divides the early energy by the total energy.


### `centre_time`

- **In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.
- **Call:** `def centre_time(impulse: Sequence[float], sample_rate: float) -> float`
- **Also:** `centre_time_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `impulse` | `Sequence[float]` | none | the impulse response, a list of samples | At least one value. Each value is finite. The first sample is the direct sound. |
| `sample_rate` | `float` | Hz | samples each second, in Hz | Finite and greater than 0. |

- **Result:** `float`, the centre time in seconds.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all samples are 0. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

impulse = [0.99**n for n in range(1000)]
print(f"{ra.centre_time(impulse, 1000.0):.4f} s")
```

```text
0.0493 s
```

- **Method:** It weights each sample time by the sample energy and divides by the total energy.


### `absorption_area`

- **In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.
- **Call:** `def absorption_area(areas: Sequence[float], coefficients: Sequence[float]) -> float`
- **Also:** `absorption_area_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `areas` | `Sequence[float]` | m^2 | the area of each surface, for example in m^2 | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `Sequence[float]` | none | the absorption coefficient of each surface | The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent. |

- **Result:** `float`, the absorption area in the same unit as the areas (for example m^2).
- **Errors:**

- `InvalidInputError` (also a `ValueError`): a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the sum is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.absorption_area([60.0, 40.0], [0.1, 0.5]):.2f} m^2")
```

```text
26.00 m^2
```

- **Method:** It multiplies each area by its coefficient and adds the results.


### `mean_absorption_coefficient`

- **In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.
- **Call:** `def mean_absorption_coefficient(areas: Sequence[float], coefficients: Sequence[float]) -> float`
- **Also:** `mean_absorption_coefficient_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `areas` | `Sequence[float]` | m^2 | the area of each surface, in one unit | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `Sequence[float]` | none | the absorption coefficient of each surface | Same length as `areas`. Each value is finite and from 0 to 1. |

- **Result:** `float`, the mean coefficient, from 0 to 1, no unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the total area is 0 or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.mean_absorption_coefficient([60.0, 40.0], [0.1, 0.5]):.3f}")
```

```text
0.260
```

- **Method:** It divides the absorption area by the total area.


### `sabine_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.
- **Call:** `def sabine_reverberation_time(volume: float, absorption_area: float, speed: float, attenuation: float) -> float`
- **Also:** `sabine_reverberation_time_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `absorption_area` | `float` | m^2 | absorption area in m^2 | Finite and 0 or more. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |
| `attenuation` | `float` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `float`, reverberation time in seconds.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): there is no absorption at all or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.sabine_reverberation_time(100.0, 20.0, 343.0, 0.0):.3f} s")
```

```text
0.806 s
```

- **Method:** It uses the Sabine formula.


### `eyring_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.
- **Call:** `def eyring_reverberation_time(volume: float, surface_area: float, mean_coefficient: float, speed: float, attenuation: float) -> float`
- **Also:** `eyring_reverberation_time_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `surface_area` | `float` | m^2 | total area of all room surfaces in m^2 | Finite and greater than 0. |
| `mean_coefficient` | `float` | none | mean absorption coefficient | Finite and from 0 to 1. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |
| `attenuation` | `float` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `float`, reverberation time in seconds. A coefficient of 1 gives 0.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): there is no absorption at all or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.eyring_reverberation_time(100.0, 130.0, 0.2, 343.0, 0.0):.3f} s")
```

```text
0.555 s
```

- **Method:** It uses the Eyring formula.


### `millington_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.
- **Call:** `def millington_reverberation_time(volume: float, areas: Sequence[float], coefficients: Sequence[float], speed: float, attenuation: float) -> float`
- **Also:** `millington_reverberation_time_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `areas` | `Sequence[float]` | m^2 | the area of each surface in m^2 | At least one value. Each value is finite and 0 or more. |
| `coefficients` | `Sequence[float]` | none | the absorption coefficient of each surface | Same length as `areas`. Each value is finite and from 0 to 1. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |
| `attenuation` | `float` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `float`, reverberation time in seconds.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.millington_reverberation_time(100.0, [60.0, 40.0], [0.1, 0.5], 343.0, 0.0):.3f} s")
```

```text
0.473 s
```

- **Method:** It uses the Millington formula, which adds one logarithm term for each surface.


### `fitzroy_reverberation_time`

- **In plain words:** Tells you how long sound rings in a room when the walls are very different. It treats the three wall pairs of a box-shaped room on their own.
- **Call:** `def fitzroy_reverberation_time(volume: float, areas: Sequence[float], coefficients: Sequence[float], speed: float) -> float`
- **Also:** `fitzroy_reverberation_time_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `areas` | `Sequence[float]` | m^2 | the area of each of the three wall pairs (floor and ceiling, two long walls, two short walls) in m^2 | Exactly three values. Each value is finite and greater than 0. |
| `coefficients` | `Sequence[float]` | none | the mean absorption coefficient of each wall pair | Exactly three values. Each value is greater than 0 and at most 1. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |

- **Result:** `float`, the reverberation time in seconds.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits or a list does not have three values. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.fitzroy_reverberation_time(100.0, [40.0, 40.0, 50.0], [0.1, 0.3, 0.5], 343.0):.3f} s")
```

```text
0.538 s
```

- **Method:** It uses the Fitzroy formula: the area share of each surface divided by -ln(1 - coefficient), summed.


### `sabine_absorption_area`

- **In plain words:** Tells you the absorption area that a room needs to get a target reverberation time. It is the Sabine formula turned around.
- **Call:** `def sabine_absorption_area(volume: float, reverberation_time: float, speed: float, attenuation: float) -> float`
- **Also:** `sabine_absorption_area_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `reverberation_time` | `float` | s | the target time in seconds | Finite and greater than 0. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |
| `attenuation` | `float` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `float`, the absorption area in m^2.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the target time is so long that the result is below 0, or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.sabine_absorption_area(100.0, 0.8, 343.0, 0.0):.2f} m^2")
```

```text
20.14 m^2
```

- **Method:** It uses A = 24 ln(10) V / (c T) - 4 m V.


### `eyring_mean_coefficient`

- **In plain words:** Tells you the mean absorption coefficient that a room needs to get a target reverberation time. It is the Eyring formula turned around.
- **Call:** `def eyring_mean_coefficient(volume: float, surface_area: float, reverberation_time: float, speed: float, attenuation: float) -> float`
- **Also:** `eyring_mean_coefficient_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `surface_area` | `float` | m^2 | total area of all room surfaces in m^2 | Finite and greater than 0. |
| `reverberation_time` | `float` | s | the target time in seconds | Finite and greater than 0. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |
| `attenuation` | `float` | 1/m | how much the air takes in, in 1/m | Finite and 0 or more. Give 0 to ignore the air. |

- **Result:** `float`, the mean coefficient, from 0 to 1.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the target time is so long that the result is below 0, or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.eyring_mean_coefficient(100.0, 130.0, 0.8, 343.0, 0.0):.4f}")
```

```text
0.1435
```

- **Method:** It uses alpha = 1 - exp(-q / S) with q = 24 ln(10) V / (c T) - 4 m V.


### `room_constant`

- **In plain words:** Tells you how much a room absorbs, as one number for the sound field. A high value means a dry room, where the reverberant sound is weak.
- **Call:** `def room_constant(absorption_area: float, mean_coefficient: float) -> float`
- **Also:** `room_constant_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `absorption_area` | `float` | m^2 | the absorption area in m^2 | Finite and greater than 0. |
| `mean_coefficient` | `float` | none | the mean absorption coefficient | Finite, 0 or more and less than 1. |

- **Result:** `float`, the room constant in m^2.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.room_constant(20.0, 0.2):.2f} m^2")
```

```text
25.00 m^2
```

- **Method:** It uses R = A / (1 - mean coefficient).


### `critical_distance`

- **In plain words:** Tells you how far from a source the direct sound and the reverberant sound are equally loud. Past this distance the room sound is louder.
- **Call:** `def critical_distance(directivity: float, room_constant: float) -> float`
- **Also:** `critical_distance_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `directivity` | `float` | none | how much the source sends sound to the listener, compared to a source that sends sound equally in all directions | Finite and greater than 0. |
| `room_constant` | `float` | m^2 | the room constant in m^2 | Finite and greater than 0. |

- **Result:** `float`, the distance in metres.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.critical_distance(1.0, 25.0):.3f} m")
```

```text
0.705 m
```

- **Method:** It uses d = sqrt(Q R / (16 pi)).


### `direct_reverberant_level`

- **In plain words:** Tells you the sound pressure level at a distance from a source in a room. It adds the direct sound and the reverberant sound.
- **Call:** `def direct_reverberant_level(power_level: float, directivity: float, distance: float, room_constant: float) -> float`
- **Also:** `direct_reverberant_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power_level` | `float` | dB | the sound power level of the source in dB | Finite. |
| `directivity` | `float` | none | the directivity of the source | Finite and greater than 0. |
| `distance` | `float` | m | the distance from the source in metres | Finite and greater than 0. |
| `room_constant` | `float` | m^2 | the room constant in m^2 | Finite and greater than 0. |

- **Result:** `float`, the level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.direct_reverberant_level(90.0, 1.0, 3.0, 25.0):.2f} dB")
```

```text
82.27 dB
```

- **Method:** It uses Lp = Lw + 10 log10(Q / (4 pi r^2) + 4 / R).


### `schroeder_frequency`

- **In plain words:** Tells you the frequency where a room changes from separate resonances (below) to a smooth sound field (above).
- **Call:** `def schroeder_frequency(reverberation_time: float, volume: float, speed: float) -> float`
- **Also:** `schroeder_frequency_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `reverberation_time` | `float` | s | the reverberation time in seconds | Finite and greater than 0. |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |

- **Result:** `float`, the frequency in Hz.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.schroeder_frequency(0.8, 100.0, 343.0):.2f} Hz")
```

```text
187.22 Hz
```

- **Method:** It uses f = sqrt(c^3 T / (4 ln(10) V)).


### `rectangular_mode_frequency`

- **In plain words:** Tells you the frequency of one standing wave (a room mode) in a box-shaped room.
- **Call:** `def rectangular_mode_frequency(lengths: Sequence[float], orders: Sequence[int], speed: float) -> float`
- **Also:** `rectangular_mode_frequency_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lengths` | `Sequence[float]` | m | the three room dimensions in metres | Finite and greater than 0. |
| `orders` | `Sequence[int]` | none | the three mode numbers, one for each dimension | Whole numbers, 0 or more. They are not all 0. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |

- **Result:** `float`, the mode frequency in Hz.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits or a list has the wrong length. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): all orders are 0 or the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.rectangular_mode_frequency([5.0, 4.0, 3.0], [1, 0, 0], 343.0):.2f} Hz")
```

```text
34.30 Hz
```

- **Method:** It uses f = (c / 2) sqrt(sum((n_i / L_i)^2)).


### `mode_count`

- **In plain words:** Counts how many room modes exist below a frequency.
- **Call:** `def mode_count(volume: float, area: float, edge_length: float, frequency: float, speed: float) -> float`
- **Also:** `mode_count_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `area` | `float` | m^2 | total surface area in m^2 | Finite and greater than 0. |
| `edge_length` | `float` | m | the sum of all edge lengths in metres | Finite and greater than 0. |
| `frequency` | `float` | Hz | the frequency in Hz | Finite and 0 or more. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |

- **Result:** `float`, the number of modes.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.mode_count(60.0, 94.0, 48.0, 200.0, 343.0):.2f}")
```

```text
78.42
```

- **Method:** It uses the Weyl formula with a volume term, an area term and an edge term.


### `modal_density`

- **In plain words:** Tells you how many room modes there are for each hertz at a frequency.
- **Call:** `def modal_density(volume: float, area: float, edge_length: float, frequency: float, speed: float) -> float`
- **Also:** `modal_density_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `area` | `float` | m^2 | total surface area in m^2 | Finite and greater than 0. |
| `edge_length` | `float` | m | the sum of all edge lengths in metres | Finite and greater than 0. |
| `frequency` | `float` | Hz | the frequency in Hz | Finite and 0 or more. |
| `speed` | `float` | m/s | speed of sound in m/s | Finite and greater than 0. |

- **Result:** `float`, the density in modes for each Hz.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.modal_density(60.0, 94.0, 48.0, 200.0, 343.0):.3f} modes/Hz")
```

```text
1.016 modes/Hz
```

- **Method:** It is the derivative of the mode count with respect to frequency.


### `mean_free_path`

- **In plain words:** Tells you the average distance that a sound ray travels between two hits on a wall.
- **Call:** `def mean_free_path(volume: float, area: float) -> float`
- **Also:** `mean_free_path_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume` | `float` | m^3 | room volume in m^3 | Finite and greater than 0. |
| `area` | `float` | m^2 | total surface area in m^2 | Finite and greater than 0. |

- **Result:** `float`, the distance in metres.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.mean_free_path(60.0, 94.0):.3f} m")
```

```text
2.553 m
```

- **Method:** It uses 4 V / S.


### `mass_law_normal`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.
- **Call:** `def mass_law_normal(surface_mass: float, frequency: float, impedance: float) -> float`
- **Also:** `mass_law_normal_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_mass` | `float` | kg/m^2 | mass of the wall for each square metre, in kg/m^2 | Finite and greater than 0. |
| `frequency` | `float` | Hz | frequency in Hz | Finite and greater than 0. |
| `impedance` | `float` | rayl | impedance of the air in rayl | Finite and greater than 0. |

- **Result:** `float`, transmission loss in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not finite or is 0 or less. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): an inner value or the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.mass_law_normal(10.0, 1000.0, 413.0):.2f} dB")
```

```text
37.62 dB
```

- **Method:** It uses the mass law for a limp wall at normal incidence.


### `mass_law_diffuse`

- **In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.
- **Call:** `def mass_law_diffuse(surface_mass: float, frequency: float, impedance: float, limit_angle: float) -> float`
- **Also:** `mass_law_diffuse_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `surface_mass` | `float` | kg/m^2 | mass of the wall for each square metre, in kg/m^2 | Finite and greater than 0. |
| `frequency` | `float` | Hz | frequency in Hz | Finite and greater than 0. |
| `impedance` | `float` | rayl | impedance of the air in rayl | Finite and greater than 0. |
| `limit_angle` | `float` | rad | the largest angle of the sound to the wall, in radians (not degrees) | Finite, greater than 0 and at most pi/2. |

- **Result:** `float`, transmission loss in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not finite or is 0 or less, or the angle is above pi/2. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): an inner value or the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.mass_law_diffuse(10.0, 1000.0, 413.0, 1.3):.2f} dB")
```

```text
33.09 dB
```

- **Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.


### `critical_frequency`

- **In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.
- **Call:** `def critical_frequency(speed: float, thickness: float, young_modulus: float, density: float, poisson_ratio: float) -> float`
- **Also:** `critical_frequency_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `speed` | `float` | m/s | speed of sound in the air, in m/s | Finite and greater than 0. |
| `thickness` | `float` | m | plate thickness in metres (not millimetres) | Finite and greater than 0. |
| `young_modulus` | `float` | Pa | stiffness of the material in pascal (Pa) | Finite and greater than 0. |
| `density` | `float` | kg/m^3 | density of the material in kg/m^3 | Finite and greater than 0. |
| `poisson_ratio` | `float` | none | how much the material gets thinner when you stretch it | No unit. Finite, from 0 up to but not including 1. |

- **Result:** `float`, the critical frequency in Hz.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not a finite number. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.critical_frequency(343.0, 0.012, 7.0e10, 2500.0, 0.22):.0f} Hz")
```

```text
996 Hz
```

- **Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.


### `highest_band_index`

- **In plain words:** Gives you the number of the highest band of one octave fraction that the sample rate can hold.
- **Call:** `def highest_band_index(fraction: int, sample_rate: float) -> int`
- **Also:** `highest_band_index_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |

- **Result:** `int`, the index of the highest band.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(ra.highest_band_index(1, 22050.0))
```

```text
2
```

- **Method:** It finds the last band whose upper edge is below half of the sample rate.


### `calibration_factor`

- **In plain words:** Gives you the factor from sample values to pascal, from a recording of a known RMS pressure.
- **Call:** `def calibration_factor(samples: Sequence[float], known_rms: float) -> float`
- **Also:** `calibration_factor_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `samples` | `Sequence[float]` | sample units | the recording of the calibrator | At least one value. Not all zero. |
| `known_rms` | `float` | Pa | the known RMS pressure | Finite and above 0. |

- **Result:** `float`, the factor in pascal for each sample unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.calibration_factor([1.0, -1.0, 1.0, -1.0], 2.0):.2f}")
```

```text
2.00
```

- **Method:** It divides the known RMS value by the RMS value of the samples.


### `calibration_level_u`

- **In plain words:** Gives you the spread of a calibration factor in dB, to the first order.
- **Call:** `def calibration_level_u(calibration: float, calibration_u: float) -> float`
- **Also:** `calibration_level_u_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `calibration` | `float` | none | the calibration factor | Finite and above 0. |
| `calibration_u` | `float` | none | its standard spread | Finite and 0 or more. |

- **Result:** `float`, the spread in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.calibration_level_u(1.0, 0.01):.4f} dB")
```

```text
0.0869 dB
```

- **Method:** It scales the relative spread by 20 / ln(10).


### `band_bank_design`

- **In plain words:** Designs a bank of band filters and writes the sections to a buffer.
- **Call:** `def band_bank_design(fraction: int, first_index: int, order: int, sample_rate: float, sos: array[float]) -> int`
- **Also:** `band_bank_design_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `first_index` | `int` | none | the band number of the first filter | Any whole number. |
| `order` | `int` | none | the filter order, the number of sections for each band | A whole number of 1 or more. |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |
| `sos` | `array[float]` | none | the buffer for the sections, six values for each section | At least `6 * order` values. |

- **Result:** `int`, the number of bands written.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

sos = array("d", [0.0] * 12)
print(ra.band_bank_design(1, 0, 2, 48000.0, sos))
```

```text
1
```

- **Method:** It designs one band filter for each band and writes its sections.


### `band_bank_accumulate`

- **In plain words:** Adds the band energies of a part of a recording to the sums in `energy`. Call it for each part in order.
- **Call:** `def band_bank_accumulate(order: int, sos: Sequence[float], state: array[float], samples: Sequence[float], calibration: float, energy: array[float]) -> array[float]`
- **Also:** `band_bank_accumulate_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `order` | `int` | none | the filter order, the number of sections for each band | A whole number of 1 or more. |
| `sos` | `Sequence[float]` | none | the section values from `band_bank_design` | Six values for each section. |
| `state` | `array[float]` | none | the filter state, two values for each section | Zero at the start. The call changes it. |
| `samples` | `Sequence[float]` | sample units | the part of the recording | Finite values. |
| `calibration` | `float` | Pa per unit | the calibration factor | Finite and above 0. |
| `energy` | `array[float]` | Pa² | the energy of each band | One value for each band. The call adds to it. |

- **Result:** `array[float]`, `energy`, changed in place.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

sos = array("d", [0.0] * 12)
ra.band_bank_design(1, 0, 2, 48000.0, sos)
energy = array("d", [0.0])
ra.band_bank_accumulate(2, sos, array("d", [0.0] * 4), [0.1] * 480, 1.0, energy)
print(f"{energy[0]:.3e}")
```

```text
1.906e-02
```

- **Method:** It filters each band and adds the squares of the output.


### `band_bank_levels`

- **In plain words:** Gives you the band levels in dB from the summed energies of a recording.
- **Call:** `def band_bank_levels(energy: Sequence[float], count: int, reference: float, out: array[float]) -> array[float]`
- **Also:** `band_bank_levels_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `energy` | `Sequence[float]` | Pa² | the summed energy of each band | Finite and 0 or more. |
| `count` | `int` | none | the number of samples that were summed | A whole number of 1 or more. |
| `reference` | `float` | Pa | the reference pressure | Finite and above 0. |
| `out` | `array[float]` | dB | the buffer for the levels | One value for each band. |

- **Result:** `array[float]`, `out`, written in place.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0])
ra.band_bank_levels([4.0], 4, 1.0, out)
print(out[0])
```

```text
0.0
```

- **Method:** It divides each energy by the count and turns the mean square into a level.


### `recording_band_levels`

- **In plain words:** Gives you the band levels in dB of a whole recording, in one call.
- **Call:** `def recording_band_levels(fraction: int, first_index: int, order: int, samples: Sequence[float], sample_rate: float, calibration: float, reference: float, sos: array[float], state: array[float], out: array[float]) -> array[float]`
- **Also:** `recording_band_levels_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fraction` | `int` | none | the band size as a part of an octave | A whole number of 1 or more. |
| `first_index` | `int` | none | the band number of the first band | Any whole number. |
| `order` | `int` | none | the filter order, the number of sections for each band | A whole number of 1 or more. |
| `samples` | `Sequence[float]` | sample units | the recording | At least one finite value. |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |
| `calibration` | `float` | Pa per unit | the calibration factor | Finite and above 0. |
| `reference` | `float` | Pa | the reference pressure | Finite and above 0. |
| `sos` | `array[float]` | none | work buffer, six values for each band | At least `6 * order` values. |
| `state` | `array[float]` | none | work buffer, two values for each band | At least `2 * order` values. |
| `out` | `array[float]` | dB | the buffer for the levels | One value for each band. |

- **Result:** `array[float]`, `out`, written in place.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

sos = array("d", [0.0] * 12)
state = array("d", [0.0] * 4)
out = array("d", [0.0])
ra.recording_band_levels(1, 0, 2, [0.1] * 480, 48000.0, 1.0, 1.0, sos, state, out)
print(f"{out[0]:.2f} dB")
```

```text
-44.01 dB
```

- **Method:** It designs the bank, runs the filters over the samples and turns the energies into levels.


### `weighted_energy_accumulate`

- **In plain words:** Adds the weighted energy of a part of a recording to a sum in `energy`.
- **Call:** `def weighted_energy_accumulate(sos: Sequence[float], state: array[float], samples: Sequence[float], calibration: float, energy: array[float]) -> array[float]`
- **Also:** `weighted_energy_accumulate_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sos` | `Sequence[float]` | none | the weighting sections | Six values for each section. An empty list means no weighting. |
| `state` | `array[float]` | none | the filter state, two values for each section | The call changes it. |
| `samples` | `Sequence[float]` | sample units | the part of the recording | Finite values. |
| `calibration` | `float` | Pa per unit | the calibration factor | Finite and above 0. |
| `energy` | `array[float]` | Pa² | the sum | Exactly one value. The call adds to it. |

- **Result:** `array[float]`, `energy`, changed in place.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

energy = array("d", [0.0])
ra.weighted_energy_accumulate([], array("d"), [1.0, -1.0], 1.0, energy)
print(energy[0])
```

```text
2.0
```

- **Method:** It filters the samples, squares them and adds the squares.


### `recording_total_level`

- **In plain words:** Gives you the weighted total level of a recording in dB.
- **Call:** `def recording_total_level(weighting: int, samples: Sequence[float], sample_rate: float, calibration: float, reference: float, sos: array[float], state: array[float]) -> float`
- **Also:** `recording_total_level_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | the weighting: 0 for A, 1 for C, 2 for Z | A whole number from 0 to 2. |
| `samples` | `Sequence[float]` | sample units | the recording | At least one finite value. |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |
| `calibration` | `float` | Pa per unit | the calibration factor | Finite and above 0. |
| `reference` | `float` | Pa | the reference pressure | Finite and above 0. |
| `sos` | `array[float]` | none | work buffer, six values for each section | At least 18 values. |
| `state` | `array[float]` | none | work buffer, two values for each section | At least 6 values. |

- **Result:** `float`, the level in dB.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

print(
    f"{ra.recording_total_level(2, [0.1] * 480, 48000.0, 1.0, 2e-5, array('d', [0.0] * 18), array('d', [0.0] * 6)):.2f} dB"
)
```

```text
73.98 dB
```

- **Method:** It filters, adds the energy and turns the mean square into a level.


### `recording_level_series`

- **In plain words:** Gives you the time-weighted level of a recording at each sample, in dB.
- **Call:** `def recording_level_series(weighting: int, samples: Sequence[float], sample_rate: float, calibration: float, reference: float, time_constant: float, sos: array[float], state: array[float], out: array[float]) -> array[float]`
- **Also:** `recording_level_series_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `weighting` | `int` | none | the weighting: 0 for A, 1 for C, 2 for Z | A whole number from 0 to 2. |
| `samples` | `Sequence[float]` | sample units | the recording | At least one finite value. |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |
| `calibration` | `float` | Pa per unit | the calibration factor | Finite and above 0. |
| `reference` | `float` | Pa | the reference pressure | Finite and above 0. |
| `time_constant` | `float` | s | the time constant, 0.125 for F and 1 for S | Finite and above 0. |
| `sos` | `array[float]` | none | work buffer, six values for each section | At least 18 values. |
| `state` | `array[float]` | none | work buffer, two values for each section | At least 6 values. |
| `out` | `array[float]` | dB | the buffer for the levels | One value for each sample. |

- **Result:** `array[float]`, `out`, written in place.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0] * 480)
ra.recording_level_series(
    2, [0.1] * 480, 48000.0, 1.0, 2e-5, 0.125, array("d", [0.0] * 18), array("d", [0.0] * 6), out
)
print(f"{out[-1]:.2f} dB")
```

```text
62.84 dB
```

- **Method:** It weights the samples, smooths the squares with the time constant and turns them into levels.


### `channel_weights`

- **In plain words:** Gives you the channel weights of a layout, as BS.1770 sets them.
- **Call:** `def channel_weights(layout: int, weights: array[float]) -> int`
- **Also:** `channel_weights_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `layout` | `int` | none | the layout: 0 mono, 1 stereo, 2 five channels and a low-frequency channel | A whole number from 0 to 2. |
| `weights` | `array[float]` | none | the buffer for the weights | At least six values. |

- **Result:** `int`, the number of weights written.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

w = array("d", [0.0] * 6)
n = ra.channel_weights(2, w)
print(n, list(w))
```

```text
6 [1.0, 1.0, 1.0, 0.0, 1.41, 1.41]
```

- **Method:** It gives 1 for a front channel, 1.41 for a surround channel and 0 for the low-frequency channel.


### `k_weighting_design`

- **In plain words:** Designs the two K-weighting filter sections for a sample rate.
- **Call:** `def k_weighting_design(sample_rate: float, out: array[float]) -> array[float]`
- **Also:** `k_weighting_design_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |
| `out` | `array[float]` | none | the buffer for two sections of six values | At least 12 values. |

- **Result:** `array[float]`, `out`, written in place.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

k = array("d", [0.0] * 12)
ra.k_weighting_design(48000.0, k)
print(f"{k[0]:.6f}")
```

```text
1.535125
```

- **Method:** At 48000 Hz it gives the table of the standard. At another rate it gives the same response as at 48 kHz, with exact poles and a three-point fit of the numerator. The largest error is 0.025 dB at 8000 Hz and 0.24 dB at 4000 Hz. Below 4000 Hz the filter is less exact. Below about 100 Hz it is not usable, because the high-pass is near half the rate.


### `segment_length`

- **In plain words:** Gives you the number of samples in one segment of 100 ms.
- **Call:** `def segment_length(sample_rate: float) -> int`
- **Also:** `segment_length_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |

- **Result:** `int`, the number of samples.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(ra.segment_length(8000.0))
```

```text
800
```

- **Method:** It rounds 0.1 s times the sample rate.


### `segment_powers`

- **In plain words:** Gives you the weighted power of each 100 ms segment of planar channels.
- **Call:** `def segment_powers(samples: Sequence[float], frames: int, channel_count: int, weights: Sequence[float], sample_rate: float, state: array[float], out: array[float]) -> int`
- **Also:** `segment_powers_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `samples` | `Sequence[float]` | sample units | the channels one after the other: channel c starts at `c * frames` | `frames * channel_count` values. |
| `frames` | `int` | none | the samples in each channel | A whole number of 1 or more. |
| `channel_count` | `int` | none | the number of channels | A whole number of 1 or more. |
| `weights` | `Sequence[float]` | none | the weight of each channel | One value for each channel. |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |
| `state` | `array[float]` | none | the filter state, four values for each channel | The call changes it. |
| `out` | `array[float]` | none | the buffer for the powers | One value for each segment. |

- **Result:** `int`, the number of segments written.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0] * 2)
n = ra.segment_powers([0.1] * 9600, 9600, 1, [1.0], 48000.0, array("d", [0.0] * 4), out)
print(n)
```

```text
2
```

- **Method:** It filters each channel with the K-weighting and takes the weighted mean square of each segment.


### `loudness_from_power`

- **In plain words:** Gives you the loudness in LUFS from a weighted power.
- **Call:** `def loudness_from_power(power: float) -> float`
- **Also:** `loudness_from_power_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `float` | none | the weighted mean square | Finite and above 0. |

- **Result:** `float`, the loudness in LUFS.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.loudness_from_power(0.5):.4f}")
```

```text
-3.7013
```

- **Method:** It computes -0.691 + 10 log10(power).


### `loudness_from_power_u`

- **In plain words:** Gives you the spread of a loudness in LU from a power and its spread.
- **Call:** `def loudness_from_power_u(power: float, power_u: float) -> float`
- **Also:** `loudness_from_power_u_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `float` | none | the weighted mean square | Finite and above 0. |
| `power_u` | `float` | none | its standard spread | Finite and 0 or more. |

- **Result:** `float`, the spread in LU.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.loudness_from_power_u(1.0, 0.1):.4f}")
```

```text
0.4343
```

- **Method:** It scales the relative spread by 10 / ln(10).


### `windowed_loudness`

- **In plain words:** Gives you the loudness of each sliding window of segments, in LUFS.
- **Call:** `def windowed_loudness(segments: Sequence[float], window: int, out: array[float]) -> int`
- **Also:** `windowed_loudness_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `segments` | `Sequence[float]` | none | the segment powers | At least `window` values. |
| `window` | `int` | none | the segments in one window | A whole number of 1 or more. |
| `out` | `array[float]` | LUFS | the buffer for the loudness values | One value for each window. |

- **Result:** `int`, the number of values written.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0] * 4)
print(ra.windowed_loudness([0.02] * 6, 4, out))
```

```text
3
```

- **Method:** It averages the powers in each window and converts the mean.


### `momentary_loudness_series`

- **In plain words:** Gives you the momentary loudness (400 ms windows) in LUFS.
- **Call:** `def momentary_loudness_series(segments: Sequence[float], out: array[float]) -> int`
- **Also:** `momentary_loudness_series_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `segments` | `Sequence[float]` | none | the segment powers | At least four values. |
| `out` | `array[float]` | LUFS | the buffer for the loudness values | One value for each window. |

- **Result:** `int`, the number of values written.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0] * 4)
print(ra.momentary_loudness_series([0.02] * 6, out))
```

```text
3
```

- **Method:** It is `windowed_loudness` with a window of four segments.


### `short_term_loudness_series`

- **In plain words:** Gives you the short-term loudness (3 s windows) in LUFS.
- **Call:** `def short_term_loudness_series(segments: Sequence[float], out: array[float]) -> int`
- **Also:** `short_term_loudness_series_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `segments` | `Sequence[float]` | none | the segment powers | At least thirty values. |
| `out` | `array[float]` | LUFS | the buffer for the loudness values | One value for each window. |

- **Result:** `int`, the number of values written.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

out = array("d", [0.0] * 4)
print(ra.short_term_loudness_series([0.02] * 32, out))
```

```text
3
```

- **Method:** It is `windowed_loudness` with a window of thirty segments.


### `integrated_loudness`

- **In plain words:** Gives you the gated integrated loudness in LUFS.
- **Call:** `def integrated_loudness(segments: Sequence[float]) -> float`
- **Also:** `integrated_loudness_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `segments` | `Sequence[float]` | none | the segment powers | At least four values. At least one passes the gates. |

- **Result:** `float`, the loudness in LUFS.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

print(f"{ra.integrated_loudness([0.02] * 8):.2f} LUFS")
```

```text
-17.68 LUFS
```

- **Method:** It applies the absolute gate and the relative gate of BS.1770 to the 400 ms blocks.


### `level_sum_and_distance`

- **In plain words:** Gives you the level of several sources together and the level of all of them at another distance, in one call and one record.
- **Call:** `def level_sum_and_distance(levels: Sequence[float], reference_distance: float, distance: float) -> LevelAtDistance`
- **Also:** `level_sum_and_distance_f32` takes 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `levels` | `Sequence[float]` | dB | the level of each source, each one measured alone at `reference_distance`. A measured level goes in as a plain number; its standard deviation goes to the sum with the weight 10^(L_i/10) / sum of 10^(L_j/10). | At least one value. Each value is finite. |
| `reference_distance` | `float` | m | the distance of the measurement | Finite and above 0. |
| `distance` | `float` | m | the distance where you want the level | Finite and above 0. |

- **Result:** `LevelAtDistance`, a frozen record with `level_sum` (dB), `attenuation` (dB; below 0 when `distance` is shorter), `level` (dB), `loudest` (the index of the largest level, from 0) and `above_loudest` (dB). No field is `None`.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra

r = ra.level_sum_and_distance(levels=[85, 88, 80], reference_distance=1, distance=10)
print(f"{r.level:.6f} dB, loudest {r.loudest}")
```

```text
70.200235 dB, loudest 1
```

- **Method:** It adds the energies of the levels, then removes the spreading loss of a point source in a free field: 20 log10 of `distance / reference_distance`. It is not right near a large source, in a room, over a reflecting ground, or for equal tones that are coherent.


### `programme_loudness`

- **In plain words:** Gives you the gated loudness in LUFS of a programme of planar channels.
- **Call:** `def programme_loudness(layout: int, samples: Sequence[float], frames: int, sample_rate: float, segments: array[float]) -> float`
- **Also:** `programme_loudness_f32` takes and returns 32-bit floats, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `layout` | `int` | none | the layout: 0 mono, 1 stereo, 2 five channels and a low-frequency channel | A whole number from 0 to 2. |
| `samples` | `Sequence[float]` | sample units | the channels one after the other | `frames` values for each channel. |
| `frames` | `int` | none | the samples in each channel | At least four segments. |
| `sample_rate` | `float` | Hz | the sample rate | Finite and above 0. |
| `segments` | `array[float]` | none | work buffer for the segment powers | One value for each segment. |

- **Result:** `float`, the loudness in LUFS.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Correct the input so that it follows the limits in the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. The result does not exist for these inputs. Use other values.

- **Example:**

```python
import pyrmathacoustics as ra
from array import array

import math

x = [0.1 * math.sin(2 * math.pi * 997.0 * i / 48000.0) for i in range(48000)]
print(f"{ra.programme_loudness(0, x, 48000, 48000.0, array('d', [0.0] * 16)):.2f} LUFS")
```

```text
-23.01 LUFS
```

- **Method:** It makes the segment powers, then gates them and converts the result.


## Numbers with a known spread

A measured number often has a spread, for example a temperature of 20 degrees plus or minus 0.5.
You can pass such a number to a function. Any object with numeric `nominal` and `std_dev` attributes works.
The call then gives a result that carries the spread of the answer. A plain call is the same as before.
The two calls below show both forms side by side.

```python
import pyrmathacoustics as ra


class Measured:
    """A number with a spread. Only the sums that the call needs are defined."""

    def __init__(self, nominal, std_dev, slope=1.0):
        self.nominal, self.std_dev, self.slope = nominal, std_dev, slope

    def __sub__(self, other):
        return Measured(self.nominal - getattr(other, "nominal", other), self.std_dev, self.slope)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, self.std_dev, factor * self.slope)

    def __radd__(self, base):
        return Measured(base + self.nominal, abs(self.slope) * self.std_dev)


measured_temperature = Measured(293.15, 0.5)
plain = ra.speed_of_sound_air(293.15)
spread = ra.speed_of_sound_air(measured_temperature)
print(f"plain:  {plain:.3f}")
print(f"spread: {spread.nominal:.3f} +- {spread.std_dev:.3f}")
```

```text
plain:  343.236
spread: 343.236 +- 0.293
```

Plain calls do not change. A call with plain numbers does not load the uncertainty code.
If a number is close to a limit or to a change of formula, the call gives a `NearLimitWarning` that names the input.
If the answer jumps at that point, the call raises the error class of the package. Read [the Python document](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python.md) for the rules.

## Errors

A failed calculation raises a subclass of `AcousticsError`:

| Class | Also a | When |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An input is outside its limits. |
| `NoValueError` | `ArithmeticError` | The result does not exist for these inputs. |
| `NullPointerError` | `ValueError` | A required value was missing. |
| `PanicError` | `RuntimeError` | The library stopped on an internal fault. |
| `UnknownError` | none | The error has no other class. |

Each error has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
- `name` is the name of the bad input.
- `reason` is a short text about the cause.
- `position` is the place of the bad value in a list, or `None`.

Catch the class that you can handle:

```python
import pyrmathacoustics as ra

try:
    ra.db_difference(60.0, 70.0)
except ra.NoValueError as error:
    print(type(error).__name__, error.status, error.kind, error.kind_name)
    print("reason:", error.reason)
    print(error.position)
except ra.AcousticsError as error:
    print("other:", error)
```

```text
NoValueError 2 2 no_value
reason: the total level must be greater than the background level
None
```

Because `InvalidInputError` is a `ValueError`, you can also catch the built-in class:

```python
import pyrmathacoustics as ra

try:
    ra.db_sum([])
except ValueError as error:
    print(isinstance(error, ra.InvalidInputError), error.name)
```

```text
True levels
```

`LibraryNotFoundError` (an `OSError`) means that the package found no compiled library. Install a wheel for your platform.

## Number types

The main name chooses a form from its real inputs. All Python `float` inputs keep the
64-bit calculation and its results. All `numpy.float32` inputs use the 32-bit calculation.
The package does not import numpy for you. The existing `_f32` names also remain available.

An `int` or `fractions.Fraction` selects the ratio calculation when all real inputs are
exact numbers. An exact result is a `Fraction`; a rounded result is a `float`. With a
`float` beside an exact number, the function uses the plain calculation. Every integer
must fit exactly in that float, so `2**53 + 1` raises an error in a rounded calculation.
Booleans are refused as real inputs. Ratios use signed 64-bit numerator and denominator
storage; a result or input beyond that storage raises an error. A zero denominator is
an error, including when Python constructs the `Fraction` before the call.

```python
import pyrmathacoustics as ra
from fractions import Fraction

print(ra.wavelength(340.0, 1000.0))
print(ra.wavelength(340, 1000))
print(ra.wavelength(Fraction(340), Fraction(1000)))
```

```text
0.34
17/50
17/50
```

```python
import numpy as np
import pyrmathacoustics as ra

print(round(ra.wavelength(np.float32(340), np.float32(1000)), 8))
```

```text
0.34
```

Whole-number controls such as band `fraction` and `index` keep their integer types.
Lists accept sequences of numbers. Output and working buffers remain caller-owned:
use `array.array("d")` for plain calls and `array.array("f")` for single precision calls.
List and record bindings use the forms their existing C storage can hold. Their integer
inputs are checked before conversion; they do not return exact ratio arrays.
The table names only forms that the present binding cannot carry.

<!-- BEGIN NUMBER FORM EXCEPTIONS -->
| Function | Forms unavailable | Reason |
|---|---|---|
| `band_filter` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `speed_of_sound_air_batch` | All | The present Python binding has no plain entry point. |
| `air_density_batch` | All | The present Python binding has no plain entry point. |
| `characteristic_impedance_air_batch` | All | The present Python binding has no plain entry point. |
| `wavelength_batch` | All | The present Python binding has no plain entry point. |
| `clarity` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `definition` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `centre_time` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `db_sum` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `db_mean` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `equivalent_level` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `exposure_level` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `max_time_weighted_level` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `peak_level` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `daily_exposure_level` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `noise_dose` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `k_weighting_design` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `integrated_loudness` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `calibration_factor` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `band_bank_design` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `weighted_energy_accumulate` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `recording_total_level` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `absorption_area` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `mean_absorption_coefficient` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `millington_reverberation_time` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `rectangular_mode_frequency` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `fitzroy_reverberation_time` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `weighting_filter` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `sos_response_db` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `weighted_total_level` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
| `level_sum_and_distance` | Ratio and integer | The C binding has no ratio storage for its lists, arrays or records. |
<!-- END NUMBER FORM EXCEPTIONS -->

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json) covers each function that has reference rows. The 35 release functions have rows in 64-bit and in 32-bit floats. The loudness and recording functions have rows in 64-bit floats only.
Tests compare the results with a second calculation at 60 digits of precision (mpmath).
A row passes when |result − reference| ≤ k × eps × scale. Here `eps` is the smallest step of the float type and `k` is a small number for each function.
The largest error that the report allows is the bound of the row, as `k` steps of the float type.
These checks describe the test data.
They do not guarantee the accuracy for every input.

## Release notes

The newest release is first. Read the [full CHANGELOG.md](https://github.com/ricemath/ricemath-acoustics/blob/main/CHANGELOG.md).

**Python 0.1.2 (2026-12-14)**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

**Python 0.1.1 (2026-12-10)**

First release on PyPI as `pyrmathacoustics`.

- All 35 functions, for Python numbers and lists.
- Errors come back as Python exceptions.

## Help

To ask a question or to report a fault, open an issue on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
