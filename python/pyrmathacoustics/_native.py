# Copyright (c) 2026 Kevin J. Rice
"""Find and load the C library; ctypes mirrors of its structs and one table of prototypes."""

from __future__ import annotations

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path

from ._types import LibraryNotFoundError


class Band(c.Structure):
    """Mirror of `rm_acoustics_band`."""

    _fields_ = (("lower", c.c_double), ("centre", c.c_double), ("upper", c.c_double))


class BandF32(c.Structure):
    """Mirror of `rm_acoustics_band_f32`."""

    _fields_ = (("lower", c.c_float), ("centre", c.c_float), ("upper", c.c_float))


class LevelAtDistance(c.Structure):
    """Mirror of `rm_acoustics_level_at_distance`."""

    _fields_ = (
        ("level_sum", c.c_double),
        ("attenuation", c.c_double),
        ("level", c.c_double),
        ("loudest", c.c_size_t),
        ("above_loudest", c.c_double),
    )


class LevelAtDistanceF32(c.Structure):
    """Mirror of `rm_acoustics_level_at_distance_f32`."""

    _fields_ = (
        ("level_sum", c.c_float),
        ("attenuation", c.c_float),
        ("level", c.c_float),
        ("loudest", c.c_size_t),
        ("above_loudest", c.c_float),
    )


class ErrorDetail(c.Structure):
    """Mirror of `rm_acoustics_error_detail`."""

    _fields_ = (
        ("code", c.c_int32),
        ("set", c.c_uint32),
        ("expected", c.c_uint64),
        ("found", c.c_uint64),
        ("index", c.c_uint64),
        ("expected_value", c.c_double),
        ("found_value", c.c_double),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    )


# Kinds in C order: r real, u uint32, i int32; a input array and c input array that the C
# function may reorder (both ptr + len); m output buffer (ptr + len); s buffer of
# six-coefficient sections (ptr + sections); `>x` is the output pointer (r, i, n, b).
PROTOTYPES = {
    "db_from_power_ratio": "r >r",
    "db_from_amplitude_ratio": "r >r",
    "power_ratio_from_db": "r >r",
    "amplitude_ratio_from_db": "r >r",
    "db_sum": "a >r",
    "db_mean": "a >r",
    "db_difference": "r r >r",
    "speed_of_sound_air": "r >r",
    "air_density": "r r >r",
    "characteristic_impedance_air": "r r >r",
    "wavelength": "r r >r",
    "exact_centre_frequency": "u i >r",
    "band_edges": "u i >b",
    "band_index": "u r >i",
    "equivalent_level": "a r >r",
    "exposure_level": "a r r >r",
    "exposure_level_from_leq": "r r >r",
    "exceedance_level": "c r >r",
    "schroeder_decay": "a m",
    "decay_time": "a r i m >r",
    "decay_time_between": "a r r r m >r",
    "clarity": "a r r >r",
    "definition": "a r r >r",
    "centre_time": "a r >r",
    "molar_mass_humid_air": "r >r",
    "heat_capacity_ratio_humid_air": "r >r",
    "speed_of_sound_humid_air": "r r >r",
    "humid_air_density": "r r r >r",
    "band_filter": "u i u r s >n",
    "exponential_mean_squares": "a r r m",
    "max_time_weighted_level": "a r r r >r",
    "peak_level": "a r >r",
    "daily_exposure_level": "a a r >r",
    "noise_dose": "a a r r r r >r",
    "allowed_duration": "r r r r >r",
    "dose_to_twa": "r r r >r",
}
FIXED = {
    "error_kind": ((c.c_int32,), c.c_int32),
    "error_kind_name": ((c.c_int32,), c.c_char_p),
    "version": ((), c.c_char_p),
}


def _argtypes(kinds: str, *, single: bool) -> list[type]:
    real = c.c_float if single else c.c_double
    out_types = {
        "r": real,
        "i": c.c_int32,
        "n": c.c_size_t,
        "b": BandF32 if single else Band,
        "l": LevelAtDistanceF32 if single else LevelAtDistance,
    }
    scalars = {"r": real, "u": c.c_uint32, "i": c.c_int32}
    types: list[type] = []
    for kind in kinds.split():
        if kind[0] == ">":
            types.append(c.POINTER(out_types[kind[1]]))
        elif kind in scalars:
            types.append(scalars[kind])
        else:
            types += [c.POINTER(real), c.c_size_t]
    return [*types, c.POINTER(ErrorDetail)]


def _library_names() -> tuple[str, str]:
    if sys.platform == "darwin":
        return "libricemath_acoustics_capi.dylib", "libricemath_acoustics_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_acoustics_capi.dll", "ricemath_acoustics_capi.dll"
    return "libricemath_acoustics_capi.so", "libricemath_acoustics_capi.so"


def _module_file() -> Path | None:
    """Return the file of the pyo3 module `_native_pyo3` (found without an import), or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or not spec.origin or not Path(spec.origin).is_file():
        return None
    return Path(spec.origin)


def load() -> c.CDLL:
    """Load the C library: `RICEMATH_ACOUSTICS_LIB`, `_lib/`, `target/release/`, then the module.

    A source package builds only the pyo3 module; that module holds the same C functions.
    """
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / _library_names()[0]
    default = here.parents[1] / "target" / "release" / _library_names()[0]
    given = os.environ.get("RICEMATH_ACOUSTICS_LIB")
    module = _module_file()
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    elif default.is_file():
        path = default
    elif module is not None:
        path = module
    else:
        path = default
    if not path.is_file():
        msg = (
            f"C library not found: RICEMATH_ACOUSTICS_LIB={given!r}, "
            f"installed {bundled}, default {default}, pyo3 module {module}"
        )
        raise LibraryNotFoundError(msg)
    lib = c.CDLL(str(path))
    for name, kinds in PROTOTYPES.items():
        for single, suffix in ((False, ""), (True, "_f32")):
            func = getattr(lib, f"rm_acoustics_{name}{suffix}")
            func.argtypes = _argtypes(kinds, single=single)
            func.restype = c.c_int32
    for name, (args, result) in FIXED.items():
        func = getattr(lib, f"rm_acoustics_{name}")
        func.argtypes, func.restype = list(args), result
    return lib


LIB = load()
