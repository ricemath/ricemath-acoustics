# Copyright (c) 2026 Kevin J. Rice
"""Parity of the pyo3 functions with the ctypes functions (pyo3_parity and pyo3_package).

Each test is named after its scenario in the definition of done.
"""

from __future__ import annotations

import array
import ctypes
import inspect
import math
import re
import struct
from typing import TYPE_CHECKING

from pyrmathacoustics._errors import AcousticsError
from pyrmathacoustics._functions import PARAMETERS, PROTOTYPES, PUBLIC

from .test_pyo3 import PYO3, native
from .test_replay import require

if TYPE_CHECKING:
    from collections.abc import Callable

# The recording and loudness functions come from the ctypes layer: the pyo3 module has the rest.
CTYPES_ONLY = frozenset(tuple(PARAMETERS)[63:])


def shared(module: object) -> dict[str, Callable[..., object]]:
    """Return the public functions that the pyo3 module holds, and require the others to be ctypes-only."""
    held = {n: f for n, f in PUBLIC.items() if hasattr(module, n)}
    left = {n.removesuffix("_f32") for n in PUBLIC if n not in held}
    require(left <= CTYPES_ONLY, f"pyo3 lacks {sorted(left - CTYPES_ONLY)}")
    return held


# Sample scalar values by parameter name; other scalars are 0.5.
SCALARS = {
    "ratio": 2.0,
    "level": 80.0,
    "total": 70.0,
    "background": 60.0,
    "temperature": 293.15,
    "pressure": 101325.0,
    "speed": 343.0,
    "frequency": 1000.0,
    "fraction": 3,
    "index": 2,
    "first_index": -5,
    "order": 2,
    "sample_rate": 48000.0,
    "reference": 2e-5,
    "leq": 80.0,
    "duration": 8.0,
    "percent": 10.0,
    "range": 1,
    "start_db": -5.0,
    "end_db": -15.0,
    "early_time": 0.05,
    "time_constant": 0.125,
    "reference_duration": 8.0,
    "criterion_level": 85.0,
    "criterion_duration": 8.0,
    "exchange_rate": 3.0,
    "threshold": 80.0,
    "dose": 50.0,
    "weighting": 0,
    "surface_mass": 10.0,
    "impedance": 415.0,
    "limit_angle": 1.4,
    "thickness": 0.01,
    "young_modulus": 7e10,
    "density": 2700.0,
    "poisson_ratio": 0.33,
    "volume": 200.0,
    "absorption_area": 40.0,
    "attenuation": 0.0,
    "surface_area": 220.0,
    "mean_coefficient": 0.2,
    "reverberation_time": 0.8,
    "directivity": 2.0,
    "room_constant": 50.0,
    "power_level": 90.0,
    "distance": 3.0,
    "area": 220.0,
    "edge_length": 60.0,
    "vapour_fraction": 0.01,
}
IMPULSE = [math.exp(-k / 400.0) * math.cos(k) for k in range(2400)]
ARRAYS = {
    "levels": [60.0, 70.0, 80.0],
    "durations": [1.0, 2.0, 5.0],
    "pressures": [math.sin(k / 7.0) for k in range(480)],
    "impulse": IMPULSE,
    "areas": [10.0, 20.0, 30.0],
    "coefficients": [0.1, 0.2, 0.3],
    "lengths": [5.0, 4.0, 3.0],
    "orders": [1, 0, 1],
    "sos": [1.0, 0.5, 0.0, 1.0, -0.2, 0.0],
    "band_levels": [60.0] * 10,
    "input": [math.sin(k / 3.0) for k in range(64)],
}
BUFFERS = {"m", "s", "t"}


def kinds(name: str) -> list[tuple[str, str]]:
    """Return (parameter, kind) pairs of a ctypes function in order (no output pointer)."""
    found = [kind for kind in PROTOTYPES[name].split() if not kind.startswith(">")]
    return list(zip(PARAMETERS[name].split(), found, strict=True))


def buffer_length(name: str, param: str) -> int:
    """Return the item count of a writable buffer argument."""
    if param == "state":
        return 2
    if param == "sos":
        return 6 * 8
    if name == "weighted_band_levels":
        return len(ARRAYS["band_levels"])
    if name == "sos_filter":
        return len(ARRAYS["input"])
    if name == "exponential_mean_squares":
        return len(ARRAYS["pressures"])
    return len(IMPULSE)


def sample(name: str, *, single: bool, view: bool) -> list[object]:
    """Return fresh sample arguments: arrays as array.array, or memoryview of one."""
    code = "f" if single else "d"
    args: list[object] = []
    for param, kind in kinds(name):
        if kind in BUFFERS:
            value: object = array.array(code, [0.0] * buffer_length(name, param))
        elif kind == "U":
            value = array.array("I", ARRAYS[param])
        elif kind in {"a", "c", "S"}:
            value = array.array(code, ARRAYS[param])
        else:
            args.append(SCALARS.get(param, 0.5))
            continue
        args.append(memoryview(value) if view else value)
    return args


