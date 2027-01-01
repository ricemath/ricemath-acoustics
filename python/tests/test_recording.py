# Copyright (c) 2026 Kevin J. Rice
"""Replay the recording and loudness reference rows, and check the C header coverage."""

from __future__ import annotations

import math
import re
from array import array
from itertools import chain
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathacoustics as ra

if TYPE_CHECKING:
    from collections.abc import Callable
import pytest

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "tests" / "data"
HEADER = ROOT / "capi" / "include" / "ricemath_acoustics.h"
# Names of the C header that this package does not offer, each with its reason.
EXCEPTIONS: dict[str, str] = {
    "error_kind": "the error classes of the package give the kind",
    "error_kind_name": "the error classes of the package give the kind name",
    "version": "the module attribute __version__ gives the version",
}
# Forms with an uncertainty are bound by operands (see test_uncertain.py), except these two
# functions, which have a plain C name of their own.
UNCERTAIN_SUFFIXES = ("_u", "_propagate")
OWN_NAME = {"calibration_level_u", "loudness_from_power_u"}


def rows(name: str) -> list[tuple[str, list[str], float]]:
    """Return (function, args, oracle) of each row of a reference file, read in place."""
    out = []
    for line in (DATA / name).read_text().splitlines():
        if line.startswith(("#", "function\t")):
            continue
        fields = line.split("\t")
        out.append((fields[0], fields[1].split(";"), float(fields[2])))
    return out


MIN_LOUDNESS_ROWS = 90
MIN_RECORDING_ROWS = 100
SINGLE_TOLERANCE = 1e-5
SEGMENT_LENGTH_8K = 800


def check(ok: object, message: str = "check failed") -> None:
    """Raise AssertionError with `message` when `ok` is false."""
    if not ok:
        raise AssertionError(message)


def near(got: float, want: float, k: float = 1e-9) -> bool:
    """Return whether |got - want| <= k max(1, |want|)."""
    return abs(got - want) <= k * max(1.0, abs(want))


def numbers(text: list[str] | str) -> list[float]:
    """Parse a colon list or a list of fields."""
    return [float(v) for v in (text.split(":") if isinstance(text, str) else text)]


