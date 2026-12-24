# Copyright (c) 2026 Kevin J. Rice
"""Error classes: one per C error kind, and the helper that turns a C code into an exception."""

from __future__ import annotations

from typing import TYPE_CHECKING

from ._native import LIB

if TYPE_CHECKING:
    from ._native import ErrorDetail

_POSITION_FLAG = 1 << 8
_SET_BITS = {
    "expected": 1,
    "found": 2,
    "index": 4,
    "expected_value": 8,
    "found_value": 16,
}


class AcousticsError(Exception):
    """A call of the C library failed; the attributes come from the code and the detail."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Keep the status and the fields of the detail that the library marked as set."""
        self.status = status
        self.kind = LIB.rm_acoustics_error_kind(status)
        self.kind_name = (LIB.rm_acoustics_error_kind_name(status) or b"").decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= _POSITION_FLAG else None
        for field, bit in _SET_BITS.items():
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(AcousticsError, ValueError):
    """Kind 1: an input is invalid."""


class NoValueError(AcousticsError, ArithmeticError):
    """Kind 2: the numeric result does not exist."""


class NullPointerError(AcousticsError, ValueError):
    """Kind 3: a pointer was null."""


class PanicError(AcousticsError, RuntimeError):
    """Kind 4: the library caught a panic."""


class UnknownError(AcousticsError):
    """Kind 5, or a kind that this package does not know."""


KINDS = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the class of the kind of `code` unless `code` is zero."""
    if code:
        raise KINDS.get(LIB.rm_acoustics_error_kind(code), UnknownError)(code, detail)