def canon(value: object) -> object:
    """Return a value in a form whose equality is equality in bits."""
    if isinstance(value, float):
        return struct.pack("d", value)
    if isinstance(value, (array.array, memoryview)):
        return bytes(value)
    if hasattr(value, "centre"):
        return tuple(struct.pack("d", getattr(value, f)) for f in ("lower", "centre", "upper"))
    return value


# The exception classes that a ctypes or pyo3 call can raise for incorrect input.
RAISED = (
    AcousticsError,
    ctypes.ArgumentError,
    TypeError,
    ValueError,
    BufferError,
    ArithmeticError,
    RuntimeError,
    LookupError,
    AttributeError,
)


def outcome(func: Callable[..., object], args: list[object]) -> tuple[object, ...]:
    """Return the result and buffers after the call, or the class, message and status raised."""
    try:
        result = func(*args)
    except RAISED as error:
        status = getattr(error, "status", None)
        return ("raise", type(error).__name__, str(error), status)
    buffers = [canon(a) for a in args if isinstance(a, (array.array, memoryview))]
    return ("ok", canon(result), buffers)


def test_every_public_function_has_the_same_signature() -> None:
    """Scenario: every public function has the same signature."""
    module = native()
    for name, func in shared(module).items():
        require(hasattr(module, name), f"{name} exists")
        want = [(p.name, p.kind, p.default) for p in inspect.signature(func).parameters.values()]
        got = inspect.signature(getattr(module, name)).parameters.values()
        require([(p.name, p.kind, p.default) for p in got] == want, f"{name} signature")


def test_f64_and_f32_forms_exist() -> None:
    """Scenario: f64 and f32 forms exist."""
    module = native()
    for name in PARAMETERS:
        require(name in PUBLIC and f"{name}_f32" in PUBLIC, f"{name} ctypes forms")
        if name in CTYPES_ONLY:
            continue
        require(callable(getattr(module, name, None)), f"{name} pyo3")
        require(callable(getattr(module, f"{name}_f32", None)), f"{name}_f32 pyo3")


def bad_inputs(name: str, *, single: bool) -> list[list[object]]:
    """Return argument lists with one incorrect array or buffer argument each."""
    cases = []
    code = "f" if single else "d"
    for position, (_, kind) in enumerate(kinds(name)):
        if kind in {"r", "i", "u"}:
            continue
        wide = memoryview(array.array(code, [1.0] * 16))[::2]
        for bad in (
            [],
            ["x"],
            [1.0],
            wide,
            b"\x00" * 16,
            array.array("i", [1, 2, 3, 4]),
            7,
        ):
            args = sample(name, single=single, view=False)
            args[position] = bad
            cases.append(args)
    return cases


def test_incorrect_input_raises_the_same_error() -> None:
    """Scenario: incorrect input raises the same error."""
    module = native()
    for name, func in shared(module).items():
        single = name.endswith("_f32")
        base = name.removesuffix("_f32")
        cases = bad_inputs(base, single=single) + bad_inputs(base, single=single)[:0]
        for args in cases:
            again = bad_inputs(base, single=single)[cases.index(args)]
            want = outcome(func, args)
            got = outcome(getattr(module, name), again)
            require(got == want, f"{name} {again!r}: {got!r} != {want!r}")


def test_buffer_inputs_give_equal_results() -> None:
    """Scenario: buffer inputs give equal results."""
    module = native()
    for name, func in shared(module).items():
        single = name.endswith("_f32")
        base = name.removesuffix("_f32")
        for view in (False, True):
            want = outcome(func, sample(base, single=single, view=view))
            got = outcome(getattr(module, name), sample(base, single=single, view=view))
            require(got == want, f"{name} view={view}: {got!r} != {want!r}")


def test_no_numpy_crate_and_no_unsafe_code() -> None:
    """Scenario: no numpy crate and no unsafe code."""
    manifest = (PYO3 / "Cargo.toml").read_text(encoding="utf-8")
    require(
        re.search(r"^\s*numpy\s*=", manifest, re.MULTILINE) is None,
        "no numpy crate",
    )
    for path in sorted((PYO3 / "src").rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        require(re.search(r"\bunsafe\b", text) is None, f"no unsafe in {path.name}")


def test_gil_is_released_around_pure_math() -> None:
    """Scenario: GIL is released around pure math."""
    text = (PYO3 / "src/functions.rs").read_text(encoding="utf-8")
    blocks = re.split(r"\n(?=(?:py_fn|scalar_fn|array_fn|pair_fn)!\()", text)
    defined = 0
    for block in blocks[1:]:
        head = block.split("(", 2)[1].split(",")[0].strip()
        defined += 1
        if block.startswith("py_fn!("):
            require(".detach(" in block, f"{head} runs inside detach")
    for helper in ("scalar_fn", "array_fn", "pair_fn"):
        body = text.split(f"macro_rules! {helper}", 1)[1].split("\n}\n", 1)[0]
        require(".detach(" in body, f"{helper} runs inside detach")
    require(
        defined == len(PARAMETERS) - len(CTYPES_ONLY),
        f"{defined} definitions for {len(PARAMETERS) - len(CTYPES_ONLY)} functions",
    )
