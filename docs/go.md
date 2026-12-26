# Go package acoustics

## Status

The pure Go port covers all 63 public Rust functions. It is on the module proxy: `go get ricemath.com/acoustics@v0.1.2` installs it.

| Part | Status |
|---|---|
| 1 | Done |
| 2 | Done |
| 3 | Done |
| 4 | Done |
| 5 | Done |
| 6 | Done |
| 7 | Done |
| 8 (document and examples) | Done |
| 9 (cgo package) | Done |

## Use

The module path is `ricemath.com/acoustics` and the package name is `acoustics`. It requires Go 1.24 or newer and
uses the standard library only. It has no third-party module dependencies and needs no C compiler at runtime.

Install the module from the module proxy:

```sh
go get ricemath.com/acoustics@latest
```

See [go/README.md](../go/README.md) for the short guide.

Import as `acoustics "ricemath.com/acoustics"`.

## API

`Float` supports `float32`, `float64` and defined types with those underlying types (`~float32 | ~float64`).
Precision is inferred from arguments; otherwise specify it, as in `ExactCentreFrequency[float64](1, -30)`.
Fallible functions return an error with the result, or only an error for output buffers. Check it before using results.

| Rust type, variant or method | Go name | Meaning |
|---|---|---|
| `Float`, `f32`, `f64` | `Float`, `float32`, `float64` | Supported numeric types |
| `Band<T>` | `Band[T]` | Fields `lower`, `centre`, `upper` become `Lower`, `Centre`, `Upper`, in Hz |
| `Weighting` | `Weighting` | Frequency weighting selector |
| `Weighting::A` | `WeightingA` | A curve |
| `Weighting::C` | `WeightingC` | C curve |
| `Weighting::Z` | `WeightingZ` | Zero correction |
| `DecayRange` | `DecayRange` | Decay fit selector |
| `DecayRange::EarlyDecay` | `DecayRangeEarlyDecay` | 0 to −10 dB |
| `DecayRange::T20` | `DecayRangeT20` | −5 to −25 dB |
| `DecayRange::T30` | `DecayRangeT30` | −5 to −35 dB |
| `DecayRange::levels_db` | `DecayRange.LevelsDB` | Start and end dB as two float64 values |
| `Error` | `error` | Inspect with the sentinel and detail types below |
| `Error::InvalidInput { name, reason }` | `ErrInvalidInput`, `*InvalidInputError` | Fields `Name`, `Reason` |
| `Error::NoValue { reason }` | `ErrNoValue`, `*NoValueError` | Field `Reason` |

`Weighting.String` and `DecayRange.String` return their selector names; these methods and `DecayRange.LevelsDB` panic on unknown selectors.
`Version` identifies the corresponding Rust crate version.

The function names map one-to-one; units are listed by group. Other consistent units work where function comments permit them.

- **Air:** K, Pa, vapour mole fraction → m/s, kg/m³, kg/mol, dimensionless heat-capacity ratio, rayl or wavelength m; see each function comment.
- **Bands:** Hz; fraction uint32, index int32; filters use sample rate Hz and dimensionless SOS coefficients.
- **Db:** Levels dB; power and amplitude ratios dimensionless.
- **Levels:** Pressures and reference in matching units; levels dB; sample rate Hz, time constant s; dose and exceedance percent; interval durations in matching units.
- **Room:** m³, m², m/s, attenuation m⁻¹; coefficients dimensionless; times s, frequencies Hz, mode counts dimensionless and modal density modes/Hz.
- **Decay:** Impulse relative amplitude, sample rate Hz, curve/fit bounds dB → times s.
- **Clarity:** Impulse relative amplitude, sample rate Hz, early time s → clarity dB, definition fraction, centre time s.
- **Partition:** Surface mass kg/m², frequency Hz, impedance rayl, angle rad → loss dB; plate speed m/s, thickness m, modulus Pa, density kg/m³ → critical frequency Hz.
- **Weighting:** Frequency/sample rate Hz, levels dB, dimensionless SOS coefficients; signal amplitudes retain their units.

