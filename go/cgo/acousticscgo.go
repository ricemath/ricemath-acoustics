//go:build cgo

package acousticscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm
#include "ricemath_acoustics.h"
*/
import "C"

import (
	"fmt"
	"unsafe"

	acoustics "github.com/ricemath/ricemath-acoustics-rust/go"
)

type (
	detail = C.rm_acoustics_error_detail
	status = C.int32_t
	c64    = C.double
	c32    = C.float
)

// pointer keeps empty slices nonnull so the core validates them in argument order.
// The conversion is confined to the C boundary; Go owns the scalar-only storage.
func pointer[R ~float32 | ~float64, T acoustics.Float](a []T) *R {
	if len(a) == 0 {
		a = make([]T, 1)
	}
	return (*R)(unsafe.Pointer(&a[0]))
}

func statusError(code status, d *detail) error {
	kind := C.rm_acoustics_error_kind(code)
	switch kind {
	case C.RM_ACOUSTICS_OK:
		return nil
	case C.RM_ACOUSTICS_INVALID_INPUT:
		return &acoustics.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: C.GoString(&d.reason[0])}
	case C.RM_ACOUSTICS_NO_VALUE:
		return &acoustics.NoValueError{Reason: C.GoString(&d.reason[0])}
	default:
		return fmt.Errorf("acousticscgo: %s (status %d)", C.GoString(C.rm_acoustics_error_kind_name(code)), int32(code))
	}
}

func invoke[R any](f func(*R, *detail) status) (R, error) {
	var out R
	var detail detail
	code := f(&out, &detail)
	return out, statusError(code, &detail)
}

func scalar[T acoustics.Float, R ~float32 | ~float64 | ~int32](f func(*R, *detail) status) (T, error) {
	out, err := invoke(f)
	return T(out), err
}

// DbFromPowerRatio calls the Rust db_from_power_ratio function with float64 inputs.
func DbFromPowerRatio(ratio float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_db_from_power_ratio(c64(ratio), out, d) })
}

// DbFromPowerRatioF32 calls the Rust db_from_power_ratio function with float32 inputs.
func DbFromPowerRatioF32(ratio float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status { return C.rm_acoustics_db_from_power_ratio_f32(c32(ratio), out, d) })
}

// DbFromAmplitudeRatio calls the Rust db_from_amplitude_ratio function with float64 inputs.
func DbFromAmplitudeRatio(ratio float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_db_from_amplitude_ratio(c64(ratio), out, d) })
}

// DbFromAmplitudeRatioF32 calls the Rust db_from_amplitude_ratio function with float32 inputs.
func DbFromAmplitudeRatioF32(ratio float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_db_from_amplitude_ratio_f32(c32(ratio), out, d)
	})
}

// PowerRatioFromDb calls the Rust power_ratio_from_db function with float64 inputs.
func PowerRatioFromDb(level float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_power_ratio_from_db(c64(level), out, d) })
}

// PowerRatioFromDbF32 calls the Rust power_ratio_from_db function with float32 inputs.
func PowerRatioFromDbF32(level float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status { return C.rm_acoustics_power_ratio_from_db_f32(c32(level), out, d) })
}

// AmplitudeRatioFromDb calls the Rust amplitude_ratio_from_db function with float64 inputs.
func AmplitudeRatioFromDb(level float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_amplitude_ratio_from_db(c64(level), out, d) })
}

// AmplitudeRatioFromDbF32 calls the Rust amplitude_ratio_from_db function with float32 inputs.
func AmplitudeRatioFromDbF32(level float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_amplitude_ratio_from_db_f32(c32(level), out, d)
	})
}

// DbSum calls the Rust db_sum function with float64 inputs.
func DbSum(levels []float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_db_sum(pointer[c64](levels), C.size_t(len(levels)), out, d)
	})
}

// DbSumF32 calls the Rust db_sum function with float32 inputs.
func DbSumF32(levels []float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_db_sum_f32(pointer[c32](levels), C.size_t(len(levels)), out, d)
	})
}

// DbMean calls the Rust db_mean function with float64 inputs.
func DbMean(levels []float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_db_mean(pointer[c64](levels), C.size_t(len(levels)), out, d)
	})
}

