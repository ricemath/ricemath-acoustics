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

// pointer keeps empty slices nonnull so the core validates them in argument order.
// The conversion is confined to the C boundary; Go owns the scalar-only storage.
func pointer[R ~float32 | ~float64, T acoustics.Float](a []T) *R {
	if len(a) == 0 {
		a = make([]T, 1)
	}
	return (*R)(unsafe.Pointer(&a[0]))
}

func statusError(code C.int32_t, d *C.rm_acoustics_error_detail) error {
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

func invoke[R any](f func(*R, *C.rm_acoustics_error_detail) C.int32_t) (R, error) {
	var out R
	var detail C.rm_acoustics_error_detail
	code := f(&out, &detail)
	return out, statusError(code, &detail)
}

func scalar[T acoustics.Float, R ~float32 | ~float64 | ~int32](f func(*R, *C.rm_acoustics_error_detail) C.int32_t) (T, error) {
	out, err := invoke(f)
	return T(out), err
}

// DbFromPowerRatio calls the Rust db_from_power_ratio function with float64 inputs.
func DbFromPowerRatio(ratio float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_from_power_ratio(C.double(ratio), out, d)
	})
}

// DbFromPowerRatioF32 calls the Rust db_from_power_ratio function with float32 inputs.
func DbFromPowerRatioF32(ratio float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_from_power_ratio_f32(C.float(ratio), out, d)
	})
}

// DbFromAmplitudeRatio calls the Rust db_from_amplitude_ratio function with float64 inputs.
func DbFromAmplitudeRatio(ratio float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_from_amplitude_ratio(C.double(ratio), out, d)
	})
}

// DbFromAmplitudeRatioF32 calls the Rust db_from_amplitude_ratio function with float32 inputs.
func DbFromAmplitudeRatioF32(ratio float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_from_amplitude_ratio_f32(C.float(ratio), out, d)
	})
}

// PowerRatioFromDb calls the Rust power_ratio_from_db function with float64 inputs.
func PowerRatioFromDb(level float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_power_ratio_from_db(C.double(level), out, d)
	})
}

// PowerRatioFromDbF32 calls the Rust power_ratio_from_db function with float32 inputs.
func PowerRatioFromDbF32(level float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_power_ratio_from_db_f32(C.float(level), out, d)
	})
}

// AmplitudeRatioFromDb calls the Rust amplitude_ratio_from_db function with float64 inputs.
func AmplitudeRatioFromDb(level float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_amplitude_ratio_from_db(C.double(level), out, d)
	})
}

// AmplitudeRatioFromDbF32 calls the Rust amplitude_ratio_from_db function with float32 inputs.
func AmplitudeRatioFromDbF32(level float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_amplitude_ratio_from_db_f32(C.float(level), out, d)
	})
}

// DbSum calls the Rust db_sum function with float64 inputs.
func DbSum(levels []float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_sum(pointer[C.double](levels), C.size_t(len(levels)), out, d)
	})
}

// DbSumF32 calls the Rust db_sum function with float32 inputs.
func DbSumF32(levels []float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_sum_f32(pointer[C.float](levels), C.size_t(len(levels)), out, d)
	})
}

// DbMean calls the Rust db_mean function with float64 inputs.
func DbMean(levels []float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_mean(pointer[C.double](levels), C.size_t(len(levels)), out, d)
	})
}

// DbMeanF32 calls the Rust db_mean function with float32 inputs.
func DbMeanF32(levels []float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_mean_f32(pointer[C.float](levels), C.size_t(len(levels)), out, d)
	})
}

// DbDifference calls the Rust db_difference function with float64 inputs.
func DbDifference(total float64, background float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_difference(C.double(total), C.double(background), out, d)
	})
}

// DbDifferenceF32 calls the Rust db_difference function with float32 inputs.
func DbDifferenceF32(total float32, background float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_db_difference_f32(C.float(total), C.float(background), out, d)
	})
}

// SpeedOfSoundAir calls the Rust speed_of_sound_air function with float64 inputs.
func SpeedOfSoundAir(t float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_speed_of_sound_air(C.double(t), out, d)
	})
}

