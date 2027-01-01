# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture through the public Python API with identical bits."""

from __future__ import annotations

import importlib.util
import os
import re
import struct
import sys
from array import array
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathacoustics as ra
import pytest

if TYPE_CHECKING:
    from types import ModuleType

MAX_DIFFERENCES = 10
FRESH_VALUES = 20
FRESH_ERRORS = 5
ROOT = Path(__file__).resolve().parents[2]
# Entries describe the native flat order and integer positions, independently of the binding.
# [] consumes the tail; ^ introduces a count for two arrays; :3 consumes a fixed triple.
FUNCTIONS = {
    "db_from_power_ratio": ("ratio", ()),
    "db_from_amplitude_ratio": ("ratio", ()),
    "power_ratio_from_db": ("level", ()),
    "amplitude_ratio_from_db": ("level", ()),
    "db_sum": ("levels[]", ()),
    "db_mean": ("levels[]", ()),
    "db_difference": ("total background", ()),
    "speed_of_sound_air": ("temperature", ()),
    "air_density": ("temperature pressure", ()),
    "characteristic_impedance_air": ("temperature pressure", ()),
    "wavelength": ("speed frequency", ()),
    "mass_law_normal": ("surface_mass frequency impedance", ()),
    "mass_law_diffuse": ("surface_mass frequency impedance limit_angle", ()),
    "critical_frequency": ("speed thickness young_modulus density poisson_ratio", ()),
    "exact_centre_frequency": ("fraction index", (0, 1)),
    "band_edges": ("fraction index", (0, 1)),
    "band_index": ("fraction frequency", (0,)),
    "a_weighting": ("frequency", ()),
    "c_weighting": ("frequency", ()),
    "frequency_weighting": ("weighting frequency", (0,)),
    "equivalent_level": ("reference pressures[]", ()),
    "exposure_level": ("sample_rate reference pressures[]", ()),
    "exposure_level_from_leq": ("leq duration", ()),
    "exceedance_level": ("percent levels[]", ()),
    "absorption_area": ("^ areas[] coefficients[]", (0,)),
    "mean_absorption_coefficient": ("^ areas[] coefficients[]", (0,)),
    "sabine_reverberation_time": ("volume absorption_area speed attenuation", ()),
    "eyring_reverberation_time": (
        "volume surface_area mean_coefficient speed attenuation",
        (),
    ),
    "millington_reverberation_time": (
        "volume speed attenuation ^ areas[] coefficients[]",
        (3,),
    ),
    "schroeder_decay": ("impulse[]", ()),
    "decay_time": ("sample_rate range impulse[]", (1,)),
    "decay_time_between": ("sample_rate start_db end_db impulse[]", ()),
    "clarity": ("sample_rate early_time impulse[]", ()),
    "definition": ("sample_rate early_time impulse[]", ()),
    "centre_time": ("sample_rate impulse[]", ()),
    "molar_mass_humid_air": ("vapour_fraction", ()),
    "heat_capacity_ratio_humid_air": ("vapour_fraction", ()),
    "speed_of_sound_humid_air": ("temperature vapour_fraction", ()),
    "humid_air_density": ("temperature pressure vapour_fraction", ()),
    "band_filter": ("fraction index order sample_rate", (0, 1, 2)),
    "exponential_mean_squares": ("sample_rate time_constant pressures[]", ()),
    "max_time_weighted_level": ("sample_rate time_constant reference pressures[]", ()),
    "peak_level": ("reference pressures[]", ()),
    "daily_exposure_level": ("reference_duration ^ levels[] durations[]", (1,)),
    "noise_dose": (
        "criterion_level criterion_duration exchange_rate threshold ^ levels[] durations[]",
        (4,),
    ),
    "allowed_duration": ("level criterion_level criterion_duration exchange_rate", ()),
    "dose_to_twa": ("dose criterion_level exchange_rate", ()),
    "sabine_absorption_area": ("volume reverberation_time speed attenuation", ()),
    "eyring_mean_coefficient": (
        "volume surface_area reverberation_time speed attenuation",
        (),
    ),
    "room_constant": ("absorption_area mean_coefficient", ()),
    "critical_distance": ("directivity room_constant", ()),
    "direct_reverberant_level": ("power_level directivity distance room_constant", ()),
    "schroeder_frequency": ("reverberation_time volume speed", ()),
    "rectangular_mode_frequency": ("speed lengths:3 orders:3", (4, 5, 6)),
    "mode_count": ("volume area edge_length frequency speed", ()),
    "modal_density": ("volume area edge_length frequency speed", ()),
    "mean_free_path": ("volume area", ()),
    "fitzroy_reverberation_time": ("volume speed areas:3 coefficients:3", ()),
    "weighting_filter": ("weighting sample_rate", (0,)),
    "sos_response_db": ("frequency sample_rate sos[]", ()),
    "sos_filter": ("sos/6 state[] input[]", (0,)),
    "weighted_band_levels": ("weighting fraction first_index band_levels[]", (0, 1, 2)),
    "weighted_total_level": ("weighting fraction first_index band_levels[]", (0, 1, 2)),
}