// DbMeanF32 calls the Rust db_mean function with float32 inputs.
func DbMeanF32(levels []float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_db_mean_f32(pointer[c32](levels), C.size_t(len(levels)), out, d)
	})
}

// DbDifference calls the Rust db_difference function with float64 inputs.
func DbDifference(total float64, background float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_db_difference(c64(total), c64(background), out, d)
	})
}

// DbDifferenceF32 calls the Rust db_difference function with float32 inputs.
func DbDifferenceF32(total float32, background float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_db_difference_f32(c32(total), c32(background), out, d)
	})
}

// SpeedOfSoundAir calls the Rust speed_of_sound_air function with float64 inputs.
func SpeedOfSoundAir(t float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_speed_of_sound_air(c64(t), out, d) })
}

// SpeedOfSoundAirF32 calls the Rust speed_of_sound_air function with float32 inputs.
func SpeedOfSoundAirF32(t float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status { return C.rm_acoustics_speed_of_sound_air_f32(c32(t), out, d) })
}

// AirDensity calls the Rust air_density function with float64 inputs.
func AirDensity(t float64, p float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_air_density(c64(t), c64(p), out, d) })
}

// AirDensityF32 calls the Rust air_density function with float32 inputs.
func AirDensityF32(t float32, p float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status { return C.rm_acoustics_air_density_f32(c32(t), c32(p), out, d) })
}

// CharacteristicImpedanceAir calls the Rust characteristic_impedance_air function with float64 inputs.
func CharacteristicImpedanceAir(t float64, p float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_characteristic_impedance_air(c64(t), c64(p), out, d)
	})
}

// CharacteristicImpedanceAirF32 calls the Rust characteristic_impedance_air function with float32 inputs.
func CharacteristicImpedanceAirF32(t float32, p float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_characteristic_impedance_air_f32(c32(t), c32(p), out, d)
	})
}

// Wavelength calls the Rust wavelength function with float64 inputs.
func Wavelength(c float64, f float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_wavelength(c64(c), c64(f), out, d) })
}

// WavelengthF32 calls the Rust wavelength function with float32 inputs.
func WavelengthF32(c float32, f float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status { return C.rm_acoustics_wavelength_f32(c32(c), c32(f), out, d) })
}

// MassLawNormal calls the Rust mass_law_normal function with float64 inputs.
func MassLawNormal(surfaceMass float64, frequency float64, impedance float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_mass_law_normal(c64(surfaceMass), c64(frequency), c64(impedance), out, d)
	})
}

// MassLawNormalF32 calls the Rust mass_law_normal function with float32 inputs.
func MassLawNormalF32(surfaceMass float32, frequency float32, impedance float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_mass_law_normal_f32(c32(surfaceMass), c32(frequency), c32(impedance), out, d)
	})
}

// MassLawDiffuse calls the Rust mass_law_diffuse function with float64 inputs.
func MassLawDiffuse(surfaceMass float64, frequency float64, impedance float64, limitAngle float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_mass_law_diffuse(c64(surfaceMass), c64(frequency), c64(impedance), c64(limitAngle), out, d)
	})
}

// MassLawDiffuseF32 calls the Rust mass_law_diffuse function with float32 inputs.
func MassLawDiffuseF32(surfaceMass float32, frequency float32, impedance float32, limitAngle float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_mass_law_diffuse_f32(c32(surfaceMass), c32(frequency), c32(impedance), c32(limitAngle), out, d)
	})
}

// CriticalFrequency calls the Rust critical_frequency function with float64 inputs.
func CriticalFrequency(speed float64, thickness float64, youngModulus float64, density float64, poissonRatio float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_critical_frequency(c64(speed), c64(thickness), c64(youngModulus), c64(density), c64(poissonRatio), out, d)
	})
}

// CriticalFrequencyF32 calls the Rust critical_frequency function with float32 inputs.
func CriticalFrequencyF32(speed float32, thickness float32, youngModulus float32, density float32, poissonRatio float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_critical_frequency_f32(c32(speed), c32(thickness), c32(youngModulus), c32(density), c32(poissonRatio), out, d)
	})
}

// ExactCentreFrequency calls the Rust exact_centre_frequency function with float64 inputs.
func ExactCentreFrequency(fraction uint32, index int32) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_exact_centre_frequency(C.uint32_t(fraction), status(index), out, d)
	})
}

