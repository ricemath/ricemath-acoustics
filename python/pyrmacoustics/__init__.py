# Copyright (c) 2026 Kevin J. Rice
"""Acoustics functions over the C library of the ricemath acoustics crate (ctypes only)."""

from __future__ import annotations

from . import _errors
from ._functions import PUBLIC, Band, DecayRange
from ._native import LIB, LibraryNotFoundError

air_density = PUBLIC["air_density"]
air_density_f32 = PUBLIC["air_density_f32"]
allowed_duration = PUBLIC["allowed_duration"]
allowed_duration_f32 = PUBLIC["allowed_duration_f32"]
amplitude_ratio_from_db = PUBLIC["amplitude_ratio_from_db"]
amplitude_ratio_from_db_f32 = PUBLIC["amplitude_ratio_from_db_f32"]
band_edges = PUBLIC["band_edges"]
band_edges_f32 = PUBLIC["band_edges_f32"]
band_filter = PUBLIC["band_filter"]
band_filter_f32 = PUBLIC["band_filter_f32"]
band_index = PUBLIC["band_index"]
band_index_f32 = PUBLIC["band_index_f32"]
centre_time = PUBLIC["centre_time"]
centre_time_f32 = PUBLIC["centre_time_f32"]
characteristic_impedance_air = PUBLIC["characteristic_impedance_air"]
characteristic_impedance_air_f32 = PUBLIC["characteristic_impedance_air_f32"]
clarity = PUBLIC["clarity"]
clarity_f32 = PUBLIC["clarity_f32"]
daily_exposure_level = PUBLIC["daily_exposure_level"]
daily_exposure_level_f32 = PUBLIC["daily_exposure_level_f32"]
db_difference = PUBLIC["db_difference"]
db_difference_f32 = PUBLIC["db_difference_f32"]
db_from_amplitude_ratio = PUBLIC["db_from_amplitude_ratio"]
db_from_amplitude_ratio_f32 = PUBLIC["db_from_amplitude_ratio_f32"]
db_from_power_ratio = PUBLIC["db_from_power_ratio"]
db_from_power_ratio_f32 = PUBLIC["db_from_power_ratio_f32"]
db_mean = PUBLIC["db_mean"]
db_mean_f32 = PUBLIC["db_mean_f32"]
db_sum = PUBLIC["db_sum"]
db_sum_f32 = PUBLIC["db_sum_f32"]
decay_time = PUBLIC["decay_time"]
decay_time_between = PUBLIC["decay_time_between"]
decay_time_between_f32 = PUBLIC["decay_time_between_f32"]
decay_time_f32 = PUBLIC["decay_time_f32"]
definition = PUBLIC["definition"]
definition_f32 = PUBLIC["definition_f32"]
dose_to_twa = PUBLIC["dose_to_twa"]
dose_to_twa_f32 = PUBLIC["dose_to_twa_f32"]
equivalent_level = PUBLIC["equivalent_level"]
equivalent_level_f32 = PUBLIC["equivalent_level_f32"]
exact_centre_frequency = PUBLIC["exact_centre_frequency"]
exact_centre_frequency_f32 = PUBLIC["exact_centre_frequency_f32"]
exceedance_level = PUBLIC["exceedance_level"]
exceedance_level_f32 = PUBLIC["exceedance_level_f32"]
exponential_mean_squares = PUBLIC["exponential_mean_squares"]
exponential_mean_squares_f32 = PUBLIC["exponential_mean_squares_f32"]
exposure_level = PUBLIC["exposure_level"]
exposure_level_f32 = PUBLIC["exposure_level_f32"]
exposure_level_from_leq = PUBLIC["exposure_level_from_leq"]
exposure_level_from_leq_f32 = PUBLIC["exposure_level_from_leq_f32"]
heat_capacity_ratio_humid_air = PUBLIC["heat_capacity_ratio_humid_air"]
heat_capacity_ratio_humid_air_f32 = PUBLIC["heat_capacity_ratio_humid_air_f32"]
humid_air_density = PUBLIC["humid_air_density"]
humid_air_density_f32 = PUBLIC["humid_air_density_f32"]
max_time_weighted_level = PUBLIC["max_time_weighted_level"]
max_time_weighted_level_f32 = PUBLIC["max_time_weighted_level_f32"]
molar_mass_humid_air = PUBLIC["molar_mass_humid_air"]
molar_mass_humid_air_f32 = PUBLIC["molar_mass_humid_air_f32"]
noise_dose = PUBLIC["noise_dose"]
noise_dose_f32 = PUBLIC["noise_dose_f32"]
peak_level = PUBLIC["peak_level"]
peak_level_f32 = PUBLIC["peak_level_f32"]
power_ratio_from_db = PUBLIC["power_ratio_from_db"]
power_ratio_from_db_f32 = PUBLIC["power_ratio_from_db_f32"]
schroeder_decay = PUBLIC["schroeder_decay"]
schroeder_decay_f32 = PUBLIC["schroeder_decay_f32"]
speed_of_sound_air = PUBLIC["speed_of_sound_air"]
speed_of_sound_air_f32 = PUBLIC["speed_of_sound_air_f32"]
speed_of_sound_humid_air = PUBLIC["speed_of_sound_humid_air"]
speed_of_sound_humid_air_f32 = PUBLIC["speed_of_sound_humid_air_f32"]
wavelength = PUBLIC["wavelength"]
wavelength_f32 = PUBLIC["wavelength_f32"]
a_weighting = PUBLIC["a_weighting"]
a_weighting_f32 = PUBLIC["a_weighting_f32"]
absorption_area = PUBLIC["absorption_area"]
absorption_area_f32 = PUBLIC["absorption_area_f32"]
c_weighting = PUBLIC["c_weighting"]
c_weighting_f32 = PUBLIC["c_weighting_f32"]
critical_distance = PUBLIC["critical_distance"]
critical_distance_f32 = PUBLIC["critical_distance_f32"]
critical_frequency = PUBLIC["critical_frequency"]
critical_frequency_f32 = PUBLIC["critical_frequency_f32"]
direct_reverberant_level = PUBLIC["direct_reverberant_level"]
direct_reverberant_level_f32 = PUBLIC["direct_reverberant_level_f32"]
eyring_mean_coefficient = PUBLIC["eyring_mean_coefficient"]
eyring_mean_coefficient_f32 = PUBLIC["eyring_mean_coefficient_f32"]
eyring_reverberation_time = PUBLIC["eyring_reverberation_time"]
eyring_reverberation_time_f32 = PUBLIC["eyring_reverberation_time_f32"]
fitzroy_reverberation_time = PUBLIC["fitzroy_reverberation_time"]
fitzroy_reverberation_time_f32 = PUBLIC["fitzroy_reverberation_time_f32"]
frequency_weighting = PUBLIC["frequency_weighting"]
frequency_weighting_f32 = PUBLIC["frequency_weighting_f32"]
mass_law_diffuse = PUBLIC["mass_law_diffuse"]
mass_law_diffuse_f32 = PUBLIC["mass_law_diffuse_f32"]
mass_law_normal = PUBLIC["mass_law_normal"]
mass_law_normal_f32 = PUBLIC["mass_law_normal_f32"]
mean_absorption_coefficient = PUBLIC["mean_absorption_coefficient"]
mean_absorption_coefficient_f32 = PUBLIC["mean_absorption_coefficient_f32"]
mean_free_path = PUBLIC["mean_free_path"]
mean_free_path_f32 = PUBLIC["mean_free_path_f32"]
millington_reverberation_time = PUBLIC["millington_reverberation_time"]
millington_reverberation_time_f32 = PUBLIC["millington_reverberation_time_f32"]
modal_density = PUBLIC["modal_density"]
modal_density_f32 = PUBLIC["modal_density_f32"]
mode_count = PUBLIC["mode_count"]
mode_count_f32 = PUBLIC["mode_count_f32"]
rectangular_mode_frequency = PUBLIC["rectangular_mode_frequency"]
rectangular_mode_frequency_f32 = PUBLIC["rectangular_mode_frequency_f32"]
room_constant = PUBLIC["room_constant"]
room_constant_f32 = PUBLIC["room_constant_f32"]
sabine_absorption_area = PUBLIC["sabine_absorption_area"]
sabine_absorption_area_f32 = PUBLIC["sabine_absorption_area_f32"]
sabine_reverberation_time = PUBLIC["sabine_reverberation_time"]
sabine_reverberation_time_f32 = PUBLIC["sabine_reverberation_time_f32"]
schroeder_frequency = PUBLIC["schroeder_frequency"]
schroeder_frequency_f32 = PUBLIC["schroeder_frequency_f32"]
sos_filter = PUBLIC["sos_filter"]
sos_filter_f32 = PUBLIC["sos_filter_f32"]
sos_response_db = PUBLIC["sos_response_db"]
sos_response_db_f32 = PUBLIC["sos_response_db_f32"]
weighted_band_levels = PUBLIC["weighted_band_levels"]
weighted_band_levels_f32 = PUBLIC["weighted_band_levels_f32"]
weighted_total_level = PUBLIC["weighted_total_level"]
weighted_total_level_f32 = PUBLIC["weighted_total_level_f32"]
weighting_filter = PUBLIC["weighting_filter"]
weighting_filter_f32 = PUBLIC["weighting_filter_f32"]
AcousticsError = _errors.AcousticsError
InvalidInputError = _errors.InvalidInputError
NoValueError = _errors.NoValueError
NullPointerError = _errors.NullPointerError
PanicError = _errors.PanicError
UnknownError = _errors.UnknownError
__version__ = (LIB.rm_acoustics_version() or b"").decode()
__all__ = [
    "AcousticsError",
    "Band",
    "DecayRange",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
__all__ += [
    "air_density",
    "air_density_f32",
    "allowed_duration",
    "allowed_duration_f32",
    "amplitude_ratio_from_db",
    "amplitude_ratio_from_db_f32",
    "band_edges",
    "band_edges_f32",
    "band_filter",
    "band_filter_f32",
    "band_index",
    "band_index_f32",
    "centre_time",
    "centre_time_f32",
    "characteristic_impedance_air",
    "characteristic_impedance_air_f32",
    "clarity",
    "clarity_f32",
    "daily_exposure_level",
    "daily_exposure_level_f32",
    "db_difference",
    "db_difference_f32",
    "db_from_amplitude_ratio",
    "db_from_amplitude_ratio_f32",
    "db_from_power_ratio",
    "db_from_power_ratio_f32",
    "db_mean",
    "db_mean_f32",
    "db_sum",
    "db_sum_f32",
    "decay_time",
    "decay_time_between",
    "decay_time_between_f32",
    "decay_time_f32",
    "definition",
    "definition_f32",
    "dose_to_twa",
    "dose_to_twa_f32",
    "equivalent_level",
    "equivalent_level_f32",
    "exact_centre_frequency",
    "exact_centre_frequency_f32",
    "exceedance_level",
    "exceedance_level_f32",
    "exponential_mean_squares",
    "exponential_mean_squares_f32",
    "exposure_level",
    "exposure_level_f32",
    "exposure_level_from_leq",
    "exposure_level_from_leq_f32",
    "heat_capacity_ratio_humid_air",
    "heat_capacity_ratio_humid_air_f32",
    "humid_air_density",
    "humid_air_density_f32",
    "max_time_weighted_level",
    "max_time_weighted_level_f32",
    "molar_mass_humid_air",
    "molar_mass_humid_air_f32",
    "noise_dose",
    "noise_dose_f32",
    "peak_level",
    "peak_level_f32",
    "power_ratio_from_db",
    "power_ratio_from_db_f32",
    "schroeder_decay",
    "schroeder_decay_f32",
    "speed_of_sound_air",
    "speed_of_sound_air_f32",
    "speed_of_sound_humid_air",
    "speed_of_sound_humid_air_f32",
    "wavelength",
    "wavelength_f32",
]
__all__ += ["a_weighting", "a_weighting_f32"]
__all__ += ["absorption_area", "absorption_area_f32"]
__all__ += ["c_weighting", "c_weighting_f32"]
__all__ += ["critical_distance", "critical_distance_f32"]
__all__ += ["critical_frequency", "critical_frequency_f32"]
__all__ += ["direct_reverberant_level", "direct_reverberant_level_f32"]
__all__ += ["eyring_mean_coefficient", "eyring_mean_coefficient_f32"]
__all__ += ["eyring_reverberation_time", "eyring_reverberation_time_f32"]
__all__ += ["fitzroy_reverberation_time", "fitzroy_reverberation_time_f32"]
__all__ += ["frequency_weighting", "frequency_weighting_f32"]
__all__ += ["mass_law_diffuse", "mass_law_diffuse_f32"]
__all__ += ["mass_law_normal", "mass_law_normal_f32"]
__all__ += ["mean_absorption_coefficient", "mean_absorption_coefficient_f32"]
__all__ += ["mean_free_path", "mean_free_path_f32"]
__all__ += ["millington_reverberation_time", "millington_reverberation_time_f32"]
__all__ += ["modal_density", "modal_density_f32"]
__all__ += ["mode_count", "mode_count_f32"]
__all__ += ["rectangular_mode_frequency", "rectangular_mode_frequency_f32"]
__all__ += ["room_constant", "room_constant_f32"]
__all__ += ["sabine_absorption_area", "sabine_absorption_area_f32"]
__all__ += ["sabine_reverberation_time", "sabine_reverberation_time_f32"]
__all__ += ["schroeder_frequency", "schroeder_frequency_f32"]
__all__ += ["sos_filter", "sos_filter_f32"]
__all__ += ["sos_response_db", "sos_response_db_f32"]
__all__ += ["weighted_band_levels", "weighted_band_levels_f32"]
__all__ += ["weighted_total_level", "weighted_total_level_f32"]
__all__ += ["weighting_filter", "weighting_filter_f32"]
