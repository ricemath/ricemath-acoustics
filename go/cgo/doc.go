// Package acousticscgo calls the Rust acoustics library through its C ABI.
// It requires cgo, a C compiler, and target/release/libricemath_acoustics_capi.a,
// built with cargo build --release -p ricemath-acoustics-capi before Go builds.
// The pure Go package acoustics is the default for portable builds.
//
// Functions use float64, with F32 counterparts for float32. Bands, weighting
// selectors, decay ranges, and errors use the types of package acoustics.
// Slice outputs and scratch storage belong to the caller; ExceedanceLevel sorts
// its input. Each call owns its C error detail record; calls share no error state.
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
