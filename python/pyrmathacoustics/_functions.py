# Copyright (c) 2026 Kevin J. Rice
"""The public functions: one table of names and parameters, one factory."""

from __future__ import annotations

import ctypes as c
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from . import _uncertain
from ._errors import check
from ._native import LIB, PROTOTYPES, BandF32, ErrorDetail
from ._native import Band as NativeBand
from ._types import DecayRange

if TYPE_CHECKING:
    from collections.abc import Callable


@dataclass(frozen=True, slots=True)
class Band:
    """Lower edge, centre and upper edge of a band, in Hz."""

    lower: float
    centre: float
    upper: float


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
    "noise_dose": (
        "levels durations criterion_level criterion_duration exchange_rate threshold"
    ),
    "allowed_duration": "level criterion_level criterion_duration exchange_rate",
    "dose_to_twa": "dose criterion_level exchange_rate",
}


# Additional C layouts: U uint32 array, S input SOS rows, t mutable state pairs.
_PART2 = {
    "mass_law_normal": "r r r >r|surface_mass frequency impedance",
    "mass_law_diffuse": "r r r r >r|surface_mass frequency impedance limit_angle",
    "critical_frequency": "r r r r r >r|speed thickness young_modulus density poisson_ratio",
    "absorption_area": "a a >r|areas coefficients",
    "mean_absorption_coefficient": "a a >r|areas coefficients",
    "sabine_reverberation_time": "r r r r >r|volume absorption_area speed attenuation",
    "eyring_reverberation_time": (
        "r r r r r >r|volume surface_area mean_coefficient speed attenuation"
    ),
    "sabine_absorption_area": "r r r r >r|volume reverberation_time speed attenuation",
    "eyring_mean_coefficient": (
        "r r r r r >r|volume surface_area reverberation_time speed attenuation"
    ),
    "millington_reverberation_time": "r a a r r >r|volume areas coefficients speed attenuation",
    "room_constant": "r r >r|absorption_area mean_coefficient",
    "critical_distance": "r r >r|directivity room_constant",
    "direct_reverberant_level": "r r r r >r|power_level directivity distance room_constant",
    "schroeder_frequency": "r r r >r|reverberation_time volume speed",
    "rectangular_mode_frequency": "a U r >r|lengths orders speed",
    "mode_count": "r r r r r >r|volume area edge_length frequency speed",
    "modal_density": "r r r r r >r|volume area edge_length frequency speed",
    "mean_free_path": "r r >r|volume area",
    "fitzroy_reverberation_time": "r a a r >r|volume areas coefficients speed",
    "a_weighting": "r >r|frequency",
    "c_weighting": "r >r|frequency",
    "frequency_weighting": "i r >r|weighting frequency",
    "weighting_filter": "i r s >n|weighting sample_rate sos",
    "sos_response_db": "S r r >r|sos frequency sample_rate",
    "sos_filter": "S t a m|sos state input out",
    "weighted_band_levels": "i u i a m|weighting fraction first_index band_levels out",
    "weighted_total_level": "i u i a >r|weighting fraction first_index band_levels",
}
for _name, _layout in _PART2.items():
    PROTOTYPES[_name], PARAMETERS[_name] = _layout.split("|")


def _argtypes(kinds: list[str], real: type, *, single: bool) -> list[Any]:
    """Return the ctypes argument types of a prototype."""
    # Configure here as well: the extension table is registered after the loader runs.
    scalars = {"r": real, "i": c.c_int32, "u": c.c_uint32}
    outputs = scalars | {"n": c.c_size_t, "b": BandF32 if single else NativeBand}
    argtypes: list[Any] = []
    for kind in kinds:
        if kind.startswith(">"):
            argtypes.append(c.POINTER(outputs[kind[1:]]))
        elif kind in scalars:
            argtypes.append(scalars[kind])
        else:
            argtypes.extend(
                (c.POINTER(c.c_uint32 if kind == "U" else real), c.c_size_t)
            )
    return argtypes


def _fallback(
    name: str, single: bool, signature: inspect.Signature, args: tuple, kwargs: dict,
    error: BaseException,
) -> object:
    """Evaluate uncertain inputs after the plain path found a non-number."""
    bound = signature.bind(*args, **kwargs).arguments
    if not _uncertain.has_uncertain(bound.values()):
        raise error
    result = _uncertain.evaluate(name, single, bound)
    if result is NotImplemented:
        raise error
    return result


def _make(name: str, *, single: bool) -> Callable[..., object]:
    real = c.c_float if single else c.c_double
    suffix = "_f32" if single else ""
    kinds = PROTOTYPES[name].split()
    argtypes = _argtypes(kinds, real, single=single)
    symbol = f"rm_acoustics_{name}{suffix}"
    cfunc = c.CFUNCTYPE(c.c_int32, *argtypes, c.POINTER(ErrorDetail))((symbol, LIB))
    setattr(LIB, symbol, cfunc)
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
                try:
                    c_args += [
                        (element * len(value))(*value),
                        len(value) // (6 if kind == "S" else 1),
                    ]
                except TypeError:
                    _uncertain.reject_batch(name, "array", value)
                    raise
            else:
                buffer = value
                c_args += [
                    (real * len(value)).from_buffer(value),
                    len(value) // {"s": 6, "t": 2}.get(kind, 1),
                ]
        detail = ErrorDetail()
        try:
            status = cfunc(*c_args, c.byref(detail))
        except c.ArgumentError as error:
            return _fallback(name, single, signature, args, kwargs, error)
        check(status, detail)
        if kinds[-1] == ">b" and out is not None:
            return Band(out.lower, out.centre, out.upper)
        return buffer if out is None else getattr(out, "value", out)

    call.__name__ = name + suffix
    call.__doc__ = f"`rm_acoustics_{name}{suffix}`; arguments {PARAMETERS[name]}."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


PUBLIC: dict[str, Callable[..., object]] = {
    name + suffix: _make(name, single=bool(suffix))
    for name in PARAMETERS
    for suffix in ("", "_f32")
}
__all__ = ["PUBLIC", "Band", "DecayRange"]