// ExactCentreFrequencyF32 calls the Rust exact_centre_frequency function with float32 inputs.
func ExactCentreFrequencyF32(fraction uint32, index int32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_exact_centre_frequency_f32(C.uint32_t(fraction), status(index), out, d)
	})
}

// BandEdges calls the Rust band_edges function with float64 inputs.
func BandEdges(fraction uint32, index int32) (acoustics.Band[float64], error) {
	b, err := invoke(func(out *C.rm_acoustics_band, d *detail) status {
		return C.rm_acoustics_band_edges(C.uint32_t(fraction), status(index), out, d)
	})
	return acoustics.Band[float64]{Lower: float64(b.lower), Centre: float64(b.centre), Upper: float64(b.upper)}, err
}

// BandEdgesF32 calls the Rust band_edges function with float32 inputs.
func BandEdgesF32(fraction uint32, index int32) (acoustics.Band[float32], error) {
	b, err := invoke(func(out *C.rm_acoustics_band_f32, d *detail) status {
		return C.rm_acoustics_band_edges_f32(C.uint32_t(fraction), status(index), out, d)
	})
	return acoustics.Band[float32]{Lower: float32(b.lower), Centre: float32(b.centre), Upper: float32(b.upper)}, err
}

// BandIndex calls the Rust band_index function with float64 inputs.
func BandIndex(fraction uint32, frequency float64) (int32, error) {
	out, err := invoke(func(out *status, d *detail) status {
		return C.rm_acoustics_band_index(C.uint32_t(fraction), c64(frequency), out, d)
	})
	return int32(out), err
}

// BandIndexF32 calls the Rust band_index function with float32 inputs.
func BandIndexF32(fraction uint32, frequency float32) (int32, error) {
	out, err := invoke(func(out *status, d *detail) status {
		return C.rm_acoustics_band_index_f32(C.uint32_t(fraction), c32(frequency), out, d)
	})
	return int32(out), err
}

// AWeighting calls the Rust a_weighting function with float64 inputs.
func AWeighting(frequency float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_a_weighting(c64(frequency), out, d) })
}

// AWeightingF32 calls the Rust a_weighting function with float32 inputs.
func AWeightingF32(frequency float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status { return C.rm_acoustics_a_weighting_f32(c32(frequency), out, d) })
}

// CWeighting calls the Rust c_weighting function with float64 inputs.
func CWeighting(frequency float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status { return C.rm_acoustics_c_weighting(c64(frequency), out, d) })
}

// CWeightingF32 calls the Rust c_weighting function with float32 inputs.
func CWeightingF32(frequency float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status { return C.rm_acoustics_c_weighting_f32(c32(frequency), out, d) })
}

// FrequencyWeighting calls the Rust frequency_weighting function with float64 inputs.
func FrequencyWeighting(weighting acoustics.Weighting, frequency float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_frequency_weighting(status(weighting), c64(frequency), out, d)
	})
}

// FrequencyWeightingF32 calls the Rust frequency_weighting function with float32 inputs.
func FrequencyWeightingF32(weighting acoustics.Weighting, frequency float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_frequency_weighting_f32(status(weighting), c32(frequency), out, d)
	})
}

// EquivalentLevel calls the Rust equivalent_level function with float64 inputs.
func EquivalentLevel(pressures []float64, reference float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_equivalent_level(pointer[c64](pressures), C.size_t(len(pressures)), c64(reference), out, d)
	})
}

// EquivalentLevelF32 calls the Rust equivalent_level function with float32 inputs.
func EquivalentLevelF32(pressures []float32, reference float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_equivalent_level_f32(pointer[c32](pressures), C.size_t(len(pressures)), c32(reference), out, d)
	})
}

// ExposureLevel calls the Rust exposure_level function with float64 inputs.
func ExposureLevel(pressures []float64, sampleRate float64, reference float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_exposure_level(pointer[c64](pressures), C.size_t(len(pressures)), c64(sampleRate), c64(reference), out, d)
	})
}

// ExposureLevelF32 calls the Rust exposure_level function with float32 inputs.
func ExposureLevelF32(pressures []float32, sampleRate float32, reference float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_exposure_level_f32(pointer[c32](pressures), C.size_t(len(pressures)), c32(sampleRate), c32(reference), out, d)
	})
}