// SpeedOfSoundAirF32 calls the Rust speed_of_sound_air function with float32 inputs.
func SpeedOfSoundAirF32(t float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_speed_of_sound_air_f32(C.float(t), out, d)
	})
}

// AirDensity calls the Rust air_density function with float64 inputs.
func AirDensity(t float64, p float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_air_density(C.double(t), C.double(p), out, d)
	})
}

// AirDensityF32 calls the Rust air_density function with float32 inputs.
func AirDensityF32(t float32, p float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_air_density_f32(C.float(t), C.float(p), out, d)
	})
}

// CharacteristicImpedanceAir calls the Rust characteristic_impedance_air function with float64 inputs.
func CharacteristicImpedanceAir(t float64, p float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_characteristic_impedance_air(C.double(t), C.double(p), out, d)
	})
}

// CharacteristicImpedanceAirF32 calls the Rust characteristic_impedance_air function with float32 inputs.
func CharacteristicImpedanceAirF32(t float32, p float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_characteristic_impedance_air_f32(C.float(t), C.float(p), out, d)
	})
}

// Wavelength calls the Rust wavelength function with float64 inputs.
func Wavelength(c float64, f float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_wavelength(C.double(c), C.double(f), out, d)
	})
}

// WavelengthF32 calls the Rust wavelength function with float32 inputs.
func WavelengthF32(c float32, f float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_wavelength_f32(C.float(c), C.float(f), out, d)
	})
}

// MassLawNormal calls the Rust mass_law_normal function with float64 inputs.
func MassLawNormal(surfaceMass float64, frequency float64, impedance float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_mass_law_normal(C.double(surfaceMass), C.double(frequency), C.double(impedance), out, d)
	})
}

// MassLawNormalF32 calls the Rust mass_law_normal function with float32 inputs.
func MassLawNormalF32(surfaceMass float32, frequency float32, impedance float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_mass_law_normal_f32(C.float(surfaceMass), C.float(frequency), C.float(impedance), out, d)
	})
}

// MassLawDiffuse calls the Rust mass_law_diffuse function with float64 inputs.
func MassLawDiffuse(surfaceMass float64, frequency float64, impedance float64, limitAngle float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_mass_law_diffuse(C.double(surfaceMass), C.double(frequency), C.double(impedance), C.double(limitAngle), out, d)
	})
}

// MassLawDiffuseF32 calls the Rust mass_law_diffuse function with float32 inputs.
func MassLawDiffuseF32(surfaceMass float32, frequency float32, impedance float32, limitAngle float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_mass_law_diffuse_f32(C.float(surfaceMass), C.float(frequency), C.float(impedance), C.float(limitAngle), out, d)
	})
}

// CriticalFrequency calls the Rust critical_frequency function with float64 inputs.
func CriticalFrequency(speed float64, thickness float64, youngModulus float64, density float64, poissonRatio float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_critical_frequency(C.double(speed), C.double(thickness), C.double(youngModulus), C.double(density), C.double(poissonRatio), out, d)
	})
}

// CriticalFrequencyF32 calls the Rust critical_frequency function with float32 inputs.
func CriticalFrequencyF32(speed float32, thickness float32, youngModulus float32, density float32, poissonRatio float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_critical_frequency_f32(C.float(speed), C.float(thickness), C.float(youngModulus), C.float(density), C.float(poissonRatio), out, d)
	})
}

// ExactCentreFrequency calls the Rust exact_centre_frequency function with float64 inputs.
func ExactCentreFrequency(fraction uint32, index int32) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exact_centre_frequency(C.uint32_t(fraction), C.int32_t(index), out, d)
	})
}

// ExactCentreFrequencyF32 calls the Rust exact_centre_frequency function with float32 inputs.
func ExactCentreFrequencyF32(fraction uint32, index int32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exact_centre_frequency_f32(C.uint32_t(fraction), C.int32_t(index), out, d)
	})
}

// BandEdges calls the Rust band_edges function with float64 inputs.
func BandEdges(fraction uint32, index int32) (acoustics.Band[float64], error) {
	b, err := invoke(func(out *C.rm_acoustics_band, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_band_edges(C.uint32_t(fraction), C.int32_t(index), out, d)
	})
	return acoustics.Band[float64]{Lower: float64(b.lower), Centre: float64(b.centre), Upper: float64(b.upper)}, err
}

