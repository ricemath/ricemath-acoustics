# Copyright (c) 2026 Kevin J. Rice
"""The public functions: one table of names and parameters, one factory."""

from __future__ import annotations

import ctypes as c
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, cast

from . import _uncertain
from ._errors import check
from ._native import LIB, PROTOTYPES, BandF32, ErrorDetail, LevelAtDistanceF32
from ._native import Band as NativeBand
from ._native import LevelAtDistance as NativeLevelAtDistance
from ._types import DecayRange

if TYPE_CHECKING:
    from collections.abc import Callable


@dataclass(frozen=True, slots=True)
class Band:
    """Lower edge, centre and upper edge of a band, in Hz."""

    lower: float
    centre: float
    upper: float


@dataclass(frozen=True, slots=True)
class LevelAtDistance:
    """The answer of `level_sum_and_distance`.

    `level_sum` is the level of all sources together at the reference distance, in dB.
    `attenuation` is the fall of the level to the distance, in dB (below 0 for a shorter
    distance). `level` is the level at the distance, in dB. `loudest` is the index, from 0, of
    the largest level (the first one when several are equal). `above_loudest` is how much
    `level_sum` is above the largest single level, in dB.

    Example: `level_sum_and_distance([85, 88, 80], 1, 10)` gives `level` 70.2002345853 and
    `loudest` 1.
    """

    level_sum: float
    attenuation: float
    level: float
    loudest: int
    above_loudest: float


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
# Recording and loudness layouts: z size_t scalar, x pointer to one mutable real (no length),
# q mutable state quadruples (four scalars per channel).
_PART3 = {
    "highest_band_index": "u r >i|fraction sample_rate",
    "calibration_factor": "a r >r|samples known_rms",
    "calibration_level_u": "r r >r|calibration calibration_u",
    "band_bank_design": "u i u r s >n|fraction first_index order sample_rate sos",
    "band_bank_accumulate": "u S t a r m|order sos state samples calibration energy",
    "band_bank_levels": "a z r m|energy count reference out",
    "recording_band_levels": (
        "u i u a r r r s t m|fraction first_index order samples sample_rate calibration "
        "reference sos state out"
    ),
    "weighted_energy_accumulate": "S t a r x|sos state samples calibration energy",
    "recording_total_level": (
        "i a r r r s t >r|weighting samples sample_rate calibration reference sos state"
    ),
    "recording_level_series": (
        "i a r r r r s t m|weighting samples sample_rate calibration reference "
        "time_constant sos state out"
    ),
    "channel_weights": "i m >n|layout weights",
    "k_weighting_design": "r m|sample_rate out",
    "segment_length": "r >n|sample_rate",
    "segment_powers": (
        "a z z a r q m >n|samples frames channel_count weights sample_rate state out"
    ),
    "loudness_from_power": "r >r|power",
    "loudness_from_power_u": "r r >r|power power_u",
    "windowed_loudness": "a z m >n|segments window out",
    "momentary_loudness_series": "a m >n|segments out",
    "short_term_loudness_series": "a m >n|segments out",
    "integrated_loudness": "a >r|segments",
    "level_sum_and_distance": "a r r >l|levels reference_distance distance",
    "programme_loudness": "i a z r m >r|layout samples frames sample_rate segments",
}
_DIVISOR = {"s": 6, "S": 6, "t": 2, "q": 4}
for _name, _layout in (_PART2 | _PART3).items():
    PROTOTYPES[_name], PARAMETERS[_name] = _layout.split("|")


def _argtypes(kinds: list[str], real: type, *, single: bool) -> list[Any]:
    """Return the ctypes argument types of a prototype."""
    # Configure here as well: the extension table is registered after the loader runs.
    scalars = {"r": real, "i": c.c_int32, "u": c.c_uint32, "z": c.c_size_t}
    outputs = scalars | {
        "n": c.c_size_t,
        "b": BandF32 if single else NativeBand,
        "l": LevelAtDistanceF32 if single else NativeLevelAtDistance,
    }
    argtypes: list[Any] = []
    for kind in kinds:
        if kind.startswith(">"):
            argtypes.append(c.POINTER(outputs[kind[1:]]))
        elif kind in scalars:
            argtypes.append(scalars[kind])
        elif kind == "x":
            argtypes.append(c.POINTER(real))
        else:
            argtypes.extend(
                (c.POINTER(c.c_uint32 if kind == "U" else real), c.c_size_t),
            )
    return argtypes


def _fallback(
    name: str,
    bound: dict[str, object],
    error: BaseException,
    *,
    single: bool,
) -> object:
    """Evaluate uncertain inputs after the plain path found a non-number."""
    if not _uncertain.has_uncertain(bound.values()):
        raise error
    result = _uncertain.evaluate(name, PARAMETERS[name], single=single, bound=bound)
    if result is NotImplemented:
        raise error
    return result


def _convert(name: str, kind: str, value: object, real: type) -> list[object]:
    """Turn one Python argument of prototype kind `kind` into C arguments."""
    if kind in "riuz":
        return [value if kind == "r" else int(cast("float", value))]
    seq = cast("list[float]", value)
    ctype = cast("Any", real)
    if kind == "x":
        if len(seq) != 1:
            msg = f"{PARAMETERS[name].split()[-1]} must hold exactly one value"
            raise ValueError(msg)
        return [(ctype * 1).from_buffer(seq)]
    divisor = _DIVISOR.get(kind, 1)
    if kind in {"a", "c", "U", "S"}:
        element = cast("Any", c.c_uint32 if kind == "U" else real)
        try:
            return [(element * len(seq))(*seq), len(seq) // divisor]
        except TypeError:
            _uncertain.reject_batch(name, "array", value)
            raise
    return [(ctype * len(seq)).from_buffer(seq), len(seq) // divisor]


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
                    "l": LevelAtDistanceF32 if single else NativeLevelAtDistance,
                }[kind[1]]()
                c_args.append(c.byref(out))
                continue
            value = next(values)
            if kind not in "riuz" and kind not in {"a", "c", "U", "S"}:
                buffer = value
            c_args += _convert(name, kind, value, real)
        detail = ErrorDetail()
        try:
            status = cfunc(*c_args, c.byref(detail))
        except c.ArgumentError as error:
            bound = signature.bind(*args, **kwargs).arguments
            return _fallback(name, bound, error, single=single)
        check(status, detail)
        if kinds[-1] == ">b" and out is not None:
            return Band(out.lower, out.centre, out.upper)
        if kinds[-1] == ">l" and out is not None:
            return LevelAtDistance(
                out.level_sum,
                out.attenuation,
                out.level,
                out.loudest,
                out.above_loudest,
            )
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
__all__ = ["PUBLIC", "Band", "DecayRange", "LevelAtDistance"]
