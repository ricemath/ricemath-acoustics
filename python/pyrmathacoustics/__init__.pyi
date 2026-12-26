# Copyright (c) 2026 Kevin J. Rice
import enum
from array import array
from collections.abc import Sequence
from dataclasses import dataclass
from typing import Any, Protocol, TypeAlias, overload

UncertainResult: TypeAlias = Any

class UncertainLike(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

__version__: str
__all__ = [
    "AcousticsError",
    "Band",
    "DecayRange",
    "InvalidInputError",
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
    "LevelAtDistance",
    "integrated_loudness",
    "integrated_loudness_f32",
    "level_sum_and_distance",
    "level_sum_and_distance_f32",
    "k_weighting_design",
    "k_weighting_design_f32",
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

class LibraryNotFoundError(OSError): ...

class AcousticsError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None
    def __init__(self, status: int, detail: object) -> None: ...

class InvalidInputError(AcousticsError, ValueError): ...
class UncertainBindingError(AcousticsError, ValueError): ...
class NearLimitWarning(UserWarning): ...
class NoValueError(AcousticsError, ArithmeticError): ...
class NullPointerError(AcousticsError, ValueError): ...
class PanicError(AcousticsError, RuntimeError): ...
class UnknownError(AcousticsError): ...

@dataclass(frozen=True, slots=True)
class Band:
    lower: float
    centre: float
    upper: float

@dataclass(frozen=True, slots=True)
class LevelAtDistance:
    """Level of several sources together at a distance, as one record.

    level_sum, attenuation, level and above_loudest are in dB; loudest is the index from 0.
    Example: level_sum_and_distance([85, 88, 80], 1, 10).level is 70.2002345853.
    """

    level_sum: float
    attenuation: float
    level: float
    loudest: int
    above_loudest: float

class DecayRange(enum.IntEnum):
    EARLY_DECAY = 0
    T20 = 1
    T30 = 2

@overload
def db_from_power_ratio(ratio: float) -> float: ...
@overload
def db_from_power_ratio(ratio: float | UncertainLike) -> UncertainResult: ...
@overload
def db_from_power_ratio_f32(ratio: float) -> float: ...
@overload
def db_from_power_ratio_f32(ratio: float | UncertainLike) -> UncertainResult: ...
@overload
def db_from_amplitude_ratio(ratio: float) -> float: ...
@overload
def db_from_amplitude_ratio(ratio: float | UncertainLike) -> UncertainResult: ...
@overload
def db_from_amplitude_ratio_f32(ratio: float) -> float: ...
@overload
def db_from_amplitude_ratio_f32(ratio: float | UncertainLike) -> UncertainResult: ...
@overload
def power_ratio_from_db(level: float) -> float: ...
@overload
def power_ratio_from_db(level: float | UncertainLike) -> UncertainResult: ...
@overload
def power_ratio_from_db_f32(level: float) -> float: ...
@overload
def power_ratio_from_db_f32(level: float | UncertainLike) -> UncertainResult: ...
@overload
def amplitude_ratio_from_db(level: float) -> float: ...
@overload
def amplitude_ratio_from_db(level: float | UncertainLike) -> UncertainResult: ...
@overload
def amplitude_ratio_from_db_f32(level: float) -> float: ...
@overload
def amplitude_ratio_from_db_f32(level: float | UncertainLike) -> UncertainResult: ...
def db_sum(levels: Sequence[float]) -> float: ...
def db_sum_f32(levels: Sequence[float]) -> float: ...
def db_mean(levels: Sequence[float]) -> float: ...
def db_mean_f32(levels: Sequence[float]) -> float: ...
@overload
def db_difference(total: float, background: float) -> float: ...
@overload
def db_difference(
    total: float | UncertainLike,
    background: float | UncertainLike,
) -> UncertainResult: ...
@overload
def db_difference_f32(total: float, background: float) -> float: ...
@overload
def db_difference_f32(
    total: float | UncertainLike,
    background: float | UncertainLike,
) -> UncertainResult: ...
@overload
def speed_of_sound_air(temperature: float) -> float: ...
@overload
def speed_of_sound_air(temperature: float | UncertainLike) -> UncertainResult: ...
@overload
def speed_of_sound_air_f32(temperature: float) -> float: ...
@overload
def speed_of_sound_air_f32(temperature: float | UncertainLike) -> UncertainResult: ...
@overload
def air_density(temperature: float, pressure: float) -> float: ...
@overload
def air_density(
    temperature: float | UncertainLike,
    pressure: float | UncertainLike,
) -> UncertainResult: ...
@overload
def air_density_f32(temperature: float, pressure: float) -> float: ...
@overload
def air_density_f32(
    temperature: float | UncertainLike,
    pressure: float | UncertainLike,
) -> UncertainResult: ...
@overload
def characteristic_impedance_air(temperature: float, pressure: float) -> float: ...
@overload
def characteristic_impedance_air(
    temperature: float | UncertainLike,
    pressure: float | UncertainLike,
) -> UncertainResult: ...
@overload
def characteristic_impedance_air_f32(temperature: float, pressure: float) -> float: ...
@overload
def characteristic_impedance_air_f32(
    temperature: float | UncertainLike,
    pressure: float | UncertainLike,
) -> UncertainResult: ...
@overload
def wavelength(speed: float, frequency: float) -> float: ...
@overload
def wavelength(
    speed: float | UncertainLike,
    frequency: float | UncertainLike,
) -> UncertainResult: ...
@overload
def wavelength_f32(speed: float, frequency: float) -> float: ...
@overload
def wavelength_f32(
    speed: float | UncertainLike,
    frequency: float | UncertainLike,
) -> UncertainResult: ...
def exact_centre_frequency(fraction: int, index: int) -> float: ...
def exact_centre_frequency_f32(fraction: int, index: int) -> float: ...
def band_edges(fraction: int, index: int) -> Band: ...
def band_edges_f32(fraction: int, index: int) -> Band: ...
def band_index(fraction: int, frequency: float) -> int: ...
def band_index_f32(fraction: int, frequency: float) -> int: ...
def equivalent_level(pressures: Sequence[float], reference: float) -> float: ...
def equivalent_level_f32(pressures: Sequence[float], reference: float) -> float: ...
def exposure_level(
    pressures: Sequence[float],
    sample_rate: float,
    reference: float,
) -> float: ...
def exposure_level_f32(
    pressures: Sequence[float],
    sample_rate: float,
    reference: float,
) -> float: ...
@overload
def exposure_level_from_leq(leq: float, duration: float) -> float: ...
@overload
def exposure_level_from_leq(
    leq: float | UncertainLike,
    duration: float | UncertainLike,
) -> UncertainResult: ...
@overload
def exposure_level_from_leq_f32(leq: float, duration: float) -> float: ...
@overload
def exposure_level_from_leq_f32(
    leq: float | UncertainLike,
    duration: float | UncertainLike,
) -> UncertainResult: ...
def exceedance_level(levels: Sequence[float], percent: float) -> float: ...
def exceedance_level_f32(levels: Sequence[float], percent: float) -> float: ...
def schroeder_decay(impulse: Sequence[float], out: array[float]) -> array[float]: ...
def schroeder_decay_f32(
    impulse: Sequence[float],
    out: array[float],
) -> array[float]: ...
def decay_time(
    impulse: Sequence[float],
    sample_rate: float,
    range: int,
    scratch: array[float],
) -> float: ...
def decay_time_f32(
    impulse: Sequence[float],
    sample_rate: float,
    range: int,
    scratch: array[float],
) -> float: ...
def decay_time_between(
    impulse: Sequence[float],
    sample_rate: float,
    start_db: float,
    end_db: float,
    scratch: array[float],
) -> float: ...
def decay_time_between_f32(
    impulse: Sequence[float],
    sample_rate: float,
    start_db: float,
    end_db: float,
    scratch: array[float],
) -> float: ...
def clarity(
    impulse: Sequence[float],
    sample_rate: float,
    early_time: float,
) -> float: ...
def clarity_f32(
    impulse: Sequence[float],
    sample_rate: float,
    early_time: float,
) -> float: ...
def definition(
    impulse: Sequence[float],
    sample_rate: float,
    early_time: float,
) -> float: ...
def definition_f32(
    impulse: Sequence[float],
    sample_rate: float,
    early_time: float,
) -> float: ...
def centre_time(impulse: Sequence[float], sample_rate: float) -> float: ...
def centre_time_f32(impulse: Sequence[float], sample_rate: float) -> float: ...
@overload
def molar_mass_humid_air(vapour_fraction: float) -> float: ...
@overload
def molar_mass_humid_air(vapour_fraction: float | UncertainLike) -> UncertainResult: ...
@overload
def molar_mass_humid_air_f32(vapour_fraction: float) -> float: ...
@overload
def molar_mass_humid_air_f32(
    vapour_fraction: float | UncertainLike,
) -> UncertainResult: ...
@overload
def heat_capacity_ratio_humid_air(vapour_fraction: float) -> float: ...
@overload
def heat_capacity_ratio_humid_air(
    vapour_fraction: float | UncertainLike,
) -> UncertainResult: ...
@overload
def heat_capacity_ratio_humid_air_f32(vapour_fraction: float) -> float: ...
@overload
def heat_capacity_ratio_humid_air_f32(
    vapour_fraction: float | UncertainLike,
) -> UncertainResult: ...
@overload
def speed_of_sound_humid_air(temperature: float, vapour_fraction: float) -> float: ...
@overload
def speed_of_sound_humid_air(
    temperature: float | UncertainLike,
    vapour_fraction: float | UncertainLike,
) -> UncertainResult: ...
@overload
def speed_of_sound_humid_air_f32(
    temperature: float,
    vapour_fraction: float,
) -> float: ...
@overload
def speed_of_sound_humid_air_f32(
    temperature: float | UncertainLike,
    vapour_fraction: float | UncertainLike,
) -> UncertainResult: ...
@overload
def humid_air_density(
    temperature: float,
    pressure: float,
    vapour_fraction: float,
) -> float: ...
@overload
def humid_air_density(
    temperature: float | UncertainLike,
    pressure: float | UncertainLike,
    vapour_fraction: float | UncertainLike,
) -> UncertainResult: ...
@overload
def humid_air_density_f32(
    temperature: float,
    pressure: float,
    vapour_fraction: float,
) -> float: ...
@overload
def humid_air_density_f32(
    temperature: float | UncertainLike,
    pressure: float | UncertainLike,
    vapour_fraction: float | UncertainLike,
) -> UncertainResult: ...
def band_filter(
    fraction: int,
    index: int,
    order: int,
    sample_rate: float,
    sos: array[float],
) -> int: ...
def band_filter_f32(
    fraction: int,
    index: int,
    order: int,
    sample_rate: float,
    sos: array[float],
) -> int: ...
def exponential_mean_squares(
    pressures: Sequence[float],
    sample_rate: float,
    time_constant: float,
    out: array[float],
) -> array[float]: ...
def exponential_mean_squares_f32(
    pressures: Sequence[float],
    sample_rate: float,
    time_constant: float,
    out: array[float],
) -> array[float]: ...
def max_time_weighted_level(
    pressures: Sequence[float],
    sample_rate: float,
    time_constant: float,
    reference: float,
) -> float: ...
def max_time_weighted_level_f32(
    pressures: Sequence[float],
    sample_rate: float,
    time_constant: float,
    reference: float,
) -> float: ...
def peak_level(pressures: Sequence[float], reference: float) -> float: ...
def peak_level_f32(pressures: Sequence[float], reference: float) -> float: ...
def daily_exposure_level(
    levels: Sequence[float],
    durations: Sequence[float],
    reference_duration: float,
) -> float: ...
def daily_exposure_level_f32(
    levels: Sequence[float],
    durations: Sequence[float],
    reference_duration: float,
) -> float: ...
def noise_dose(
    levels: Sequence[float],
    durations: Sequence[float],
    criterion_level: float,
    criterion_duration: float,
    exchange_rate: float,
    threshold: float,
) -> float: ...
def noise_dose_f32(
    levels: Sequence[float],
    durations: Sequence[float],
    criterion_level: float,
    criterion_duration: float,
    exchange_rate: float,
    threshold: float,
) -> float: ...
def allowed_duration(
    level: float,
    criterion_level: float,
    criterion_duration: float,
    exchange_rate: float,
) -> float: ...
def allowed_duration_f32(
    level: float,
    criterion_level: float,
    criterion_duration: float,
    exchange_rate: float,
) -> float: ...
@overload
def dose_to_twa(dose: float, criterion_level: float, exchange_rate: float) -> float: ...
@overload
def dose_to_twa(
    dose: float | UncertainLike,
    criterion_level: float | UncertainLike,
    exchange_rate: float | UncertainLike,
) -> UncertainResult: ...
@overload
def dose_to_twa_f32(
    dose: float,
    criterion_level: float,
    exchange_rate: float,
) -> float: ...
@overload
def dose_to_twa_f32(
    dose: float | UncertainLike,
    criterion_level: float | UncertainLike,
    exchange_rate: float | UncertainLike,
) -> UncertainResult: ...

F: TypeAlias = float
V: TypeAlias = Sequence[F]
B: TypeAlias = array[F]

@overload
def mass_law_normal(surface_mass: F, frequency: F, impedance: F) -> F: ...
@overload
def mass_law_normal(
    surface_mass: float | UncertainLike,
    frequency: float | UncertainLike,
    impedance: float | UncertainLike,
) -> UncertainResult: ...
@overload
def mass_law_normal_f32(surface_mass: F, frequency: F, impedance: F) -> F: ...
@overload
def mass_law_normal_f32(
    surface_mass: float | UncertainLike,
    frequency: float | UncertainLike,
    impedance: float | UncertainLike,
) -> UncertainResult: ...
@overload
def mass_law_diffuse(
    surface_mass: F,
    frequency: F,
    impedance: F,
    limit_angle: F,
) -> F: ...
@overload
def mass_law_diffuse(
    surface_mass: float | UncertainLike,
    frequency: float | UncertainLike,
    impedance: float | UncertainLike,
    limit_angle: float | UncertainLike,
) -> UncertainResult: ...
@overload
def mass_law_diffuse_f32(
    surface_mass: F,
    frequency: F,
    impedance: F,
    limit_angle: F,
) -> F: ...
@overload
def mass_law_diffuse_f32(
    surface_mass: float | UncertainLike,
    frequency: float | UncertainLike,
    impedance: float | UncertainLike,
    limit_angle: float | UncertainLike,
) -> UncertainResult: ...
def critical_frequency(
    speed: F,
    thickness: F,
    young_modulus: F,
    density: F,
    poisson_ratio: F,
) -> F: ...
def critical_frequency_f32(
    speed: F,
    thickness: F,
    young_modulus: F,
    density: F,
    poisson_ratio: F,
) -> F: ...
def absorption_area(areas: V, coefficients: V) -> F: ...
def absorption_area_f32(areas: V, coefficients: V) -> F: ...
def mean_absorption_coefficient(areas: V, coefficients: V) -> F: ...
def mean_absorption_coefficient_f32(areas: V, coefficients: V) -> F: ...
@overload
def sabine_reverberation_time(
    volume: F,
    absorption_area: F,
    speed: F,
    attenuation: F,
) -> F: ...
@overload
def sabine_reverberation_time(
    volume: float | UncertainLike,
    absorption_area: float | UncertainLike,
    speed: float | UncertainLike,
    attenuation: float | UncertainLike,
) -> UncertainResult: ...
@overload
def sabine_reverberation_time_f32(
    volume: F,
    absorption_area: F,
    speed: F,
    attenuation: F,
) -> F: ...
@overload
def sabine_reverberation_time_f32(
    volume: float | UncertainLike,
    absorption_area: float | UncertainLike,
    speed: float | UncertainLike,
    attenuation: float | UncertainLike,
) -> UncertainResult: ...
def eyring_reverberation_time(
    volume: F,
    surface_area: F,
    mean_coefficient: F,
    speed: F,
    attenuation: F,
) -> F: ...
def eyring_reverberation_time_f32(
    volume: F,
    surface_area: F,
    mean_coefficient: F,
    speed: F,
    attenuation: F,
) -> F: ...
@overload
def sabine_absorption_area(
    volume: F,
    reverberation_time: F,
    speed: F,
    attenuation: F,
) -> F: ...
@overload
def sabine_absorption_area(
    volume: float | UncertainLike,
    reverberation_time: float | UncertainLike,
    speed: float | UncertainLike,
    attenuation: float | UncertainLike,
) -> UncertainResult: ...
@overload
def sabine_absorption_area_f32(
    volume: F,
    reverberation_time: F,
    speed: F,
    attenuation: F,
) -> F: ...
@overload
def sabine_absorption_area_f32(
    volume: float | UncertainLike,
    reverberation_time: float | UncertainLike,
    speed: float | UncertainLike,
    attenuation: float | UncertainLike,
) -> UncertainResult: ...
def eyring_mean_coefficient(
    volume: F,
    surface_area: F,
    reverberation_time: F,
    speed: F,
    attenuation: F,
) -> F: ...
def eyring_mean_coefficient_f32(
    volume: F,
    surface_area: F,
    reverberation_time: F,
    speed: F,
    attenuation: F,
) -> F: ...
def millington_reverberation_time(
    volume: F,
    areas: V,
    coefficients: V,
    speed: F,
    attenuation: F,
) -> F: ...
def millington_reverberation_time_f32(
    volume: F,
    areas: V,
    coefficients: V,
    speed: F,
    attenuation: F,
) -> F: ...
@overload
def room_constant(absorption_area: F, mean_coefficient: F) -> F: ...
@overload
def room_constant(
    absorption_area: float | UncertainLike,
    mean_coefficient: float | UncertainLike,
) -> UncertainResult: ...
@overload
def room_constant_f32(absorption_area: F, mean_coefficient: F) -> F: ...
@overload
def room_constant_f32(
    absorption_area: float | UncertainLike,
    mean_coefficient: float | UncertainLike,
) -> UncertainResult: ...
@overload
def critical_distance(directivity: F, room_constant: F) -> F: ...
@overload
def critical_distance(
    directivity: float | UncertainLike,
    room_constant: float | UncertainLike,
) -> UncertainResult: ...
@overload
def critical_distance_f32(directivity: F, room_constant: F) -> F: ...
@overload
def critical_distance_f32(
    directivity: float | UncertainLike,
    room_constant: float | UncertainLike,
) -> UncertainResult: ...
def direct_reverberant_level(
    power_level: F,
    directivity: F,
    distance: F,
    room_constant: F,
) -> F: ...
def direct_reverberant_level_f32(
    power_level: F,
    directivity: F,
    distance: F,
    room_constant: F,
) -> F: ...
@overload
def schroeder_frequency(reverberation_time: F, volume: F, speed: F) -> F: ...
@overload
def schroeder_frequency(
    reverberation_time: float | UncertainLike,
    volume: float | UncertainLike,
    speed: float | UncertainLike,
) -> UncertainResult: ...
@overload
def schroeder_frequency_f32(reverberation_time: F, volume: F, speed: F) -> F: ...
@overload
def schroeder_frequency_f32(
    reverberation_time: float | UncertainLike,
    volume: float | UncertainLike,
    speed: float | UncertainLike,
) -> UncertainResult: ...
def rectangular_mode_frequency(lengths: V, orders: Sequence[int], speed: F) -> F: ...
def rectangular_mode_frequency_f32(
    lengths: V,
    orders: Sequence[int],
    speed: F,
) -> F: ...
@overload
def mode_count(volume: F, area: F, edge_length: F, frequency: F, speed: F) -> F: ...
@overload
def mode_count(
    volume: float | UncertainLike,
    area: float | UncertainLike,
    edge_length: float | UncertainLike,
    frequency: float | UncertainLike,
    speed: float | UncertainLike,
) -> UncertainResult: ...
@overload
def mode_count_f32(volume: F, area: F, edge_length: F, frequency: F, speed: F) -> F: ...
@overload
def mode_count_f32(
    volume: float | UncertainLike,
    area: float | UncertainLike,
    edge_length: float | UncertainLike,
    frequency: float | UncertainLike,
    speed: float | UncertainLike,
) -> UncertainResult: ...
@overload
def modal_density(volume: F, area: F, edge_length: F, frequency: F, speed: F) -> F: ...
@overload
def modal_density(
    volume: float | UncertainLike,
    area: float | UncertainLike,
    edge_length: float | UncertainLike,
    frequency: float | UncertainLike,
    speed: float | UncertainLike,
) -> UncertainResult: ...
@overload
def modal_density_f32(
    volume: F,
    area: F,
    edge_length: F,
    frequency: F,
    speed: F,
) -> F: ...
@overload
def modal_density_f32(
    volume: float | UncertainLike,
    area: float | UncertainLike,
    edge_length: float | UncertainLike,
    frequency: float | UncertainLike,
    speed: float | UncertainLike,
) -> UncertainResult: ...
@overload
def mean_free_path(volume: F, area: F) -> F: ...
@overload
def mean_free_path(
    volume: float | UncertainLike,
    area: float | UncertainLike,
) -> UncertainResult: ...
@overload
def mean_free_path_f32(volume: F, area: F) -> F: ...
@overload
def mean_free_path_f32(
    volume: float | UncertainLike,
    area: float | UncertainLike,
) -> UncertainResult: ...
def fitzroy_reverberation_time(volume: F, areas: V, coefficients: V, speed: F) -> F: ...
def fitzroy_reverberation_time_f32(
    volume: F,
    areas: V,
    coefficients: V,
    speed: F,
) -> F: ...
@overload
def a_weighting(frequency: F) -> F: ...
@overload
def a_weighting(frequency: float | UncertainLike) -> UncertainResult: ...
@overload
def a_weighting_f32(frequency: F) -> F: ...
@overload
def a_weighting_f32(frequency: float | UncertainLike) -> UncertainResult: ...
@overload
def c_weighting(frequency: F) -> F: ...
@overload
def c_weighting(frequency: float | UncertainLike) -> UncertainResult: ...
@overload
def c_weighting_f32(frequency: F) -> F: ...
@overload
def c_weighting_f32(frequency: float | UncertainLike) -> UncertainResult: ...
@overload
def frequency_weighting(weighting: int, frequency: F) -> F: ...
@overload
def frequency_weighting(
    weighting: int,
    frequency: float | UncertainLike,
) -> UncertainResult: ...
@overload
def frequency_weighting_f32(weighting: int, frequency: F) -> F: ...
@overload
def frequency_weighting_f32(
    weighting: int,
    frequency: float | UncertainLike,
) -> UncertainResult: ...
def weighting_filter(weighting: int, sample_rate: F, sos: B) -> int: ...
def weighting_filter_f32(weighting: int, sample_rate: F, sos: B) -> int: ...
def sos_response_db(sos: V, frequency: F, sample_rate: F) -> F: ...
def sos_response_db_f32(sos: V, frequency: F, sample_rate: F) -> F: ...
def sos_filter(sos: V, state: B, input: V, out: B) -> B: ...
def sos_filter_f32(sos: V, state: B, input: V, out: B) -> B: ...
def weighted_band_levels(
    weighting: int,
    fraction: int,
    first_index: int,
    band_levels: V,
    out: B,
) -> B: ...
def weighted_band_levels_f32(
    weighting: int,
    fraction: int,
    first_index: int,
    band_levels: V,
    out: B,
) -> B: ...
def weighted_total_level(
    weighting: int,
    fraction: int,
    first_index: int,
    band_levels: V,
) -> F: ...
def weighted_total_level_f32(
    weighting: int,
    fraction: int,
    first_index: int,
    band_levels: V,
) -> F: ...
def highest_band_index(fraction: int, sample_rate: float) -> int: ...
def highest_band_index_f32(fraction: int, sample_rate: float) -> int: ...
def calibration_factor(samples: V, known_rms: float) -> F: ...
def calibration_factor_f32(samples: V, known_rms: float) -> F: ...
def calibration_level_u(calibration: float, calibration_u: float) -> F: ...
def calibration_level_u_f32(calibration: float, calibration_u: float) -> F: ...
def band_bank_design(
    fraction: int,
    first_index: int,
    order: int,
    sample_rate: float,
    sos: B,
) -> int: ...
def band_bank_design_f32(
    fraction: int,
    first_index: int,
    order: int,
    sample_rate: float,
    sos: B,
) -> int: ...
def band_bank_accumulate(
    order: int,
    sos: V,
    state: B,
    samples: V,
    calibration: float,
    energy: B,
) -> B: ...
def band_bank_accumulate_f32(
    order: int,
    sos: V,
    state: B,
    samples: V,
    calibration: float,
    energy: B,
) -> B: ...
def band_bank_levels(energy: V, count: int, reference: float, out: B) -> B: ...
def band_bank_levels_f32(energy: V, count: int, reference: float, out: B) -> B: ...
def recording_band_levels(
    fraction: int,
    first_index: int,
    order: int,
    samples: V,
    sample_rate: float,
    calibration: float,
    reference: float,
    sos: B,
    state: B,
    out: B,
) -> B: ...
def recording_band_levels_f32(
    fraction: int,
    first_index: int,
    order: int,
    samples: V,
    sample_rate: float,
    calibration: float,
    reference: float,
    sos: B,
    state: B,
    out: B,
) -> B: ...
def weighted_energy_accumulate(
    sos: V,
    state: B,
    samples: V,
    calibration: float,
    energy: B,
) -> B: ...
def weighted_energy_accumulate_f32(
    sos: V,
    state: B,
    samples: V,
    calibration: float,
    energy: B,
) -> B: ...
def recording_total_level(
    weighting: int,
    samples: V,
    sample_rate: float,
    calibration: float,
    reference: float,
    sos: B,
    state: B,
) -> F: ...
def recording_total_level_f32(
    weighting: int,
    samples: V,
    sample_rate: float,
    calibration: float,
    reference: float,
    sos: B,
    state: B,
) -> F: ...
def recording_level_series(
    weighting: int,
    samples: V,
    sample_rate: float,
    calibration: float,
    reference: float,
    time_constant: float,
    sos: B,
    state: B,
    out: B,
) -> B: ...
def recording_level_series_f32(
    weighting: int,
    samples: V,
    sample_rate: float,
    calibration: float,
    reference: float,
    time_constant: float,
    sos: B,
    state: B,
    out: B,
) -> B: ...
def channel_weights(layout: int, weights: B) -> int: ...
def channel_weights_f32(layout: int, weights: B) -> int: ...
def k_weighting_design(sample_rate: float, out: B) -> B: ...
def k_weighting_design_f32(sample_rate: float, out: B) -> B: ...
def segment_length(sample_rate: float) -> int: ...
def segment_length_f32(sample_rate: float) -> int: ...
def segment_powers(
    samples: V,
    frames: int,
    channel_count: int,
    weights: V,
    sample_rate: float,
    state: B,
    out: B,
) -> int: ...
def segment_powers_f32(
    samples: V,
    frames: int,
    channel_count: int,
    weights: V,
    sample_rate: float,
    state: B,
    out: B,
) -> int: ...
def loudness_from_power(power: float) -> F: ...
def loudness_from_power_f32(power: float) -> F: ...
def loudness_from_power_u(power: float, power_u: float) -> F: ...
def loudness_from_power_u_f32(power: float, power_u: float) -> F: ...
def windowed_loudness(segments: V, window: int, out: B) -> int: ...
def windowed_loudness_f32(segments: V, window: int, out: B) -> int: ...
def momentary_loudness_series(segments: V, out: B) -> int: ...
def momentary_loudness_series_f32(segments: V, out: B) -> int: ...
def short_term_loudness_series(segments: V, out: B) -> int: ...
def short_term_loudness_series_f32(segments: V, out: B) -> int: ...
def integrated_loudness(segments: V) -> F: ...
def integrated_loudness_f32(segments: V) -> F: ...
def level_sum_and_distance(
    levels: V, reference_distance: float, distance: float
) -> LevelAtDistance: ...
def level_sum_and_distance_f32(
    levels: V, reference_distance: float, distance: float
) -> LevelAtDistance: ...
def programme_loudness(
    layout: int,
    samples: V,
    frames: int,
    sample_rate: float,
    segments: B,
) -> F: ...
def programme_loudness_f32(
    layout: int,
    samples: V,
    frames: int,
    sample_rate: float,
    segments: B,
) -> F: ...
