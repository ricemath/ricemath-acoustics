# Copyright (c) 2026 Kevin J. Rice
"""Number dispatch, exact arithmetic, and generated form coverage."""

from __future__ import annotations

import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import numpy as np
import pyrmathacoustics as ra
import pytest


def test_exact_ratio_and_integer_inputs() -> None:
    """Exact scalar forms return a Fraction without rounding large integers."""
    assert ra.wavelength(1, 3) == Fraction(1, 3)
    assert ra.wavelength(2**53 + 1, 3) == Fraction(2**53 + 1, 3)
    assert ra.room_constant(Fraction(1, 3), Fraction(1, 2)) == Fraction(2, 3)


def test_rounded_integer_is_checked() -> None:
    """Rounded and mixed plain forms reject integers not held by float64."""
    with pytest.raises((ValueError, OverflowError)):
        ra.speed_of_sound_air(2**53 + 1)
    with pytest.raises((ValueError, OverflowError)):
        ra.wavelength(2**53 + 1, 3.0)


def test_float32_dispatch_and_overflow() -> None:
    """Float32 inputs call the existing single precision backend."""
    value = ra.speed_of_sound_air(np.float32(293.15))
    assert struct.pack("d", value) == struct.pack("d", ra.speed_of_sound_air_f32(293.15))
    with pytest.raises((ValueError, OverflowError)):
        ra.speed_of_sound_air(np.float32(float("inf")))


def test_bool_and_zero_denominator() -> None:
    """Boolean real inputs and zero denominators are refused."""
    with pytest.raises(TypeError):
        ra.wavelength(speed=True, frequency=3)
    with pytest.raises(ZeroDivisionError):
        ra.wavelength(Fraction(1, 0), 3)
    with pytest.raises(ValueError, match="frequency"):
        ra.wavelength(Fraction(1), Fraction(0))


def test_import_does_not_import_numpy() -> None:
    """Loading the package alone leaves numpy unloaded."""
    result = subprocess.run(
        [sys.executable, "-c", "import sys, pyrmathacoustics; assert 'numpy' not in sys.modules"],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


def test_generated_number_forms_are_current() -> None:
    """The generator checks every shared row without loading a native library."""
    root = Path(__file__).resolve().parents[2]
    command = [sys.executable, "-I", str(root / "tools/gen_python_number_forms.py"), "--check"]
    result = subprocess.run(
        command,
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr + result.stdout
