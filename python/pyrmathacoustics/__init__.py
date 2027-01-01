# Copyright (c) 2026 Kevin J. Rice
"""Acoustics functions of the ricemath acoustics crate.

The package uses the compiled pyo3 module `pyrmathacoustics._native_pyo3` when it can be imported
(an installed wheel), else the ctypes layer over the C library. The public names are the same.
"""

from __future__ import annotations

import importlib
from types import SimpleNamespace
from typing import TYPE_CHECKING, Any

from ._types import DecayRange, LibraryNotFoundError
from ._uncertain import NearLimitWarning, UncertainBindingError

if TYPE_CHECKING:
    from collections.abc import Callable


def _backend() -> tuple[str, Any]:
    """Return the name and the module that give the functions, error classes and `Band`."""
    try:
        native = importlib.import_module(f"{__name__}._native_pyo3")
    except ImportError:
        # The ctypes layer loads the C library: import it only when the pyo3 module is absent.
        _errors = importlib.import_module(f"{__name__}._errors")
        _functions = importlib.import_module(f"{__name__}._functions")

        layer = SimpleNamespace(**vars(_errors))
        for _name, _value in _functions.PUBLIC.items():
            setattr(layer, _name, _value)
        layer.Band = _functions.Band
        layer.__version__ = (_functions.LIB.rm_acoustics_version() or b"").decode()
        return "ctypes", layer
    return "pyo3", native


_BACKEND, _MODULE = _backend()
AcousticsError = _MODULE.AcousticsError
Band = _MODULE.Band
InvalidInputError = _MODULE.InvalidInputError
NoValueError = _MODULE.NoValueError
NullPointerError = _MODULE.NullPointerError
PanicError = _MODULE.PanicError
UnknownError = _MODULE.UnknownError
__version__: str = _MODULE.__version__

