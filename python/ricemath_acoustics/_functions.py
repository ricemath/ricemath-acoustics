# Copyright (c) 2026 Kevin J. Rice
"""The public functions: one table of names and parameters, one factory."""

from __future__ import annotations

import ctypes as c
import enum
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ._errors import check
from ._native import LIB, PROTOTYPES, BandF32, ErrorDetail
from ._native import Band as NativeBand

if TYPE_CHECKING:
    from collections.abc import Callable


@dataclass(frozen=True, slots=True)
class Band:
    """Lower edge, centre and upper edge of a band, in Hz."""

    lower: float
    centre: float
    upper: float


class DecayRange(enum.IntEnum):
    """Range code of `decay_time`."""

    EARLY_DECAY = 0
    T20 = 1
    T30 = 2


# name -> parameter names in C order (arrays count once, outputs are not parameters).
PARAMETERS = {
    "db_from_power_ratio": "ratio",
    "db_from_amplitude_ratio": "ratio",
    "power_ratio_from_db": "level",
    "amplitude_ratio_from_db": "level",
    "db_sum": "levels",
    "db_mean": "levels",
    "db_difference": "total background",
    "speed_of_sound_air": "temperature",
    "air_density": "temperature pressure",
    "characteristic_impedance_air": "temperature pressure",
    "wavelength": "speed frequency",
    "exact_centre_frequency": "fraction index",
    "band_edges": "fraction index",
    "band_index": "fraction frequency",
    "equivalent_level": "pressures reference",
    "exposure_level": "pressures sample_rate reference",
    "exposure_level_from_leq": "leq duration",
    "exceedance_level": "levels percent",
    "schroeder_decay": "impulse out",
    "decay_time": "impulse sample_rate range scratch",
    "decay_time_between": "impulse sample_rate start_db end_db scratch",
    "clarity": "impulse sample_rate early_time",
    "definition": "impulse sample_rate early_time",
    "centre_time": "impulse sample_rate",
    "molar_mass_humid_air": "vapour_fraction",
    "heat_capacity_ratio_humid_air": "vapour_fraction",
    "speed_of_sound_humid_air": "temperature vapour_fraction",
    "humid_air_density": "temperature pressure vapour_fraction",
    "band_filter": "fraction index order sample_rate sos",
    "exponential_mean_squares": "pressures sample_rate time_constant out",
    "max_time_weighted_level": "pressures sample_rate time_constant reference",
    "peak_level": "pressures reference",
    "daily_exposure_level": "levels durations reference_duration",
    "noise_dose": ("levels durations criterion_level criterion_duration exchange_rate threshold"),
    "allowed_duration": "level criterion_level criterion_duration exchange_rate",
    "dose_to_twa": "dose criterion_level exchange_rate",
}


