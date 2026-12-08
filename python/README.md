# pyrmathacoustics

`pyrmathacoustics` calculates acoustic quantities in Python for engineers and scientists.
It calculates sound levels in decibels, IEC 61260-1 band frequencies and IEC 61672-1 weightings.
It also calculates reverberation times and Schroeder room impulse response metrics.

## Install

```sh
pip install pyrmathacoustics
```

The package needs Python 3.11 or later.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux_2_28 and musllinux_1_2).
- macOS x86_64 and arm64.
- Windows AMD64.

A wheel has no runtime dependency.
For more data, read the [install guide](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python-notes.md).

## Example

This example adds two sources of 90 dB.
Then it calculates the speed of sound, a one-third-octave band and a Sabine reverberation time.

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

The example prints:

```text
total level: 93.01 dB
speed of sound: 343.24 m/s
band: 891.3 to 1122.0 Hz
reverberation time: 0.805 s
```

## What you can calculate

Each function also has an `_f32` form, for example `db_sum_f32`.

- Decibels: `db_from_power_ratio`, `db_from_amplitude_ratio`, `power_ratio_from_db`,
  `amplitude_ratio_from_db`, `db_sum`, `db_mean`, `db_difference`.
- Dry air and wavelength: `speed_of_sound_air`, `air_density`, `characteristic_impedance_air`,
  `wavelength`.
- Humid air: `molar_mass_humid_air`, `heat_capacity_ratio_humid_air`, `speed_of_sound_humid_air`,
  `humid_air_density`.
- Frequency bands and filters: `exact_centre_frequency`, `band_edges`, `band_index`, `band_filter`,
  `sos_filter`, `sos_response_db`.
- Frequency weightings: `a_weighting`, `c_weighting`, `frequency_weighting`, `weighting_filter`,
  `weighted_band_levels`, `weighted_total_level`.
- Sound levels: `equivalent_level` (Leq), `exposure_level` (SEL), `exposure_level_from_leq`,
  `exceedance_level` (Ln), `exponential_mean_squares`, `max_time_weighted_level`, `peak_level`.
- Noise exposure: `daily_exposure_level`, `noise_dose`, `allowed_duration`, `dose_to_twa`.
- Room impulse responses: `schroeder_decay`, `decay_time` (EDT, T20, T30), `decay_time_between`,
  `clarity` (C50, C80), `definition` (D50), `centre_time`.
- Room absorption and reverberation: `absorption_area`, `mean_absorption_coefficient`,
  `sabine_reverberation_time`, `eyring_reverberation_time`, `millington_reverberation_time`,
  `fitzroy_reverberation_time`, `sabine_absorption_area`, `eyring_mean_coefficient`.
- Room sound field and modes: `room_constant`, `critical_distance`, `direct_reverberant_level`,
  `schroeder_frequency`, `rectangular_mode_frequency`, `mode_count`, `modal_density`,
  `mean_free_path`.
- Partitions: `mass_law_normal`, `mass_law_diffuse`, `critical_frequency`.

Units are SI. The [Python document](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/python.md)
tells you more about the package.
The [guide](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/guide/index.md) helps you
to choose a function.

## Errors and number types

A failed calculation raises a subclass of `AcousticsError`:

- `InvalidInputError` (also a `ValueError`): an input is invalid.
- `NoValueError` (also an `ArithmeticError`): the result does not exist for these inputs.
- `NullPointerError` (also a `ValueError`): a pointer was null.
- `PanicError` (also a `RuntimeError`): the library caught a panic.
- `UnknownError`: the error has no other class.

The error has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
A scalar of a wrong type raises `ctypes.ArgumentError`.
`LibraryNotFoundError` (an `OSError`) means that the package found no compiled library.

A function without a suffix calculates in 64-bit floats.
A function with the `_f32` suffix calculates in 32-bit floats.
Scalars accept Python numbers.
Input arrays accept sequences of numbers, for example a `list` or an `array.array`.
Output and scratch buffers must be writable.
Use `array.array("d")` for 64-bit functions and `array.array("f")` for `_f32` functions.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/validation-report.json)
covers 35 functions of the Rust core, with 1,072 f64 rows and 1,063 f32 rows.
Tests compare the values with mpmath at 60 digits.
A numeric row passes when |result − oracle| ≤ k × eps × scale.
These checks describe the test data.
They do not guarantee the accuracy for every input.

## Rust core

The package calls the Rust crate [ricemath-acoustics](https://crates.io/crates/ricemath-acoustics).
A wheel holds a compiled module and the C library of the crate.
The package uses the compiled module.
If it cannot import the module, it calls the C library through `ctypes`.
Both give the same bits as the Rust result.

## Licence

`MIT OR Apache-2.0`
