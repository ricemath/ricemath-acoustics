# Copyright (c) 2026 Kevin J. Rice
"""Public types that need neither the C library nor the pyo3 module."""

from __future__ import annotations

import enum


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places that are searched."""


class DecayRange(enum.IntEnum):
    """Range code of `decay_time`."""

    EARLY_DECAY = 0
    T20 = 1
    T30 = 2