air_density = _MODULE.air_density
air_density_f32 = _MODULE.air_density_f32
allowed_duration = _MODULE.allowed_duration
allowed_duration_f32 = _MODULE.allowed_duration_f32
amplitude_ratio_from_db = _MODULE.amplitude_ratio_from_db
amplitude_ratio_from_db_f32 = _MODULE.amplitude_ratio_from_db_f32
band_edges = _MODULE.band_edges
band_edges_f32 = _MODULE.band_edges_f32
band_filter = _MODULE.band_filter
band_filter_f32 = _MODULE.band_filter_f32
band_index = _MODULE.band_index
band_index_f32 = _MODULE.band_index_f32
centre_time = _MODULE.centre_time
centre_time_f32 = _MODULE.centre_time_f32
characteristic_impedance_air = _MODULE.characteristic_impedance_air
characteristic_impedance_air_f32 = _MODULE.characteristic_impedance_air_f32
clarity = _MODULE.clarity
clarity_f32 = _MODULE.clarity_f32
daily_exposure_level = _MODULE.daily_exposure_level
daily_exposure_level_f32 = _MODULE.daily_exposure_level_f32
db_difference = _MODULE.db_difference
db_difference_f32 = _MODULE.db_difference_f32
db_from_amplitude_ratio = _MODULE.db_from_amplitude_ratio
db_from_amplitude_ratio_f32 = _MODULE.db_from_amplitude_ratio_f32
db_from_power_ratio = _MODULE.db_from_power_ratio
db_from_power_ratio_f32 = _MODULE.db_from_power_ratio_f32
db_mean = _MODULE.db_mean
db_mean_f32 = _MODULE.db_mean_f32
db_sum = _MODULE.db_sum
db_sum_f32 = _MODULE.db_sum_f32
decay_time = _MODULE.decay_time
decay_time_between = _MODULE.decay_time_between
decay_time_between_f32 = _MODULE.decay_time_between_f32
decay_time_f32 = _MODULE.decay_time_f32
definition = _MODULE.definition
definition_f32 = _MODULE.definition_f32
dose_to_twa = _MODULE.dose_to_twa
dose_to_twa_f32 = _MODULE.dose_to_twa_f32
equivalent_level = _MODULE.equivalent_level
equivalent_level_f32 = _MODULE.equivalent_level_f32
exact_centre_frequency = _MODULE.exact_centre_frequency
exact_centre_frequency_f32 = _MODULE.exact_centre_frequency_f32
exceedance_level = _MODULE.exceedance_level
exceedance_level_f32 = _MODULE.exceedance_level_f32
exponential_mean_squares = _MODULE.exponential_mean_squares
exponential_mean_squares_f32 = _MODULE.exponential_mean_squares_f32
exposure_level = _MODULE.exposure_level
exposure_level_f32 = _MODULE.exposure_level_f32
exposure_level_from_leq = _MODULE.exposure_level_from_leq
exposure_level_from_leq_f32 = _MODULE.exposure_level_from_leq_f32
heat_capacity_ratio_humid_air = _MODULE.heat_capacity_ratio_humid_air
heat_capacity_ratio_humid_air_f32 = _MODULE.heat_capacity_ratio_humid_air_f32
humid_air_density = _MODULE.humid_air_density
humid_air_density_f32 = _MODULE.humid_air_density_f32
max_time_weighted_level = _MODULE.max_time_weighted_level
max_time_weighted_level_f32 = _MODULE.max_time_weighted_level_f32
molar_mass_humid_air = _MODULE.molar_mass_humid_air
molar_mass_humid_air_f32 = _MODULE.molar_mass_humid_air_f32
noise_dose = _MODULE.noise_dose
noise_dose_f32 = _MODULE.noise_dose_f32
peak_level = _MODULE.peak_level
peak_level_f32 = _MODULE.peak_level_f32
power_ratio_from_db = _MODULE.power_ratio_from_db
power_ratio_from_db_f32 = _MODULE.power_ratio_from_db_f32
schroeder_decay = _MODULE.schroeder_decay
schroeder_decay_f32 = _MODULE.schroeder_decay_f32
speed_of_sound_air = _MODULE.speed_of_sound_air
speed_of_sound_air_f32 = _MODULE.speed_of_sound_air_f32
speed_of_sound_humid_air = _MODULE.speed_of_sound_humid_air
speed_of_sound_humid_air_f32 = _MODULE.speed_of_sound_humid_air_f32
wavelength = _MODULE.wavelength
wavelength_f32 = _MODULE.wavelength_f32
a_weighting = _MODULE.a_weighting
a_weighting_f32 = _MODULE.a_weighting_f32
absorption_area = _MODULE.absorption_area
absorption_area_f32 = _MODULE.absorption_area_f32
c_weighting = _MODULE.c_weighting
c_weighting_f32 = _MODULE.c_weighting_f32
critical_distance = _MODULE.critical_distance
critical_distance_f32 = _MODULE.critical_distance_f32
critical_frequency = _MODULE.critical_frequency
critical_frequency_f32 = _MODULE.critical_frequency_f32
direct_reverberant_level = _MODULE.direct_reverberant_level
direct_reverberant_level_f32 = _MODULE.direct_reverberant_level_f32
eyring_mean_coefficient = _MODULE.eyring_mean_coefficient
eyring_mean_coefficient_f32 = _MODULE.eyring_mean_coefficient_f32
eyring_reverberation_time = _MODULE.eyring_reverberation_time
eyring_reverberation_time_f32 = _MODULE.eyring_reverberation_time_f32
fitzroy_reverberation_time = _MODULE.fitzroy_reverberation_time
fitzroy_reverberation_time_f32 = _MODULE.fitzroy_reverberation_time_f32
frequency_weighting = _MODULE.frequency_weighting
frequency_weighting_f32 = _MODULE.frequency_weighting_f32
mass_law_diffuse = _MODULE.mass_law_diffuse
mass_law_diffuse_f32 = _MODULE.mass_law_diffuse_f32
mass_law_normal = _MODULE.mass_law_normal
mass_law_normal_f32 = _MODULE.mass_law_normal_f32
mean_absorption_coefficient = _MODULE.mean_absorption_coefficient
mean_absorption_coefficient_f32 = _MODULE.mean_absorption_coefficient_f32
mean_free_path = _MODULE.mean_free_path
mean_free_path_f32 = _MODULE.mean_free_path_f32
millington_reverberation_time = _MODULE.millington_reverberation_time
millington_reverberation_time_f32 = _MODULE.millington_reverberation_time_f32
modal_density = _MODULE.modal_density
modal_density_f32 = _MODULE.modal_density_f32
mode_count = _MODULE.mode_count
mode_count_f32 = _MODULE.mode_count_f32
rectangular_mode_frequency = _MODULE.rectangular_mode_frequency
rectangular_mode_frequency_f32 = _MODULE.rectangular_mode_frequency_f32
room_constant = _MODULE.room_constant
room_constant_f32 = _MODULE.room_constant_f32
sabine_absorption_area = _MODULE.sabine_absorption_area
sabine_absorption_area_f32 = _MODULE.sabine_absorption_area_f32
sabine_reverberation_time = _MODULE.sabine_reverberation_time
sabine_reverberation_time_f32 = _MODULE.sabine_reverberation_time_f32
schroeder_frequency = _MODULE.schroeder_frequency
schroeder_frequency_f32 = _MODULE.schroeder_frequency_f32
sos_filter = _MODULE.sos_filter
sos_filter_f32 = _MODULE.sos_filter_f32
sos_response_db = _MODULE.sos_response_db
sos_response_db_f32 = _MODULE.sos_response_db_f32
weighted_band_levels = _MODULE.weighted_band_levels
weighted_band_levels_f32 = _MODULE.weighted_band_levels_f32
weighted_total_level = _MODULE.weighted_total_level
weighted_total_level_f32 = _MODULE.weighted_total_level_f32
weighting_filter = _MODULE.weighting_filter
weighting_filter_f32 = _MODULE.weighting_filter_f32


