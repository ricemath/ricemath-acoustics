#ifndef RICEMATH_ACOUSTICS_UNCERTAIN_H
#define RICEMATH_ACOUSTICS_UNCERTAIN_H
/* Measured numbers (a value with a standard deviation) for the C API.
 * This header includes the plain header, which is unchanged.
 *
 * FROZEN LAYOUTS. The four structs below are frozen: field order, field types, sizes and
 * offsets never change. Each has its own guard, so another header can define the same type
 * under the same guard and both headers can be included in either order, in C and C++.
 *   rm_measured          { double value, std_dev; }                 16 bytes, offsets 0, 8
 *   rm_measured_out      { double value, std_dev; int32_t note; }   offsets 0, 8, 16
 *   rm_measured_f32      { float value, std_dev; }                  8 bytes, offsets 0, 4
 *   rm_measured_out_f32  { float value, std_dev; int32_t note; }    12 bytes, offsets 0, 4, 8
 * std_dev has the unit of value; for a temperature it is a temperature difference.
 * std_dev must be finite and not negative; 0 means an exact input.
 *
 * NOTE ENCODING. note 0 means nothing to report. Otherwise
 *   note = kind + 256 * (input position + 1)
 * where the input position is the zero-based C parameter position of the input. A kind alone
 * (no 256 part) names a seam with no named input.
 *   kind 1 near_limit:  the result is complete; the two-standard-deviation interval of the named
 *                       input leaves its valid range, or the nominal point is near a seam.
 *   kind 2 unavailable: value and std_dev are NaN.
 * A call that returns a note returns status 0, so always inspect note, also when status is 0.
 *
 * ERROR KINDS (new, added to the plain kinds 0 to 5; full code = kind + 256 * (position + 1)):
 *   16 bad_std_dev: a std_dev is negative, infinite or NaN; the position names that std_dev input.
 *   17 bad_correlation: the correlation matrix is not valid.
 *   18 all_unavailable: every output is unavailable; no output memory is written.
 * An error leaves all output memory unchanged. Correlation matrices are row-major; NULL means
 * the identity. Plain error codes and statuses are unchanged.
 *
 * rm_acoustics_note_text returns static nul-terminated text for the kind of a note; do not free it.
 */