// BandEdgesF32 calls the Rust band_edges function with float32 inputs.
func BandEdgesF32(fraction uint32, index int32) (acoustics.Band[float32], error) {
	b, err := invoke(func(out *C.rm_acoustics_band_f32, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_band_edges_f32(C.uint32_t(fraction), C.int32_t(index), out, d)
	})
	return acoustics.Band[float32]{Lower: float32(b.lower), Centre: float32(b.centre), Upper: float32(b.upper)}, err
}

// BandIndex calls the Rust band_index function with float64 inputs.
func BandIndex(fraction uint32, frequency float64) (int32, error) {
	out, err := invoke(func(out *C.int32_t, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_band_index(C.uint32_t(fraction), C.double(frequency), out, d)
	})
	return int32(out), err
}

// BandIndexF32 calls the Rust band_index function with float32 inputs.
func BandIndexF32(fraction uint32, frequency float32) (int32, error) {
	out, err := invoke(func(out *C.int32_t, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_band_index_f32(C.uint32_t(fraction), C.float(frequency), out, d)
	})
	return int32(out), err
}

// AWeighting calls the Rust a_weighting function with float64 inputs.
func AWeighting(frequency float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_a_weighting(C.double(frequency), out, d)
	})
}

// AWeightingF32 calls the Rust a_weighting function with float32 inputs.
func AWeightingF32(frequency float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_a_weighting_f32(C.float(frequency), out, d)
	})
}

// CWeighting calls the Rust c_weighting function with float64 inputs.
func CWeighting(frequency float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_c_weighting(C.double(frequency), out, d)
	})
}

// CWeightingF32 calls the Rust c_weighting function with float32 inputs.
func CWeightingF32(frequency float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_c_weighting_f32(C.float(frequency), out, d)
	})
}

// FrequencyWeighting calls the Rust frequency_weighting function with float64 inputs.
func FrequencyWeighting(weighting acoustics.Weighting, frequency float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_frequency_weighting(C.int32_t(weighting), C.double(frequency), out, d)
	})
}

// FrequencyWeightingF32 calls the Rust frequency_weighting function with float32 inputs.
func FrequencyWeightingF32(weighting acoustics.Weighting, frequency float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_frequency_weighting_f32(C.int32_t(weighting), C.float(frequency), out, d)
	})
}

// EquivalentLevel calls the Rust equivalent_level function with float64 inputs.
func EquivalentLevel(pressures []float64, reference float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_equivalent_level(pointer[C.double](pressures), C.size_t(len(pressures)), C.double(reference), out, d)
	})
}

// EquivalentLevelF32 calls the Rust equivalent_level function with float32 inputs.
func EquivalentLevelF32(pressures []float32, reference float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_equivalent_level_f32(pointer[C.float](pressures), C.size_t(len(pressures)), C.float(reference), out, d)
	})
}

// ExposureLevel calls the Rust exposure_level function with float64 inputs.
func ExposureLevel(pressures []float64, sampleRate float64, reference float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exposure_level(pointer[C.double](pressures), C.size_t(len(pressures)), C.double(sampleRate), C.double(reference), out, d)
	})
}

// ExposureLevelF32 calls the Rust exposure_level function with float32 inputs.
func ExposureLevelF32(pressures []float32, sampleRate float32, reference float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exposure_level_f32(pointer[C.float](pressures), C.size_t(len(pressures)), C.float(sampleRate), C.float(reference), out, d)
	})
}

// ExposureLevelFromLeq calls the Rust exposure_level_from_leq function with float64 inputs.
func ExposureLevelFromLeq(leq float64, duration float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exposure_level_from_leq(C.double(leq), C.double(duration), out, d)
	})
}

// ExposureLevelFromLeqF32 calls the Rust exposure_level_from_leq function with float32 inputs.
func ExposureLevelFromLeqF32(leq float32, duration float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exposure_level_from_leq_f32(C.float(leq), C.float(duration), out, d)
	})
}

