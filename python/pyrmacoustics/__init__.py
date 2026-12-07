# Copyright (c) 2026 Kevin J. Rice
"""Acoustics functions of the ricemath acoustics crate.

The package uses the compiled pyo3 module `pyrmacoustics._native_pyo3` when it can be imported
(an installed wheel), else the ctypes layer over the C library. The public names are the same.
"""

from __future__ import annotations

import importlib
from types import ModuleType

from ._types import DecayRange, LibraryNotFoundError


def _backend() -> tuple[str, ModuleType]:
    """Return the name and the module that give the functions, error classes and `Band`."""
    try:
        native = importlib.import_module(f"{__name__}._native_pyo3")
    except ImportError:
        # The ctypes layer loads the C library, so it is imported only when the pyo3 module is absent.
        _errors = importlib.import_module(f"{__name__}._errors")
        _functions = importlib.import_module(f"{__name__}._functions")

        layer = ModuleType("pyrmacoustics._ctypes_layer")
        layer.__dict__.update(vars(_errors))
        layer.__dict__.update(_functions.PUBLIC)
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
globals().update({name: getattr(_MODULE, name) for name in __all__ if name[0].islower()})