// ExposureLevelFromLeq calls the Rust exposure_level_from_leq function with float64 inputs.
func ExposureLevelFromLeq(leq float64, duration float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_exposure_level_from_leq(c64(leq), c64(duration), out, d)
	})
}

// ExposureLevelFromLeqF32 calls the Rust exposure_level_from_leq function with float32 inputs.
func ExposureLevelFromLeqF32(leq float32, duration float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_exposure_level_from_leq_f32(c32(leq), c32(duration), out, d)
	})
}

// ExceedanceLevel calls the Rust exceedance_level function with float64 inputs.
func ExceedanceLevel(levels []float64, percent float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_exceedance_level(pointer[c64](levels), C.size_t(len(levels)), c64(percent), out, d)
	})
}

// ExceedanceLevelF32 calls the Rust exceedance_level function with float32 inputs.
func ExceedanceLevelF32(levels []float32, percent float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_exceedance_level_f32(pointer[c32](levels), C.size_t(len(levels)), c32(percent), out, d)
	})
}

// AbsorptionArea calls the Rust absorption_area function with float64 inputs.
func AbsorptionArea(areas []float64, coefficients []float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_absorption_area(pointer[c64](areas), C.size_t(len(areas)), pointer[c64](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// AbsorptionAreaF32 calls the Rust absorption_area function with float32 inputs.
func AbsorptionAreaF32(areas []float32, coefficients []float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_absorption_area_f32(pointer[c32](areas), C.size_t(len(areas)), pointer[c32](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// MeanAbsorptionCoefficient calls the Rust mean_absorption_coefficient function with float64 inputs.
func MeanAbsorptionCoefficient(areas []float64, coefficients []float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_mean_absorption_coefficient(pointer[c64](areas), C.size_t(len(areas)), pointer[c64](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// MeanAbsorptionCoefficientF32 calls the Rust mean_absorption_coefficient function with float32 inputs.
func MeanAbsorptionCoefficientF32(areas []float32, coefficients []float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_mean_absorption_coefficient_f32(pointer[c32](areas), C.size_t(len(areas)), pointer[c32](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// SabineReverberationTime calls the Rust sabine_reverberation_time function with float64 inputs.
func SabineReverberationTime(volume float64, absorptionArea float64, speed float64, attenuation float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_sabine_reverberation_time(c64(volume), c64(absorptionArea), c64(speed), c64(attenuation), out, d)
	})
}

// SabineReverberationTimeF32 calls the Rust sabine_reverberation_time function with float32 inputs.
func SabineReverberationTimeF32(volume float32, absorptionArea float32, speed float32, attenuation float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_sabine_reverberation_time_f32(c32(volume), c32(absorptionArea), c32(speed), c32(attenuation), out, d)
	})
}

// EyringReverberationTime calls the Rust eyring_reverberation_time function with float64 inputs.
func EyringReverberationTime(volume float64, surfaceArea float64, meanCoefficient float64, speed float64, attenuation float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_eyring_reverberation_time(c64(volume), c64(surfaceArea), c64(meanCoefficient), c64(speed), c64(attenuation), out, d)
	})
}

// EyringReverberationTimeF32 calls the Rust eyring_reverberation_time function with float32 inputs.
func EyringReverberationTimeF32(volume float32, surfaceArea float32, meanCoefficient float32, speed float32, attenuation float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_eyring_reverberation_time_f32(c32(volume), c32(surfaceArea), c32(meanCoefficient), c32(speed), c32(attenuation), out, d)
	})
}

// MillingtonReverberationTime calls the Rust millington_reverberation_time function with float64 inputs.
func MillingtonReverberationTime(volume float64, areas []float64, coefficients []float64, speed float64, attenuation float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_millington_reverberation_time(c64(volume), pointer[c64](areas), C.size_t(len(areas)), pointer[c64](coefficients), C.size_t(len(coefficients)), c64(speed), c64(attenuation), out, d)
	})
}

// MillingtonReverberationTimeF32 calls the Rust millington_reverberation_time function with float32 inputs.
func MillingtonReverberationTimeF32(volume float32, areas []float32, coefficients []float32, speed float32, attenuation float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_millington_reverberation_time_f32(c32(volume), pointer[c32](areas), C.size_t(len(areas)), pointer[c32](coefficients), C.size_t(len(coefficients)), c32(speed), c32(attenuation), out, d)
	})
}