def withdrawn_names() -> set[str]:
    """Read the names that docs/withdrawn.txt closes; their rows are not replayed."""
    lines = (ROOT / "docs/withdrawn.txt").read_text(encoding="utf-8").splitlines()
    return {line.split("\t")[0] for line in lines if line.strip() and not line.startswith("#")}


def require(condition: object, message: str) -> None:
    """Fail with a contract diagnostic, including in optimized Python runs."""
    if not condition:
        pytest.fail(message)


def function_names() -> list[str]:
    """Read the Rust runner's independently numbered function catalog."""
    source = (ROOT / "wasm/src/lib.rs").read_text(encoding="utf-8")
    catalog = re.search(r"pub const FUNCTION_NAMES:.*?\];", source, re.DOTALL)
    if catalog is None:
        pytest.fail("Rust FUNCTION_NAMES catalog missing")
    names = re.findall(r'c"(\w+)"', catalog[0])
    require(names, "Rust FUNCTION_NAMES catalog empty")
    return names


def decode_bits(field: str) -> list[float]:
    """Decode the runner's f64 hex, including f32 values widened to f64."""
    return (
        [] if field == "-" else [struct.unpack(">d", bytes.fromhex(h))[0] for h in field.split(",")]
    )


def result_bits(values: list[float]) -> str:
    """Encode widened results without losing signed zero or nonfinite bits."""
    return ",".join(struct.pack(">d", v).hex() for v in values) or "-"


@dataclass(frozen=True)
class Row:
    """One native call, with its expected outcome and optional buffer capacities."""

    precision: str
    name: str
    case: str
    arguments: str
    results: str
    status: int
    detail: str
    capacities: tuple[int, ...]


def decode_line(line: str, names: list[str]) -> Row:
    """Decode one R line for replay and the thread tests."""
    fields = line.split("\t")
    require(len(fields) in (8, 9), f"Invalid R field count: {len(fields)}")
    _, precision, ident, case, arguments, results, status, detail, *capacity = fields
    require(precision in {"f32", "f64"}, f"Invalid precision: {precision}")
    number = int(ident)
    require(0 <= number < len(names), f"Unknown function id: {ident}")
    return Row(
        precision,
        names[number],
        case,
        arguments,
        results,
        int(status),
        detail,
        tuple(map(int, capacity[0].split(","))) if capacity and capacity[0] else (),
    )


def fixture_rows() -> tuple[list[Row], int]:
    """Require the gate-provided native results and exactly one final END count."""
    path = os.environ.get("RICEMATH_ACOUSTICS_RESULTS")
    if not path:
        pytest.fail(
            "RICEMATH_ACOUSTICS_RESULTS must name the native fixture_results.tsv",
        )
    names = function_names()
    rows = []
    end = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if line.startswith("R\t"):
            require(end is None, "R line follows END")
            rows.append(decode_line(line, names))
        elif line.startswith("END "):
            require(end is None, "Duplicate END")
            end = int(line[4:])
        else:
            require(not line.strip(), f"Unexpected fixture line: {line[:80]}")
    if end is None:
        pytest.fail("Missing END count")
    require(rows, "Native fixture results contain no R lines")
    return rows, end


def arguments(row: Row) -> dict[str, object]:
    """Restore public keyword arguments and caller-owned buffers from a flat call."""
    layout, integers = FUNCTIONS[row.name]
    flat = decode_bits(row.arguments)
    for position in integers:
        flat[position] = int(flat[position])
    code = "f" if row.precision == "f32" else "d"
    kwargs = {}
    offset, count = 0, None
    for parameter in layout.split():
        if parameter == "^":
            count = int(flat[offset])
            offset += 1
        elif parameter.endswith("[]"):
            size = len(flat) - offset if count is None else count
            kwargs[parameter[:-2]] = flat[offset : offset + size]
            offset += size
        elif parameter.endswith(":3"):
            kwargs[parameter[:-2]] = flat[offset : offset + 3]
            offset += 3
        elif parameter == "sos/6":
            count = int(flat[offset])
            kwargs["sos"] = flat[offset + 1 : offset + 1 + count * 6]
            offset += 1 + count * 6
            kwargs["state"] = array(code, flat[offset : offset + count * 2])
            offset += count * 2
            kwargs["input"] = flat[offset:]
            state_count = row.capacities[1] if len(row.capacities) > 1 else count
            state = kwargs["state"]
            kwargs["state"] = array(
                code,
                [*state, *([0.0] * (state_count * 2))][: state_count * 2],
            )
            break
        else:
            kwargs[parameter] = flat[offset]
            offset += 1
    defaults = {
        "schroeder_decay": len(kwargs.get("impulse", [])),
        "exponential_mean_squares": len(kwargs.get("pressures", [])),
        "weighted_band_levels": len(kwargs.get("band_levels", [])),
        "sos_filter": len(kwargs.get("input", [])),
        "band_filter": 4,
        "weighting_filter": 3,
    }
    if row.name in defaults:
        size = row.capacities[0] if row.capacities else defaults[row.name]
        sections = row.name in {"band_filter", "weighting_filter"}
        kwargs["sos" if sections else "out"] = array(
            code,
            [0.0] * size * (6 if sections else 1),
        )
    if row.name in {"decay_time", "decay_time_between"}:
        kwargs["scratch"] = array(code, [0.0] * len(kwargs["impulse"]))
    return kwargs