# Recording and loudness functions. The ctypes layer gives them. The pyo3 module may not hold
# them: then they come from the ctypes layer, which finds the C functions in the pyo3 file.
def _recording(name: str) -> Callable[..., object]:
    """Return the function `name` from the backend, else from the ctypes layer."""
    if hasattr(_MODULE, name):
        return getattr(_MODULE, name)
    return importlib.import_module(f"{__name__}._functions").PUBLIC[name]


band_bank_accumulate = _recording("band_bank_accumulate")
band_bank_accumulate_f32 = _recording("band_bank_accumulate_f32")
band_bank_design = _recording("band_bank_design")
band_bank_design_f32 = _recording("band_bank_design_f32")
band_bank_levels = _recording("band_bank_levels")
band_bank_levels_f32 = _recording("band_bank_levels_f32")
calibration_factor = _recording("calibration_factor")
calibration_factor_f32 = _recording("calibration_factor_f32")
calibration_level_u = _recording("calibration_level_u")
calibration_level_u_f32 = _recording("calibration_level_u_f32")
channel_weights = _recording("channel_weights")
channel_weights_f32 = _recording("channel_weights_f32")
highest_band_index = _recording("highest_band_index")
highest_band_index_f32 = _recording("highest_band_index_f32")
integrated_loudness = _recording("integrated_loudness")
integrated_loudness_f32 = _recording("integrated_loudness_f32")
k_weighting_design = _recording("k_weighting_design")
k_weighting_design_f32 = _recording("k_weighting_design_f32")
loudness_from_power = _recording("loudness_from_power")
loudness_from_power_f32 = _recording("loudness_from_power_f32")
loudness_from_power_u = _recording("loudness_from_power_u")
loudness_from_power_u_f32 = _recording("loudness_from_power_u_f32")
momentary_loudness_series = _recording("momentary_loudness_series")
momentary_loudness_series_f32 = _recording("momentary_loudness_series_f32")
level_sum_and_distance = _recording("level_sum_and_distance")
level_sum_and_distance_f32 = _recording("level_sum_and_distance_f32")
LevelAtDistance = importlib.import_module(f"{__name__}._functions").LevelAtDistance
programme_loudness = _recording("programme_loudness")
programme_loudness_f32 = _recording("programme_loudness_f32")
recording_band_levels = _recording("recording_band_levels")
recording_band_levels_f32 = _recording("recording_band_levels_f32")
recording_level_series = _recording("recording_level_series")
recording_level_series_f32 = _recording("recording_level_series_f32")
recording_total_level = _recording("recording_total_level")
recording_total_level_f32 = _recording("recording_total_level_f32")
segment_length = _recording("segment_length")
segment_length_f32 = _recording("segment_length_f32")
segment_powers = _recording("segment_powers")
segment_powers_f32 = _recording("segment_powers_f32")
short_term_loudness_series = _recording("short_term_loudness_series")
short_term_loudness_series_f32 = _recording("short_term_loudness_series_f32")
weighted_energy_accumulate = _recording("weighted_energy_accumulate")
weighted_energy_accumulate_f32 = _recording("weighted_energy_accumulate_f32")
windowed_loudness = _recording("windowed_loudness")
windowed_loudness_f32 = _recording("windowed_loudness_f32")