def channels(fs: float, count: int, freq: float, amps: list, gains: list) -> list[list[float]]:
    """Make the synthetic planar channels of the generator."""
    seg = ra.segment_length(fs)
    return [
        [
            amps[c] * gains[i // seg] * math.sin(math.tau * (freq + 137.0 * c) * i / fs)
            for i in range(seg * len(gains))
        ]
        for c in range(count)
    ]


def weights_of(layout: int) -> list[float]:
    """Return the channel weights of a layout."""
    w = array("d", [0.0] * 6)
    return list(w[: ra.channel_weights(layout, w)])


def segments_of(a: list[str]) -> tuple[float, int, array]:
    """Return fs, layout and the segment powers of a synthetic programme."""
    fs, layout = float(a[0]), int(float(a[1]))
    w = weights_of(layout)
    chans = channels(fs, len(w), float(a[2]), numbers(a[3]), numbers(a[4]))
    frames = len(chans[0])
    flat = array("d", chain.from_iterable(chans))
    state = array("d", [0.0] * (4 * len(w)))
    out = array("d", [0.0] * (frames // ra.segment_length(fs) + 1))
    count = ra.segment_powers(flat, frames, len(w), array("d", w), fs, state, out)
    return fs, layout, out[:count]


def band_row(name: str, a: list[float]) -> float:
    """Run a band row: fraction;index;order;fs;calibration;reference;samples."""
    order = int(a[2])
    sos = array("d", [0.0] * (6 * order))
    state = array("d", [0.0] * (2 * order))
    samples = array("d", a[6:])
    out = array("d", [0.0])
    if name == "band_bank_accumulate":
        ra.band_bank_design(int(a[0]), int(a[1]), order, a[3], sos)
        ra.band_bank_accumulate(order, list(sos), state, samples, a[4], out)
    else:
        ra.recording_band_levels(
            int(a[0]),
            int(a[1]),
            order,
            samples,
            a[3],
            a[4],
            a[5],
            sos,
            state,
            out,
        )
    return out[0]


def total_row(name: str, a: list[float]) -> float:
    """Run a Z-weighted row (see the Rust test of the recording module)."""
    sos, state = array("d", [0.0] * 18), array("d", [0.0] * 6)
    if name == "weighted_energy_accumulate":
        energy = array("d", [0.0])
        ra.weighted_energy_accumulate([], array("d"), array("d", a[1:]), a[0], energy)
        return energy[0]
    if name == "recording_total_level":
        samples = array("d", a[3:])
        return ra.recording_total_level(2, samples, a[0], a[1], a[2], sos, state)
    samples = array("d", a[4:])
    out = array("d", [0.0] * len(samples))
    ra.recording_level_series(2, samples, a[0], a[1], a[3], a[2], sos, state, out)
    return out[-1]


def _series(kind: str, a: list[str]) -> float:
    """Run a windowed, momentary or short-term series row; return the chosen value."""
    out = array("d", [0.0] * 64)
    if kind == "windowed_loudness":
        ra.windowed_loudness(array("d", numbers(a[2:])), int(float(a[0])), out)
        return out[int(float(a[1]))]
    run = getattr(ra, kind)
    run(array("d", numbers(a[1:])), out)
    return out[int(float(a[0]))]


def _k_row(a: list[str]) -> float:
    """Run a k_weighting_design row."""
    k = array("d", [0.0] * 12)
    ra.k_weighting_design(float(a[0]), k)
    return k[6 * int(float(a[1])) + int(float(a[2]))]


def _programme_row(a: list[str]) -> float:
    """Run a programme_loudness row."""
    fs, layout, _ = segments_of(a)
    chans = channels(
        fs,
        len(weights_of(layout)),
        float(a[2]),
        numbers(a[3]),
        numbers(a[4]),
    )
    flat = array("d", chain.from_iterable(chans))
    return ra.programme_loudness(
        layout,
        flat,
        len(chans[0]),
        fs,
        array("d", [0.0] * 64),
    )


_SERIES = (
    "windowed_loudness",
    "momentary_loudness_series",
    "short_term_loudness_series",
)
_LOUDNESS_ROWS = {
    "channel_weights": lambda a: weights_of(int(float(a[0])))[int(float(a[1]))],
    "segment_length": lambda a: float(ra.segment_length(float(a[0]))),
    "k_weighting_design": _k_row,
    "segment_powers": lambda a: segments_of(a)[2][int(float(a[5]))],
    "programme_loudness": _programme_row,
    "loudness_from_power": lambda a: ra.loudness_from_power(float(a[0])),
    "loudness_from_power_u": lambda a: ra.loudness_from_power_u(
        float(a[0]),
        float(a[1]),
    ),
}


def loudness_row(name: str, a: list[str]) -> float:
    """Run a loudness row."""
    if name in _SERIES:
        return _series(name, a)
    if name in _LOUDNESS_ROWS:
        return _LOUDNESS_ROWS[name](a)
    return ra.integrated_loudness(array("d", numbers(a)))


def test_loudness_rows_replay() -> None:
    """Given the loudness rows, when replayed, then each matches the oracle to 1e-9."""
    data = rows("loudness.tsv")
    check(len(data) > MIN_LOUDNESS_ROWS)
    for name, args, want in data:
        got = loudness_row(name, args)
        check(near(got, want), f"{name} {args[:3]}: got {got}, want {want}")


def test_recording_rows_replay() -> None:
    """Given the recording rows, when replayed, then each matches the oracle."""
    data = rows("recording.tsv")
    check(len(data) > MIN_RECORDING_ROWS)
    for name, args, want in data:
        a = [float(v) for v in args]
        if name == "band_bank_design":
            sos = array("d", [0.0] * 6 * int(a[2]))
            ra.band_bank_design(int(a[0]), int(a[1]), int(a[2]), a[3], sos)
            got, k = sos[6 * int(a[4]) + int(a[5])], 1e-12
        elif name in {"band_bank_accumulate", "recording_band_levels"}:
            got, k = band_row(name, a), 1e-9
        elif name == "band_bank_levels":
            out = array("d", [0.0])
            ra.band_bank_levels([a[0]], int(a[1]), a[2], out)
            got, k = out[0], 1e-9
        elif name == "calibration_factor":
            got, k = ra.calibration_factor(a[1:], a[0]), 1e-9
        elif name == "calibration_level_u":
            got, k = ra.calibration_level_u(a[0], a[1]), 1e-9
        elif name == "highest_band_index":
            got, k = float(ra.highest_band_index(int(a[0]), a[1])), 1e-9
        else:
            got, k = total_row(name, a), 1e-9
        check(near(got, want, k), f"{name} {args[:4]}: got {got}, want {want}")


def test_single_precision_forms_run() -> None:
    """Given the f32 forms, when called with valid input, then they return near the f64 value."""
    check(abs(ra.loudness_from_power_f32(0.5) - ra.loudness_from_power(0.5)) < SINGLE_TOLERANCE)
    check(ra.segment_length_f32(8000.0) == SEGMENT_LENGTH_8K)
    check(ra.highest_band_index_f32(1, 22050.0) == ra.highest_band_index(1, 22050.0))


@pytest.mark.parametrize(
    "call",
    [
        lambda: ra.loudness_from_power(-1.0),
        lambda: ra.segment_length(0.0),
        lambda: ra.integrated_loudness([]),
        lambda: ra.calibration_factor([0.0, 0.0], 1.0),
        lambda: ra.highest_band_index(0, 48000.0),
        lambda: ra.band_bank_levels([1.0], 0, 1.0, array("d", [0.0])),
        lambda: ra.channel_weights(99, array("d", [0.0] * 6)),
        lambda: ra.k_weighting_design(48000.0, array("d", [0.0])),
        lambda: ra.calibration_level_u(-1.0, 0.1),
    ],
)
def test_invalid_input_raises_the_package_error(call: Callable[[], object]) -> None:
    """Given invalid input, when a new function is called, then the package error is raised."""
    with pytest.raises(ra.AcousticsError):
        call()


def header_names() -> set[str]:
    """Return the C names of the header without the prefix and without `_f32`."""
    text = HEADER.read_text()
    found = re.findall(r"\brm_acoustics_(\w+)\(", text)
    # The forms of this language come with its own task. Only exclude a form with a plain sibling.
    return {
        n.removesuffix("_f32")
        for n in found
        if not any(n.endswith(s) and n.removesuffix(s) in found for s in ("_ratio", "_i64"))
    }


def missing_names(namespace: object) -> list[str]:
    """Return the header names that a namespace lacks (a plain and an `_f32` form)."""
    missing = []
    for name in sorted(header_names()):
        if name in EXCEPTIONS or (name.endswith(UNCERTAIN_SUFFIXES) and name not in OWN_NAME):
            continue
        missing.extend(
            form for form in (name, name + "_f32") if not callable(getattr(namespace, form, None))
        )
    return missing


def test_every_header_function_is_in_the_package() -> None:
    """Given the C header, when the package is read, then no function is missing."""
    check(not missing_names(ra))


def test_coverage_fails_and_names_a_function_that_is_missing() -> None:
    """Given a copy of the package without a function, when checked, then the test names it."""

    class Without:
        """A view of the package that hides one function."""

        def __getattr__(self, name: str) -> object:
            if name == "segment_powers":
                raise AttributeError(name)
            return getattr(ra, name)

    check(missing_names(Without()) == ["segment_powers"])
