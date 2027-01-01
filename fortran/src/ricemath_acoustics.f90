! Fortran binding of the C library of capi/ (header capi/include/ricemath_acoustics.h).
! One bind(C) interface per C function and one subroutine per function.
! Every subroutine ends with an integer status: 0 is ok, any other value is an error code
! (see error_kind and error_kind_name). The result is the argument before status.
! Array lengths come from the arrays. Unsigned 32-bit C arguments are integer(c_int32_t).
module ricemath_acoustics
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: ra_band, ra_band_f32, error_kind, error_kind_name, version
  integer, parameter, public :: RA_OK = 0, RA_INVALID_INPUT = 1, RA_NO_VALUE = 2
  integer, parameter, public :: RA_NULL_POINTER = 3, RA_PANIC = 4, RA_UNKNOWN_ERROR = 5
  integer, parameter, public :: RA_WEIGHTING_A = 0, RA_WEIGHTING_C = 1, RA_WEIGHTING_Z = 2
  integer, parameter, public :: RA_DECAY_RANGE_EARLY_DECAY = 0, RA_DECAY_RANGE_T20 = 1
  integer, parameter, public :: RA_DECAY_RANGE_T30 = 2
  type, bind(C) :: ra_band
    real(c_double) :: lower, centre, upper
  end type
  type, bind(C) :: ra_band_f32
    real(c_float) :: lower, centre, upper
  end type
  ! Matches the C record field order; loudest is a zero-based size_t index.
  type, bind(C) :: ra_level_at_distance
    real(c_double) :: level_sum, attenuation, level
    integer(c_size_t) :: loudest
    real(c_double) :: above_loudest
  end type
  public :: ra_level_at_distance, level_sum_and_distance
  public :: db_from_power_ratio
  public :: db_from_power_ratio_f32
  public :: db_from_amplitude_ratio
  public :: db_from_amplitude_ratio_f32
  public :: power_ratio_from_db
  public :: power_ratio_from_db_f32
  public :: amplitude_ratio_from_db
  public :: amplitude_ratio_from_db_f32
  public :: db_sum
  public :: db_sum_f32
  public :: db_mean
  public :: db_mean_f32
  public :: db_difference
  public :: db_difference_f32
  public :: speed_of_sound_air
  public :: speed_of_sound_air_f32
  public :: air_density
  public :: air_density_f32
  public :: characteristic_impedance_air
  public :: characteristic_impedance_air_f32
  public :: wavelength
  public :: wavelength_f32
  public :: mass_law_normal
  public :: mass_law_normal_f32
  public :: mass_law_diffuse
  public :: mass_law_diffuse_f32
  public :: critical_frequency
  public :: critical_frequency_f32
  public :: exact_centre_frequency
  public :: exact_centre_frequency_f32
  public :: band_edges
  public :: band_edges_f32
  public :: band_index
  public :: band_index_f32
  public :: a_weighting
  public :: a_weighting_f32
  public :: c_weighting
  public :: c_weighting_f32
  public :: frequency_weighting
  public :: frequency_weighting_f32
  public :: equivalent_level
  public :: equivalent_level_f32
  public :: exposure_level
  public :: exposure_level_f32
  public :: exposure_level_from_leq
  public :: exposure_level_from_leq_f32
  public :: exceedance_level
  public :: exceedance_level_f32
  public :: absorption_area
  public :: absorption_area_f32
  public :: mean_absorption_coefficient
  public :: mean_absorption_coefficient_f32
  public :: sabine_reverberation_time
  public :: sabine_reverberation_time_f32
  public :: eyring_reverberation_time
  public :: eyring_reverberation_time_f32
  public :: millington_reverberation_time
  public :: millington_reverberation_time_f32
  public :: schroeder_decay
  public :: schroeder_decay_f32
  public :: decay_time
  public :: decay_time_f32
  public :: decay_time_between
  public :: decay_time_between_f32
  public :: clarity
  public :: clarity_f32
  public :: definition
  public :: definition_f32
  public :: centre_time
  public :: centre_time_f32
  public :: molar_mass_humid_air
  public :: molar_mass_humid_air_f32
  public :: heat_capacity_ratio_humid_air
  public :: heat_capacity_ratio_humid_air_f32
  public :: speed_of_sound_humid_air
  public :: speed_of_sound_humid_air_f32
  public :: humid_air_density
  public :: humid_air_density_f32
  public :: band_filter
  public :: band_filter_f32
  public :: exponential_mean_squares
  public :: exponential_mean_squares_f32
  public :: max_time_weighted_level
  public :: max_time_weighted_level_f32
  public :: peak_level
  public :: peak_level_f32
  public :: daily_exposure_level
  public :: daily_exposure_level_f32
  public :: noise_dose
  public :: noise_dose_f32
  public :: allowed_duration
  public :: allowed_duration_f32
  public :: dose_to_twa
  public :: dose_to_twa_f32
  public :: sabine_absorption_area
  public :: sabine_absorption_area_f32
  public :: eyring_mean_coefficient
  public :: eyring_mean_coefficient_f32
  public :: room_constant
  public :: room_constant_f32
  public :: critical_distance
  public :: critical_distance_f32
  public :: direct_reverberant_level
  public :: direct_reverberant_level_f32
  public :: schroeder_frequency
  public :: schroeder_frequency_f32
  public :: rectangular_mode_frequency
  public :: rectangular_mode_frequency_f32
  public :: mode_count
  public :: mode_count_f32
  public :: modal_density
  public :: modal_density_f32
  public :: mean_free_path
  public :: mean_free_path_f32
  public :: fitzroy_reverberation_time
  public :: fitzroy_reverberation_time_f32
  public :: weighting_filter
  public :: weighting_filter_f32
  public :: sos_response_db
  public :: sos_response_db_f32
  public :: sos_filter
  public :: sos_filter_f32
  public :: weighted_band_levels
  public :: weighted_band_levels_f32
  public :: weighted_total_level
  public :: weighted_total_level_f32
  public :: highest_band_index
  public :: highest_band_index_f32
  public :: calibration_factor
  public :: calibration_factor_f32
  public :: calibration_level_u
  public :: calibration_level_u_f32
  public :: band_bank_design
  public :: band_bank_design_f32
  public :: band_bank_accumulate
  public :: band_bank_accumulate_f32
  public :: band_bank_levels
  public :: band_bank_levels_f32
  public :: recording_band_levels
  public :: recording_band_levels_f32
  public :: weighted_energy_accumulate
  public :: weighted_energy_accumulate_f32
  public :: recording_total_level
  public :: recording_total_level_f32
  public :: recording_level_series
  public :: recording_level_series_f32
  public :: programme_loudness
  public :: programme_loudness_f32
  public :: channel_weights
  public :: channel_weights_f32
  public :: k_weighting_design
  public :: k_weighting_design_f32
  public :: segment_length
  public :: segment_length_f32
  public :: segment_powers
  public :: segment_powers_f32
  public :: loudness_from_power
  public :: loudness_from_power_f32
  public :: loudness_from_power_u
  public :: loudness_from_power_u_f32
  public :: windowed_loudness
  public :: windowed_loudness_f32
  public :: momentary_loudness_series
  public :: momentary_loudness_series_f32
  public :: short_term_loudness_series
  public :: short_term_loudness_series_f32
  public :: integrated_loudness
  public :: integrated_loudness_f32

  interface
    function c_error_kind(code) bind(C, name="rm_acoustics_error_kind") result(kind)
      import
      implicit none
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function
    function c_error_kind_name(code) bind(C, name="rm_acoustics_error_kind_name") result(p)
      import
      implicit none
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function
    function c_level_sum_and_distance(levels, levels_len, reference_distance, distance, out, detail) &
        bind(C, name="rm_acoustics_level_sum_and_distance") result(status)
      import
      implicit none
      real(c_double), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_double), value :: reference_distance, distance
      type(ra_level_at_distance), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_version() bind(C, name="rm_acoustics_version") result(p)
      import
      implicit none
      type(c_ptr) :: p
    end function
    function c_db_from_power_ratio(ratio, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_from_power_ratio") &
        result(status)
      import
      implicit none
      real(c_double), value :: ratio
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_from_power_ratio_f32(ratio, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_from_power_ratio_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: ratio
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_from_amplitude_ratio(ratio, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_from_amplitude_ratio") &
        result(status)
      import
      implicit none
      real(c_double), value :: ratio
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_from_amplitude_ratio_f32(ratio, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_from_amplitude_ratio_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: ratio
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_power_ratio_from_db(level, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_power_ratio_from_db") &
        result(status)
      import
      implicit none
      real(c_double), value :: level
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_power_ratio_from_db_f32(level, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_power_ratio_from_db_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: level
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_amplitude_ratio_from_db(level, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_amplitude_ratio_from_db") &
        result(status)
      import
      implicit none
      real(c_double), value :: level
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_amplitude_ratio_from_db_f32(level, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_amplitude_ratio_from_db_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: level
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_sum(levels, &
        levels_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_sum") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_sum_f32(levels, &
        levels_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_sum_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_mean(levels, &
        levels_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_mean") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_mean_f32(levels, &
        levels_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_mean_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_difference(total, &
        background, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_difference") &
        result(status)
      import
      implicit none
      real(c_double), value :: total
      real(c_double), value :: background
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_db_difference_f32(total, &
        background, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_db_difference_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: total
      real(c_float), value :: background
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_speed_of_sound_air(temperature, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_speed_of_sound_air") &
        result(status)
      import
      implicit none
      real(c_double), value :: temperature
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_speed_of_sound_air_f32(temperature, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_speed_of_sound_air_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: temperature
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_air_density(temperature, &
        pressure, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_air_density") &
        result(status)
      import
      implicit none
      real(c_double), value :: temperature
      real(c_double), value :: pressure
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_air_density_f32(temperature, &
        pressure, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_air_density_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: temperature
      real(c_float), value :: pressure
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_characteristic_impedance_air(temperature, &
        pressure, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_characteristic_impedance_air") &
        result(status)
      import
      implicit none
      real(c_double), value :: temperature
      real(c_double), value :: pressure
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_characteristic_impedance_air_f32(temperature, &
        pressure, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_characteristic_impedance_air_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: temperature
      real(c_float), value :: pressure
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_wavelength(speed, &
        frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_wavelength") &
        result(status)
      import
      implicit none
      real(c_double), value :: speed
      real(c_double), value :: frequency
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_wavelength_f32(speed, &
        frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_wavelength_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: speed
      real(c_float), value :: frequency
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mass_law_normal(surface_mass, &
        frequency, &
        impedance, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mass_law_normal") &
        result(status)
      import
      implicit none
      real(c_double), value :: surface_mass
      real(c_double), value :: frequency
      real(c_double), value :: impedance
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mass_law_normal_f32(surface_mass, &
        frequency, &
        impedance, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mass_law_normal_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: surface_mass
      real(c_float), value :: frequency
      real(c_float), value :: impedance
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mass_law_diffuse(surface_mass, &
        frequency, &
        impedance, &
        limit_angle, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mass_law_diffuse") &
        result(status)
      import
      implicit none
      real(c_double), value :: surface_mass
      real(c_double), value :: frequency
      real(c_double), value :: impedance
      real(c_double), value :: limit_angle
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mass_law_diffuse_f32(surface_mass, &
        frequency, &
        impedance, &
        limit_angle, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mass_law_diffuse_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: surface_mass
      real(c_float), value :: frequency
      real(c_float), value :: impedance
      real(c_float), value :: limit_angle
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_critical_frequency(speed, &
        thickness, &
        young_modulus, &
        density, &
        poisson_ratio, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_critical_frequency") &
        result(status)
      import
      implicit none
      real(c_double), value :: speed
      real(c_double), value :: thickness
      real(c_double), value :: young_modulus
      real(c_double), value :: density
      real(c_double), value :: poisson_ratio
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_critical_frequency_f32(speed, &
        thickness, &
        young_modulus, &
        density, &
        poisson_ratio, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_critical_frequency_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: speed
      real(c_float), value :: thickness
      real(c_float), value :: young_modulus
      real(c_float), value :: density
      real(c_float), value :: poisson_ratio
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exact_centre_frequency(fraction, &
        index, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exact_centre_frequency") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: index
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exact_centre_frequency_f32(fraction, &
        index, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exact_centre_frequency_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: index
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_edges(fraction, &
        index, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_edges") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: index
      type(ra_band), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_edges_f32(fraction, &
        index, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_edges_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: index
      type(ra_band_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_index(fraction, &
        frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_index") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      real(c_double), value :: frequency
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_index_f32(fraction, &
        frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_index_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      real(c_float), value :: frequency
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_a_weighting(frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_a_weighting") &
        result(status)
      import
      implicit none
      real(c_double), value :: frequency
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_a_weighting_f32(frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_a_weighting_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: frequency
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_c_weighting(frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_c_weighting") &
        result(status)
      import
      implicit none
      real(c_double), value :: frequency
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_c_weighting_f32(frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_c_weighting_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: frequency
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_frequency_weighting(weighting, &
        frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_frequency_weighting") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_double), value :: frequency
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_frequency_weighting_f32(weighting, &
        frequency, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_frequency_weighting_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_float), value :: frequency
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_equivalent_level(pressures, &
        pressures_len, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_equivalent_level") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_double), value :: reference
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_equivalent_level_f32(pressures, &
        pressures_len, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_equivalent_level_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_float), value :: reference
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exposure_level(pressures, &
        pressures_len, &
        sample_rate, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exposure_level") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_double), value :: sample_rate
      real(c_double), value :: reference
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exposure_level_f32(pressures, &
        pressures_len, &
        sample_rate, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exposure_level_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_float), value :: sample_rate
      real(c_float), value :: reference
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exposure_level_from_leq(leq, &
        duration, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exposure_level_from_leq") &
        result(status)
      import
      implicit none
      real(c_double), value :: leq
      real(c_double), value :: duration
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exposure_level_from_leq_f32(leq, &
        duration, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exposure_level_from_leq_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: leq
      real(c_float), value :: duration
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exceedance_level(levels, &
        levels_len, &
        percent, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exceedance_level") &
        result(status)
      import
      implicit none
      real(c_double), intent(inout) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_double), value :: percent
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exceedance_level_f32(levels, &
        levels_len, &
        percent, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_exceedance_level_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(inout) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_float), value :: percent
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_absorption_area(areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_absorption_area") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_double), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_absorption_area_f32(areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_absorption_area_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_float), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mean_absorption_coefficient(areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mean_absorption_coefficient") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_double), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mean_absorption_coefficient_f32(areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mean_absorption_coefficient_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_float), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sabine_reverberation_time(volume, &
        absorption_area, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_sabine_reverberation_time") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), value :: absorption_area
      real(c_double), value :: speed
      real(c_double), value :: attenuation
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sabine_reverberation_time_f32(volume, &
        absorption_area, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_sabine_reverberation_time_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), value :: absorption_area
      real(c_float), value :: speed
      real(c_float), value :: attenuation
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_eyring_reverberation_time(volume, &
        surface_area, &
        mean_coefficient, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_eyring_reverberation_time") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), value :: surface_area
      real(c_double), value :: mean_coefficient
      real(c_double), value :: speed
      real(c_double), value :: attenuation
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_eyring_reverberation_time_f32(volume, &
        surface_area, &
        mean_coefficient, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_eyring_reverberation_time_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), value :: surface_area
      real(c_float), value :: mean_coefficient
      real(c_float), value :: speed
      real(c_float), value :: attenuation
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_millington_reverberation_time(volume, &
        areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_millington_reverberation_time") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_double), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_double), value :: speed
      real(c_double), value :: attenuation
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_millington_reverberation_time_f32(volume, &
        areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_millington_reverberation_time_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_float), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_float), value :: speed
      real(c_float), value :: attenuation
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_schroeder_decay(impulse, &
        impulse_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_schroeder_decay") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_schroeder_decay_f32(impulse, &
        impulse_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_schroeder_decay_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_decay_time(impulse, &
        impulse_len, &
        sample_rate, &
        range, &
        scratch, &
        scratch_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_decay_time") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_double), value :: sample_rate
      integer(c_int32_t), value :: range
      real(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_decay_time_f32(impulse, &
        impulse_len, &
        sample_rate, &
        range, &
        scratch, &
        scratch_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_decay_time_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_float), value :: sample_rate
      integer(c_int32_t), value :: range
      real(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_decay_time_between(impulse, &
        impulse_len, &
        sample_rate, &
        start_db, &
        end_db, &
        scratch, &
        scratch_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_decay_time_between") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_double), value :: sample_rate
      real(c_double), value :: start_db
      real(c_double), value :: end_db
      real(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_decay_time_between_f32(impulse, &
        impulse_len, &
        sample_rate, &
        start_db, &
        end_db, &
        scratch, &
        scratch_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_decay_time_between_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_float), value :: sample_rate
      real(c_float), value :: start_db
      real(c_float), value :: end_db
      real(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_clarity(impulse, &
        impulse_len, &
        sample_rate, &
        early_time, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_clarity") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_double), value :: sample_rate
      real(c_double), value :: early_time
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_clarity_f32(impulse, &
        impulse_len, &
        sample_rate, &
        early_time, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_clarity_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_float), value :: sample_rate
      real(c_float), value :: early_time
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_definition(impulse, &
        impulse_len, &
        sample_rate, &
        early_time, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_definition") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_double), value :: sample_rate
      real(c_double), value :: early_time
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_definition_f32(impulse, &
        impulse_len, &
        sample_rate, &
        early_time, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_definition_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_float), value :: sample_rate
      real(c_float), value :: early_time
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_centre_time(impulse, &
        impulse_len, &
        sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_centre_time") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_double), value :: sample_rate
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_centre_time_f32(impulse, &
        impulse_len, &
        sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_centre_time_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: impulse(*)
      integer(c_size_t), value :: impulse_len
      real(c_float), value :: sample_rate
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_molar_mass_humid_air(vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_molar_mass_humid_air") &
        result(status)
      import
      implicit none
      real(c_double), value :: vapour_fraction
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_molar_mass_humid_air_f32(vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_molar_mass_humid_air_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: vapour_fraction
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_heat_capacity_ratio_humid_air(vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_heat_capacity_ratio_humid_air") &
        result(status)
      import
      implicit none
      real(c_double), value :: vapour_fraction
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_heat_capacity_ratio_humid_air_f32(vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_heat_capacity_ratio_humid_air_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: vapour_fraction
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_speed_of_sound_humid_air(temperature, &
        vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_speed_of_sound_humid_air") &
        result(status)
      import
      implicit none
      real(c_double), value :: temperature
      real(c_double), value :: vapour_fraction
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_speed_of_sound_humid_air_f32(temperature, &
        vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_speed_of_sound_humid_air_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: temperature
      real(c_float), value :: vapour_fraction
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_humid_air_density(temperature, &
        pressure, &
        vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_humid_air_density") &
        result(status)
      import
      implicit none
      real(c_double), value :: temperature
      real(c_double), value :: pressure
      real(c_double), value :: vapour_fraction
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_humid_air_density_f32(temperature, &
        pressure, &
        vapour_fraction, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_humid_air_density_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: temperature
      real(c_float), value :: pressure
      real(c_float), value :: vapour_fraction
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_filter(fraction, &
        index, &
        order, &
        sample_rate, &
        sos, &
        sos_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_filter") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: index
      integer(c_int32_t), value :: order
      real(c_double), value :: sample_rate
      real(c_double), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_filter_f32(fraction, &
        index, &
        order, &
        sample_rate, &
        sos, &
        sos_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_filter_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: index
      integer(c_int32_t), value :: order
      real(c_float), value :: sample_rate
      real(c_float), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exponential_mean_squares(pressures, &
        pressures_len, &
        sample_rate, &
        time_constant, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_exponential_mean_squares") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_double), value :: sample_rate
      real(c_double), value :: time_constant
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_exponential_mean_squares_f32(pressures, &
        pressures_len, &
        sample_rate, &
        time_constant, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_exponential_mean_squares_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_float), value :: sample_rate
      real(c_float), value :: time_constant
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_max_time_weighted_level(pressures, &
        pressures_len, &
        sample_rate, &
        time_constant, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_max_time_weighted_level") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_double), value :: sample_rate
      real(c_double), value :: time_constant
      real(c_double), value :: reference
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_max_time_weighted_level_f32(pressures, &
        pressures_len, &
        sample_rate, &
        time_constant, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_max_time_weighted_level_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_float), value :: sample_rate
      real(c_float), value :: time_constant
      real(c_float), value :: reference
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_peak_level(pressures, &
        pressures_len, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_peak_level") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_double), value :: reference
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_peak_level_f32(pressures, &
        pressures_len, &
        reference, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_peak_level_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: pressures(*)
      integer(c_size_t), value :: pressures_len
      real(c_float), value :: reference
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_daily_exposure_level(levels, &
        levels_len, &
        durations, &
        durations_len, &
        reference_duration, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_daily_exposure_level") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_double), intent(in) :: durations(*)
      integer(c_size_t), value :: durations_len
      real(c_double), value :: reference_duration
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_daily_exposure_level_f32(levels, &
        levels_len, &
        durations, &
        durations_len, &
        reference_duration, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_daily_exposure_level_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_float), intent(in) :: durations(*)
      integer(c_size_t), value :: durations_len
      real(c_float), value :: reference_duration
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_noise_dose(levels, &
        levels_len, &
        durations, &
        durations_len, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        threshold, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_noise_dose") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_double), intent(in) :: durations(*)
      integer(c_size_t), value :: durations_len
      real(c_double), value :: criterion_level
      real(c_double), value :: criterion_duration
      real(c_double), value :: exchange_rate
      real(c_double), value :: threshold
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_noise_dose_f32(levels, &
        levels_len, &
        durations, &
        durations_len, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        threshold, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_noise_dose_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: levels(*)
      integer(c_size_t), value :: levels_len
      real(c_float), intent(in) :: durations(*)
      integer(c_size_t), value :: durations_len
      real(c_float), value :: criterion_level
      real(c_float), value :: criterion_duration
      real(c_float), value :: exchange_rate
      real(c_float), value :: threshold
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_allowed_duration(level, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_allowed_duration") &
        result(status)
      import
      implicit none
      real(c_double), value :: level
      real(c_double), value :: criterion_level
      real(c_double), value :: criterion_duration
      real(c_double), value :: exchange_rate
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_allowed_duration_f32(level, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_allowed_duration_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: level
      real(c_float), value :: criterion_level
      real(c_float), value :: criterion_duration
      real(c_float), value :: exchange_rate
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_dose_to_twa(dose, &
        criterion_level, &
        exchange_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_dose_to_twa") &
        result(status)
      import
      implicit none
      real(c_double), value :: dose
      real(c_double), value :: criterion_level
      real(c_double), value :: exchange_rate
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_dose_to_twa_f32(dose, &
        criterion_level, &
        exchange_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_dose_to_twa_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: dose
      real(c_float), value :: criterion_level
      real(c_float), value :: exchange_rate
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sabine_absorption_area(volume, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_sabine_absorption_area") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), value :: reverberation_time
      real(c_double), value :: speed
      real(c_double), value :: attenuation
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sabine_absorption_area_f32(volume, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_sabine_absorption_area_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), value :: reverberation_time
      real(c_float), value :: speed
      real(c_float), value :: attenuation
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_eyring_mean_coefficient(volume, &
        surface_area, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_eyring_mean_coefficient") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), value :: surface_area
      real(c_double), value :: reverberation_time
      real(c_double), value :: speed
      real(c_double), value :: attenuation
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_eyring_mean_coefficient_f32(volume, &
        surface_area, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_eyring_mean_coefficient_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), value :: surface_area
      real(c_float), value :: reverberation_time
      real(c_float), value :: speed
      real(c_float), value :: attenuation
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_room_constant(absorption_area, &
        mean_coefficient, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_room_constant") &
        result(status)
      import
      implicit none
      real(c_double), value :: absorption_area
      real(c_double), value :: mean_coefficient
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_room_constant_f32(absorption_area, &
        mean_coefficient, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_room_constant_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: absorption_area
      real(c_float), value :: mean_coefficient
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_critical_distance(directivity, &
        room_constant, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_critical_distance") &
        result(status)
      import
      implicit none
      real(c_double), value :: directivity
      real(c_double), value :: room_constant
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_critical_distance_f32(directivity, &
        room_constant, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_critical_distance_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: directivity
      real(c_float), value :: room_constant
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_direct_reverberant_level(power_level, &
        directivity, &
        distance, &
        room_constant, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_direct_reverberant_level") &
        result(status)
      import
      implicit none
      real(c_double), value :: power_level
      real(c_double), value :: directivity
      real(c_double), value :: distance
      real(c_double), value :: room_constant
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_direct_reverberant_level_f32(power_level, &
        directivity, &
        distance, &
        room_constant, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_direct_reverberant_level_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: power_level
      real(c_float), value :: directivity
      real(c_float), value :: distance
      real(c_float), value :: room_constant
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_schroeder_frequency(reverberation_time, &
        volume, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_schroeder_frequency") &
        result(status)
      import
      implicit none
      real(c_double), value :: reverberation_time
      real(c_double), value :: volume
      real(c_double), value :: speed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_schroeder_frequency_f32(reverberation_time, &
        volume, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_schroeder_frequency_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: reverberation_time
      real(c_float), value :: volume
      real(c_float), value :: speed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_rectangular_mode_frequency(lengths, &
        lengths_len, &
        orders, &
        orders_len, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_rectangular_mode_frequency") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: lengths(*)
      integer(c_size_t), value :: lengths_len
      integer(c_int32_t), intent(in) :: orders(*)
      integer(c_size_t), value :: orders_len
      real(c_double), value :: speed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_rectangular_mode_frequency_f32(lengths, &
        lengths_len, &
        orders, &
        orders_len, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_rectangular_mode_frequency_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: lengths(*)
      integer(c_size_t), value :: lengths_len
      integer(c_int32_t), intent(in) :: orders(*)
      integer(c_size_t), value :: orders_len
      real(c_float), value :: speed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mode_count(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mode_count") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), value :: area
      real(c_double), value :: edge_length
      real(c_double), value :: frequency
      real(c_double), value :: speed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mode_count_f32(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mode_count_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), value :: area
      real(c_float), value :: edge_length
      real(c_float), value :: frequency
      real(c_float), value :: speed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_modal_density(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_modal_density") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), value :: area
      real(c_double), value :: edge_length
      real(c_double), value :: frequency
      real(c_double), value :: speed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_modal_density_f32(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_modal_density_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), value :: area
      real(c_float), value :: edge_length
      real(c_float), value :: frequency
      real(c_float), value :: speed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mean_free_path(volume, &
        area, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mean_free_path") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), value :: area
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_mean_free_path_f32(volume, &
        area, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_mean_free_path_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), value :: area
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_fitzroy_reverberation_time(volume, &
        areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_fitzroy_reverberation_time") &
        result(status)
      import
      implicit none
      real(c_double), value :: volume
      real(c_double), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_double), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_double), value :: speed
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_fitzroy_reverberation_time_f32(volume, &
        areas, &
        areas_len, &
        coefficients, &
        coefficients_len, &
        speed, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_fitzroy_reverberation_time_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: volume
      real(c_float), intent(in) :: areas(*)
      integer(c_size_t), value :: areas_len
      real(c_float), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_float), value :: speed
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighting_filter(weighting, &
        sample_rate, &
        sos, &
        sos_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_weighting_filter") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_double), value :: sample_rate
      real(c_double), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighting_filter_f32(weighting, &
        sample_rate, &
        sos, &
        sos_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_weighting_filter_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_float), value :: sample_rate
      real(c_float), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sos_response_db(sos, &
        sos_len, &
        frequency, &
        sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_sos_response_db") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_double), value :: frequency
      real(c_double), value :: sample_rate
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sos_response_db_f32(sos, &
        sos_len, &
        frequency, &
        sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_sos_response_db_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_float), value :: frequency
      real(c_float), value :: sample_rate
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sos_filter(sos, &
        sos_len, &
        state, &
        state_len, &
        input, &
        input_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_sos_filter") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_double), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_double), intent(in) :: input(*)
      integer(c_size_t), value :: input_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_sos_filter_f32(sos, &
        sos_len, &
        state, &
        state_len, &
        input, &
        input_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_sos_filter_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_float), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_float), intent(in) :: input(*)
      integer(c_size_t), value :: input_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighted_band_levels(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        band_levels_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_weighted_band_levels") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      real(c_double), intent(in) :: band_levels(*)
      integer(c_size_t), value :: band_levels_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighted_band_levels_f32(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        band_levels_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_weighted_band_levels_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      real(c_float), intent(in) :: band_levels(*)
      integer(c_size_t), value :: band_levels_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighted_total_level(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        band_levels_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_weighted_total_level") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      real(c_double), intent(in) :: band_levels(*)
      integer(c_size_t), value :: band_levels_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighted_total_level_f32(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        band_levels_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_weighted_total_level_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      real(c_float), intent(in) :: band_levels(*)
      integer(c_size_t), value :: band_levels_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_highest_band_index(fraction, &
        sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_highest_band_index") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      real(c_double), value :: sample_rate
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_highest_band_index_f32(fraction, &
        sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_highest_band_index_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      real(c_float), value :: sample_rate
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_calibration_factor(samples, &
        samples_len, &
        known_rms, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_calibration_factor") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_double), value :: known_rms
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_calibration_factor_f32(samples, &
        samples_len, &
        known_rms, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_calibration_factor_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_float), value :: known_rms
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_calibration_level_u(calibration, &
        calibration_u, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_calibration_level_u") &
        result(status)
      import
      implicit none
      real(c_double), value :: calibration
      real(c_double), value :: calibration_u
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_calibration_level_u_f32(calibration, &
        calibration_u, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_calibration_level_u_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: calibration
      real(c_float), value :: calibration_u
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_bank_design(fraction, &
        first_index, &
        order, &
        sample_rate, &
        sos, &
        sos_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_bank_design") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      integer(c_int32_t), value :: order
      real(c_double), value :: sample_rate
      real(c_double), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_bank_design_f32(fraction, &
        first_index, &
        order, &
        sample_rate, &
        sos, &
        sos_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_band_bank_design_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      integer(c_int32_t), value :: order
      real(c_float), value :: sample_rate
      real(c_float), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_bank_accumulate(order, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        samples, &
        samples_len, &
        calibration, &
        energy, &
        energy_len, &
        detail) &
        bind(C, name="rm_acoustics_band_bank_accumulate") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: order
      real(c_double), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_double), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_double), value :: calibration
      real(c_double), intent(inout) :: energy(*)
      integer(c_size_t), value :: energy_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_bank_accumulate_f32(order, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        samples, &
        samples_len, &
        calibration, &
        energy, &
        energy_len, &
        detail) &
        bind(C, name="rm_acoustics_band_bank_accumulate_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: order
      real(c_float), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_float), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_float), value :: calibration
      real(c_float), intent(inout) :: energy(*)
      integer(c_size_t), value :: energy_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_bank_levels(energy, &
        energy_len, &
        count, &
        reference, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_band_bank_levels") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: energy(*)
      integer(c_size_t), value :: energy_len
      integer(c_size_t), value :: count
      real(c_double), value :: reference
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_bank_levels_f32(energy, &
        energy_len, &
        count, &
        reference, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_band_bank_levels_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: energy(*)
      integer(c_size_t), value :: energy_len
      integer(c_size_t), value :: count
      real(c_float), value :: reference
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_recording_band_levels(fraction, &
        first_index, &
        order, &
        samples, &
        samples_len, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_recording_band_levels") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      integer(c_int32_t), value :: order
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_double), value :: sample_rate
      real(c_double), value :: calibration
      real(c_double), value :: reference
      real(c_double), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_double), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_recording_band_levels_f32(fraction, &
        first_index, &
        order, &
        samples, &
        samples_len, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_recording_band_levels_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: fraction
      integer(c_int32_t), value :: first_index
      integer(c_int32_t), value :: order
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_float), value :: sample_rate
      real(c_float), value :: calibration
      real(c_float), value :: reference
      real(c_float), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_float), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighted_energy_accumulate(sos, &
        sos_len, &
        state, &
        state_len, &
        samples, &
        samples_len, &
        calibration, &
        energy, &
        detail) &
        bind(C, name="rm_acoustics_weighted_energy_accumulate") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_double), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_double), value :: calibration
      real(c_double), intent(out) :: energy
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_weighted_energy_accumulate_f32(sos, &
        sos_len, &
        state, &
        state_len, &
        samples, &
        samples_len, &
        calibration, &
        energy, &
        detail) &
        bind(C, name="rm_acoustics_weighted_energy_accumulate_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_float), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_float), value :: calibration
      real(c_float), intent(out) :: energy
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_recording_total_level(weighting, &
        samples, &
        samples_len, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_recording_total_level") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_double), value :: sample_rate
      real(c_double), value :: calibration
      real(c_double), value :: reference
      real(c_double), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_double), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_recording_total_level_f32(weighting, &
        samples, &
        samples_len, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_recording_total_level_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_float), value :: sample_rate
      real(c_float), value :: calibration
      real(c_float), value :: reference
      real(c_float), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_float), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_recording_level_series(weighting, &
        samples, &
        samples_len, &
        sample_rate, &
        calibration, &
        reference, &
        time_constant, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_recording_level_series") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_double), value :: sample_rate
      real(c_double), value :: calibration
      real(c_double), value :: reference
      real(c_double), value :: time_constant
      real(c_double), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_double), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_recording_level_series_f32(weighting, &
        samples, &
        samples_len, &
        sample_rate, &
        calibration, &
        reference, &
        time_constant, &
        sos, &
        sos_len, &
        state, &
        state_len, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_recording_level_series_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: weighting
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      real(c_float), value :: sample_rate
      real(c_float), value :: calibration
      real(c_float), value :: reference
      real(c_float), value :: time_constant
      real(c_float), intent(inout) :: sos(*)
      integer(c_size_t), value :: sos_len
      real(c_float), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_programme_loudness(layout, &
        samples, &
        samples_len, &
        frames, &
        sample_rate, &
        segments, &
        segments_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_programme_loudness") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: layout
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      integer(c_size_t), value :: frames
      real(c_double), value :: sample_rate
      real(c_double), intent(inout) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_programme_loudness_f32(layout, &
        samples, &
        samples_len, &
        frames, &
        sample_rate, &
        segments, &
        segments_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_programme_loudness_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: layout
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      integer(c_size_t), value :: frames
      real(c_float), value :: sample_rate
      real(c_float), intent(inout) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_channel_weights(layout, &
        weights, &
        weights_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_channel_weights") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: layout
      real(c_double), intent(inout) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_channel_weights_f32(layout, &
        weights, &
        weights_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_channel_weights_f32") &
        result(status)
      import
      implicit none
      integer(c_int32_t), value :: layout
      real(c_float), intent(inout) :: weights(*)
      integer(c_size_t), value :: weights_len
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_k_weighting_design(sample_rate, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_k_weighting_design") &
        result(status)
      import
      implicit none
      real(c_double), value :: sample_rate
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_k_weighting_design_f32(sample_rate, &
        out, &
        out_len, &
        detail) &
        bind(C, name="rm_acoustics_k_weighting_design_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: sample_rate
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_segment_length(sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_segment_length") &
        result(status)
      import
      implicit none
      real(c_double), value :: sample_rate
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_segment_length_f32(sample_rate, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_segment_length_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: sample_rate
      integer(c_size_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_segment_powers(samples, &
        samples_len, &
        frames, &
        channel_count, &
        weights, &
        weights_len, &
        sample_rate, &
        state, &
        state_len, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_segment_powers") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      integer(c_size_t), value :: frames
      integer(c_size_t), value :: channel_count
      real(c_double), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      real(c_double), value :: sample_rate
      real(c_double), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_segment_powers_f32(samples, &
        samples_len, &
        frames, &
        channel_count, &
        weights, &
        weights_len, &
        sample_rate, &
        state, &
        state_len, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_segment_powers_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: samples(*)
      integer(c_size_t), value :: samples_len
      integer(c_size_t), value :: frames
      integer(c_size_t), value :: channel_count
      real(c_float), intent(in) :: weights(*)
      integer(c_size_t), value :: weights_len
      real(c_float), value :: sample_rate
      real(c_float), intent(inout) :: state(*)
      integer(c_size_t), value :: state_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_loudness_from_power(power, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_loudness_from_power") &
        result(status)
      import
      implicit none
      real(c_double), value :: power
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_loudness_from_power_f32(power, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_loudness_from_power_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: power
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_loudness_from_power_u(power, &
        power_u, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_loudness_from_power_u") &
        result(status)
      import
      implicit none
      real(c_double), value :: power
      real(c_double), value :: power_u
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_loudness_from_power_u_f32(power, &
        power_u, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_loudness_from_power_u_f32") &
        result(status)
      import
      implicit none
      real(c_float), value :: power
      real(c_float), value :: power_u
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_windowed_loudness(segments, &
        segments_len, &
        window, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_windowed_loudness") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      integer(c_size_t), value :: window
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_windowed_loudness_f32(segments, &
        segments_len, &
        window, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_windowed_loudness_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      integer(c_size_t), value :: window
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_momentary_loudness_series(segments, &
        segments_len, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_momentary_loudness_series") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_momentary_loudness_series_f32(segments, &
        segments_len, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_momentary_loudness_series_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_short_term_loudness_series(segments, &
        segments_len, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_short_term_loudness_series") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_short_term_loudness_series_f32(segments, &
        segments_len, &
        out, &
        out_len, &
        written, &
        detail) &
        bind(C, name="rm_acoustics_short_term_loudness_series_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_integrated_loudness(segments, &
        segments_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_integrated_loudness") &
        result(status)
      import
      implicit none
      real(c_double), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
    function c_integrated_loudness_f32(segments, &
        segments_len, &
        out, &
        detail) &
        bind(C, name="rm_acoustics_integrated_loudness_f32") &
        result(status)
      import
      implicit none
      real(c_float), intent(in) :: segments(*)
      integer(c_size_t), value :: segments_len
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: status
    end function
  end interface

contains
  subroutine level_sum_and_distance(levels, reference_distance, distance, out, status)
    real(c_double), intent(in) :: levels(:), reference_distance, distance
    type(ra_level_at_distance), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_level_sum_and_distance(levels, int(size(levels), c_size_t), reference_distance, distance, out, c_null_ptr)
  end subroutine


  function error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function

  function c_text(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n, i
    n = 0
    call c_f_pointer(p, a, [4096])
    do while (n < 4096)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function

  function error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = c_text(c_error_kind_name(code))
  end function

  function version() result(s)
    character(len=:), allocatable :: s
    s = c_text(c_version())
  end function

  subroutine db_from_power_ratio(ratio, &
        out, &
        status)
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_from_power_ratio(ratio, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_from_power_ratio_f32(ratio, &
        out, &
        status)
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_from_power_ratio_f32(ratio, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_from_amplitude_ratio(ratio, &
        out, &
        status)
    real(c_double), intent(in) :: ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_from_amplitude_ratio(ratio, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_from_amplitude_ratio_f32(ratio, &
        out, &
        status)
    real(c_float), intent(in) :: ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_from_amplitude_ratio_f32(ratio, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine power_ratio_from_db(level, &
        out, &
        status)
    real(c_double), intent(in) :: level
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_power_ratio_from_db(level, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine power_ratio_from_db_f32(level, &
        out, &
        status)
    real(c_float), intent(in) :: level
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_power_ratio_from_db_f32(level, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine amplitude_ratio_from_db(level, &
        out, &
        status)
    real(c_double), intent(in) :: level
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_amplitude_ratio_from_db(level, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine amplitude_ratio_from_db_f32(level, &
        out, &
        status)
    real(c_float), intent(in) :: level
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_amplitude_ratio_from_db_f32(level, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_sum(levels, &
        out, &
        status)
    real(c_double), intent(in) :: levels(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_sum(levels, &
        int(size(levels), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_sum_f32(levels, &
        out, &
        status)
    real(c_float), intent(in) :: levels(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_sum_f32(levels, &
        int(size(levels), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_mean(levels, &
        out, &
        status)
    real(c_double), intent(in) :: levels(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_mean(levels, &
        int(size(levels), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_mean_f32(levels, &
        out, &
        status)
    real(c_float), intent(in) :: levels(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_mean_f32(levels, &
        int(size(levels), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_difference(total, &
        background, &
        out, &
        status)
    real(c_double), intent(in) :: total
    real(c_double), intent(in) :: background
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_difference(total, &
        background, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine db_difference_f32(total, &
        background, &
        out, &
        status)
    real(c_float), intent(in) :: total
    real(c_float), intent(in) :: background
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_db_difference_f32(total, &
        background, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine speed_of_sound_air(temperature, &
        out, &
        status)
    real(c_double), intent(in) :: temperature
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_speed_of_sound_air(temperature, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine speed_of_sound_air_f32(temperature, &
        out, &
        status)
    real(c_float), intent(in) :: temperature
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_speed_of_sound_air_f32(temperature, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine air_density(temperature, &
        pressure, &
        out, &
        status)
    real(c_double), intent(in) :: temperature
    real(c_double), intent(in) :: pressure
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_air_density(temperature, &
        pressure, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine air_density_f32(temperature, &
        pressure, &
        out, &
        status)
    real(c_float), intent(in) :: temperature
    real(c_float), intent(in) :: pressure
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_air_density_f32(temperature, &
        pressure, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine characteristic_impedance_air(temperature, &
        pressure, &
        out, &
        status)
    real(c_double), intent(in) :: temperature
    real(c_double), intent(in) :: pressure
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_characteristic_impedance_air(temperature, &
        pressure, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine characteristic_impedance_air_f32(temperature, &
        pressure, &
        out, &
        status)
    real(c_float), intent(in) :: temperature
    real(c_float), intent(in) :: pressure
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_characteristic_impedance_air_f32(temperature, &
        pressure, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine wavelength(speed, &
        frequency, &
        out, &
        status)
    real(c_double), intent(in) :: speed
    real(c_double), intent(in) :: frequency
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_wavelength(speed, &
        frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine wavelength_f32(speed, &
        frequency, &
        out, &
        status)
    real(c_float), intent(in) :: speed
    real(c_float), intent(in) :: frequency
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_wavelength_f32(speed, &
        frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mass_law_normal(surface_mass, &
        frequency, &
        impedance, &
        out, &
        status)
    real(c_double), intent(in) :: surface_mass
    real(c_double), intent(in) :: frequency
    real(c_double), intent(in) :: impedance
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mass_law_normal(surface_mass, &
        frequency, &
        impedance, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mass_law_normal_f32(surface_mass, &
        frequency, &
        impedance, &
        out, &
        status)
    real(c_float), intent(in) :: surface_mass
    real(c_float), intent(in) :: frequency
    real(c_float), intent(in) :: impedance
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mass_law_normal_f32(surface_mass, &
        frequency, &
        impedance, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mass_law_diffuse(surface_mass, &
        frequency, &
        impedance, &
        limit_angle, &
        out, &
        status)
    real(c_double), intent(in) :: surface_mass
    real(c_double), intent(in) :: frequency
    real(c_double), intent(in) :: impedance
    real(c_double), intent(in) :: limit_angle
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mass_law_diffuse(surface_mass, &
        frequency, &
        impedance, &
        limit_angle, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mass_law_diffuse_f32(surface_mass, &
        frequency, &
        impedance, &
        limit_angle, &
        out, &
        status)
    real(c_float), intent(in) :: surface_mass
    real(c_float), intent(in) :: frequency
    real(c_float), intent(in) :: impedance
    real(c_float), intent(in) :: limit_angle
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mass_law_diffuse_f32(surface_mass, &
        frequency, &
        impedance, &
        limit_angle, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine critical_frequency(speed, &
        thickness, &
        young_modulus, &
        density, &
        poisson_ratio, &
        out, &
        status)
    real(c_double), intent(in) :: speed
    real(c_double), intent(in) :: thickness
    real(c_double), intent(in) :: young_modulus
    real(c_double), intent(in) :: density
    real(c_double), intent(in) :: poisson_ratio
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_critical_frequency(speed, &
        thickness, &
        young_modulus, &
        density, &
        poisson_ratio, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine critical_frequency_f32(speed, &
        thickness, &
        young_modulus, &
        density, &
        poisson_ratio, &
        out, &
        status)
    real(c_float), intent(in) :: speed
    real(c_float), intent(in) :: thickness
    real(c_float), intent(in) :: young_modulus
    real(c_float), intent(in) :: density
    real(c_float), intent(in) :: poisson_ratio
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_critical_frequency_f32(speed, &
        thickness, &
        young_modulus, &
        density, &
        poisson_ratio, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exact_centre_frequency(fraction, &
        index, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: index
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exact_centre_frequency(fraction, &
        index, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exact_centre_frequency_f32(fraction, &
        index, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: index
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exact_centre_frequency_f32(fraction, &
        index, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_edges(fraction, &
        index, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: index
    type(ra_band), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_edges(fraction, &
        index, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_edges_f32(fraction, &
        index, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: index
    type(ra_band_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_edges_f32(fraction, &
        index, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_index(fraction, &
        frequency, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    real(c_double), intent(in) :: frequency
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_index(fraction, &
        frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_index_f32(fraction, &
        frequency, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    real(c_float), intent(in) :: frequency
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_index_f32(fraction, &
        frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine a_weighting(frequency, &
        out, &
        status)
    real(c_double), intent(in) :: frequency
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_a_weighting(frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine a_weighting_f32(frequency, &
        out, &
        status)
    real(c_float), intent(in) :: frequency
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_a_weighting_f32(frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine c_weighting(frequency, &
        out, &
        status)
    real(c_double), intent(in) :: frequency
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_c_weighting(frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine c_weighting_f32(frequency, &
        out, &
        status)
    real(c_float), intent(in) :: frequency
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_c_weighting_f32(frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine frequency_weighting(weighting, &
        frequency, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_double), intent(in) :: frequency
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_frequency_weighting(weighting, &
        frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine frequency_weighting_f32(weighting, &
        frequency, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_float), intent(in) :: frequency
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_frequency_weighting_f32(weighting, &
        frequency, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine equivalent_level(pressures, &
        reference, &
        out, &
        status)
    real(c_double), intent(in) :: pressures(:)
    real(c_double), intent(in) :: reference
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_equivalent_level(pressures, &
        int(size(pressures), c_size_t), &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine equivalent_level_f32(pressures, &
        reference, &
        out, &
        status)
    real(c_float), intent(in) :: pressures(:)
    real(c_float), intent(in) :: reference
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_equivalent_level_f32(pressures, &
        int(size(pressures), c_size_t), &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exposure_level(pressures, &
        sample_rate, &
        reference, &
        out, &
        status)
    real(c_double), intent(in) :: pressures(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: reference
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exposure_level(pressures, &
        int(size(pressures), c_size_t), &
        sample_rate, &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exposure_level_f32(pressures, &
        sample_rate, &
        reference, &
        out, &
        status)
    real(c_float), intent(in) :: pressures(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: reference
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exposure_level_f32(pressures, &
        int(size(pressures), c_size_t), &
        sample_rate, &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exposure_level_from_leq(leq, &
        duration, &
        out, &
        status)
    real(c_double), intent(in) :: leq
    real(c_double), intent(in) :: duration
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exposure_level_from_leq(leq, &
        duration, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exposure_level_from_leq_f32(leq, &
        duration, &
        out, &
        status)
    real(c_float), intent(in) :: leq
    real(c_float), intent(in) :: duration
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exposure_level_from_leq_f32(leq, &
        duration, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exceedance_level(levels, &
        percent, &
        out, &
        status)
    real(c_double), intent(inout) :: levels(:)
    real(c_double), intent(in) :: percent
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exceedance_level(levels, &
        int(size(levels), c_size_t), &
        percent, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exceedance_level_f32(levels, &
        percent, &
        out, &
        status)
    real(c_float), intent(inout) :: levels(:)
    real(c_float), intent(in) :: percent
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_exceedance_level_f32(levels, &
        int(size(levels), c_size_t), &
        percent, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine absorption_area(areas, &
        coefficients, &
        out, &
        status)
    real(c_double), intent(in) :: areas(:)
    real(c_double), intent(in) :: coefficients(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_absorption_area(areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine absorption_area_f32(areas, &
        coefficients, &
        out, &
        status)
    real(c_float), intent(in) :: areas(:)
    real(c_float), intent(in) :: coefficients(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_absorption_area_f32(areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mean_absorption_coefficient(areas, &
        coefficients, &
        out, &
        status)
    real(c_double), intent(in) :: areas(:)
    real(c_double), intent(in) :: coefficients(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mean_absorption_coefficient(areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mean_absorption_coefficient_f32(areas, &
        coefficients, &
        out, &
        status)
    real(c_float), intent(in) :: areas(:)
    real(c_float), intent(in) :: coefficients(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mean_absorption_coefficient_f32(areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine sabine_reverberation_time(volume, &
        absorption_area, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: absorption_area
    real(c_double), intent(in) :: speed
    real(c_double), intent(in) :: attenuation
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_sabine_reverberation_time(volume, &
        absorption_area, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine sabine_reverberation_time_f32(volume, &
        absorption_area, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: absorption_area
    real(c_float), intent(in) :: speed
    real(c_float), intent(in) :: attenuation
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_sabine_reverberation_time_f32(volume, &
        absorption_area, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine eyring_reverberation_time(volume, &
        surface_area, &
        mean_coefficient, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: surface_area
    real(c_double), intent(in) :: mean_coefficient
    real(c_double), intent(in) :: speed
    real(c_double), intent(in) :: attenuation
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_eyring_reverberation_time(volume, &
        surface_area, &
        mean_coefficient, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine eyring_reverberation_time_f32(volume, &
        surface_area, &
        mean_coefficient, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: surface_area
    real(c_float), intent(in) :: mean_coefficient
    real(c_float), intent(in) :: speed
    real(c_float), intent(in) :: attenuation
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_eyring_reverberation_time_f32(volume, &
        surface_area, &
        mean_coefficient, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine millington_reverberation_time(volume, &
        areas, &
        coefficients, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: areas(:)
    real(c_double), intent(in) :: coefficients(:)
    real(c_double), intent(in) :: speed
    real(c_double), intent(in) :: attenuation
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_millington_reverberation_time(volume, &
        areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine millington_reverberation_time_f32(volume, &
        areas, &
        coefficients, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: areas(:)
    real(c_float), intent(in) :: coefficients(:)
    real(c_float), intent(in) :: speed
    real(c_float), intent(in) :: attenuation
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_millington_reverberation_time_f32(volume, &
        areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine schroeder_decay(impulse, &
        out, &
        status)
    real(c_double), intent(in) :: impulse(:)
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_schroeder_decay(impulse, &
        int(size(impulse), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine schroeder_decay_f32(impulse, &
        out, &
        status)
    real(c_float), intent(in) :: impulse(:)
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_schroeder_decay_f32(impulse, &
        int(size(impulse), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine decay_time(impulse, &
        sample_rate, &
        range, &
        scratch, &
        out, &
        status)
    real(c_double), intent(in) :: impulse(:)
    real(c_double), intent(in) :: sample_rate
    integer(c_int32_t), intent(in) :: range
    real(c_double), intent(out) :: scratch(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_decay_time(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        range, &
        scratch, &
        int(size(scratch), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine decay_time_f32(impulse, &
        sample_rate, &
        range, &
        scratch, &
        out, &
        status)
    real(c_float), intent(in) :: impulse(:)
    real(c_float), intent(in) :: sample_rate
    integer(c_int32_t), intent(in) :: range
    real(c_float), intent(out) :: scratch(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_decay_time_f32(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        range, &
        scratch, &
        int(size(scratch), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine decay_time_between(impulse, &
        sample_rate, &
        start_db, &
        end_db, &
        scratch, &
        out, &
        status)
    real(c_double), intent(in) :: impulse(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: start_db
    real(c_double), intent(in) :: end_db
    real(c_double), intent(out) :: scratch(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_decay_time_between(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        start_db, &
        end_db, &
        scratch, &
        int(size(scratch), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine decay_time_between_f32(impulse, &
        sample_rate, &
        start_db, &
        end_db, &
        scratch, &
        out, &
        status)
    real(c_float), intent(in) :: impulse(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: start_db
    real(c_float), intent(in) :: end_db
    real(c_float), intent(out) :: scratch(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_decay_time_between_f32(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        start_db, &
        end_db, &
        scratch, &
        int(size(scratch), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine clarity(impulse, &
        sample_rate, &
        early_time, &
        out, &
        status)
    real(c_double), intent(in) :: impulse(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: early_time
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_clarity(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        early_time, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine clarity_f32(impulse, &
        sample_rate, &
        early_time, &
        out, &
        status)
    real(c_float), intent(in) :: impulse(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: early_time
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_clarity_f32(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        early_time, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine definition(impulse, &
        sample_rate, &
        early_time, &
        out, &
        status)
    real(c_double), intent(in) :: impulse(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: early_time
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_definition(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        early_time, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine definition_f32(impulse, &
        sample_rate, &
        early_time, &
        out, &
        status)
    real(c_float), intent(in) :: impulse(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: early_time
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_definition_f32(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        early_time, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine centre_time(impulse, &
        sample_rate, &
        out, &
        status)
    real(c_double), intent(in) :: impulse(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_centre_time(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine centre_time_f32(impulse, &
        sample_rate, &
        out, &
        status)
    real(c_float), intent(in) :: impulse(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_centre_time_f32(impulse, &
        int(size(impulse), c_size_t), &
        sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine molar_mass_humid_air(vapour_fraction, &
        out, &
        status)
    real(c_double), intent(in) :: vapour_fraction
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_molar_mass_humid_air(vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine molar_mass_humid_air_f32(vapour_fraction, &
        out, &
        status)
    real(c_float), intent(in) :: vapour_fraction
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_molar_mass_humid_air_f32(vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine heat_capacity_ratio_humid_air(vapour_fraction, &
        out, &
        status)
    real(c_double), intent(in) :: vapour_fraction
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_heat_capacity_ratio_humid_air(vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine heat_capacity_ratio_humid_air_f32(vapour_fraction, &
        out, &
        status)
    real(c_float), intent(in) :: vapour_fraction
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_heat_capacity_ratio_humid_air_f32(vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine speed_of_sound_humid_air(temperature, &
        vapour_fraction, &
        out, &
        status)
    real(c_double), intent(in) :: temperature
    real(c_double), intent(in) :: vapour_fraction
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_speed_of_sound_humid_air(temperature, &
        vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine speed_of_sound_humid_air_f32(temperature, &
        vapour_fraction, &
        out, &
        status)
    real(c_float), intent(in) :: temperature
    real(c_float), intent(in) :: vapour_fraction
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_speed_of_sound_humid_air_f32(temperature, &
        vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine humid_air_density(temperature, &
        pressure, &
        vapour_fraction, &
        out, &
        status)
    real(c_double), intent(in) :: temperature
    real(c_double), intent(in) :: pressure
    real(c_double), intent(in) :: vapour_fraction
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_humid_air_density(temperature, &
        pressure, &
        vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine humid_air_density_f32(temperature, &
        pressure, &
        vapour_fraction, &
        out, &
        status)
    real(c_float), intent(in) :: temperature
    real(c_float), intent(in) :: pressure
    real(c_float), intent(in) :: vapour_fraction
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_humid_air_density_f32(temperature, &
        pressure, &
        vapour_fraction, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_filter(fraction, &
        index, &
        order, &
        sample_rate, &
        sos, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: index
    integer(c_int32_t), intent(in) :: order
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(out) :: sos(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_filter(fraction, &
        index, &
        order, &
        sample_rate, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_filter_f32(fraction, &
        index, &
        order, &
        sample_rate, &
        sos, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: index
    integer(c_int32_t), intent(in) :: order
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(out) :: sos(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_filter_f32(fraction, &
        index, &
        order, &
        sample_rate, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine exponential_mean_squares(pressures, &
        sample_rate, &
        time_constant, &
        out, &
        status)
    real(c_double), intent(in) :: pressures(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: time_constant
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_exponential_mean_squares(pressures, &
        int(size(pressures), c_size_t), &
        sample_rate, &
        time_constant, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine exponential_mean_squares_f32(pressures, &
        sample_rate, &
        time_constant, &
        out, &
        status)
    real(c_float), intent(in) :: pressures(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: time_constant
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_exponential_mean_squares_f32(pressures, &
        int(size(pressures), c_size_t), &
        sample_rate, &
        time_constant, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine max_time_weighted_level(pressures, &
        sample_rate, &
        time_constant, &
        reference, &
        out, &
        status)
    real(c_double), intent(in) :: pressures(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: time_constant
    real(c_double), intent(in) :: reference
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_max_time_weighted_level(pressures, &
        int(size(pressures), c_size_t), &
        sample_rate, &
        time_constant, &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine max_time_weighted_level_f32(pressures, &
        sample_rate, &
        time_constant, &
        reference, &
        out, &
        status)
    real(c_float), intent(in) :: pressures(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: time_constant
    real(c_float), intent(in) :: reference
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_max_time_weighted_level_f32(pressures, &
        int(size(pressures), c_size_t), &
        sample_rate, &
        time_constant, &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine peak_level(pressures, &
        reference, &
        out, &
        status)
    real(c_double), intent(in) :: pressures(:)
    real(c_double), intent(in) :: reference
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_peak_level(pressures, &
        int(size(pressures), c_size_t), &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine peak_level_f32(pressures, &
        reference, &
        out, &
        status)
    real(c_float), intent(in) :: pressures(:)
    real(c_float), intent(in) :: reference
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_peak_level_f32(pressures, &
        int(size(pressures), c_size_t), &
        reference, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine daily_exposure_level(levels, &
        durations, &
        reference_duration, &
        out, &
        status)
    real(c_double), intent(in) :: levels(:)
    real(c_double), intent(in) :: durations(:)
    real(c_double), intent(in) :: reference_duration
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_daily_exposure_level(levels, &
        int(size(levels), c_size_t), &
        durations, &
        int(size(durations), c_size_t), &
        reference_duration, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine daily_exposure_level_f32(levels, &
        durations, &
        reference_duration, &
        out, &
        status)
    real(c_float), intent(in) :: levels(:)
    real(c_float), intent(in) :: durations(:)
    real(c_float), intent(in) :: reference_duration
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_daily_exposure_level_f32(levels, &
        int(size(levels), c_size_t), &
        durations, &
        int(size(durations), c_size_t), &
        reference_duration, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine noise_dose(levels, &
        durations, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        threshold, &
        out, &
        status)
    real(c_double), intent(in) :: levels(:)
    real(c_double), intent(in) :: durations(:)
    real(c_double), intent(in) :: criterion_level
    real(c_double), intent(in) :: criterion_duration
    real(c_double), intent(in) :: exchange_rate
    real(c_double), intent(in) :: threshold
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_noise_dose(levels, &
        int(size(levels), c_size_t), &
        durations, &
        int(size(durations), c_size_t), &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        threshold, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine noise_dose_f32(levels, &
        durations, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        threshold, &
        out, &
        status)
    real(c_float), intent(in) :: levels(:)
    real(c_float), intent(in) :: durations(:)
    real(c_float), intent(in) :: criterion_level
    real(c_float), intent(in) :: criterion_duration
    real(c_float), intent(in) :: exchange_rate
    real(c_float), intent(in) :: threshold
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_noise_dose_f32(levels, &
        int(size(levels), c_size_t), &
        durations, &
        int(size(durations), c_size_t), &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        threshold, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine allowed_duration(level, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        out, &
        status)
    real(c_double), intent(in) :: level
    real(c_double), intent(in) :: criterion_level
    real(c_double), intent(in) :: criterion_duration
    real(c_double), intent(in) :: exchange_rate
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_allowed_duration(level, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine allowed_duration_f32(level, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        out, &
        status)
    real(c_float), intent(in) :: level
    real(c_float), intent(in) :: criterion_level
    real(c_float), intent(in) :: criterion_duration
    real(c_float), intent(in) :: exchange_rate
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_allowed_duration_f32(level, &
        criterion_level, &
        criterion_duration, &
        exchange_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine dose_to_twa(dose, &
        criterion_level, &
        exchange_rate, &
        out, &
        status)
    real(c_double), intent(in) :: dose
    real(c_double), intent(in) :: criterion_level
    real(c_double), intent(in) :: exchange_rate
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_dose_to_twa(dose, &
        criterion_level, &
        exchange_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine dose_to_twa_f32(dose, &
        criterion_level, &
        exchange_rate, &
        out, &
        status)
    real(c_float), intent(in) :: dose
    real(c_float), intent(in) :: criterion_level
    real(c_float), intent(in) :: exchange_rate
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_dose_to_twa_f32(dose, &
        criterion_level, &
        exchange_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine sabine_absorption_area(volume, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: reverberation_time
    real(c_double), intent(in) :: speed
    real(c_double), intent(in) :: attenuation
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_sabine_absorption_area(volume, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine sabine_absorption_area_f32(volume, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: reverberation_time
    real(c_float), intent(in) :: speed
    real(c_float), intent(in) :: attenuation
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_sabine_absorption_area_f32(volume, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine eyring_mean_coefficient(volume, &
        surface_area, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: surface_area
    real(c_double), intent(in) :: reverberation_time
    real(c_double), intent(in) :: speed
    real(c_double), intent(in) :: attenuation
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_eyring_mean_coefficient(volume, &
        surface_area, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine eyring_mean_coefficient_f32(volume, &
        surface_area, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: surface_area
    real(c_float), intent(in) :: reverberation_time
    real(c_float), intent(in) :: speed
    real(c_float), intent(in) :: attenuation
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_eyring_mean_coefficient_f32(volume, &
        surface_area, &
        reverberation_time, &
        speed, &
        attenuation, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine room_constant(absorption_area, &
        mean_coefficient, &
        out, &
        status)
    real(c_double), intent(in) :: absorption_area
    real(c_double), intent(in) :: mean_coefficient
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_room_constant(absorption_area, &
        mean_coefficient, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine room_constant_f32(absorption_area, &
        mean_coefficient, &
        out, &
        status)
    real(c_float), intent(in) :: absorption_area
    real(c_float), intent(in) :: mean_coefficient
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_room_constant_f32(absorption_area, &
        mean_coefficient, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine critical_distance(directivity, &
        room_constant, &
        out, &
        status)
    real(c_double), intent(in) :: directivity
    real(c_double), intent(in) :: room_constant
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_critical_distance(directivity, &
        room_constant, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine critical_distance_f32(directivity, &
        room_constant, &
        out, &
        status)
    real(c_float), intent(in) :: directivity
    real(c_float), intent(in) :: room_constant
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_critical_distance_f32(directivity, &
        room_constant, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine direct_reverberant_level(power_level, &
        directivity, &
        distance, &
        room_constant, &
        out, &
        status)
    real(c_double), intent(in) :: power_level
    real(c_double), intent(in) :: directivity
    real(c_double), intent(in) :: distance
    real(c_double), intent(in) :: room_constant
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_direct_reverberant_level(power_level, &
        directivity, &
        distance, &
        room_constant, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine direct_reverberant_level_f32(power_level, &
        directivity, &
        distance, &
        room_constant, &
        out, &
        status)
    real(c_float), intent(in) :: power_level
    real(c_float), intent(in) :: directivity
    real(c_float), intent(in) :: distance
    real(c_float), intent(in) :: room_constant
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_direct_reverberant_level_f32(power_level, &
        directivity, &
        distance, &
        room_constant, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine schroeder_frequency(reverberation_time, &
        volume, &
        speed, &
        out, &
        status)
    real(c_double), intent(in) :: reverberation_time
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: speed
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_schroeder_frequency(reverberation_time, &
        volume, &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine schroeder_frequency_f32(reverberation_time, &
        volume, &
        speed, &
        out, &
        status)
    real(c_float), intent(in) :: reverberation_time
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: speed
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_schroeder_frequency_f32(reverberation_time, &
        volume, &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine rectangular_mode_frequency(lengths, &
        orders, &
        speed, &
        out, &
        status)
    real(c_double), intent(in) :: lengths(:)
    integer(c_int32_t), intent(in) :: orders(:)
    real(c_double), intent(in) :: speed
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_rectangular_mode_frequency(lengths, &
        int(size(lengths), c_size_t), &
        orders, &
        int(size(orders), c_size_t), &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine rectangular_mode_frequency_f32(lengths, &
        orders, &
        speed, &
        out, &
        status)
    real(c_float), intent(in) :: lengths(:)
    integer(c_int32_t), intent(in) :: orders(:)
    real(c_float), intent(in) :: speed
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_rectangular_mode_frequency_f32(lengths, &
        int(size(lengths), c_size_t), &
        orders, &
        int(size(orders), c_size_t), &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mode_count(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: area
    real(c_double), intent(in) :: edge_length
    real(c_double), intent(in) :: frequency
    real(c_double), intent(in) :: speed
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mode_count(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mode_count_f32(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: area
    real(c_float), intent(in) :: edge_length
    real(c_float), intent(in) :: frequency
    real(c_float), intent(in) :: speed
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mode_count_f32(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine modal_density(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: area
    real(c_double), intent(in) :: edge_length
    real(c_double), intent(in) :: frequency
    real(c_double), intent(in) :: speed
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_modal_density(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine modal_density_f32(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: area
    real(c_float), intent(in) :: edge_length
    real(c_float), intent(in) :: frequency
    real(c_float), intent(in) :: speed
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_modal_density_f32(volume, &
        area, &
        edge_length, &
        frequency, &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mean_free_path(volume, &
        area, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: area
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mean_free_path(volume, &
        area, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine mean_free_path_f32(volume, &
        area, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: area
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_mean_free_path_f32(volume, &
        area, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine fitzroy_reverberation_time(volume, &
        areas, &
        coefficients, &
        speed, &
        out, &
        status)
    real(c_double), intent(in) :: volume
    real(c_double), intent(in) :: areas(:)
    real(c_double), intent(in) :: coefficients(:)
    real(c_double), intent(in) :: speed
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_fitzroy_reverberation_time(volume, &
        areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine fitzroy_reverberation_time_f32(volume, &
        areas, &
        coefficients, &
        speed, &
        out, &
        status)
    real(c_float), intent(in) :: volume
    real(c_float), intent(in) :: areas(:)
    real(c_float), intent(in) :: coefficients(:)
    real(c_float), intent(in) :: speed
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_fitzroy_reverberation_time_f32(volume, &
        areas, &
        int(size(areas), c_size_t), &
        coefficients, &
        int(size(coefficients), c_size_t), &
        speed, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine weighting_filter(weighting, &
        sample_rate, &
        sos, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(out) :: sos(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_weighting_filter(weighting, &
        sample_rate, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine weighting_filter_f32(weighting, &
        sample_rate, &
        sos, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(out) :: sos(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_weighting_filter_f32(weighting, &
        sample_rate, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine sos_response_db(sos, &
        frequency, &
        sample_rate, &
        out, &
        status)
    real(c_double), intent(in) :: sos(:)
    real(c_double), intent(in) :: frequency
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_sos_response_db(sos, &
        int(size(sos) / 6, c_size_t), &
        frequency, &
        sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine sos_response_db_f32(sos, &
        frequency, &
        sample_rate, &
        out, &
        status)
    real(c_float), intent(in) :: sos(:)
    real(c_float), intent(in) :: frequency
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_sos_response_db_f32(sos, &
        int(size(sos) / 6, c_size_t), &
        frequency, &
        sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine sos_filter(sos, &
        state, &
        input, &
        out, &
        status)
    real(c_double), intent(in) :: sos(:)
    real(c_double), intent(inout) :: state(:)
    real(c_double), intent(in) :: input(:)
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_sos_filter(sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        input, &
        int(size(input), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine sos_filter_f32(sos, &
        state, &
        input, &
        out, &
        status)
    real(c_float), intent(in) :: sos(:)
    real(c_float), intent(inout) :: state(:)
    real(c_float), intent(in) :: input(:)
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_sos_filter_f32(sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        input, &
        int(size(input), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine weighted_band_levels(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    real(c_double), intent(in) :: band_levels(:)
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_weighted_band_levels(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        int(size(band_levels), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine weighted_band_levels_f32(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    real(c_float), intent(in) :: band_levels(:)
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_weighted_band_levels_f32(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        int(size(band_levels), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine weighted_total_level(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    real(c_double), intent(in) :: band_levels(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_weighted_total_level(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        int(size(band_levels), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine weighted_total_level_f32(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    real(c_float), intent(in) :: band_levels(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_weighted_total_level_f32(weighting, &
        fraction, &
        first_index, &
        band_levels, &
        int(size(band_levels), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine highest_band_index(fraction, &
        sample_rate, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    real(c_double), intent(in) :: sample_rate
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_highest_band_index(fraction, &
        sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine highest_band_index_f32(fraction, &
        sample_rate, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    real(c_float), intent(in) :: sample_rate
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_highest_band_index_f32(fraction, &
        sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine calibration_factor(samples, &
        known_rms, &
        out, &
        status)
    real(c_double), intent(in) :: samples(:)
    real(c_double), intent(in) :: known_rms
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_calibration_factor(samples, &
        int(size(samples), c_size_t), &
        known_rms, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine calibration_factor_f32(samples, &
        known_rms, &
        out, &
        status)
    real(c_float), intent(in) :: samples(:)
    real(c_float), intent(in) :: known_rms
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_calibration_factor_f32(samples, &
        int(size(samples), c_size_t), &
        known_rms, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine calibration_level_u(calibration, &
        calibration_u, &
        out, &
        status)
    real(c_double), intent(in) :: calibration
    real(c_double), intent(in) :: calibration_u
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_calibration_level_u(calibration, &
        calibration_u, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine calibration_level_u_f32(calibration, &
        calibration_u, &
        out, &
        status)
    real(c_float), intent(in) :: calibration
    real(c_float), intent(in) :: calibration_u
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_calibration_level_u_f32(calibration, &
        calibration_u, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_bank_design(fraction, &
        first_index, &
        order, &
        sample_rate, &
        sos, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    integer(c_int32_t), intent(in) :: order
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(inout) :: sos(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_bank_design(fraction, &
        first_index, &
        order, &
        sample_rate, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_bank_design_f32(fraction, &
        first_index, &
        order, &
        sample_rate, &
        sos, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    integer(c_int32_t), intent(in) :: order
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(inout) :: sos(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_band_bank_design_f32(fraction, &
        first_index, &
        order, &
        sample_rate, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine band_bank_accumulate(order, &
        sos, &
        state, &
        samples, &
        calibration, &
        energy, &
        status)
    integer(c_int32_t), intent(in) :: order
    real(c_double), intent(in) :: sos(:)
    real(c_double), intent(inout) :: state(:)
    real(c_double), intent(in) :: samples(:)
    real(c_double), intent(in) :: calibration
    real(c_double), intent(inout) :: energy(:)
    integer(c_int32_t), intent(out) :: status
    status = c_band_bank_accumulate(order, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        samples, &
        int(size(samples), c_size_t), &
        calibration, &
        energy, &
        int(size(energy), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine band_bank_accumulate_f32(order, &
        sos, &
        state, &
        samples, &
        calibration, &
        energy, &
        status)
    integer(c_int32_t), intent(in) :: order
    real(c_float), intent(in) :: sos(:)
    real(c_float), intent(inout) :: state(:)
    real(c_float), intent(in) :: samples(:)
    real(c_float), intent(in) :: calibration
    real(c_float), intent(inout) :: energy(:)
    integer(c_int32_t), intent(out) :: status
    status = c_band_bank_accumulate_f32(order, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        samples, &
        int(size(samples), c_size_t), &
        calibration, &
        energy, &
        int(size(energy), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine band_bank_levels(energy, &
        count, &
        reference, &
        out, &
        status)
    real(c_double), intent(in) :: energy(:)
    integer(c_size_t), intent(in) :: count
    real(c_double), intent(in) :: reference
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_band_bank_levels(energy, &
        int(size(energy), c_size_t), &
        count, &
        reference, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine band_bank_levels_f32(energy, &
        count, &
        reference, &
        out, &
        status)
    real(c_float), intent(in) :: energy(:)
    integer(c_size_t), intent(in) :: count
    real(c_float), intent(in) :: reference
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_band_bank_levels_f32(energy, &
        int(size(energy), c_size_t), &
        count, &
        reference, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine recording_band_levels(fraction, &
        first_index, &
        order, &
        samples, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        state, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    integer(c_int32_t), intent(in) :: order
    real(c_double), intent(in) :: samples(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: calibration
    real(c_double), intent(in) :: reference
    real(c_double), intent(inout) :: sos(:)
    real(c_double), intent(inout) :: state(:)
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_recording_band_levels(fraction, &
        first_index, &
        order, &
        samples, &
        int(size(samples), c_size_t), &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine recording_band_levels_f32(fraction, &
        first_index, &
        order, &
        samples, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        state, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: fraction
    integer(c_int32_t), intent(in) :: first_index
    integer(c_int32_t), intent(in) :: order
    real(c_float), intent(in) :: samples(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: calibration
    real(c_float), intent(in) :: reference
    real(c_float), intent(inout) :: sos(:)
    real(c_float), intent(inout) :: state(:)
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_recording_band_levels_f32(fraction, &
        first_index, &
        order, &
        samples, &
        int(size(samples), c_size_t), &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine weighted_energy_accumulate(sos, &
        state, &
        samples, &
        calibration, &
        energy, &
        status)
    real(c_double), intent(in) :: sos(:)
    real(c_double), intent(inout) :: state(:)
    real(c_double), intent(in) :: samples(:)
    real(c_double), intent(in) :: calibration
    real(c_double), intent(out) :: energy
    integer(c_int32_t), intent(out) :: status
    status = c_weighted_energy_accumulate(sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        samples, &
        int(size(samples), c_size_t), &
        calibration, &
        energy, &
        c_null_ptr)
  end subroutine
  subroutine weighted_energy_accumulate_f32(sos, &
        state, &
        samples, &
        calibration, &
        energy, &
        status)
    real(c_float), intent(in) :: sos(:)
    real(c_float), intent(inout) :: state(:)
    real(c_float), intent(in) :: samples(:)
    real(c_float), intent(in) :: calibration
    real(c_float), intent(out) :: energy
    integer(c_int32_t), intent(out) :: status
    status = c_weighted_energy_accumulate_f32(sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        samples, &
        int(size(samples), c_size_t), &
        calibration, &
        energy, &
        c_null_ptr)
  end subroutine
  subroutine recording_total_level(weighting, &
        samples, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        state, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_double), intent(in) :: samples(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: calibration
    real(c_double), intent(in) :: reference
    real(c_double), intent(inout) :: sos(:)
    real(c_double), intent(inout) :: state(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_recording_total_level(weighting, &
        samples, &
        int(size(samples), c_size_t), &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine recording_total_level_f32(weighting, &
        samples, &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        state, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_float), intent(in) :: samples(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: calibration
    real(c_float), intent(in) :: reference
    real(c_float), intent(inout) :: sos(:)
    real(c_float), intent(inout) :: state(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_recording_total_level_f32(weighting, &
        samples, &
        int(size(samples), c_size_t), &
        sample_rate, &
        calibration, &
        reference, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine recording_level_series(weighting, &
        samples, &
        sample_rate, &
        calibration, &
        reference, &
        time_constant, &
        sos, &
        state, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_double), intent(in) :: samples(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(in) :: calibration
    real(c_double), intent(in) :: reference
    real(c_double), intent(in) :: time_constant
    real(c_double), intent(inout) :: sos(:)
    real(c_double), intent(inout) :: state(:)
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_recording_level_series(weighting, &
        samples, &
        int(size(samples), c_size_t), &
        sample_rate, &
        calibration, &
        reference, &
        time_constant, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine recording_level_series_f32(weighting, &
        samples, &
        sample_rate, &
        calibration, &
        reference, &
        time_constant, &
        sos, &
        state, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: weighting
    real(c_float), intent(in) :: samples(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(in) :: calibration
    real(c_float), intent(in) :: reference
    real(c_float), intent(in) :: time_constant
    real(c_float), intent(inout) :: sos(:)
    real(c_float), intent(inout) :: state(:)
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_recording_level_series_f32(weighting, &
        samples, &
        int(size(samples), c_size_t), &
        sample_rate, &
        calibration, &
        reference, &
        time_constant, &
        sos, &
        int(size(sos) / 6, c_size_t), &
        state, &
        int(size(state) / 2, c_size_t), &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine programme_loudness(layout, &
        samples, &
        frames, &
        sample_rate, &
        segments, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: layout
    real(c_double), intent(in) :: samples(:)
    integer(c_size_t), intent(in) :: frames
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(inout) :: segments(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_programme_loudness(layout, &
        samples, &
        int(size(samples), c_size_t), &
        frames, &
        sample_rate, &
        segments, &
        int(size(segments), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine programme_loudness_f32(layout, &
        samples, &
        frames, &
        sample_rate, &
        segments, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: layout
    real(c_float), intent(in) :: samples(:)
    integer(c_size_t), intent(in) :: frames
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(inout) :: segments(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_programme_loudness_f32(layout, &
        samples, &
        int(size(samples), c_size_t), &
        frames, &
        sample_rate, &
        segments, &
        int(size(segments), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine channel_weights(layout, &
        weights, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: layout
    real(c_double), intent(inout) :: weights(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_channel_weights(layout, &
        weights, &
        int(size(weights), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine channel_weights_f32(layout, &
        weights, &
        out, &
        status)
    integer(c_int32_t), intent(in) :: layout
    real(c_float), intent(inout) :: weights(:)
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_channel_weights_f32(layout, &
        weights, &
        int(size(weights), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine k_weighting_design(sample_rate, &
        out, &
        status)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_k_weighting_design(sample_rate, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine k_weighting_design_f32(sample_rate, &
        out, &
        status)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_k_weighting_design_f32(sample_rate, &
        out, &
        int(size(out), c_size_t), &
        c_null_ptr)
  end subroutine
  subroutine segment_length(sample_rate, &
        out, &
        status)
    real(c_double), intent(in) :: sample_rate
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_segment_length(sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine segment_length_f32(sample_rate, &
        out, &
        status)
    real(c_float), intent(in) :: sample_rate
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_segment_length_f32(sample_rate, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine segment_powers(samples, &
        frames, &
        channel_count, &
        weights, &
        sample_rate, &
        state, &
        out, &
        written, &
        status)
    real(c_double), intent(in) :: samples(:)
    integer(c_size_t), intent(in) :: frames
    integer(c_size_t), intent(in) :: channel_count
    real(c_double), intent(in) :: weights(:)
    real(c_double), intent(in) :: sample_rate
    real(c_double), intent(inout) :: state(:)
    real(c_double), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_segment_powers(samples, &
        int(size(samples), c_size_t), &
        frames, &
        channel_count, &
        weights, &
        int(size(weights), c_size_t), &
        sample_rate, &
        state, &
        int(size(state) / 4, c_size_t), &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine segment_powers_f32(samples, &
        frames, &
        channel_count, &
        weights, &
        sample_rate, &
        state, &
        out, &
        written, &
        status)
    real(c_float), intent(in) :: samples(:)
    integer(c_size_t), intent(in) :: frames
    integer(c_size_t), intent(in) :: channel_count
    real(c_float), intent(in) :: weights(:)
    real(c_float), intent(in) :: sample_rate
    real(c_float), intent(inout) :: state(:)
    real(c_float), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_segment_powers_f32(samples, &
        int(size(samples), c_size_t), &
        frames, &
        channel_count, &
        weights, &
        int(size(weights), c_size_t), &
        sample_rate, &
        state, &
        int(size(state) / 4, c_size_t), &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine loudness_from_power(power, &
        out, &
        status)
    real(c_double), intent(in) :: power
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_loudness_from_power(power, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine loudness_from_power_f32(power, &
        out, &
        status)
    real(c_float), intent(in) :: power
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_loudness_from_power_f32(power, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine loudness_from_power_u(power, &
        power_u, &
        out, &
        status)
    real(c_double), intent(in) :: power
    real(c_double), intent(in) :: power_u
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_loudness_from_power_u(power, &
        power_u, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine loudness_from_power_u_f32(power, &
        power_u, &
        out, &
        status)
    real(c_float), intent(in) :: power
    real(c_float), intent(in) :: power_u
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_loudness_from_power_u_f32(power, &
        power_u, &
        out, &
        c_null_ptr)
  end subroutine
  subroutine windowed_loudness(segments, &
        window, &
        out, &
        written, &
        status)
    real(c_double), intent(in) :: segments(:)
    integer(c_size_t), intent(in) :: window
    real(c_double), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_windowed_loudness(segments, &
        int(size(segments), c_size_t), &
        window, &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine windowed_loudness_f32(segments, &
        window, &
        out, &
        written, &
        status)
    real(c_float), intent(in) :: segments(:)
    integer(c_size_t), intent(in) :: window
    real(c_float), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_windowed_loudness_f32(segments, &
        int(size(segments), c_size_t), &
        window, &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine momentary_loudness_series(segments, &
        out, &
        written, &
        status)
    real(c_double), intent(in) :: segments(:)
    real(c_double), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_momentary_loudness_series(segments, &
        int(size(segments), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine momentary_loudness_series_f32(segments, &
        out, &
        written, &
        status)
    real(c_float), intent(in) :: segments(:)
    real(c_float), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_momentary_loudness_series_f32(segments, &
        int(size(segments), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine short_term_loudness_series(segments, &
        out, &
        written, &
        status)
    real(c_double), intent(in) :: segments(:)
    real(c_double), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_short_term_loudness_series(segments, &
        int(size(segments), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine short_term_loudness_series_f32(segments, &
        out, &
        written, &
        status)
    real(c_float), intent(in) :: segments(:)
    real(c_float), intent(out) :: out(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    status = c_short_term_loudness_series_f32(segments, &
        int(size(segments), c_size_t), &
        out, &
        int(size(out), c_size_t), &
        written, &
        c_null_ptr)
  end subroutine
  subroutine integrated_loudness(segments, &
        out, &
        status)
    real(c_double), intent(in) :: segments(:)
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_integrated_loudness(segments, &
        int(size(segments), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
  subroutine integrated_loudness_f32(segments, &
        out, &
        status)
    real(c_float), intent(in) :: segments(:)
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_integrated_loudness_f32(segments, &
        int(size(segments), c_size_t), &
        out, &
        c_null_ptr)
  end subroutine
end module ricemath_acoustics