| Group | Rust function | Go function |
|---|---|---|
| Air | `speed_of_sound_air` | `SpeedOfSoundAir` |
| Air | `air_density` | `AirDensity` |
| Air | `molar_mass_humid_air` | `MolarMassHumidAir` |
| Air | `heat_capacity_ratio_humid_air` | `HeatCapacityRatioHumidAir` |
| Air | `speed_of_sound_humid_air` | `SpeedOfSoundHumidAir` |
| Air | `humid_air_density` | `HumidAirDensity` |
| Air | `characteristic_impedance_air` | `CharacteristicImpedanceAir` |
| Air | `wavelength` | `Wavelength` |
| Bands | `exact_centre_frequency` | `ExactCentreFrequency` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Bands | `band_edges` | `BandEdges` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Bands | `band_index` | `BandIndex` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Bands | `band_filter` | `BandFilter` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Db | `db_from_power_ratio` | `DbFromPowerRatio` |
| Db | `db_from_amplitude_ratio` | `DbFromAmplitudeRatio` |
| Db | `power_ratio_from_db` | `PowerRatioFromDb` |
| Db | `amplitude_ratio_from_db` | `AmplitudeRatioFromDb` |
| Db | `db_sum` | `DbSum` |
| Db | `db_mean` | `DbMean` |
| Db | `db_difference` | `DbDifference` |
| Levels | `equivalent_level` | `EquivalentLevel` |
| Levels | `exposure_level` | `ExposureLevel` |
| Levels | `exposure_level_from_leq` | `ExposureLevelFromLeq` |
| Levels | `exceedance_level` | `ExceedanceLevel` |
| Levels | `exponential_mean_squares` | `ExponentialMeanSquares` |
| Levels | `max_time_weighted_level` | `MaxTimeWeightedLevel` |
| Levels | `peak_level` | `PeakLevel` |
| Levels | `daily_exposure_level` | `DailyExposureLevel` |
| Levels | `noise_dose` | `NoiseDose` |
| Levels | `allowed_duration` | `AllowedDuration` |
| Levels | `dose_to_twa` | `DoseToTwa` |
| Room | `absorption_area` | `AbsorptionArea` |
| Room | `mean_absorption_coefficient` | `MeanAbsorptionCoefficient` |
| Room | `sabine_reverberation_time` | `SabineReverberationTime` |
| Room | `eyring_reverberation_time` | `EyringReverberationTime` |
| Room | `sabine_absorption_area` | `SabineAbsorptionArea` |
| Room | `eyring_mean_coefficient` | `EyringMeanCoefficient` |
| Room | `millington_reverberation_time` | `MillingtonReverberationTime` |
| Room | `room_constant` | `RoomConstant` |
| Room | `critical_distance` | `CriticalDistance` |
| Room | `direct_reverberant_level` | `DirectReverberantLevel` |
| Room | `schroeder_frequency` | `SchroederFrequency` |
| Room | `rectangular_mode_frequency` | `RectangularModeFrequency` |
| Room | `mode_count` | `ModeCount` |
| Room | `modal_density` | `ModalDensity` |
| Room | `mean_free_path` | `MeanFreePath` |
| Room | `fitzroy_reverberation_time` | `FitzroyReverberationTime` |
| Decay | `schroeder_decay` | `SchroederDecay` |
| Decay | `decay_time` | `DecayTime` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Decay | `decay_time_between` | `DecayTimeBetween` |
| Clarity | `clarity` | `Clarity` |
| Clarity | `definition` | `Definition` |
| Clarity | `centre_time` | `CentreTime` |
| Partition | `mass_law_normal` | `MassLawNormal` |
| Partition | `mass_law_diffuse` | `MassLawDiffuse` |
| Partition | `critical_frequency` | `CriticalFrequency` |
| Weighting | `aweighting` | `AWeighting` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Weighting | `cweighting` | `CWeighting` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Weighting | `frequency_weighting` | `FrequencyWeighting` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Weighting | `weighting_filter` | `WeightingFilter` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Weighting | `sos_response_db` | `SosResponseDb` |
| Weighting | `sos_filter` | `SosFilter` |
| Weighting | `weighted_band_levels` | `WeightedBandLevels` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Weighting | `weighted_total_level` | `WeightedTotalLevel` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Recording | `highest_band_index` | `HighestBandIndex` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Recording | `calibration_factor` | `CalibrationFactor` |
| Recording | `calibration_level_u` | `CalibrationLevelU` |
| Recording | `band_bank_design` | `BandBankDesign` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Recording | `band_bank_accumulate` | `BandBankAccumulate` |
| Recording | `band_bank_levels` | `BandBankLevels` |
| Recording | `recording_band_levels` | `RecordingBandLevels` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Recording | `weighted_energy_accumulate` | `WeightedEnergyAccumulate` |
| Recording | `recording_total_level` | `RecordingTotalLevel` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Recording | `recording_level_series` | `RecordingLevelSeries` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) |
| Loudness | `channel_weights` | `ChannelWeights` |
| Loudness | `k_weighting_design` | `KWeightingDesign` |
| Loudness | `segment_length` | `SegmentLength` |
| Loudness | `segment_powers` | `SegmentPowers` |
| Loudness | `loudness_from_power` | `LoudnessFromPower` |
| Loudness | `loudness_from_power_u` | `LoudnessFromPowerU` |
| Loudness | `windowed_loudness` | `WindowedLoudness` |
| Loudness | `momentary_loudness_series` | `MomentaryLoudnessSeries` |
| Loudness | `short_term_loudness_series` | `ShortTermLoudnessSeries` |
| Loudness | `integrated_loudness` | `IntegratedLoudness` |
| Loudness | `programme_loudness` | `ProgrammeLoudness` |
| Loudness | `LoudnessMeter::new` | `NewLoudnessMeter` |

