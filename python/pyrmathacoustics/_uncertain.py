# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs: objects with numeric `nominal` and `std_dev` attributes.

The plain path runs first. This module is entered only after the C call refused a non-number.
It calls the `_propagate` export of the C library, then builds the result with the caller's
own operators as `value + sum(g[i] * (x[i] - x[i].nominal))`. It imports no uncertainty package.
"""

from __future__ import annotations

import ctypes as c
import warnings
from typing import TYPE_CHECKING

from ._errors import AcousticsError, check
from ._native import LIB, PROTOTYPES, ErrorDetail

if TYPE_CHECKING:
    from collections.abc import Callable

_NOTE_NEAR_LIMIT = 1
_NOTE_UNAVAILABLE = 2
_BAD_STD_DEV = 16
_BAD_CORRELATION = 17
_ALL_UNAVAILABLE = 18


class NearLimitWarning(UserWarning):
    """The two-standard-deviation interval of an input leaves its range or a corner."""


class UncertainBindingError(AcousticsError, ValueError):
    """The binding or the C propagation refused the uncertain inputs (kinds 16, 17 and 18)."""


class _Out64(c.Structure):
    _fields_ = (("value", c.c_double), ("std_dev", c.c_double), ("note", c.c_int32))


class _Out32(c.Structure):
    _fields_ = (("value", c.c_float), ("std_dev", c.c_float), ("note", c.c_int32))


def _out_type(real: type) -> type:
    return _Out32 if real is c.c_float else _Out64


def _is_number(x: object) -> bool:
    return isinstance(x, (int, float)) and not isinstance(x, bool)


def _is_uncertain(x: object) -> bool:
    return _is_number(getattr(x, "nominal", None)) and _is_number(getattr(x, "std_dev", None))


def has_uncertain(values: object) -> bool:
    """True when one value has numeric `nominal` and `std_dev` (checked after the plain path)."""
    return any(_is_uncertain(v) for v in values)  # type: ignore[attr-defined]


def reject_batch(name: str, parameter: str, array: object) -> None:
    """Raise a clear `TypeError` when a batch array holds an uncertain element."""
    try:
        elements = list(array)  # type: ignore[call-overload]
    except TypeError:
        return
    if has_uncertain(elements):
        msg = f"{name}: batch array {parameter!r} holds an uncertain element; pass plain numbers"
        raise TypeError(msg)


def _correlation(xs: list[object], sds: list[float]) -> list[float] | None:
    """Row-major correlation from the covariance function of the caller, or None."""
    n = len(xs)
    matrix = [0.0] * (n * n)
    linked = False
    for i in range(n):
        matrix[i * n + i] = 1.0
        for j in range(i + 1, n):
            r = 0.0
            if xs[i] is xs[j] and _is_uncertain(xs[i]):
                r = 1.0 if sds[i] > 0 else 0.0
            elif _is_uncertain(xs[i]) and _is_uncertain(xs[j]) and sds[i] > 0 and sds[j] > 0:
                cov = getattr(xs[i], "covariance", None)
                if callable(cov):
                    value = cov(xs[j])
                    if _is_number(value):
                        r = float(value) / (sds[i] * sds[j])
            if r != 0.0:
                linked = True
            matrix[i * n + j] = matrix[j * n + i] = r
    return matrix if linked else None


def _raise(code: int, detail: ErrorDetail) -> None:
    kind = code & 0xFF
    if kind in {_BAD_STD_DEV, _BAD_CORRELATION, _ALL_UNAVAILABLE}:
        err = UncertainBindingError(code, detail)
        what = {
            _BAD_STD_DEV: "invalid std_dev",
            _BAD_CORRELATION: "invalid correlation",
            _ALL_UNAVAILABLE: "no output is available",
        }[kind]
        err.args = (f"{what}: input {err.name}: {err.reason}",)
        raise err
    check(code, detail)


def _split(
    name: str, params: list[str], kinds: list[str], bound: dict[str, object]
) -> tuple[list[object], list[object], list[str]] | None:
    """Split the bound arguments into integer prefix arguments and real inputs."""
    pre_args: list[object] = []
    xs: list[object] = []
    names: list[str] = []
    for param, kind in zip(params, kinds, strict=True):
        value = bound[param]
        if kind == "r":
            xs.append(value)
            names.append(param)
        elif kind in "iu":
            pre_args.append(int(value))  # type: ignore[call-overload]
        else:
            return None
    return pre_args, xs, names


def _numbers(name: str, names: list[str], xs: list[object]) -> tuple[list[float], list[float]]:
    """Return the nominal values and standard deviations of the real inputs."""
    values: list[float] = []
    sds: list[float] = []
    for param, x in zip(names, xs, strict=True):
        if _is_number(x):
            values.append(float(x))  # type: ignore[arg-type]
            sds.append(0.0)
        elif _is_uncertain(x):
            values.append(float(x.nominal))  # type: ignore[attr-defined]
            sds.append(float(x.std_dev))  # type: ignore[attr-defined]
        else:
            msg = f"{name}: argument {param!r} is neither a number nor has nominal and std_dev"
            raise TypeError(msg)
    return values, sds


def evaluate(name: str, single: bool, bound: dict[str, object]) -> object:
    """Evaluate `name` for the bound arguments; `NotImplemented` when it has no uncertain form."""
    from ._functions import PARAMETERS

    symbol = f"rm_acoustics_{name}{'_f32' if single else ''}_propagate"
    try:
        cfunc = getattr(LIB, symbol)
    except AttributeError:
        return NotImplemented
    real = c.c_float if single else c.c_double
    kinds = [k for k in PROTOTYPES[name].split() if k[0] != ">"]
    params = PARAMETERS[name].split()
    split = _split(name, params, kinds, bound)
    if split is None:
        return NotImplemented
    pre_args, xs, names = split
    values, sds = _numbers(name, names, xs)
    n = len(xs)
    matrix = [0.0] * (n * n)
    linked = False
    for i in range(n):
        matrix[i * n + i] = 1.0
        for j in range(i + 1, n):
            r = 0.0
            if xs[i] is xs[j] and _is_uncertain(xs[i]):
                r = 1.0 if sds[i] > 0 else 0.0
            elif _is_uncertain(xs[i]) and _is_uncertain(xs[j]) and sds[i] > 0 and sds[j] > 0:
                cov = getattr(xs[i], "covariance", None)
                if callable(cov):
                    value = cov(xs[j])
                    if _is_number(value):
                        r = float(value) / (sds[i] * sds[j])
            if r != 0.0:
                linked = True
            matrix[i * n + j] = matrix[j * n + i] = r
    return matrix if linked else None


def _raise(code: int, detail: ErrorDetail) -> None:
    kind = code & 0xFF
    if kind in {_BAD_STD_DEV, _BAD_CORRELATION, _ALL_UNAVAILABLE}:
        err = UncertainBindingError(code, detail)
        what = {
            _BAD_STD_DEV: "invalid std_dev",
            _BAD_CORRELATION: "invalid correlation",
            _ALL_UNAVAILABLE: "no output is available",
        }[kind]
        err.args = (f"{what}: input {err.name}: {err.reason}",)
        raise err
    check(code, detail)


def evaluate(name: str, single: bool, bound: dict[str, object]) -> object:
    """Evaluate `name` for the bound arguments; `NotImplemented` when it has no uncertain form."""
    from ._functions import PARAMETERS

    symbol = f"rm_acoustics_{name}{'_f32' if single else ''}_propagate"
    try:
        cfunc = getattr(LIB, symbol)
    except AttributeError:
        return NotImplemented
    real = c.c_float if single else c.c_double
    kinds = [k for k in PROTOTYPES[name].split() if k[0] != ">"]
    params = PARAMETERS[name].split()
    pre_args: list[object] = []
    xs: list[object] = []
    names: list[str] = []
    for param, kind in zip(params, kinds, strict=True):
        value = bound[param]
        if kind == "r":
            xs.append(value)
            names.append(param)
        elif kind in "iu":
            pre_args.append(int(value))  # type: ignore[call-overload]
        else:
            return NotImplemented
    values: list[float] = []
    sds: list[float] = []
    for param, x in zip(names, xs, strict=True):
        if _is_number(x):
            values.append(float(x))  # type: ignore[arg-type]
            sds.append(0.0)
        elif _is_uncertain(x):
            values.append(float(x.nominal))  # type: ignore[attr-defined]
            sds.append(float(x.std_dev))  # type: ignore[attr-defined]
        else:
            msg = f"{name}: argument {param!r} is neither a number nor has nominal and std_dev"
            raise TypeError(msg)
    n = len(xs)
    cfunc.argtypes = [
        *([c.c_int32] * len(pre_args)),
        c.POINTER(real),
        c.POINTER(real),
        c.POINTER(real),
        c.POINTER(_out_type(real)),
        c.POINTER(real),
        c.POINTER(ErrorDetail),
    ]
    cfunc.restype = c.c_int32
    corr = _correlation(xs, sds)
    out = _out_type(real)()
    grad = (real * n)()
    detail = ErrorDetail()
    status = cfunc(
        *pre_args,
        (real * n)(*values),
        (real * n)(*sds),
        (real * (n * n))(*corr) if corr is not None else None,
        c.byref(out),
        grad,
        c.byref(detail),
    )
    if status:
        _raise(status, detail)
    if out.note & 0xFF == _NOTE_UNAVAILABLE:
        err = UncertainBindingError(_ALL_UNAVAILABLE, detail)
        err.args = (f"{name}: the output is unavailable",)
        raise err
    if out.note & 0xFF == _NOTE_NEAR_LIMIT:
        position = (out.note >> 8) - 1
        at = params[position] if 0 <= position < len(params) else "an input"
        warnings.warn(
            NearLimitWarning(f"{name}: input {at} is near a limit of its range"),
            stacklevel=4,
        )
    terms = [
        g * (x - x.nominal)  # type: ignore[attr-defined]
        for g, x in zip(grad, xs, strict=True)
        if _is_uncertain(x)
    ]
    total = terms[0]
    for t in terms[1:]:
        total = total + t
    return out.value + total


def hook(name: str, single: bool) -> Callable[[dict[str, object]], object]:
    """Return the evaluator of `name` for the plain function to call after a refusal."""
    return lambda bound: evaluate(name, single, bound)


__all__ = ["NearLimitWarning", "UncertainBindingError", "has_uncertain", "hook"]