// ExceedanceLevel calls the Rust exceedance_level function with float64 inputs.
func ExceedanceLevel(levels []float64, percent float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exceedance_level(pointer[C.double](levels), C.size_t(len(levels)), C.double(percent), out, d)
	})
}

// ExceedanceLevelF32 calls the Rust exceedance_level function with float32 inputs.
func ExceedanceLevelF32(levels []float32, percent float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_exceedance_level_f32(pointer[C.float](levels), C.size_t(len(levels)), C.float(percent), out, d)
	})
}

// AbsorptionArea calls the Rust absorption_area function with float64 inputs.
func AbsorptionArea(areas []float64, coefficients []float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_absorption_area(pointer[C.double](areas), C.size_t(len(areas)), pointer[C.double](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// AbsorptionAreaF32 calls the Rust absorption_area function with float32 inputs.
func AbsorptionAreaF32(areas []float32, coefficients []float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_absorption_area_f32(pointer[C.float](areas), C.size_t(len(areas)), pointer[C.float](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// MeanAbsorptionCoefficient calls the Rust mean_absorption_coefficient function with float64 inputs.
func MeanAbsorptionCoefficient(areas []float64, coefficients []float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_mean_absorption_coefficient(pointer[C.double](areas), C.size_t(len(areas)), pointer[C.double](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// MeanAbsorptionCoefficientF32 calls the Rust mean_absorption_coefficient function with float32 inputs.
func MeanAbsorptionCoefficientF32(areas []float32, coefficients []float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_mean_absorption_coefficient_f32(pointer[C.float](areas), C.size_t(len(areas)), pointer[C.float](coefficients), C.size_t(len(coefficients)), out, d)
	})
}

// SabineReverberationTime calls the Rust sabine_reverberation_time function with float64 inputs.
func SabineReverberationTime(volume float64, absorptionArea float64, speed float64, attenuation float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_sabine_reverberation_time(C.double(volume), C.double(absorptionArea), C.double(speed), C.double(attenuation), out, d)
	})
}

// SabineReverberationTimeF32 calls the Rust sabine_reverberation_time function with float32 inputs.
func SabineReverberationTimeF32(volume float32, absorptionArea float32, speed float32, attenuation float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_sabine_reverberation_time_f32(C.float(volume), C.float(absorptionArea), C.float(speed), C.float(attenuation), out, d)
	})
}

// EyringReverberationTime calls the Rust eyring_reverberation_time function with float64 inputs.
func EyringReverberationTime(volume float64, surfaceArea float64, meanCoefficient float64, speed float64, attenuation float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_eyring_reverberation_time(C.double(volume), C.double(surfaceArea), C.double(meanCoefficient), C.double(speed), C.double(attenuation), out, d)
	})
}

// EyringReverberationTimeF32 calls the Rust eyring_reverberation_time function with float32 inputs.
func EyringReverberationTimeF32(volume float32, surfaceArea float32, meanCoefficient float32, speed float32, attenuation float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_eyring_reverberation_time_f32(C.float(volume), C.float(surfaceArea), C.float(meanCoefficient), C.float(speed), C.float(attenuation), out, d)
	})
}

// MillingtonReverberationTime calls the Rust millington_reverberation_time function with float64 inputs.
func MillingtonReverberationTime(volume float64, areas []float64, coefficients []float64, speed float64, attenuation float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_millington_reverberation_time(C.double(volume), pointer[C.double](areas), C.size_t(len(areas)), pointer[C.double](coefficients), C.size_t(len(coefficients)), C.double(speed), C.double(attenuation), out, d)
	})
}

// MillingtonReverberationTimeF32 calls the Rust millington_reverberation_time function with float32 inputs.
func MillingtonReverberationTimeF32(volume float32, areas []float32, coefficients []float32, speed float32, attenuation float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_millington_reverberation_time_f32(C.float(volume), pointer[C.float](areas), C.size_t(len(areas)), pointer[C.float](coefficients), C.size_t(len(coefficients)), C.float(speed), C.float(attenuation), out, d)
	})
}

// SchroederDecay calls the Rust schroeder_decay function with float64 inputs.
func SchroederDecay(impulse []float64, out []float64) error {
	var d C.rm_acoustics_error_detail
	return statusError(C.rm_acoustics_schroeder_decay(pointer[C.double](impulse), C.size_t(len(impulse)), pointer[C.double](out), C.size_t(len(out)), &d), &d)
}

