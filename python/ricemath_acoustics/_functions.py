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


def _make(name: str, *, single: bool) -> Callable[..., object]:
    real = c.c_float if single else c.c_double
    suffix = "_f32" if single else ""
    cfunc = getattr(LIB, f"rm_acoustics_{name}{suffix}")
    kinds = PROTOTYPES[name].split()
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
            elif kind in "ac":
                c_args += [(real * len(value))(*value), len(value)]
            else:
                buffer = value
                c_args += [
                    (real * len(value)).from_buffer(value),
                    len(value) // (6 if kind == "s" else 1),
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