#include "ricemath_acoustics.h"
#ifdef __cplusplus
extern "C" {
#endif

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

#define RM_ACOUSTICS_NOTE_NEAR_LIMIT 1
#define RM_ACOUSTICS_NOTE_UNAVAILABLE 2
#define RM_ACOUSTICS_BAD_STD_DEV 16
#define RM_ACOUSTICS_BAD_CORRELATION 17
#define RM_ACOUSTICS_ALL_UNAVAILABLE 18

/* BEGIN GENERATED MEASURED CALLS: python3 -I tools/gen_capi.py */
/* Measured and linked-input calls of `air_density`. */
int32_t rm_acoustics_air_density_u(rm_measured temperature, rm_measured pressure, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_air_density_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_air_density_f32_u(rm_measured_f32 temperature, rm_measured_f32 pressure, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_air_density_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `characteristic_impedance_air`. */
int32_t rm_acoustics_characteristic_impedance_air_u(rm_measured temperature, rm_measured pressure, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_characteristic_impedance_air_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_characteristic_impedance_air_f32_u(rm_measured_f32 temperature, rm_measured_f32 pressure, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_characteristic_impedance_air_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `heat_capacity_ratio_humid_air`. */
int32_t rm_acoustics_heat_capacity_ratio_humid_air_u(rm_measured vapour_fraction, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_heat_capacity_ratio_humid_air_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_heat_capacity_ratio_humid_air_f32_u(rm_measured_f32 vapour_fraction, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `humid_air_density`. */
int32_t rm_acoustics_humid_air_density_u(rm_measured temperature, rm_measured pressure, rm_measured vapour_fraction, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_humid_air_density_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_humid_air_density_f32_u(rm_measured_f32 temperature, rm_measured_f32 pressure, rm_measured_f32 vapour_fraction, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_humid_air_density_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `molar_mass_humid_air`. */
int32_t rm_acoustics_molar_mass_humid_air_u(rm_measured vapour_fraction, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_molar_mass_humid_air_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_molar_mass_humid_air_f32_u(rm_measured_f32 vapour_fraction, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_molar_mass_humid_air_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `speed_of_sound_air`. */
int32_t rm_acoustics_speed_of_sound_air_u(rm_measured temperature, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_air_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_air_f32_u(rm_measured_f32 temperature, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_air_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `speed_of_sound_humid_air`. */
int32_t rm_acoustics_speed_of_sound_humid_air_u(rm_measured temperature, rm_measured vapour_fraction, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_humid_air_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_humid_air_f32_u(rm_measured_f32 temperature, rm_measured_f32 vapour_fraction, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_speed_of_sound_humid_air_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `wavelength`. */
int32_t rm_acoustics_wavelength_u(rm_measured speed, rm_measured frequency, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_wavelength_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_wavelength_f32_u(rm_measured_f32 speed, rm_measured_f32 frequency, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_wavelength_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `amplitude_ratio_from_db`. */
int32_t rm_acoustics_amplitude_ratio_from_db_u(rm_measured level, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_amplitude_ratio_from_db_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_amplitude_ratio_from_db_f32_u(rm_measured_f32 level, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_amplitude_ratio_from_db_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `db_difference`. */
int32_t rm_acoustics_db_difference_u(rm_measured total, rm_measured background, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_difference_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_difference_f32_u(rm_measured_f32 total, rm_measured_f32 background, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_difference_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `db_from_amplitude_ratio`. */
int32_t rm_acoustics_db_from_amplitude_ratio_u(rm_measured ratio, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_amplitude_ratio_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_amplitude_ratio_f32_u(rm_measured_f32 ratio, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_amplitude_ratio_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `db_from_power_ratio`. */
int32_t rm_acoustics_db_from_power_ratio_u(rm_measured ratio, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_power_ratio_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_power_ratio_f32_u(rm_measured_f32 ratio, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_db_from_power_ratio_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `power_ratio_from_db`. */
int32_t rm_acoustics_power_ratio_from_db_u(rm_measured level, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_power_ratio_from_db_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_power_ratio_from_db_f32_u(rm_measured_f32 level, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_power_ratio_from_db_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `allowed_duration`. */
int32_t rm_acoustics_allowed_duration_u(rm_measured level, rm_measured criterion_level, rm_measured criterion_duration, rm_measured exchange_rate, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_allowed_duration_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_allowed_duration_f32_u(rm_measured_f32 level, rm_measured_f32 criterion_level, rm_measured_f32 criterion_duration, rm_measured_f32 exchange_rate, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_allowed_duration_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `dose_to_twa`. */
int32_t rm_acoustics_dose_to_twa_u(rm_measured dose, rm_measured criterion_level, rm_measured exchange_rate, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_dose_to_twa_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_dose_to_twa_f32_u(rm_measured_f32 dose, rm_measured_f32 criterion_level, rm_measured_f32 exchange_rate, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_dose_to_twa_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `exposure_level_from_leq`. */
int32_t rm_acoustics_exposure_level_from_leq_u(rm_measured leq, rm_measured duration, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exposure_level_from_leq_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exposure_level_from_leq_f32_u(rm_measured_f32 leq, rm_measured_f32 duration, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_exposure_level_from_leq_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `critical_frequency`. */
int32_t rm_acoustics_critical_frequency_u(rm_measured speed, rm_measured thickness, rm_measured young_modulus, rm_measured density, rm_measured poisson_ratio, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_frequency_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_frequency_f32_u(rm_measured_f32 speed, rm_measured_f32 thickness, rm_measured_f32 young_modulus, rm_measured_f32 density, rm_measured_f32 poisson_ratio, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_frequency_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `mass_law_diffuse`. */
int32_t rm_acoustics_mass_law_diffuse_u(rm_measured surface_mass, rm_measured frequency, rm_measured impedance, rm_measured limit_angle, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_diffuse_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_diffuse_f32_u(rm_measured_f32 surface_mass, rm_measured_f32 frequency, rm_measured_f32 impedance, rm_measured_f32 limit_angle, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_diffuse_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `mass_law_normal`. */
int32_t rm_acoustics_mass_law_normal_u(rm_measured surface_mass, rm_measured frequency, rm_measured impedance, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_normal_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_normal_f32_u(rm_measured_f32 surface_mass, rm_measured_f32 frequency, rm_measured_f32 impedance, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mass_law_normal_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `critical_distance`. */
int32_t rm_acoustics_critical_distance_u(rm_measured directivity, rm_measured room_constant, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_distance_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_distance_f32_u(rm_measured_f32 directivity, rm_measured_f32 room_constant, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_critical_distance_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `direct_reverberant_level`. */
int32_t rm_acoustics_direct_reverberant_level_u(rm_measured power_level, rm_measured directivity, rm_measured distance, rm_measured room_constant, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_direct_reverberant_level_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_direct_reverberant_level_f32_u(rm_measured_f32 power_level, rm_measured_f32 directivity, rm_measured_f32 distance, rm_measured_f32 room_constant, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_direct_reverberant_level_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `eyring_mean_coefficient`. */
int32_t rm_acoustics_eyring_mean_coefficient_u(rm_measured volume, rm_measured surface_area, rm_measured reverberation_time, rm_measured speed, rm_measured attenuation, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_mean_coefficient_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_mean_coefficient_f32_u(rm_measured_f32 volume, rm_measured_f32 surface_area, rm_measured_f32 reverberation_time, rm_measured_f32 speed, rm_measured_f32 attenuation, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_mean_coefficient_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `eyring_reverberation_time`. */
int32_t rm_acoustics_eyring_reverberation_time_u(rm_measured volume, rm_measured surface_area, rm_measured mean_coefficient, rm_measured speed, rm_measured attenuation, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_reverberation_time_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_reverberation_time_f32_u(rm_measured_f32 volume, rm_measured_f32 surface_area, rm_measured_f32 mean_coefficient, rm_measured_f32 speed, rm_measured_f32 attenuation, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_eyring_reverberation_time_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `mean_free_path`. */
int32_t rm_acoustics_mean_free_path_u(rm_measured volume, rm_measured area, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mean_free_path_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mean_free_path_f32_u(rm_measured_f32 volume, rm_measured_f32 area, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mean_free_path_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `modal_density`. */
int32_t rm_acoustics_modal_density_u(rm_measured volume, rm_measured area, rm_measured edge_length, rm_measured frequency, rm_measured speed, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_modal_density_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_modal_density_f32_u(rm_measured_f32 volume, rm_measured_f32 area, rm_measured_f32 edge_length, rm_measured_f32 frequency, rm_measured_f32 speed, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_modal_density_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `mode_count`. */
int32_t rm_acoustics_mode_count_u(rm_measured volume, rm_measured area, rm_measured edge_length, rm_measured frequency, rm_measured speed, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mode_count_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mode_count_f32_u(rm_measured_f32 volume, rm_measured_f32 area, rm_measured_f32 edge_length, rm_measured_f32 frequency, rm_measured_f32 speed, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_mode_count_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `room_constant`. */
int32_t rm_acoustics_room_constant_u(rm_measured absorption_area, rm_measured mean_coefficient, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_room_constant_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_room_constant_f32_u(rm_measured_f32 absorption_area, rm_measured_f32 mean_coefficient, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_room_constant_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `sabine_absorption_area`. */
int32_t rm_acoustics_sabine_absorption_area_u(rm_measured volume, rm_measured reverberation_time, rm_measured speed, rm_measured attenuation, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_absorption_area_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_absorption_area_f32_u(rm_measured_f32 volume, rm_measured_f32 reverberation_time, rm_measured_f32 speed, rm_measured_f32 attenuation, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_absorption_area_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `sabine_reverberation_time`. */
int32_t rm_acoustics_sabine_reverberation_time_u(rm_measured volume, rm_measured absorption_area, rm_measured speed, rm_measured attenuation, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_reverberation_time_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_reverberation_time_f32_u(rm_measured_f32 volume, rm_measured_f32 absorption_area, rm_measured_f32 speed, rm_measured_f32 attenuation, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_sabine_reverberation_time_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `schroeder_frequency`. */
int32_t rm_acoustics_schroeder_frequency_u(rm_measured reverberation_time, rm_measured volume, rm_measured speed, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_schroeder_frequency_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_schroeder_frequency_f32_u(rm_measured_f32 reverberation_time, rm_measured_f32 volume, rm_measured_f32 speed, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_schroeder_frequency_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `a_weighting`. */
int32_t rm_acoustics_a_weighting_u(rm_measured frequency, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_a_weighting_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_a_weighting_f32_u(rm_measured_f32 frequency, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_a_weighting_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `c_weighting`. */
int32_t rm_acoustics_c_weighting_u(rm_measured frequency, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_c_weighting_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_c_weighting_f32_u(rm_measured_f32 frequency, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_c_weighting_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* Measured and linked-input calls of `frequency_weighting`. */
int32_t rm_acoustics_frequency_weighting_u(int32_t weighting, rm_measured frequency, rm_measured_out *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_frequency_weighting_propagate(int32_t weighting, const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_frequency_weighting_f32_u(int32_t weighting, rm_measured_f32 frequency, rm_measured_out_f32 *out, rm_acoustics_error_detail *detail);
int32_t rm_acoustics_frequency_weighting_f32_propagate(int32_t weighting, const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_acoustics_error_detail *detail);
/* END GENERATED MEASURED CALLS */

const char *rm_acoustics_note_text(int32_t note);

#ifdef __cplusplus
}
#endif
#endif