Callers supply output, scratch and SOS state slices. `ExceedanceLevel` sorts its input in place.
`SchroederDecay` can write negative infinity for a zero-energy tail. Impulses start at the direct sound.
Function comments specify validation order, buffer sizes and updates retained after errors.

## Recording levels and programme loudness

`RecordingTotalLevel` gives the level in dB of a recording through the A, C or Z weighting. `RecordingBandLevels`
gives the level of each octave or 1/b-octave band. `RecordingLevelSeries` gives the Fast or Slow level after each
sample. `ProgrammeLoudness` gives the integrated loudness in LKFS of a programme (`LayoutMono`, `LayoutStereo` or
`LayoutSurround51`). `Setup` holds the sample rate (Hz), the calibration factor (Pa for each sample unit) and the
reference pressure (Pa). You give the work memory (`sos`, `state`, output and segment slices); nothing is allocated for
you. A function that has no result returns `ErrInvalidInput` (a bad input, named in `Name`) or `ErrNoValue`
(for example a band with no energy). Call the plain function first; the stream forms (`BandBankAccumulate`,
`WeightedEnergyAccumulate`, `LoudnessMeter`) give the same bits for any split of a recording. The function
`LoudnessMeter.Process`, `Momentary`, `ShortTerm` and `Integrated` are methods of `NewLoudnessMeter`.

```go
func Example_recordingLevels() {
	samples := []float64{2, 2, 2, 2, 2, 2, 2, 2}
	setup := acoustics.Setup[float64]{SampleRate: 48000, Calibration: 1, Reference: 1}
	sos, state := make([][6]float64, 3), make([][2]float64, 3)
	level, err := acoustics.RecordingTotalLevel(acoustics.WeightingZ, samples, setup, sos, state)
	if err != nil {
		panic(err)
	}
	loudness, err := acoustics.LoudnessFromPower(1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.4f dB\n%.3f LKFS\n", level, loudness)
	// Output:
	// 6.0206 dB
	// -0.691 LKFS
}
```

## Errors

