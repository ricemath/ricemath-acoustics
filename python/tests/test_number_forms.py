# Copyright (c) 2026 Kevin J. Rice
"""Number dispatch, exact arithmetic, and generated form coverage."""

from __future__ import annotations

import ast
import csv
import operator
import re
import runpy
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import numpy as np
import pyrmathacoustics as ra
import pytest
from pyrmathacoustics._number_forms import FORMS

from .test_replay import require


def test_exact_ratio_and_integer_inputs() -> None:
    """Exact scalar forms return a Fraction without rounding large integers."""
    require(ra.wavelength(1, 3) == Fraction(1, 3), "number-form contract differs")
    require(ra.wavelength(2**53 + 1, 3) == Fraction(2**53 + 1, 3), "number-form contract differs")
    require(
        ra.room_constant(Fraction(1, 3), Fraction(1, 2)) == Fraction(2, 3),
        "number-form contract differs",
    )


def test_rounded_integer_is_checked() -> None:
    """Rounded and mixed plain forms reject integers not held by float64."""
    with pytest.raises((ValueError, OverflowError)):
        ra.speed_of_sound_air(2**53 + 1)
    with pytest.raises((ValueError, OverflowError)):
        ra.wavelength(2**53 + 1, 3.0)


def test_float32_dispatch_and_overflow() -> None:
    """Float32 inputs call the existing single precision backend."""
    value = ra.speed_of_sound_air(np.float32(293.15))
    require(
        struct.pack("d", value) == struct.pack("d", ra.speed_of_sound_air_f32(293.15)),
        "number-form contract differs",
    )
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
    require(result.returncode == 0, result.stderr)


def test_generated_number_forms_are_current() -> None:
    """The generator checks every shared row without loading a native library."""
    root = Path(__file__).resolve().parents[2]
    namespace = runpy.run_path(str(root / "tools/gen_python_number_forms.py"))
    files = namespace["render"]()
    for path, text in files.items():
        require(path.read_text() == text, str(path))


def test_coverage_of_every_shared_form() -> None:
    """Every available form is registered or has a technical reason on the page."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()

    with (root / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    for row in rows:
        name = row["function"]
        if name not in FORMS:
            if any(row[k] != "-" for k in ("f64", "f32", "ratio", "integer")):
                require(f"| `{name}` | All |" in page, "number-form contract differs")
            continue
        require(callable(getattr(ra, name)), "number-form contract differs")
        require(
            row["f32"] == "-" or callable(getattr(ra, name + "_f32")),
            "number-form contract differs",
        )
        _, mode, _, aliases = FORMS[name]
        if row["ratio"] != "-":
            require(
                mode != "-" or f"| `{name}` | Ratio and integer |" in page,
                "number-form contract differs",
            )
        if mode != "-":
            require(aliases == [name + "_ratio", name + "_i64"], "number-form contract differs")


def test_all_scalar_examples_use_their_ratio_forms() -> None:
    """Every scalar ratio example exercises both its plain and exact input paths."""
    root = Path(__file__).resolve().parents[2]
    with (root / "docs/number-forms.tsv").open() as stream:
        rows = {row["function"]: row for row in csv.DictReader(stream, delimiter="\t")}
    for name, (parameters, mode, _, _) in FORMS.items():
        if mode == "-":
            continue
        example = rows[name]["example"].replace("Weighting::Z", "2")
        example = re.sub(r"_(?:f64|f32)\b", "", example)
        values = list(ast.literal_eval("[" + example + "]"))
        plain = getattr(ra, name)(*values)
        exact = [
            Fraction(str(value)) if kind == "r" else value
            for value, (_, kind) in zip(values, parameters, strict=True)
        ]
        answer = getattr(ra, name)(*exact)
        if mode == "exact":
            require(isinstance(answer, Fraction), "number-form contract differs")
            formula = rows[name]["formula"]
            expected = _formula(
                ast.parse(formula, mode="eval").body,
                dict(zip((p[0] for p in parameters), exact, strict=True)),
            )
            require(answer == expected, "number-form contract differs")
        else:
            require(
                float(answer) == pytest.approx(float(plain), rel=1e-14, abs=1e-14),
                "number-form contract differs",
            )
        # Integer instances use the same ratio path when an example is integral.
        integers = [
            int(value) if isinstance(value, Fraction) and value.denominator == 1 else value
            for value in exact
        ]
        require(getattr(ra, name)(*integers) == answer, "number-form contract differs")
        single_values = [
            np.float32(value) if kind == "r" else value
            for value, (_, kind) in zip(values, parameters, strict=True)
        ]
        dispatched = getattr(ra, name)(*single_values)
        direct = getattr(ra, name + "_f32")(*single_values)
        require(
            struct.pack("d", dispatched) == struct.pack("d", direct),
            "number-form contract differs",
        )


def _formula(node: ast.AST, values: dict[str, object]) -> object:
    """Evaluate only the arithmetic operators used in the shared exact formulas."""
    if isinstance(node, ast.Name):
        return values[node.id]
    if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
        return Fraction(node.value)
    if isinstance(node, ast.BinOp):
        left, right = _formula(node.left, values), _formula(node.right, values)
        return {
            ast.Add: operator.add,
            ast.Sub: operator.sub,
            ast.Mult: operator.mul,
            ast.Div: operator.truediv,
        }[type(node.op)](left, right)
    raise AssertionError(ast.dump(node))
