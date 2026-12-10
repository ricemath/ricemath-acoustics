// Package acousticscgo calls the Rust acoustics library through its C ABI.
// It requires cgo, a C compiler, and target/release/libricemath_acoustics_capi.a,
// built with cargo build --release -p ricemath-acoustics-capi before Go builds.
// The pure Go package acoustics is the default for portable builds.
//
// The Go files that use the C library have the build tag ricemath_capi. They are for tests
// in a clone of this repository. Build the C library first (cargo build --release of the
// capi crate, as tools/gate.sh does). Then run go test -tags ricemath_capi ./cgo/... in go/.
// It does not work from the module cache.
//
// Functions use float64, with F32 counterparts for float32. Bands, weighting
// selectors, decay ranges, and errors use the types of package acoustics.
// Output and scratch slices must not overlap inputs or each other, as in the C ABI.
// ExceedanceLevel sorts its input. Each call owns its C error detail record.
//
// Functions without a C entry point remain available only in pure Go:
// AllowedDuration, BandFilter, CriticalDistance, DailyExposureLevel, DirectReverberantLevel,
// DoseToTwa, ExponentialMeanSquares, EyringMeanCoefficient, FitzroyReverberationTime,
// HeatCapacityRatioHumidAir, HumidAirDensity, MaxTimeWeightedLevel, MeanFreePath,
// ModalDensity, ModeCount, MolarMassHumidAir, NoiseDose, PeakLevel,
// RectangularModeFrequency, RoomConstant, SabineAbsorptionArea, SchroederFrequency,
// SosFilter, SosResponseDb, SpeedOfSoundHumidAir, WeightedBandLevels, WeightedTotalLevel,
// WeightingFilter.
package acousticscgo