Use `errors.Is` with `ErrInvalidInput` for nonfinite or out-of-domain inputs, or `ErrNoValue` for valid inputs without a finite result.
`errors.As` retrieves `*InvalidInputError` (`Name`, `Reason`) or `*NoValueError` (`Reason`), including through wrapped errors.
`Name` preserves Rust parameter names, including underscores. Sentinel texts are `invalid input` and `no value`.
The detail types preserve Rust's `Display` formats:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Results and bits

Go follows Rust's arithmetic steps, but Go's `math` transcendental functions differ from Rust's `libm` algorithms.
Go evaluates these functions for `float32` in `float64`, then rounds. Results can differ in the last bits and need not be bit-identical.
Go tests keep every fixture result within its row's tolerance, using the same bounds as Rust:
`|result − oracle| ≤ k × eps × scale`, with `eps` of 2⁻²³ for float32 or 2⁻⁵² for float64; headers define `k` and `scale`.
These bounds describe tested rows, not all inputs. Products feeding sums use `T(x*y) + z` to force rounding before addition,
preventing architecture-dependent FMA (fused multiply-add).

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv` and the additional tables under `tests/data/`: `humid_air`,
`time_weighting`, `noise_dose`, `room_inverse`, `room_field`, `room_modes`, `weighting_filters` and `weighted_bands`, each with `.tsv` and
`_f32.tsv` files, and `band_filters.tsv`. They check oracle bounds, independent comparisons where present, error categories and fields, and
properties of the public functions. `TestEveryRustFunctionHasAGoFunction` checks all 63 Rust/Go mappings.

From the repository root, run `nice -n 10 tools/gate.sh` for the full gate. Its Go steps run the commands below from `go/` (formatting
checks from the root use `gofumpt -l go` and `goimports -l go` instead). Go tools use local toolchains, `GOPROXY=off` and `GOWORK=off`.

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./... # reads .golangci.yml (go/.golangci.yml in the repository)
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

The gate skips optional lint tools when absent. Without a C compiler, it runs ordinary Go tests and benchmarks with `CGO_ENABLED=0` instead
of race tests. It also cross-builds with `CGO_ENABLED=0 go build ./...` for each `GOOS/GOARCH` pair: `linux/arm64`, `darwin/arm64`,
`windows/amd64`, `js/wasm` and big-endian `linux/s390x`; the last pair also runs `go vet ./...`.

Run the five examples and document checks with `go test -race -run 'Example|Docs' -v ./...` from `go/`.
`TestDocsGoHoldsTheExample` checks the marked code and output; `TestDocsGoNamesEveryFunction` checks the function index.

## Example

The examples use the first successful rows for their functions in `values.tsv`; the error example uses its first error row
(`db_from_power_ratio` at zero). Numeric output uses 10 significant digits. In a Go program, import `fmt`, `errors` and the `acoustics`
package as needed, and put these snippets in a function. The unusually low temperature is a fixture input to the ideal-gas relation.

```go
speed, err := acoustics.SpeedOfSoundAir(0.001) // temperature in kelvin
if err != nil {
	panic(err)
}
fmt.Printf("Sound speed: %.10g m/s\n", speed)
```

```go
_, err := acoustics.DbFromPowerRatio(0.0)
fmt.Printf("No value: %t\n", errors.Is(err, acoustics.ErrNoValue))
var detail *acoustics.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("Reason: %s\n", detail.Reason)
}
fmt.Printf("Error: %v\n", err)
```

<!-- expected output of go/example_test.go -->

```text
Sound speed: 0.6339399079 m/s
No value: true
Reason: the result is not a finite value of the type
Error: no value: the result is not a finite value of the type
```

## Uncertainty

`go/uncertain.go` adds measured numbers and uncertainty propagation, ported from `src/uncertain.rs`. Go only: the plain
calls and the cgo package do not change. `Measured` holds `Value` and `StdDev`; `Uncertain` holds the result, `Warning`
and `Err`. Typed errors (`BadStdDevError`, `BadCorrelationError`, `UnavailableError`) work with `errors.As`.

| Function | Use |
|---|---|
| `NewMeasured` | Makes a `Measured` and rejects a negative, infinite or NaN `StdDev`. |
| `Exact` | Makes a `Measured` with `StdDev` 0. |
| `NoLimit` | Makes an input range with no bounds. |
| `Propagate` | Combines a gradient, the `StdDev` values and an optional correlation matrix; checks ranges. |
| `ApplySeams` | Applies the corner and jump rule to every nearby seam. |
| `CheckOutputs` | Returns an error when a sole or every output is unavailable. |

### Uncertainty forms of the smooth functions

Each function in the next table has no formula seam in `docs/uncertainty-scope.md`. Its `U` form takes one `Measured` per numeric input in the
order of the plain call and returns an `Uncertain` and an error; the nominal value has the bits of the plain call. Its `Propagate` form takes
`values`, `stdDevs` and an optional correlation matrix (nil means independent) and returns `Propagated` with the full gradient, also for
exact inputs. The derivatives come from `src/*.rs` and use the units of the plain inputs; a temperature standard deviation is a difference.
Plain errors keep their types. A `near_limit` warning is returned with a nil error and a complete result.

| Plain call | `U` form | `Propagate` form |
|---|---|---|
| `SpeedOfSoundAir` | `SpeedOfSoundAirU` | `SpeedOfSoundAirPropagate` |
| `AirDensity` | `AirDensityU` | `AirDensityPropagate` |
| `MolarMassHumidAir` | `MolarMassHumidAirU` | `MolarMassHumidAirPropagate` |
| `HeatCapacityRatioHumidAir` | `HeatCapacityRatioHumidAirU` | `HeatCapacityRatioHumidAirPropagate` |
| `SpeedOfSoundHumidAir` | `SpeedOfSoundHumidAirU` | `SpeedOfSoundHumidAirPropagate` |
| `HumidAirDensity` | `HumidAirDensityU` | `HumidAirDensityPropagate` |
| `CharacteristicImpedanceAir` | `CharacteristicImpedanceAirU` | `CharacteristicImpedanceAirPropagate` |
| `Wavelength` | `WavelengthU` | `WavelengthPropagate` |
| `DbFromPowerRatio` | `DbFromPowerRatioU` | `DbFromPowerRatioPropagate` |
| `DbFromAmplitudeRatio` | `DbFromAmplitudeRatioU` | `DbFromAmplitudeRatioPropagate` |
| `PowerRatioFromDb` | `PowerRatioFromDbU` | `PowerRatioFromDbPropagate` |
| `AmplitudeRatioFromDb` | `AmplitudeRatioFromDbU` | `AmplitudeRatioFromDbPropagate` |
| `DbDifference` | `DbDifferenceU` | `DbDifferencePropagate` |
| `ExposureLevelFromLeq` | `ExposureLevelFromLeqU` | `ExposureLevelFromLeqPropagate` |
| `AllowedDuration` | `AllowedDurationU` | `AllowedDurationPropagate` |
| `DoseToTwa` | `DoseToTwaU` | `DoseToTwaPropagate` |
| `CriticalFrequency` | `CriticalFrequencyU` | `CriticalFrequencyPropagate` |
| `SabineReverberationTime` | `SabineReverberationTimeU` | `SabineReverberationTimePropagate` |
| `RoomConstant` | `RoomConstantU` | `RoomConstantPropagate` |
| `CriticalDistance` | `CriticalDistanceU` | `CriticalDistancePropagate` |
| `ModeCount` | `ModeCountU` | `ModeCountPropagate` |
| `ModalDensity` | `ModalDensityU` | `ModalDensityPropagate` |
| `MeanFreePath` | `MeanFreePathU` | `MeanFreePathPropagate` |

### Uncertainty forms of the functions with a formula seam

These functions have a seam or a stable-form switch in `docs/uncertainty-scope.md`. Their forms follow the rules above and the rules of
`ApplySeams`: `MassLawDiffuse*` applies the corner or jump rule at its clamp, `SabineAbsorptionArea*` and `EyringMeanCoefficient*` warn
`near_limit` for `reverberation_time` near the edge where the plain call fails, and `EyringReverberationTime*` has no finite slope at a
`mean_coefficient` of 1 (the `U` form accepts an exact 1, the `Propagate` form does not). The other functions have switches that are
the same real function, so they have no seam. `FrequencyWeighting*` takes the `Weighting` first.

| Plain call | `U` form | `Propagate` form |
|---|---|---|
| `MassLawNormal` | `MassLawNormalU` | `MassLawNormalPropagate` |
| `MassLawDiffuse` | `MassLawDiffuseU` | `MassLawDiffusePropagate` |
| `EyringReverberationTime` | `EyringReverberationTimeU` | `EyringReverberationTimePropagate` |
| `SabineAbsorptionArea` | `SabineAbsorptionAreaU` | `SabineAbsorptionAreaPropagate` |
| `EyringMeanCoefficient` | `EyringMeanCoefficientU` | `EyringMeanCoefficientPropagate` |
| `DirectReverberantLevel` | `DirectReverberantLevelU` | `DirectReverberantLevelPropagate` |
| `SchroederFrequency` | `SchroederFrequencyU` | `SchroederFrequencyPropagate` |
| `AWeighting` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) | `AWeightingU` | `AWeightingPropagate` |
| `CWeighting` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) | `CWeightingU` | `CWeightingPropagate` |
| `FrequencyWeighting` (withdrawn: [docs/WITHDRAWN.md](WITHDRAWN.md)) | `FrequencyWeightingU` | `FrequencyWeightingPropagate` |

### Plain and uncertain calls side by side

Plain calls do not change. The first call below is the plain one; the second gives the same value and adds the standard deviation.

```go
plain, err := acoustics.SabineReverberationTime(200.0, 40, 343, 0.001)
if err != nil {
	panic(err)
}
measured, err := acoustics.SabineReverberationTimeU(
	acoustics.Measured[float64]{Value: 200, StdDev: 2}, acoustics.Measured[float64]{Value: 40, StdDev: 1},
	acoustics.Measured[float64]{Value: 343, StdDev: 1}, acoustics.Measured[float64]{Value: 0.001, StdDev: 0.0001})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f\n", plain, measured.Value, measured.StdDev)
```

The output is `0.789774 0.789774 0.021032`: the value and the standard deviation in seconds.


## cgo package

Import `acousticscgo "ricemath.com/acoustics/cgo"` to get Rust results through the C library.
Build the static library from the repository root before building or testing the Go package:

```sh
cargo build --release -p ricemath-acoustics-capi
```

This optional package needs cgo and a C compiler. It wraps all 35 numeric C entry points with float64 functions and
float32 functions suffixed `F32`. It shares `acoustics.Band[T]`, `Weighting`, `DecayRange`, and error types with pure Go.
The package comment lists the 28 functions available only in pure Go. Error names and reasons come from a caller-owned
C error record on each call. Output and scratch slices must not overlap inputs or each other, as required by the C ABI.
With `CGO_ENABLED=0`, only the package documentation builds; use pure Go for computation.

One run of `GOMAXPROCS=2 go test -run '^$' -bench . -benchtime 100ms ./cgo/`, using the first successful fixture inputs,
gave the results below. CPU model: Intel(R) Xeon(R) CPU @ 2.80GHz. These measurements include the Go-to-C call cost
and are specific to these inputs; they are not performance guarantees.

| Benchmark | ns/op |
|---|---:|
| AWeightingGo | 139.1 |
| AWeightingCgo | 340.4 |
| SpeedOfSoundAirGo | 8.206 |
| SpeedOfSoundAirCgo | 248.1 |

Choose pure Go by default for portability, the full API, and lower overhead for small scalar calls.
Choose cgo when the exact Rust computation is required. Agreement tests replay both fixture precisions, check each
package against the oracle and each other, and log equal-bit counts. An eight-goroutine test checks independent values and errors.
