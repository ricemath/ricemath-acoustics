# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs of the Python package, with an offline first-order test double."""

from __future__ import annotations

import ctypes
import math
import struct
import sys
import warnings
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import pytest

import pyrmathacoustics as ra

ROOT = Path(__file__).resolve().parents[2]
TSV = ROOT / "tests" / "data" / "uncertain_reference.tsv"


class U:
    """Numeric double: nominal, std_dev and a first-order sum over shared independent sources."""

    def __init__(self, nominal, terms):
        self.nominal = nominal
        self._t = terms  # source -> (coefficient, variance)

    @classmethod
    def source(cls, nominal, sd, key=None):
        return cls(nominal, {key or object(): (1.0, sd * sd)})

    @property
    def std_dev(self):
        return math.sqrt(sum(c * c * v for c, v in self._t.values()))

    def covariance(self, other):
        return sum(
            c * other._t[k][0] * v for k, (c, v) in self._t.items() if k in other._t
        )

    def _lin(self, other, sign, scale):
        t = {k: (c * scale, v) for k, (c, v) in self._t.items()}
        if isinstance(other, U):
            for k, (c, v) in other._t.items():
                t[k] = (t.get(k, (0.0, v))[0] + sign * c, v)
        return t

    def __add__(self, o):
        return U(self.nominal + getattr(o, "nominal", o), self._lin(o, 1, 1))

    __radd__ = __add__

    def __sub__(self, o):
        return U(self.nominal - getattr(o, "nominal", o), self._lin(o, -1, 1))

    def __rsub__(self, o):
        return U(o - self.nominal, self._lin(None, 1, -1))

    def __mul__(self, k):
        return U(self.nominal * k, self._lin(None, 1, k))

    __rmul__ = __mul__


def _rows():
    for line in TSV.read_text().splitlines()[1:]:
        name, inputs, partials = line.split("\t")
        yield (
            name,
            [float(x) for x in inputs.split(",")],
            [float(x) for x in partials.split(",")],
        )


ROWS = [r for r in _rows() if hasattr(ra, r[0])]
BITS = lambda x: struct.pack("<d", x)


def test_plain_path_keeps_types_and_bits() -> None:
    assert isinstance(ra.speed_of_sound_air(293.15), float)
    assert ra.speed_of_sound_air(293) == ra.speed_of_sound_air(293.0)
    with pytest.raises(ra.InvalidInputError):
        ra.speed_of_sound_air(-1.0)
    with pytest.raises(ctypes.ArgumentError):
        ra.speed_of_sound_air("x")  # type: ignore[arg-type]


@pytest.mark.parametrize(("name", "inputs", "partials"), ROWS)
def test_reference_std_dev_and_nominal_bits(name, inputs, partials) -> None:
    sds = [abs(x) * 1e-3 or 1e-3 for x in inputs]
    args = [U.source(x, s) for x, s in zip(inputs, sds, strict=True)]
    try:
        plain = getattr(ra, name)(*inputs)
        result = getattr(ra, name)(*args)
    except ra.AcousticsError:
        pytest.skip("inputs outside the plain range")
    assert BITS(result.nominal) == BITS(plain)
    expect = math.sqrt(sum((g * s) ** 2 for g, s in zip(partials, sds, strict=True)))
    assert result.std_dev == pytest.approx(expect, rel=1e-9)


def test_mixed_and_exact_inputs() -> None:
    t = U.source(293.15, 0.5)
    r = ra.air_density(t, 101325.0)
    assert r.std_dev == pytest.approx(0.004107415769998348 * 0.5, rel=1e-9)
    assert ra.air_density(U.source(293.15, 0.0), U.source(101325.0, 0.0)).std_dev == 0.0
    r2 = ra.air_density(293.15, U.source(101325.0, 10.0))
    assert r2.std_dev == pytest.approx(0.00001188343383148300 * 10.0, rel=1e-9)


def test_correlation_and_cancellation() -> None:
    t = U.source(293.15, 0.5)
    assert (ra.speed_of_sound_air(t) - ra.speed_of_sound_air(t)).std_dev == 0.0
    shared = object()
    a, b = U.source(300.0, 1.0, shared), U.source(300.0, 1.0, shared)
    d = ra.speed_of_sound_air(a) - ra.speed_of_sound_air(b)
    assert d.std_dev == pytest.approx(0.0, abs=1e-12)
    x, y = U.source(293.15, 0.5), U.source(101325.0, 10.0)
    both = ra.air_density(x, y)
    assert (both - ra.air_density(x, y)).std_dev == 0.0


def test_invalid_inputs() -> None:
    for sd in (-1.0, math.inf, math.nan):
        with pytest.raises(ra.UncertainBindingError, match="std_dev"):
            ra.speed_of_sound_air(
                U.source(293.15, 0.0) if sd == 0 else _bad(293.15, sd)
            )
    with pytest.raises(ra.InvalidInputError):
        ra.speed_of_sound_air(U.source(-5.0, 0.1))
    with pytest.raises(TypeError, match="neither a number"):
        ra.air_density(U.source(293.15, 0.5), "x")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="uncertain element"):
        ra.db_sum([U.source(1.0, 0.1)])  # type: ignore[list-item]


def _bad(nominal, sd):
    class Bad(U):
        std_dev = sd  # pyright: ignore[reportIncompatibleMethodOverride]

    return Bad.source(nominal, 0.0)


def test_near_limit_warning() -> None:
    assert issubclass(ra.NearLimitWarning, UserWarning)
    with pytest.warns(ra.NearLimitWarning, match="temperature"):
        r = ra.speed_of_sound_air(U.source(1.0, 0.8))
    assert r.std_dev > 0
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        ra.speed_of_sound_air(U.source(293.15, 0.5))
