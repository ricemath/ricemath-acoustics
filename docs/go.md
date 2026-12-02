# Go package acoustics

## Status

The pure Go port covers all 63 public Rust functions. It is not published.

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
| 9 (cgo package) | Planned |

## Use

The module path is `github.com/ricemath/ricemath-acoustics-rust/go` and the package
name is `acoustics`. It requires Go 1.24 or newer and uses the standard library
only. It has no third-party module dependencies and needs no C compiler at runtime.

Until publication, use a clone of this repository. In your application's `go.mod`,
use a local replacement (change the path to your clone):

```go
require github.com/ricemath/ricemath-acoustics-rust/go v0.0.0

replace github.com/ricemath/ricemath-acoustics-rust/go => /path/to/clone/go
```

Import the package with:

```go
import "github.com/ricemath/ricemath-acoustics-rust/go"
```

## API

Generic functions support `float32` and `float64`, including defined types with
those underlying types, through the type set `Float` (`~float32 | ~float64`).
Type inference normally selects the precision from an argument; functions such as
`ExactCentreFrequency[float64](1, -30)` need an explicit type argument.
Fallible functions return an `error` alongside a result, or just an `error` when
writing a caller-owned output. Check the error before using the result.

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

`Weighting.String` and `DecayRange.String` return their selector names; these
methods and `DecayRange.LevelsDB` panic on unknown selectors. `Version` identifies
the corresponding Rust crate version.

The function names below map one-to-one. Units assume SI: temperature K, pressure
Pa, speed m/s, density kg/m³, impedance rayl (Pa s/m), length m, area m², volume m³,
time s and frequency Hz. Ratios and coefficients are dimensionless. Other
consistent unit systems work where the function comments permit them.

### Air

K, Pa, vapour mole fraction → m/s, kg/m³, kg/mol, dimensionless heat-capacity ratio, rayl or wavelength m; see each function comment.

| Rust function | Go function |
|---|---|
| `speed_of_sound_air` | `SpeedOfSoundAir` |
| `air_density` | `AirDensity` |
| `molar_mass_humid_air` | `MolarMassHumidAir` |
| `heat_capacity_ratio_humid_air` | `HeatCapacityRatioHumidAir` |
| `speed_of_sound_humid_air` | `SpeedOfSoundHumidAir` |
| `humid_air_density` | `HumidAirDensity` |
| `characteristic_impedance_air` | `CharacteristicImpedanceAir` |
| `wavelength` | `Wavelength` |

### Bands

Hz; fraction uint32, index int32; filters use sample rate Hz and dimensionless SOS coefficients.

| Rust function | Go function |
|---|---|
| `exact_centre_frequency` | `ExactCentreFrequency` |
| `band_edges` | `BandEdges` |
| `band_index` | `BandIndex` |
| `band_filter` | `BandFilter` |

### Db

Levels dB; power and amplitude ratios dimensionless.

| Rust function | Go function |
|---|---|
| `db_from_power_ratio` | `DbFromPowerRatio` |
| `db_from_amplitude_ratio` | `DbFromAmplitudeRatio` |
| `power_ratio_from_db` | `PowerRatioFromDb` |
| `amplitude_ratio_from_db` | `AmplitudeRatioFromDb` |
| `db_sum` | `DbSum` |
| `db_mean` | `DbMean` |
| `db_difference` | `DbDifference` |

### Levels

Pressures and reference in matching units; levels dB; sample rate Hz, time constant s; dose and exceedance percent; interval durations in matching units.

| Rust function | Go function |
|---|---|
| `equivalent_level` | `EquivalentLevel` |
| `exposure_level` | `ExposureLevel` |
| `exposure_level_from_leq` | `ExposureLevelFromLeq` |
| `exceedance_level` | `ExceedanceLevel` |
| `exponential_mean_squares` | `ExponentialMeanSquares` |
| `max_time_weighted_level` | `MaxTimeWeightedLevel` |
| `peak_level` | `PeakLevel` |
| `daily_exposure_level` | `DailyExposureLevel` |
| `noise_dose` | `NoiseDose` |
| `allowed_duration` | `AllowedDuration` |
| `dose_to_twa` | `DoseToTwa` |

### Room

m³, m², m/s, attenuation m⁻¹; coefficients dimensionless; times s, frequencies Hz, mode counts dimensionless and modal density modes/Hz.

| Rust function | Go function |
|---|---|
| `absorption_area` | `AbsorptionArea` |
| `mean_absorption_coefficient` | `MeanAbsorptionCoefficient` |
| `sabine_reverberation_time` | `SabineReverberationTime` |
| `eyring_reverberation_time` | `EyringReverberationTime` |
| `sabine_absorption_area` | `SabineAbsorptionArea` |
| `eyring_mean_coefficient` | `EyringMeanCoefficient` |
| `millington_reverberation_time` | `MillingtonReverberationTime` |
| `room_constant` | `RoomConstant` |
| `critical_distance` | `CriticalDistance` |
| `direct_reverberant_level` | `DirectReverberantLevel` |
| `schroeder_frequency` | `SchroederFrequency` |
| `rectangular_mode_frequency` | `RectangularModeFrequency` |
| `mode_count` | `ModeCount` |
| `modal_density` | `ModalDensity` |
| `mean_free_path` | `MeanFreePath` |
| `fitzroy_reverberation_time` | `FitzroyReverberationTime` |

