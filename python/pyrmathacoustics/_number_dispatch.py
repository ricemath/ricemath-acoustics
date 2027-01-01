# Copyright (c) 2026 Kevin J. Rice
"""Select native number forms while keeping plain backend calls unchanged."""

from __future__ import annotations

import ctypes as c
import inspect
import math
import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING, Any

from ._errors import check
from ._native import LIB, ErrorDetail

if TYPE_CHECKING:
    from collections.abc import Callable


class _Ratio(c.Structure):
    """The C ABI's signed 64-bit numerator and denominator."""

    _fields_ = (("num", c.c_int64), ("den", c.c_int64))


def _float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: int | Fraction) -> float:
    """Convert an exact input only when no integer bits are lost."""
    result = float(value)
    if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
        msg = "integer is not exactly held by float64"
        raise ValueError(msg)
    if isinstance(value, Fraction) and value.denominator == 1:
        return _checked_float(value.numerator)
    return result


def _ratio_call(name: str, values: list[Any], kinds: list[str], mode: str, output: str) -> object:
    """Call the C ratio form and convert its exact result to Fraction."""
    types = {"r": _Ratio, "u": c.c_uint32, "i": c.c_int32, "z": c.c_size_t}
    result_type = (
        _Ratio if mode == "exact" else {"r": c.c_double, "i": c.c_int32, "n": c.c_size_t}[output]
    )
    converted = []
    for value, kind in zip(values, kinds, strict=True):
        if kind == "r":
            ratio = Fraction(value)
            if mode != "exact" and ratio.denominator == 1:
                _checked_float(ratio.numerator)
            if not (-(2**63) <= ratio.numerator < 2**63 and 0 < ratio.denominator < 2**63):
                msg = "ratio numerator or denominator exceeds the signed 64-bit C range"
                raise OverflowError(msg)
            converted.append(_Ratio(ratio.numerator, ratio.denominator))
        else:
            converted.append(value)
    function = getattr(LIB, "rm_acoustics_" + name + "_ratio")
    function.argtypes = [*(types[k] for k in kinds), c.POINTER(result_type), c.POINTER(ErrorDetail)]
    function.restype = c.c_int32
    result, detail = result_type(), ErrorDetail()
    check(function(*converted, c.byref(result), c.byref(detail)), detail)
    if mode == "exact":
        return Fraction(result.num, result.den)
    return result.value


def _real_inputs(bound: dict[str, Any], parameters: list[tuple[str, str]]) -> list[Any]:
    """Inspect real input scalars, leaving output storage in the caller's hands."""
    reals = []
    for name, kind in parameters:
        value = bound[name]
        if kind == "r":
            reals.append(value)
        elif kind in ("a", "c"):
            reals.extend(value)
        elif kind == "S":
            reals.extend(item for row in value for item in row)
    return reals


def _convert_exact(bound: dict[str, Any], parameters: list[tuple[str, str]]) -> None:
    """Check all exact numbers before passing mixed inputs to the plain backend."""
    for name, kind in parameters:
        value = bound[name]
        if kind == "r" and isinstance(value, (int, Fraction)):
            bound[name] = _checked_float(value)
        elif kind in ("a", "c", "S"):
            items = (x for row in value for x in row) if kind == "S" else value
            for item in items:
                if isinstance(item, (int, Fraction)):
                    _checked_float(item)


def _wrap(
    plain: Callable[..., Any],
    single: Callable[..., Any],
    parameters: list[tuple[str, str]],
    mode: str,
    output: str,
) -> Callable[..., Any]:
    """Build one dispatcher with the existing signature and backend for plain inputs."""
    signature = inspect.signature(plain)
    kinds = [kind for _, kind in parameters]

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        reals = _real_inputs(bound.arguments, parameters)
        if any(isinstance(value, bool) for value in reals):
            msg = "bool is not a real-number input"
            raise TypeError(msg)
        if reals and all(_float32(value) for value in reals):
            if any(not math.isfinite(float(value)) for value in reals):
                msg = "float32 input is outside its finite range"
                raise ValueError(msg)
            return single(*args, **kwargs)
        exact_inputs = any(isinstance(value, (int, Fraction)) for value in reals)
        if (
            mode != "-"
            and exact_inputs
            and all(isinstance(value, (int, Fraction)) for value in reals)
        ):
            return _ratio_call(plain.__name__, list(bound.arguments.values()), kinds, mode, output)
        if exact_inputs:
            _convert_exact(bound.arguments, parameters)
        return plain(*bound.args, **bound.kwargs)

    call.__signature__ = signature  # type: ignore[attr-defined]
    return call
