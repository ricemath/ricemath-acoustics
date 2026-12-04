# Copyright (c) 2026 Kevin J. Rice
"""Acoustics functions over the C library of the ricemath acoustics crate (ctypes only)."""

from __future__ import annotations

from . import _errors
from ._functions import PUBLIC, Band, DecayRange
from ._native import LIB, LibraryNotFoundError

globals().update(PUBLIC)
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
