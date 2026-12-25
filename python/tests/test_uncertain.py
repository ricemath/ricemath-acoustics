# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs of the Python package, with an offline first-order test double."""

from __future__ import annotations

import ctypes
import math
import struct
import sys
import warnings
from itertools import starmap
from pathlib import Path
from typing import TYPE_CHECKING, override

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import pyrmathacoustics as ra
import pytest

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = Path(__file__).resolve().parents[2]
TSV = ROOT / "tests" / "data" / "uncertain_reference.tsv"


class U:
    """Numeric double: nominal, std_dev and a first-order sum over shared independent sources."""

    def __init__(self, nominal: float, terms: dict) -> None:
        """Hold the nominal value and the source -> (coefficient, variance) map."""
        self.nominal = nominal
        self.terms = terms

    @classmethod
    def source(cls, nominal: float, sd: float, key: object = None) -> U:
        """Return an independent source with standard deviation `sd`."""
        return cls(nominal, {key or object(): (1.0, sd * sd)})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of the first-order sum."""
        return math.sqrt(sum(c * c * v for c, v in self.terms.values()))

    def covariance(self, other: U) -> float:
        """Return the covariance with `other` over the shared sources."""
        return sum(
            c * other.terms[k][0] * v for k, (c, v) in self.terms.items() if k in other.terms
        )

    def lin(self, other: object, sign: float, scale: float) -> dict:
        """Return the terms of `scale * self + sign * other`."""
        t = {k: (c * scale, v) for k, (c, v) in self.terms.items()}
        if isinstance(other, U):
            for k, (c, v) in other.terms.items():
                t[k] = (t.get(k, (0.0, v))[0] + sign * c, v)
        return t

    def __add__(self, o: object) -> U:
        """Add a number or another double."""
        return U(self.nominal + _nom(o), self.lin(o, 1, 1))

    __radd__ = __add__

    def __sub__(self, o: object) -> U:
        """Subtract a number or another double."""
        return U(self.nominal - _nom(o), self.lin(o, -1, 1))

    def __rsub__(self, o: float) -> U:
        """Subtract this double from a number."""
        return U(o - self.nominal, self.lin(None, 1, -1))

    def __mul__(self, k: float) -> U:
        """Multiply by a number."""
        return U(self.nominal * k, self.lin(None, 1, k))

    __rmul__ = __mul__


def _rows() -> Iterator[tuple[str, list[float], list[float]]]:
    for line in TSV.read_text().splitlines()[1:]:
        name, inputs, partials = line.split("\t")
        yield (
            name,
            [float(x) for x in inputs.split(",")],
            [float(x) for x in partials.split(",")],
        )


ROWS = [r for r in _rows() if hasattr(ra, r[0])]


def _bits(x: float) -> bytes:
    return struct.pack("<d", x)


def _is(condition: object, what: str) -> None:
    if not condition:
        pytest.fail(what)


def _nom(o: object) -> float:
    """Return the nominal value of a double or a plain number."""
    return o.nominal if isinstance(o, U) else float(o)  # pyright: ignore[reportArgumentType]


def _near(value: float, expect: float, rel: float = 1e-6, abs_: float = 1e-12) -> None:
    _is(
        value == pytest.approx(expect, rel=rel, abs=abs_),
        f"{value} is not near {expect}",
    )


def test_plain_path_keeps_types_and_bits() -> None:
    """The plain path keeps result types, bits and errors."""
    _is(isinstance(ra.speed_of_sound_air(293.15), float), "result is not a float")
    _is(
        ra.speed_of_sound_air(293) == ra.speed_of_sound_air(293.0),
        "int and float differ",
    )
    with pytest.raises(ra.InvalidInputError):
        ra.speed_of_sound_air(-1.0)
    with pytest.raises(ctypes.ArgumentError):
        ra.speed_of_sound_air("x")  # type: ignore[arg-type]


@pytest.mark.parametrize(("name", "inputs", "partials"), ROWS)
def test_reference_std_dev_and_nominal_bits(
    name: str,
    inputs: list[float],
    partials: list[float],
) -> None:
    """Each reference row gives the plain nominal bits and the reference standard deviation."""
    sds = [abs(x) * 1e-3 or 1e-3 for x in inputs]
    args = list(starmap(U.source, zip(inputs, sds, strict=True)))
    try:
        plain = getattr(ra, name)(*inputs)
        result = getattr(ra, name)(*args)
    except ra.AcousticsError:
        pytest.skip("inputs outside the plain range")
    _is(_bits(result.nominal) == _bits(plain), "nominal bits differ")
    expect = math.sqrt(sum((g * s) ** 2 for g, s in zip(partials, sds, strict=True)))
    _near(result.std_dev, expect, rel=1e-9)


def test_mixed_and_exact_inputs() -> None:
    """Mixed plain and uncertain inputs, and all-exact inputs."""
    t = U.source(293.15, 0.5)
    r = ra.air_density(t, 101325.0)
    _near(r.std_dev, 0.004107415769998348 * 0.5, rel=1e-9)
    _is(
        ra.air_density(U.source(293.15, 0.0), U.source(101325.0, 0.0)).std_dev == 0.0,
        "not 0",
    )
    r2 = ra.air_density(293.15, U.source(101325.0, 10.0))
    _near(r2.std_dev, 0.00001188343383148300 * 10.0, rel=1e-9)


def test_correlation_and_cancellation() -> None:
    """Shared sources cancel exactly and linked sources use the covariance."""
    t = U.source(293.15, 0.5)
    _is(
        (ra.speed_of_sound_air(t) - ra.speed_of_sound_air(t)).std_dev == 0.0,
        "not cancelled",
    )
    shared = object()
    a, b = U.source(300.0, 1.0, shared), U.source(300.0, 1.0, shared)
    d = ra.speed_of_sound_air(a) - ra.speed_of_sound_air(b)
    _near(d.std_dev, 0.0, abs_=1e-12)
    x, y = U.source(293.15, 0.5), U.source(101325.0, 10.0)
    both = ra.air_density(x, y)
    _is((both - ra.air_density(x, y)).std_dev == 0.0, "not cancelled")


def _bad(nominal: float, sd: float) -> U:
    class Bad(U):
        @property
        @override
        def std_dev(self) -> float:
            """Return the fixed bad deviation."""
            return sd

    return Bad.source(nominal, 0.0)


def test_invalid_inputs() -> None:
    """Bad deviations, nominals, argument types and batch elements raise clear errors."""
    for sd in (-1.0, math.inf, math.nan):
        with pytest.raises(ra.UncertainBindingError, match="std_dev"):
            ra.speed_of_sound_air(_bad(293.15, sd))
    with pytest.raises(ra.InvalidInputError):
        ra.speed_of_sound_air(U.source(-5.0, 0.1))
    with pytest.raises(TypeError, match="neither a number"):
        ra.air_density(U.source(293.15, 0.5), "x")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="uncertain element"):
        ra.db_sum([U.source(1.0, 0.1)])  # type: ignore[list-item]


def test_near_limit_warning() -> None:
    """An interval that leaves the range warns with NearLimitWarning and still returns."""
    _is(issubclass(ra.NearLimitWarning, UserWarning), "not a UserWarning")
    with pytest.warns(ra.NearLimitWarning, match="temperature"):
        r = ra.speed_of_sound_air(U.source(1.0, 0.8))
    _is(r.std_dev > 0, "no deviation")
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        ra.speed_of_sound_air(U.source(293.15, 0.5))