def call_row(row: Row, api: ModuleType = ra) -> tuple[int, str, str]:
    """Call a public binding of `api` and return status, detail field and widened result bits."""
    kwargs = arguments(row)
    function = getattr(api, row.name + ("_f32" if row.precision == "f32" else ""))
    try:
        result = function(**kwargs)
    except api.AcousticsError as error:
        return error.status, error.name or "-", "-"
    if isinstance(result, api.Band):
        values = [result.lower, result.centre, result.upper]
    elif row.name in {"band_filter", "weighting_filter"}:
        sos = kwargs["sos"]
        if not isinstance(sos, array):
            pytest.fail("Filter replay requires an SOS output array")
        values = list(sos[: int(result) * 6])
    elif row.name == "sos_filter":
        out, state = kwargs["out"], kwargs["state"]
        if not isinstance(out, array) or not isinstance(state, array):
            pytest.fail("SOS filter replay requires output and state arrays")
        values = [*out, *state]
    elif isinstance(result, array):
        values = list(result)
    else:
        values = [float(result)]
    return 0, "-", result_bits(values)


def compare_row(row: Row, api: ModuleType = ra) -> str | None:
    """Compare one call; return a diagnostic only when its outcome differs."""
    expected = row.status, row.detail, row.results
    actual = call_row(row, api)
    if actual != expected:
        return f"{row.case} {row.precision} {row.name}: want {expected}; got {actual}"
    return None


def test_missing_results_variable_fails() -> None:
    """Given no results path, when rows are read, then the failure names the variable."""
    saved = os.environ.pop("RICEMATH_ACOUSTICS_RESULTS", None)
    try:
        with pytest.raises(pytest.fail.Exception, match="RICEMATH_ACOUSTICS_RESULTS"):
            fixture_rows()
    finally:
        if saved is not None:
            os.environ["RICEMATH_ACOUSTICS_RESULTS"] = saved


def pyo3_module() -> ModuleType:
    """Return the compiled module in use, or the build that RICEMATH_ACOUSTICS_PYO3 names."""
    name = "pyrmathacoustics._native_pyo3"
    if name in sys.modules:
        return sys.modules[name]
    path = os.environ.get("RICEMATH_ACOUSTICS_PYO3")
    if not path:
        pytest.skip("the pyo3 module is not built (set RICEMATH_ACOUSTICS_PYO3)")
    spec = importlib.util.spec_from_file_location(name, path)
    require(spec is not None and spec.loader is not None, f"no module spec for {path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def replay(api: ModuleType, precisions: set[str]) -> None:
    """Replay every R row of the given precisions through `api`; fail on any difference."""
    rows, _ = fixture_rows()
    closed = withdrawn_names()
    rows = [row for row in rows if row.precision in precisions and row.name not in closed]
    require(rows, f"no R rows for {sorted(precisions)}")
    differences = []
    count = 0
    for row in rows:
        difference = compare_row(row, api)
        if difference is not None:
            count += 1
            if len(differences) < MAX_DIFFERENCES:
                differences.append(difference)
    require(not count, f"{count} differences (first ten):\n" + "\n".join(differences))


def test_fixture_rows_replay() -> None:
    """Given native R rows, when replayed, then match every status, detail and result bit."""
    replay(ra, {"f32", "f64"})


@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_fixture_rows_replay_through_pyo3(precision: str) -> None:
    """Given the pyo3 module, when one precision replays through it, then the bits are equal."""
    replay(pyo3_module(), {precision})


def test_every_function_covered() -> None:
    """Given native results, when checked, then cover the catalog and match END's count."""
    rows, end = fixture_rows()
    names = set(function_names())
    require(
        names == set(FUNCTIONS),
        "Replay table differs from the Rust function catalog",
    )
    require(len(rows) == end, f"R count {len(rows)} differs from END {end}")
    replayed = names - withdrawn_names()
    for precision in ("f32", "f64"):
        require(
            {row.name for row in rows if row.precision == precision} - withdrawn_names()
            == replayed,
            "Replay contract mismatch",
        )
        for name in names:
            require(
                callable(getattr(ra, name + ("_f32" if precision == "f32" else ""))),
                "Replay contract mismatch",
            )


def test_fresh_binding_coverage() -> None:
    """Require fresh values and errors for every open function in both precisions."""
    rows, _ = fixture_rows()
    names = set(function_names()[:63]) - withdrawn_names()
    for precision in ("f32", "f64"):
        for name in names:
            values = [
                row
                for row in rows
                if row.precision == precision and row.name == name and row.case.startswith("fresh:")
            ]
            errors = [
                row
                for row in rows
                if row.precision == precision
                and row.name == name
                and row.case.startswith("fresh-bad:")
            ]
            require(len(values) >= FRESH_VALUES, f"{precision} {name}: missing fresh values")
            require(len(errors) == FRESH_ERRORS, f"{precision} {name}: missing fresh errors")
