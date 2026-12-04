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
__all__ = sorted(
    [
        "AcousticsError",
        "Band",
        "DecayRange",
        "InvalidInputError",
        "LibraryNotFoundError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
        *PUBLIC,
    ]
)