# Additional C layouts: U uint32 array, S input SOS rows, t mutable state pairs.
PROTOTYPES.update(
    {
        "mass_law_normal": "r r r >r",
        "mass_law_diffuse": "r r r r >r",
        "critical_frequency": "r r r r r >r",
        "absorption_area": "a a >r",
        "mean_absorption_coefficient": "a a >r",
        "sabine_reverberation_time": "r r r r >r",
        "eyring_reverberation_time": "r r r r r >r",
        "sabine_absorption_area": "r r r r >r",
        "eyring_mean_coefficient": "r r r r r >r",
        "millington_reverberation_time": "r a a r r >r",
        "room_constant": "r r >r",
        "critical_distance": "r r >r",
        "direct_reverberant_level": "r r r r >r",
        "schroeder_frequency": "r r r >r",
        "rectangular_mode_frequency": "a U r >r",
        "mode_count": "r r r r r >r",
        "modal_density": "r r r r r >r",
        "mean_free_path": "r r >r",
        "fitzroy_reverberation_time": "r a a r >r",
        "a_weighting": "r >r",
        "c_weighting": "r >r",
        "frequency_weighting": "i r >r",
        "weighting_filter": "i r s >n",
        "sos_response_db": "S r r >r",
        "sos_filter": "S t a m",
        "weighted_band_levels": "i u i a m",
        "weighted_total_level": "i u i a >r",
    },
)
PARAMETERS.update(
    {
        "mass_law_normal": "surface_mass frequency impedance",
        "mass_law_diffuse": "surface_mass frequency impedance limit_angle",
        "critical_frequency": "speed thickness young_modulus density poisson_ratio",
        "absorption_area": "areas coefficients",
        "mean_absorption_coefficient": "areas coefficients",
        "sabine_reverberation_time": "volume absorption_area speed attenuation",
        "eyring_reverberation_time": "volume surface_area mean_coefficient speed attenuation",
        "sabine_absorption_area": "volume reverberation_time speed attenuation",
        "eyring_mean_coefficient": "volume surface_area reverberation_time speed attenuation",
        "millington_reverberation_time": "volume areas coefficients speed attenuation",
        "room_constant": "absorption_area mean_coefficient",
        "critical_distance": "directivity room_constant",
        "direct_reverberant_level": "power_level directivity distance room_constant",
        "schroeder_frequency": "reverberation_time volume speed",
        "rectangular_mode_frequency": "lengths orders speed",
        "mode_count": "volume area edge_length frequency speed",
        "modal_density": "volume area edge_length frequency speed",
        "mean_free_path": "volume area",
        "fitzroy_reverberation_time": "volume areas coefficients speed",
        "a_weighting": "frequency",
        "c_weighting": "frequency",
        "frequency_weighting": "weighting frequency",
        "weighting_filter": "weighting sample_rate sos",
        "sos_response_db": "sos frequency sample_rate",
        "sos_filter": "sos state input out",
        "weighted_band_levels": "weighting fraction first_index band_levels out",
        "weighted_total_level": "weighting fraction first_index band_levels",
    },
)


def _make(name: str, *, single: bool) -> Callable[..., object]:
    real = c.c_float if single else c.c_double
    suffix = "_f32" if single else ""
    cfunc = getattr(LIB, f"rm_acoustics_{name}{suffix}")
    kinds = PROTOTYPES[name].split()
    # Configure here as well: the extension table is registered after the loader runs.
    scalars = {"r": real, "i": c.c_int32, "u": c.c_uint32}
    outputs = {**scalars, "n": c.c_size_t, "b": BandF32 if single else NativeBand}
    argtypes = []
    for kind in kinds:
        if kind.startswith(">"):
            argtypes.append(c.POINTER(outputs[kind[1:]]))
        elif kind in scalars:
            argtypes.append(scalars[kind])
        else:
            argtypes.extend((c.POINTER(c.c_uint32 if kind == "U" else real), c.c_size_t))
    cfunc.argtypes = [*argtypes, c.POINTER(ErrorDetail)]
    cfunc.restype = c.c_int32
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for p in PARAMETERS[name].split()
        ],
    )

    def call(*args: object, **kwargs: object) -> object:
        values = iter(signature.bind(*args, **kwargs).arguments.values())
        c_args: list[object] = []
        out = buffer = None
        for kind in kinds:
            if kind[0] == ">":
                out = {
                    "r": real,
                    "i": c.c_int32,
                    "n": c.c_size_t,
                    "b": BandF32 if single else NativeBand,
                }[kind[1]]()
                c_args.append(c.byref(out))
                continue
            value = next(values)
            if kind in "riu":
                c_args.append(value if kind == "r" else int(value))
            elif kind in {"a", "c", "U", "S"}:
                element = c.c_uint32 if kind == "U" else real
                c_args += [(element * len(value))(*value), len(value) // (6 if kind == "S" else 1)]
            else:
                buffer = value
                c_args += [
                    (real * len(value)).from_buffer(value),
                    len(value) // {"s": 6, "t": 2}.get(kind, 1),
                ]
        detail = ErrorDetail()
        check(cfunc(*c_args, c.byref(detail)), detail)
        if kinds[-1] == ">b":
            return Band(out.lower, out.centre, out.upper)
        return buffer if out is None else getattr(out, "value", out)

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"`rm_acoustics_{name}{suffix}`; arguments {PARAMETERS[name]}."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


PUBLIC: dict[str, Callable[..., object]] = {
    name + suffix: _make(name, single=bool(suffix))
    for name in PARAMETERS
    for suffix in ("", "_f32")
}
__all__ = ["PUBLIC", "Band", "DecayRange"]