### Decay

Impulse relative amplitude, sample rate Hz, curve/fit bounds dB → times s.

| Rust function | Go function |
|---|---|
| `schroeder_decay` | `SchroederDecay` |
| `decay_time` | `DecayTime` |
| `decay_time_between` | `DecayTimeBetween` |

### Clarity

Impulse relative amplitude, sample rate Hz, early time s → clarity dB, definition fraction, centre time s.

| Rust function | Go function |
|---|---|
| `clarity` | `Clarity` |
| `definition` | `Definition` |
| `centre_time` | `CentreTime` |

### Partition

Surface mass kg/m², frequency Hz, impedance rayl, angle rad → loss dB; plate speed m/s, thickness m, modulus Pa, density kg/m³ → critical frequency Hz.

| Rust function | Go function |
|---|---|
| `mass_law_normal` | `MassLawNormal` |
| `mass_law_diffuse` | `MassLawDiffuse` |
| `critical_frequency` | `CriticalFrequency` |

### Weighting

Frequency/sample rate Hz, levels dB, dimensionless SOS coefficients; signal amplitudes retain their units.

| Rust function | Go function |
|---|---|
| `aweighting` | `AWeighting` |
| `cweighting` | `CWeighting` |
| `frequency_weighting` | `FrequencyWeighting` |
| `weighting_filter` | `WeightingFilter` |
| `sos_response_db` | `SosResponseDb` |
| `sos_filter` | `SosFilter` |
| `weighted_band_levels` | `WeightedBandLevels` |
| `weighted_total_level` | `WeightedTotalLevel` |

Callers supply output, scratch and SOS state slices. `ExceedanceLevel` sorts its
input slice in place. `SchroederDecay` can write negative infinity for a trailing
zero-energy tail. Impulse responses start at the direct sound. Read the function
comments for validation order, buffer sizes and updates retained after an error.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. `errors.Is` identifies
the category, including through wrapped errors. `errors.As` retrieves the detail
as `*InvalidInputError` (fields `Name`, `Reason`) or `*NoValueError` (`Reason`).
The `Name` field preserves the Rust parameter name, including underscores.

`ErrInvalidInput` means an argument is nonfinite or outside its domain.
`ErrNoValue` means valid inputs cannot give the requested finite result, for
example a zero power ratio, a silent impulse, insufficient decay or overflow.
The sentinel texts are `invalid input` and `no value`; the detail types preserve
the Rust `Display` formats exactly:

```text
invalid input {name}: {reason}
no value: {reason}
```

The error example below shows the zero-ratio case. Do not compare error strings
to select a category: use `errors.Is`, and use `errors.As` to inspect the reason.

## Results and bits

Go functions follow the arithmetic steps of the Rust implementation. Go's `math`
transcendental functions use different algorithms from Rust's `libm`, and the Go
port computes these functions for `float32` by evaluating in `float64` and then
rounding to the selected type. Go results can therefore differ in the last bits;
they are not guaranteed to be bit-identical to Rust results.

Go tests hold every fixture result within the tolerance of its row, using the
same bounds as the Rust tests: `|result − oracle| ≤ k × eps × scale`, where `eps`
is 2⁻²³ for float32 or 2⁻⁵² for float64. The fixture headers define `k` and `scale`.
This describes the tested rows, rather than an accuracy guarantee for all inputs.
Products that feed a sum are written `T(x*y) + z`, with an explicit conversion
that forces rounding before addition so an architecture cannot fuse the steps
into an FMA (fused multiply-add).

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv` and the
additional tables under `tests/data/`: `humid_air`, `time_weighting`,
`noise_exposure`, `room_inverse`, `room_acoustics`, `room_modes`, `room_advanced`,
`weighting_filters` and `weighted_bands`, each with `.tsv` and `_f32.tsv` files,
and `band_filters.tsv`. They check oracle bounds, independent comparisons where
present, error categories and fields, and properties of the public functions.
`TestEveryRustFunctionHasAGoFunction` checks all 63 Rust/Go mappings.

From the repository root, run `nice -n 10 tools/gate.sh` for the full gate.
Its Go steps run the commands below from `go/` (formatting checks from the root
use `gofumpt -l go` and `goimports -l go` instead). Go tools use local toolchains,
`GOPROXY=off` and `GOWORK=off`.

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./... # reads go/.golangci.yml when run from the repository root's go/ directory
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

The gate skips optional lint tools when absent. Without a C compiler, it runs
ordinary Go tests and benchmarks with `CGO_ENABLED=0` instead of race tests.
It also cross-builds with `CGO_ENABLED=0 go build ./...` for each `GOOS/GOARCH`
pair: `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and big-endian
`linux/s390x`; the last pair also runs `go vet ./...`.

The document checks and five executable examples can be run separately:

```sh
go test -race -run 'Example|Docs' -v ./...
```

`TestDocsGoHoldsTheExample` keeps the following marked code and output equal to
`go/example_test.go`; `TestDocsGoNamesEveryFunction` checks the function index.

## Example

The examples use the first successful rows for their functions in `values.tsv`;
the error example uses its first error row (`db_from_power_ratio` at zero).
Numeric output uses 10 significant digits. In a Go program, import `fmt`,
`errors` and the `acoustics` package as needed, and put these snippets in a function.
The unusually low temperature is a fixture input to the ideal-gas relation.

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