// SchroederDecayF32 calls the Rust schroeder_decay function with float32 inputs.
func SchroederDecayF32(impulse []float32, out []float32) error {
	var d C.rm_acoustics_error_detail
	return statusError(C.rm_acoustics_schroeder_decay_f32(pointer[C.float](impulse), C.size_t(len(impulse)), pointer[C.float](out), C.size_t(len(out)), &d), &d)
}

// DecayTime calls the Rust decay_time function with float64 inputs.
func DecayTime(impulse []float64, sampleRate float64, decayRange acoustics.DecayRange, scratch []float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_decay_time(pointer[C.double](impulse), C.size_t(len(impulse)), C.double(sampleRate), C.int32_t(decayRange), pointer[C.double](scratch), C.size_t(len(scratch)), out, d)
	})
}

// DecayTimeF32 calls the Rust decay_time function with float32 inputs.
func DecayTimeF32(impulse []float32, sampleRate float32, decayRange acoustics.DecayRange, scratch []float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_decay_time_f32(pointer[C.float](impulse), C.size_t(len(impulse)), C.float(sampleRate), C.int32_t(decayRange), pointer[C.float](scratch), C.size_t(len(scratch)), out, d)
	})
}

// DecayTimeBetween calls the Rust decay_time_between function with float64 inputs.
func DecayTimeBetween(impulse []float64, sampleRate float64, startDb float64, endDb float64, scratch []float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_decay_time_between(pointer[C.double](impulse), C.size_t(len(impulse)), C.double(sampleRate), C.double(startDb), C.double(endDb), pointer[C.double](scratch), C.size_t(len(scratch)), out, d)
	})
}

// DecayTimeBetweenF32 calls the Rust decay_time_between function with float32 inputs.
func DecayTimeBetweenF32(impulse []float32, sampleRate float32, startDb float32, endDb float32, scratch []float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_decay_time_between_f32(pointer[C.float](impulse), C.size_t(len(impulse)), C.float(sampleRate), C.float(startDb), C.float(endDb), pointer[C.float](scratch), C.size_t(len(scratch)), out, d)
	})
}

// Clarity calls the Rust clarity function with float64 inputs.
func Clarity(impulse []float64, sampleRate float64, earlyTime float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_clarity(pointer[C.double](impulse), C.size_t(len(impulse)), C.double(sampleRate), C.double(earlyTime), out, d)
	})
}

// ClarityF32 calls the Rust clarity function with float32 inputs.
func ClarityF32(impulse []float32, sampleRate float32, earlyTime float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_clarity_f32(pointer[C.float](impulse), C.size_t(len(impulse)), C.float(sampleRate), C.float(earlyTime), out, d)
	})
}

// Definition calls the Rust definition function with float64 inputs.
func Definition(impulse []float64, sampleRate float64, earlyTime float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_definition(pointer[C.double](impulse), C.size_t(len(impulse)), C.double(sampleRate), C.double(earlyTime), out, d)
	})
}

// DefinitionF32 calls the Rust definition function with float32 inputs.
func DefinitionF32(impulse []float32, sampleRate float32, earlyTime float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_definition_f32(pointer[C.float](impulse), C.size_t(len(impulse)), C.float(sampleRate), C.float(earlyTime), out, d)
	})
}

// CentreTime calls the Rust centre_time function with float64 inputs.
func CentreTime(impulse []float64, sampleRate float64) (float64, error) {
	return scalar[float64](func(out *C.double, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_centre_time(pointer[C.double](impulse), C.size_t(len(impulse)), C.double(sampleRate), out, d)
	})
}

// CentreTimeF32 calls the Rust centre_time function with float32 inputs.
func CentreTimeF32(impulse []float32, sampleRate float32) (float32, error) {
	return scalar[float32](func(out *C.float, d *C.rm_acoustics_error_detail) C.int32_t {
		return C.rm_acoustics_centre_time_f32(pointer[C.float](impulse), C.size_t(len(impulse)), C.float(sampleRate), out, d)
	})
}