// SchroederDecay calls the Rust schroeder_decay function with float64 inputs.
func SchroederDecay(impulse []float64, out []float64) error {
	var d detail
	return statusError(C.rm_acoustics_schroeder_decay(pointer[c64](impulse), C.size_t(len(impulse)), pointer[c64](out), C.size_t(len(out)), &d), &d)
}

// SchroederDecayF32 calls the Rust schroeder_decay function with float32 inputs.
func SchroederDecayF32(impulse []float32, out []float32) error {
	var d detail
	return statusError(C.rm_acoustics_schroeder_decay_f32(pointer[c32](impulse), C.size_t(len(impulse)), pointer[c32](out), C.size_t(len(out)), &d), &d)
}

// DecayTime calls the Rust decay_time function with float64 inputs.
func DecayTime(impulse []float64, sampleRate float64, decayRange acoustics.DecayRange, scratch []float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_decay_time(pointer[c64](impulse), C.size_t(len(impulse)), c64(sampleRate), status(decayRange), pointer[c64](scratch), C.size_t(len(scratch)), out, d)
	})
}

// DecayTimeF32 calls the Rust decay_time function with float32 inputs.
func DecayTimeF32(impulse []float32, sampleRate float32, decayRange acoustics.DecayRange, scratch []float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_decay_time_f32(pointer[c32](impulse), C.size_t(len(impulse)), c32(sampleRate), status(decayRange), pointer[c32](scratch), C.size_t(len(scratch)), out, d)
	})
}

// DecayTimeBetween calls the Rust decay_time_between function with float64 inputs.
func DecayTimeBetween(impulse []float64, sampleRate float64, startDb float64, endDb float64, scratch []float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_decay_time_between(pointer[c64](impulse), C.size_t(len(impulse)), c64(sampleRate), c64(startDb), c64(endDb), pointer[c64](scratch), C.size_t(len(scratch)), out, d)
	})
}

// DecayTimeBetweenF32 calls the Rust decay_time_between function with float32 inputs.
func DecayTimeBetweenF32(impulse []float32, sampleRate float32, startDb float32, endDb float32, scratch []float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_decay_time_between_f32(pointer[c32](impulse), C.size_t(len(impulse)), c32(sampleRate), c32(startDb), c32(endDb), pointer[c32](scratch), C.size_t(len(scratch)), out, d)
	})
}

// Clarity calls the Rust clarity function with float64 inputs.
func Clarity(impulse []float64, sampleRate float64, earlyTime float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_clarity(pointer[c64](impulse), C.size_t(len(impulse)), c64(sampleRate), c64(earlyTime), out, d)
	})
}

// ClarityF32 calls the Rust clarity function with float32 inputs.
func ClarityF32(impulse []float32, sampleRate float32, earlyTime float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_clarity_f32(pointer[c32](impulse), C.size_t(len(impulse)), c32(sampleRate), c32(earlyTime), out, d)
	})
}

// Definition calls the Rust definition function with float64 inputs.
func Definition(impulse []float64, sampleRate float64, earlyTime float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_definition(pointer[c64](impulse), C.size_t(len(impulse)), c64(sampleRate), c64(earlyTime), out, d)
	})
}

// DefinitionF32 calls the Rust definition function with float32 inputs.
func DefinitionF32(impulse []float32, sampleRate float32, earlyTime float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_definition_f32(pointer[c32](impulse), C.size_t(len(impulse)), c32(sampleRate), c32(earlyTime), out, d)
	})
}

// CentreTime calls the Rust centre_time function with float64 inputs.
func CentreTime(impulse []float64, sampleRate float64) (float64, error) {
	return scalar[float64](func(out *c64, d *detail) status {
		return C.rm_acoustics_centre_time(pointer[c64](impulse), C.size_t(len(impulse)), c64(sampleRate), out, d)
	})
}

// CentreTimeF32 calls the Rust centre_time function with float32 inputs.
func CentreTimeF32(impulse []float32, sampleRate float32) (float32, error) {
	return scalar[float32](func(out *c32, d *detail) status {
		return C.rm_acoustics_centre_time_f32(pointer[c32](impulse), C.size_t(len(impulse)), c32(sampleRate), out, d)
	})
}
