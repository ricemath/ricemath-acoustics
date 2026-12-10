# acoustics

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/acoustics.svg)](https://pkg.go.dev/ricemath.com/acoustics)

This package calculates room and building acoustics, sound levels and frequency weighting for float32 and float64 values. It is a port to Go of the Rust crate in the repository https://github.com/ricemath/ricemath-acoustics.

## Install

```sh
go get ricemath.com/acoustics@latest
```

The module needs Go 1.24 or later. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	acoustics "ricemath.com/acoustics"
)

func main() {
	speed, err := acoustics.SpeedOfSoundAir(0.001) // temperature in kelvin
	if err != nil {
		panic(err)
	}
	fmt.Printf("Sound speed: %.10g m/s\n", speed)
}
```

```text
Sound speed: 0.6339399079 m/s
```

## Functions

`Float` is the set of supported types. `Band[T]` holds the lower, centre and upper frequency of a band in Hz. `Weighting` selects a frequency weighting. `DecayRange` selects a decay fit. `Version` is the version of the Rust crate.

| Group | Go function | Meaning |
|---|---|---|
| Air | `SpeedOfSoundAir` | Rust function `speed_of_sound_air` |
| Air | `AirDensity` | Rust function `air_density` |
| Air | `MolarMassHumidAir` | Rust function `molar_mass_humid_air` |
| Air | `HeatCapacityRatioHumidAir` | Rust function `heat_capacity_ratio_humid_air` |
| Air | `SpeedOfSoundHumidAir` | Rust function `speed_of_sound_humid_air` |
| Air | `HumidAirDensity` | Rust function `humid_air_density` |
| Air | `CharacteristicImpedanceAir` | Rust function `characteristic_impedance_air` |
| Air | `Wavelength` | Rust function `wavelength` |
| Bands | `ExactCentreFrequency` | Rust function `exact_centre_frequency` |
| Bands | `BandEdges` | Rust function `band_edges` |
| Bands | `BandIndex` | Rust function `band_index` |
| Bands | `BandFilter` | Rust function `band_filter` |
| Db | `DbFromPowerRatio` | Rust function `db_from_power_ratio` |
| Db | `DbFromAmplitudeRatio` | Rust function `db_from_amplitude_ratio` |
| Db | `PowerRatioFromDb` | Rust function `power_ratio_from_db` |
| Db | `AmplitudeRatioFromDb` | Rust function `amplitude_ratio_from_db` |
| Db | `DbSum` | Rust function `db_sum` |
| Db | `DbMean` | Rust function `db_mean` |
| Db | `DbDifference` | Rust function `db_difference` |
| Levels | `EquivalentLevel` | Rust function `equivalent_level` |
| Levels | `ExposureLevel` | Rust function `exposure_level` |
| Levels | `ExposureLevelFromLeq` | Rust function `exposure_level_from_leq` |
| Levels | `ExceedanceLevel` | Rust function `exceedance_level` |
| Levels | `ExponentialMeanSquares` | Rust function `exponential_mean_squares` |
| Levels | `MaxTimeWeightedLevel` | Rust function `max_time_weighted_level` |
| Levels | `PeakLevel` | Rust function `peak_level` |
| Levels | `DailyExposureLevel` | Rust function `daily_exposure_level` |
| Levels | `NoiseDose` | Rust function `noise_dose` |
| Levels | `AllowedDuration` | Rust function `allowed_duration` |
| Levels | `DoseToTwa` | Rust function `dose_to_twa` |
| Room | `AbsorptionArea` | Rust function `absorption_area` |
| Room | `MeanAbsorptionCoefficient` | Rust function `mean_absorption_coefficient` |
| Room | `SabineReverberationTime` | Rust function `sabine_reverberation_time` |
| Room | `EyringReverberationTime` | Rust function `eyring_reverberation_time` |
| Room | `SabineAbsorptionArea` | Rust function `sabine_absorption_area` |
| Room | `EyringMeanCoefficient` | Rust function `eyring_mean_coefficient` |
| Room | `MillingtonReverberationTime` | Rust function `millington_reverberation_time` |
| Room | `RoomConstant` | Rust function `room_constant` |
| Room | `CriticalDistance` | Rust function `critical_distance` |
| Room | `DirectReverberantLevel` | Rust function `direct_reverberant_level` |
| Room | `SchroederFrequency` | Rust function `schroeder_frequency` |
| Room | `RectangularModeFrequency` | Rust function `rectangular_mode_frequency` |
| Room | `ModeCount` | Rust function `mode_count` |
| Room | `ModalDensity` | Rust function `modal_density` |
| Room | `MeanFreePath` | Rust function `mean_free_path` |
| Room | `FitzroyReverberationTime` | Rust function `fitzroy_reverberation_time` |
| Decay | `SchroederDecay` | Rust function `schroeder_decay` |
| Decay | `DecayTime` | Rust function `decay_time` |
| Decay | `DecayTimeBetween` | Rust function `decay_time_between` |
| Clarity | `Clarity` | Rust function `clarity` |
| Clarity | `Definition` | Rust function `definition` |
| Clarity | `CentreTime` | Rust function `centre_time` |
| Partition | `MassLawNormal` | Rust function `mass_law_normal` |
| Partition | `MassLawDiffuse` | Rust function `mass_law_diffuse` |
| Partition | `CriticalFrequency` | Rust function `critical_frequency` |
| Weighting | `AWeighting` | Rust function `aweighting` |
| Weighting | `CWeighting` | Rust function `cweighting` |
| Weighting | `FrequencyWeighting` | Rust function `frequency_weighting` |
| Weighting | `WeightingFilter` | Rust function `weighting_filter` |
| Weighting | `SosResponseDb` | Rust function `sos_response_db` |
| Weighting | `SosFilter` | Rust function `sos_filter` |
| Weighting | `WeightedBandLevels` | Rust function `weighted_band_levels` |
| Weighting | `WeightedTotalLevel` | Rust function `weighted_total_level` |

## Errors

Check the error before you use a result. Use `errors.Is` with `ErrInvalidInput` for an input that is not finite or is out of domain. Use `errors.Is` with `ErrNoValue` for a valid input that has no finite result. Use `errors.As` to get `*InvalidInputError` (fields `Name`, `Reason`) or `*NoValueError` (field `Reason`).

The messages are `invalid input {name}: {reason}` and `no value: {reason}`.

## Accuracy

Go follows the arithmetic steps of Rust. The `math` functions of Go differ from the `libm` algorithms of Rust. Results can differ in the last bits. The tests keep each fixture result within the tolerance of its row. The bound is `|result - oracle| <= k * eps * scale`. The value of `eps` is 2^-23 for float32 and 2^-52 for float64. These bounds describe the tested rows, not all inputs.

## Versions

A release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/acoustics
- https://github.com/ricemath/ricemath-acoustics/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