__all__ = [
    "AcousticsError",
    "Band",
    "DecayRange",
    "InvalidInputError",
    "LevelAtDistance",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UncertainBindingError",
    "UnknownError",
    "a_weighting",
    "a_weighting_f32",
    "absorption_area",
    "absorption_area_f32",
    "air_density",
    "air_density_f32",
    "allowed_duration",
    "allowed_duration_f32",
    "amplitude_ratio_from_db",
    "amplitude_ratio_from_db_f32",
    "band_bank_accumulate",
    "band_bank_accumulate_f32",
    "band_bank_design",
    "band_bank_design_f32",
    "band_bank_levels",
    "band_bank_levels_f32",
    "band_edges",
    "band_edges_f32",
    "band_filter",
    "band_filter_f32",
    "band_index",
    "band_index_f32",
    "c_weighting",
    "c_weighting_f32",
    "calibration_factor",
    "calibration_factor_f32",
    "calibration_level_u",
    "calibration_level_u_f32",
    "centre_time",
    "centre_time_f32",
    "channel_weights",
    "channel_weights_f32",
    "characteristic_impedance_air",
    "characteristic_impedance_air_f32",
    "clarity",
    "clarity_f32",
    "critical_distance",
    "critical_distance_f32",
    "critical_frequency",
    "critical_frequency_f32",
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
    "direct_reverberant_level",
    "direct_reverberant_level_f32",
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
    "eyring_mean_coefficient",
    "eyring_mean_coefficient_f32",
    "eyring_reverberation_time",
    "eyring_reverberation_time_f32",
    "fitzroy_reverberation_time",
    "fitzroy_reverberation_time_f32",
    "frequency_weighting",
    "frequency_weighting_f32",
    "heat_capacity_ratio_humid_air",
    "heat_capacity_ratio_humid_air_f32",
    "highest_band_index",
    "highest_band_index_f32",
    "humid_air_density",
    "humid_air_density_f32",
    "integrated_loudness",
    "integrated_loudness_f32",
    "k_weighting_design",
    "k_weighting_design_f32",
    "level_sum_and_distance",
    "level_sum_and_distance_f32",
    "loudness_from_power",
    "loudness_from_power_f32",
    "loudness_from_power_u",
    "loudness_from_power_u_f32",
    "mass_law_diffuse",
    "mass_law_diffuse_f32",
    "mass_law_normal",
    "mass_law_normal_f32",
    "max_time_weighted_level",
    "max_time_weighted_level_f32",
    "mean_absorption_coefficient",
    "mean_absorption_coefficient_f32",
    "mean_free_path",
    "mean_free_path_f32",
    "millington_reverberation_time",
    "millington_reverberation_time_f32",
    "modal_density",
    "modal_density_f32",
    "mode_count",
    "mode_count_f32",
    "molar_mass_humid_air",
    "molar_mass_humid_air_f32",
    "momentary_loudness_series",
    "momentary_loudness_series_f32",
    "noise_dose",
    "noise_dose_f32",
    "peak_level",
    "peak_level_f32",
    "power_ratio_from_db",
    "power_ratio_from_db_f32",
    "programme_loudness",
    "programme_loudness_f32",
    "recording_band_levels",
    "recording_band_levels_f32",
    "recording_level_series",
    "recording_level_series_f32",
    "recording_total_level",
    "recording_total_level_f32",
    "rectangular_mode_frequency",
    "rectangular_mode_frequency_f32",
    "room_constant",
    "room_constant_f32",
    "sabine_absorption_area",
    "sabine_absorption_area_f32",
    "sabine_reverberation_time",
    "sabine_reverberation_time_f32",
    "schroeder_decay",
    "schroeder_decay_f32",
    "schroeder_frequency",
    "schroeder_frequency_f32",
    "segment_length",
    "segment_length_f32",
    "segment_powers",
    "segment_powers_f32",
    "short_term_loudness_series",
    "short_term_loudness_series_f32",
    "sos_filter",
    "sos_filter_f32",
    "sos_response_db",
    "sos_response_db_f32",
    "speed_of_sound_air",
    "speed_of_sound_air_f32",
    "speed_of_sound_humid_air",
    "speed_of_sound_humid_air_f32",
    "wavelength",
    "wavelength_f32",
    "weighted_band_levels",
    "weighted_band_levels_f32",
    "weighted_energy_accumulate",
    "weighted_energy_accumulate_f32",
    "weighted_total_level",
    "weighted_total_level_f32",
    "weighting_filter",
    "weighting_filter_f32",
    "windowed_loudness",
    "windowed_loudness_f32",
]

# Generated registration keeps the existing names and backend signatures.
from ._number_forms import install as _install_number_forms

_install_number_forms(globals())
