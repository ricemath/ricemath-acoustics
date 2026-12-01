"""Write the fixtures of ricemath-acoustics and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy and the package
acoustics), about one minute:

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has one, or when an input error row is not an error.
"""

import argparse
import hashlib
import importlib.util
import math
import pathlib
import platform
import types
from collections.abc import Callable
from dataclasses import dataclass, field

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
DIGITS = 60
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "variant", "args", "error", "o", "o_dec", "scale", "k", "x"]
NAN, INF = float("nan"), float("inf")
# T::PI * T::HALF of the type of the file being written (the rule of limit_angle).
TYPE_PI = {"half": math.pi / 2}


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mp.mp.dps = DIGITS
F = _load("formulas")
M = _load("mirror")
S_TOL = mp.mpf(10) ** -35

Args = list[float]
Oracle = Callable[[str, list[mp.mpf]], mp.mpf]
Check = Callable[[str, Args], str | None]


# ---- input rules -----------------------------------------------------------------------------


def finite(v: float) -> bool:
    """Return True for a finite value."""
    return math.isfinite(v)


def positive(v: float) -> bool:
    """Return True for a finite value above 0."""
    return finite(v) and v > 0


def non_negative(v: float) -> bool:
    """Return True for a finite value at least 0."""
    return finite(v) and v >= 0


def unit(v: float) -> bool:
    """Return True for a finite value in [0, 1]."""
    return finite(v) and 0 <= v <= 1


def first_bad(pairs: list[tuple[str, bool]]) -> str | None:
    """Return the name of the first argument whose rule fails."""
    return next((name for name, ok in pairs if not ok), None)


def slice_ok(values: Args) -> bool:
    """Return True for a slice that is not empty and holds only finite values."""
    return len(values) > 0 and all(finite(v) for v in values)


def check_signal(a: Args, rest: list[tuple[str, bool]]) -> str | None:
    """Return the first bad argument of a decay or clarity row (impulse first)."""
    return first_bad([("impulse", int(a[3]) > 0), *rest])


def check_room(kind: str, a: Args) -> str | None:
    """Return the first bad argument of a room row."""
    if kind in {"area", "mean"}:
        n = len(a) // 2
        s, al = a[:n], a[n:]
        return first_bad([("areas", slice_ok(s) and all(v >= 0 for v in s)),
                          ("coefficients", slice_ok(al) and all(unit(v) for v in al))])
    if kind == "sabine":
        return first_bad([("volume", positive(a[0])), ("absorption_area", non_negative(a[1])),
                          ("speed", positive(a[2])), ("attenuation", non_negative(a[3]))])
    if kind == "eyring":
        return first_bad([("volume", positive(a[0])), ("surface_area", positive(a[1])),
                          ("mean_coefficient", unit(a[2])), ("speed", positive(a[3])),
                          ("attenuation", non_negative(a[4]))])
    n = (len(a) - 3) // 2
    s, al = a[1 : 1 + n], a[1 + n : 1 + 2 * n]
    return first_bad([("volume", positive(a[0])),
                      ("areas", slice_ok(s) and all(v >= 0 for v in s)),
                      ("coefficients", slice_ok(al) and all(unit(v) for v in al)),
                      ("speed", positive(a[-2])), ("attenuation", non_negative(a[-1]))])


def check_partition(kind: str, a: Args) -> str | None:
    """Return the first bad argument of a partition row."""
    if kind == "critical":
        names = ["speed", "thickness", "young_modulus", "density"]
        return first_bad([*[(n, positive(v)) for n, v in zip(names, a, strict=False)],
                          ("poisson_ratio", finite(a[4]) and 0 <= a[4] < 1)])
    pairs = [(n, positive(v)) for n, v in zip(["surface_mass", "frequency", "impedance"], a,
                                              strict=False)]
    if kind == "diffuse":
        pairs.append(("limit_angle", finite(a[3]) and 0 < a[3] <= TYPE_PI["half"]))
    return first_bad(pairs)


# ---- the functions ---------------------------------------------------------------------------


@dataclass
class Spec:
    """One function of the plan: its oracle routes, input rule, scale kind and options."""

    o: Oracle
    s: Oracle | None
    check: Check
    scale: str = "mixed"
    small: str = "drop"
    xtol: float = 1e-6


def _one(fn: Callable[..., mp.mpf]) -> Oracle:
    return lambda _v, a: fn(*a)


def _signal_o(kind: str, *, route_s: bool) -> Oracle:
    cache: dict[tuple[mp.mpf, ...], list[mp.mpf]] = {}

    def curve(params: list[mp.mpf]) -> list[mp.mpf]:
        key = tuple(params)
        if key not in cache:
            tails = F.tail_sums_direct(params) if route_s else F.tail_sums_closed(params)
            cache[key] = F.edc(tails)
        return cache[key]

    def run(v: str, a: list[mp.mpf]) -> mp.mpf:
        params, rest = a[:4], a[4:]
        if kind == "edc":
            return curve(params)[int(rest[0])]
        if kind in {"decay_time", "decay_between"}:
            if kind == "decay_time":
                start, end = {"EarlyDecay": (0, -10), "T20": (-5, -25), "T30": (-5, -35)}[v]
            else:
                start, end = rest[1], rest[2]
            fit = F.decay_time_s if route_s else F.decay_time_o
            return fit(curve(params), rest[0], mp.mpf(start), mp.mpf(end))
        if kind == "centre_time":
            return (F.centre_time_s if route_s else F.centre_time_o)(params, rest[0])
        energies = F.energies_direct if route_s else F.energies_closed
        early, late = energies(params, rest[0], rest[1])
        if kind == "clarity":
            return F.clarity_from(early, late)
        if early + late == 0:
            raise F.NoValueError
        return early / (early + late)

    return run


def _room_o(kind: str, *, route_s: bool) -> Oracle:
    def run(_v: str, a: list[mp.mpf]) -> mp.mpf:
        time = F.reverb_time_s if route_s else F.reverb_time
        if kind in {"area", "mean"}:
            n = len(a) // 2
            area = mp.fsum(x * y for x, y in zip(a[:n], a[n:], strict=True))
            if kind == "area":
                return area
            total = mp.fsum(a[:n])
            if total == 0:
                raise F.NoValueError
            return area / total
        if kind == "sabine":
            return time(a[0], a[1], a[2], a[3])
        if kind == "eyring":
            return time(a[0], F.eyring_area(a[1], a[2], log1p=route_s), a[3], a[4])
        n = (len(a) - 3) // 2
        areas = [F.eyring_area(x, y, log1p=route_s)
                 for x, y in zip(a[1 : 1 + n], a[1 + n : 1 + 2 * n], strict=True)]
        total = mp.inf if any(mp.isinf(x) for x in areas) else mp.fsum(areas)
        return time(a[0], total, a[-2], a[-1])

    return run


def _levels_o(kind: str, *, route_s: bool) -> Oracle:
    def run(_v: str, a: list[mp.mpf]) -> mp.mpf:
        if kind == "leq":
            return (F.equivalent_level_s if route_s else F.equivalent_level_o)(a[:-1], a[-1])
        if kind == "sel":
            fn = F.exposure_level_s if route_s else F.exposure_level_o
            return fn(a[:-2], a[-2], a[-1])
        if kind == "from_leq":
            return a[0] + (10 * mp.ln(a[1]) / mp.ln(10) if route_s else 10 * mp.log10(a[1]))
        return (F.exceedance_s if route_s else F.exceedance_o)(a[:-1], a[-1])

    return run


def _band_o(field_name: str | None, *, route_s: bool) -> Oracle:
    def run(v: str, a: list[mp.mpf]) -> mp.mpf:
        fn = F.band_s if route_s else F.band_o
        return fn(int(a[0]), int(a[1]), field_name or v)

    return run


def _band_index_o(*, route_s: bool) -> Oracle:
    def run(_v: str, a: list[mp.mpf]) -> mp.mpf:
        fn = F.band_index_s if route_s else F.band_index_o
        return mp.mpf(fn(int(a[0]), a[1]))

    return run


def _weighting_o(name: str | None, *, route_s: bool) -> Oracle:
    def run(v: str, a: list[mp.mpf]) -> mp.mpf:
        return (F.weighting_s if route_s else F.weighting_o)(name or v, a[0])

    return run


def _check_args(names: list[str], rule: Callable[[float], bool]) -> Check:
    return lambda _v, a: first_bad([(n, rule(x)) for n, x in zip(names, a, strict=True)])


def _check_slice_then(name: str, tail: list[tuple[str, Callable[[float], bool]]]) -> Check:
    def run(_v: str, a: Args) -> str | None:
        k = len(tail)
        head, rest = a[: len(a) - k], a[len(a) - k :]
        return first_bad([(name, slice_ok(head)),
                          *[(n, rule(x)) for (n, rule), x in zip(tail, rest, strict=True)]])

    return run


def _check_bands(_v: str, a: Args) -> str | None:
    return first_bad([("fraction", a[0] >= 1)])


def _check_band_index(_v: str, a: Args) -> str | None:
    return first_bad([("fraction", a[0] >= 1), ("frequency", positive(a[1]))])


def _check_signal_rows(kind: str) -> Check:
    def run(_v: str, a: Args) -> str | None:
        rest = []
        if kind != "edc":
            rest.append(("sample_rate", positive(a[4])))
        if kind == "decay_between":
            rest += [("start_db", finite(a[5]) and a[5] <= 0),
                     ("end_db", finite(a[6]) and a[6] < a[5])]
        if kind in {"clarity", "definition"}:
            rest.append(("early_time", positive(a[5])))
        return check_signal(a, rest)

    return run


def _db_o(kind: str, factor: int, *, route_s: bool) -> Oracle:
    def run(_v: str, a: list[mp.mpf]) -> mp.mpf:
        if kind == "from_ratio":
            return (F.db_from_ratio_s if route_s else F.db_from_ratio_o)(a[0], factor)
        return (F.ratio_from_db_s if route_s else F.ratio_from_db_o)(a[0], factor)

    return run


def _db_set_o(kind: str, *, route_s: bool) -> Oracle:
    def run(_v: str, a: list[mp.mpf]) -> mp.mpf:
        total = F.db_sum_s(a) if route_s else F.db_sum_o(a)
        return total if kind == "sum" else total - 10 * mp.log10(len(a))

    return run


def _spec_pair(make: Callable[..., Oracle], *a: object) -> tuple[Oracle, Oracle]:
    return make(*a, route_s=False), make(*a, route_s=True)


def build_specs() -> dict[str, Spec]:
    """Return the specs of every function of the plan, in the order of the modules."""
    sp: dict[str, Spec] = {}
    for name, kind, factor in [("db_from_power_ratio", "from_ratio", 10),
                               ("db_from_amplitude_ratio", "from_ratio", 20),
                               ("power_ratio_from_db", "to_ratio", 10),
                               ("amplitude_ratio_from_db", "to_ratio", 20)]:
        o, s = _spec_pair(_db_o, kind, factor)
        rule = non_negative if kind == "from_ratio" else finite
        argname = "ratio" if kind == "from_ratio" else "level"
        sp[name] = Spec(o, s, _check_args([argname], rule))
    for name, kind in [("db_sum", "sum"), ("db_mean", "mean")]:
        o, s = _spec_pair(_db_set_o, kind)
        sp[name] = Spec(o, s, _check_slice_then("levels", []))
    sp["db_difference"] = Spec(_one(F.db_difference_o), _one(F.db_difference_s),
                               _check_args(["total", "background"], finite))
    sp["speed_of_sound_air"] = Spec(_one(F.speed_o), _one(F.speed_s),
                                    _check_args(["temperature"], positive))
    sp["air_density"] = Spec(_one(F.density_o), _one(F.density_s),
                             _check_args(["temperature", "pressure"], positive))
    sp["characteristic_impedance_air"] = Spec(_one(F.impedance_o), _one(F.impedance_s),
                                              _check_args(["temperature", "pressure"], positive))
    sp["wavelength"] = Spec(lambda _v, a: a[0] / a[1], lambda _v, a: a[0] * (1 / a[1]),
                            _check_args(["speed", "frequency"], positive))
    o, s = _spec_pair(_band_o, "centre")
    sp["exact_centre_frequency"] = Spec(o, s, _check_bands, "rel", "novalue")
    o, s = _spec_pair(_band_o, None)
    sp["band_edges"] = Spec(o, s, _check_bands, "rel", "novalue")
    o, s = _spec_pair(_band_index_o)
    sp["band_index"] = Spec(o, s, _check_band_index, "exact", "novalue")
    for name, w in [("a_weighting", "A"), ("c_weighting", "C"), ("frequency_weighting", None)]:
        o, s = _spec_pair(_weighting_o, w)
        sp[name] = Spec(o, s, _check_args(["frequency"], positive), xtol=2e-3)
    sp.update(level_specs())
    sp.update(room_specs())
    sp.update(signal_specs())
    sp.update(partition_specs())
    return sp


def level_specs() -> dict[str, Spec]:
    """Return the specs of the levels module."""
    o, s = _spec_pair(_levels_o, "leq")
    out = {"equivalent_level": Spec(o, s, _check_slice_then("pressures",
                                                            [("reference", positive)]))}
    o, s = _spec_pair(_levels_o, "sel")
    out["exposure_level"] = Spec(o, s, _check_slice_then(
        "pressures", [("sample_rate", positive), ("reference", positive)]))
    o, s = _spec_pair(_levels_o, "from_leq")
    out["exposure_level_from_leq"] = Spec(o, s, lambda _v, a: first_bad(
        [("leq", finite(a[0])), ("duration", positive(a[1]))]))
    o, s = _spec_pair(_levels_o, "exceedance")
    out["exceedance_level"] = Spec(o, s, _check_slice_then(
        "levels", [("percent", lambda p: finite(p) and 0 <= p <= 100)]), "exact")
    return out


def room_specs() -> dict[str, Spec]:
    """Return the specs of the room module."""
    out = {}
    for name, kind in [("absorption_area", "area"), ("mean_absorption_coefficient", "mean"),
                       ("sabine_reverberation_time", "sabine"),
                       ("eyring_reverberation_time", "eyring"),
                       ("millington_reverberation_time", "millington")]:
        o, s = _spec_pair(_room_o, kind)
        out[name] = Spec(o, s, lambda _v, a, kind=kind: check_room(kind, a))
    return out


def signal_specs() -> dict[str, Spec]:
    """Return the specs of the decay and clarity modules (scale: see the file header)."""
    out = {}
    for name, kind, scale in [("schroeder_decay", "edc", "dbsig"),
                              ("decay_time", "decay_time", "rel"),
                              ("decay_time_between", "decay_between", "rel"),
                              ("clarity", "clarity", "dbsig"),
                              ("definition", "definition", "rel"),
                              ("centre_time", "centre_time", "rel")]:
        o, s = _spec_pair(_signal_o, kind)
        out[name] = Spec(o, s, _check_signal_rows(kind), scale)
    return out


def partition_specs() -> dict[str, Spec]:
    """Return the specs of the partition module."""
    return {
        "mass_law_normal": Spec(_one(F.mass_law_normal_o), _one(F.mass_law_normal_s),
                                lambda _v, a: check_partition("normal", a)),
        "mass_law_diffuse": Spec(_one(F.mass_law_diffuse_o), _one(F.mass_law_diffuse_s),
                                 lambda _v, a: check_partition("diffuse", a), "tau"),
        "critical_frequency": Spec(_one(F.critical_frequency_o), _one(F.critical_frequency_s),
                                   lambda _v, a: check_partition("critical", a)),
    }


# ---- the grids -------------------------------------------------------------------------------

RATIOS = [0.0, 1e-30, 1e-10, 1e-3, 0.5, 1 - 2.0**-20, 1.0, 1 + 2.0**-20, 2.0, 10.0, 1000.0,
          1e30, 3e38, 1e300]
LEVELS = [-3000.0, -300.0, -100.0, -30.0, -3.0, -1e-6, 0.0, 1e-6, 0.1, 3.0, 10.0, 30.0, 60.0,
          120.0, 200.0, 380.0, 390.0, 770.0, 3000.0, 3090.0]
DB_SETS = [[90.0, 90.0, 93.0], [0.0], [-3.0103, -3.0103], [42.5], [80.0, 80.0, 80.0, 80.0],
           [100.0, 40.0], [100.0, -100.0], [380.0, 380.0], [3500.0, 3500.0, 3490.0],
           [-400.0, -400.0], [1e-9, -1e-9], [60.0 + i for i in range(10)], [0.1, 0.2, 0.3]]
DIFFS = [[93.0, 90.0], [90.0, 90.0 - 1e-6], [100.0, 0.0], [100.0, 99.99], [50.0, -1000.0],
         [90.0, 90.0], [80.0, 90.0], [1e-3, 0.0], [3000.0, 2990.0]]
TEMPS = [1e-3, 1.0, 200.0, 273.15, 293.15, 300.0, 1000.0, 1e6]
PRESSURES = [1.0, 101325.0, 1e7]
FRACTIONS = [1, 2, 3, 6, 12, 24]
INDICES = [-30, -10, -1, 0, 1, 2, 5, 13]
BAND_EXTRA = [[1, 120], [1, 200], [1, -130], [1, -140], [1, 1100], [3, 2147483520],
              [24, -2147483648]]
BAND_FREQS = [1e-3, 20.0, 25.0, 31.5, 63.0, 100.0, 707.0, 999.0, 1000.0, 1001.0, 1122.0,
              1123.0, 8000.0, 20000.0, 1e6, 1e30]
W_FREQS = [1e-30, 1e-3, 1.0, 10.0, 12.5, 20.0, 31.5, 63.0, 100.0, 250.0, 500.0, 999.9, 1000.0,
           1000.1, 2000.0, 4000.0, 8000.0, 10000.0, 12500.0, 16000.0, 20000.0, 1e5, 1e8, 1e30]
SINE = [math.sin(2 * math.pi * k / 8 + 0.3) for k in range(8)]
P_SETS = [[1.0, -1.0, 1.0, -1.0], [0.02], [0.5, -0.25, 0.125], [2e-5], [1e20, -1e20, 5e19],
          [1e-25, 2e-25], [0.0, 0.0, 1e-3], SINE, [0.0, 0.0, 0.0]]
EXC_SETS = [[50.0, 60.0, 70.0, 80.0, 90.0, 55.0, 65.0, 75.0, 85.0, 95.0], [42.0],
            [1.0, 1.0, 2.0, 2.0, 3.0]]
PERCENTS = [0.0, 10.0, 33.3, 50.0, 90.0, 100.0]
AREA_SETS = [([10.0, 20.0], [0.1, 0.5]), ([100.0, 50.0, 25.0], [0.02, 0.3, 1.0]),
             ([1e-3], [1e-9]), ([6.0, 6.0, 9.0, 9.0, 12.0, 12.0], [0.1, 0.1, 0.2, 0.2, 0.6, 0.05]),
             ([0.0, 5.0], [0.5, 0.0])]
SABINE = [[100.0, 11.0, 343.0, 0.0], [5000.0, 800.0, 343.0, 0.001], [1e-3, 1e-4, 343.0, 0.0],
          [100.0, 0.0, 343.0, 0.0], [100.0, 0.0, 343.0, 0.01], [1e6, 1e3, 1500.0, 0.0]]
EYRING = [[100.0, 30.0, 0.3667, 343.0, 0.0], [100.0, 130.0, 1e-9, 343.0, 0.0],
          [100.0, 130.0, 1.0, 343.0, 0.0], [5000.0, 1800.0, 0.45, 343.0, 0.001],
          [100.0, 130.0, 0.0, 343.0, 0.0], [100.0, 130.0, 0.0, 343.0, 0.002],
          [1.0, 6.0, 0.999999, 343.0, 0.0]]
SIGNALS = [([1000.0, 1000.0, 0.0, 2500.0], 1000.0), ([4000.0, 4000.0, 0.0, 8000.0], 8000.0),
           ([300.0, 300.0, 0.0, 900.0], 1000.0), ([1500.0, 300.0, 9.0, 3000.0], 1000.0),
           ([24000.0, 24000.0, 0.0, 100.0], 48000.0), ([22050.0, 4410.0, 0.5, 6000.0], 44100.0)]
RANGES = [[0.0, -20.0], [-10.0, -40.0], [-2.5, -12.5], [-60.0, -100.0]]
EARLY = [0.05, 0.08, 0.002, 1e-6, 10.0]
ML_NORMAL = [[m, f, 413.3] for m in [1.0, 10.0, 100.0] for f in [1e-3, 50.0, 100.0, 1000.0, 1e4]]
ML_NORMAL += [[1e-6, 1e-3, 413.3], [1e4, 1e8, 1.0]]
ANGLES = [math.pi / 2, 78 * math.pi / 180, 0.1]
CRITICAL = [[343.0, 0.0125, 2.5e9, 690.0, 0.24], [343.0, 0.006, 7e10, 2500.0, 0.22],
            [343.0, 0.2, 3e10, 2300.0, 0.2], [1500.0, 0.01, 2e11, 7850.0, 0.3],
            [343.0, 1e-3, 7e10, 2700.0, 0.0], [343.0, 0.01, 1e9, 1000.0, 0.999]]


def _bad(base: Args, values: dict[int, list[float]]) -> list[Args]:
    out = []
    for i, vals in values.items():
        for v in vals:
            a = list(base)
            a[i] = v
            out.append(a)
    return out


BAD_POS = [0.0, -1.0, NAN, INF]


def value_rows() -> dict[str, list[tuple[str, Args]]]:
    """Return the rows of every function: (variant, args) in the order of the signature."""
    r: dict[str, list[tuple[str, Args]]] = {}
    r["db_from_power_ratio"] = [("-", [v]) for v in [*RATIOS, -1.0, NAN, INF]]
    r["db_from_amplitude_ratio"] = list(r["db_from_power_ratio"])
    r["power_ratio_from_db"] = [("-", [v]) for v in [*LEVELS, NAN, INF, -INF]]
    r["amplitude_ratio_from_db"] = list(r["power_ratio_from_db"])
    sets = [*DB_SETS, [], [1.0, NAN], [INF]]
    r["db_sum"] = [("-", s) for s in sets]
    r["db_mean"] = [("-", s) for s in sets]
    r["db_difference"] = [("-", d) for d in [*DIFFS, [NAN, 1.0], [1.0, NAN], [INF, 1.0]]]
    r["speed_of_sound_air"] = [("-", [t]) for t in [*TEMPS, *BAD_POS]]
    pairs = [[t, p] for t in TEMPS for p in PRESSURES]
    bad_tp = _bad([300.0, 101325.0], {0: BAD_POS, 1: BAD_POS})
    r["air_density"] = [("-", a) for a in pairs + bad_tp]
    r["characteristic_impedance_air"] = list(r["air_density"])
    wl = [[343.0, 1000.0], [340.0, 20.0], [1500.0, 1e6], [1e-3, 1e3], [1e30, 1e-30]]
    r["wavelength"] = [("-", a) for a in wl + _bad([343.0, 1000.0], {0: BAD_POS, 1: BAD_POS})]
    bands = [[b, x] for b in FRACTIONS for x in INDICES] + BAND_EXTRA + [[0, 0]]
    r["exact_centre_frequency"] = [("-", a) for a in bands]
    r["band_edges"] = [(f, a) for a in bands for f in ["lower", "centre", "upper"]]
    idx = [[b, f] for b in FRACTIONS for f in BAND_FREQS]
    r["band_index"] = [("-", a) for a in [*idx, [0, 1000.0], *_bad([3, 1000.0], {1: BAD_POS})]]
    wf = [("-", [f]) for f in [*W_FREQS, *BAD_POS]]
    r["a_weighting"] = wf
    r["c_weighting"] = list(wf)
    r["frequency_weighting"] = [(w, [f]) for w in "ACZ" for f in [10.0, 1000.0, 1e4, 1e30]]
    r["frequency_weighting"] += [("A", [0.0]), ("Z", [NAN])]
    r.update(level_rows())
    r.update(room_rows())
    r.update(signal_rows())
    r.update(partition_rows())
    return r


def level_rows() -> dict[str, list[tuple[str, Args]]]:
    """Return the rows of the levels module."""
    r = {}
    leq = [[*p, ref] for p in P_SETS for ref in [2e-5, 1.0]]
    leq += [[2e-5], [1.0, NAN, 2e-5], *[[1.0, -1.0, b] for b in BAD_POS]]
    r["equivalent_level"] = [("-", a) for a in leq]
    sel = [[*p, fs, ref] for p in P_SETS for fs in [8000.0, 1.0] for ref in [2e-5, 1.0]]
    sel += [[8000.0, 2e-5], *[[1.0, b, 2e-5] for b in BAD_POS],
            *[[1.0, 8000.0, b] for b in BAD_POS]]
    r["exposure_level"] = [("-", a) for a in sel]
    fl = [[80.0, 3600.0], [60.0, 1e-3], [-10.0, 1.0], [100.0, 1e6]]
    fl += [[NAN, 1.0], [INF, 1.0], *[[80.0, b] for b in BAD_POS]]
    r["exposure_level_from_leq"] = [("-", a) for a in fl]
    exc = [[*s, p] for s in EXC_SETS for p in PERCENTS]
    exc += [[50.0], [1.0, NAN, 50.0], [1.0, 2.0, -1.0], [1.0, 2.0, 101.0], [1.0, 2.0, NAN]]
    r["exceedance_level"] = [("-", a) for a in exc]
    return r


def room_rows() -> dict[str, list[tuple[str, Args]]]:
    """Return the rows of the room module."""
    r = {}
    sets = [s + al for s, al in AREA_SETS]
    sets += [[-1.0, 0.5], [NAN, 0.5], [1.0, 1.5], [1.0, NAN], [1.0, -0.1]]
    r["absorption_area"] = [("-", a) for a in sets]
    r["mean_absorption_coefficient"] = list(r["absorption_area"])
    bad = {0: BAD_POS, 1: [-1.0, NAN, INF], 2: BAD_POS, 3: [-1.0, NAN, INF]}
    r["sabine_reverberation_time"] = [("-", a) for a in SABINE + _bad(SABINE[0], bad)]
    bad = {0: BAD_POS, 1: BAD_POS, 2: [-0.1, 1.5, NAN], 3: BAD_POS, 4: [-1.0, NAN, INF]}
    r["eyring_reverberation_time"] = [("-", a) for a in EYRING + _bad(EYRING[0], bad)]
    mil = []
    for (s, al), (v, c, m) in zip(AREA_SETS, [(100.0, 343.0, 0.0), (5000.0, 343.0, 0.001),
                                             (1e-3, 343.0, 0.0), (300.0, 343.0, 0.0),
                                             (50.0, 343.0, 0.0)], strict=True):
        mil.append([v, *s, *al, c, m])
    mil += [[100.0, 130.0, 1e-9, 343.0, 0.0], [100.0, 130.0, 0.0, 343.0, 0.0]]
    mil += [[b, 10.0, 0.5, 343.0, 0.0] for b in BAD_POS]
    mil += [[100.0, -1.0, 0.5, 343.0, 0.0], [100.0, 10.0, 1.5, 343.0, 0.0]]
    mil += [[100.0, 10.0, 0.5, b, 0.0] for b in BAD_POS] + [[100.0, 10.0, 0.5, 343.0, -1.0]]
    r["millington_reverberation_time"] = [("-", a) for a in mil]
    return r


def signal_rows() -> dict[str, list[tuple[str, Args]]]:
    """Return the rows of the decay and clarity modules."""
    r: dict[str, list[tuple[str, Args]]] = {k: [] for k in [
        "schroeder_decay", "decay_time", "decay_time_between", "clarity", "definition",
        "centre_time"]}
    for params, fs in SIGNALS:
        n = int(params[3])
        for i in sorted({0, 1, n // 4, n // 2, n - 2, n - 1}):
            r["schroeder_decay"].append(("-", [*params, float(i)]))
        for v in ["EarlyDecay", "T20", "T30"]:
            r["decay_time"].append((v, [*params, fs]))
        for start, end in RANGES:
            r["decay_time_between"].append(("-", [*params, fs, start, end]))
        for te in EARLY:
            r["clarity"].append(("-", [*params, fs, te]))
            r["definition"].append(("-", [*params, fs, te]))
        r["centre_time"].append(("-", [*params, fs]))
    base, empty = SIGNALS[0][0], [1000.0, 1000.0, 0.0, 0.0]
    r["schroeder_decay"].append(("-", [*empty, 0.0]))
    r["decay_time"] += [("T30", [*empty, 1000.0])] + [("T30", [*base, b]) for b in BAD_POS]
    r["decay_time_between"] += [("-", [*empty, 1000.0, -5.0, -25.0])]
    r["decay_time_between"] += [("-", [*base, b, -5.0, -25.0]) for b in BAD_POS]
    r["decay_time_between"] += [("-", [*base, 1000.0, s, e]) for s, e in
                                [(1.0, -25.0), (NAN, -25.0), (-5.0, -5.0), (-5.0, NAN)]]
    for name in ["clarity", "definition"]:
        r[name] += [("-", [*empty, 1000.0, 0.08])]
        r[name] += [("-", [*base, b, 0.08]) for b in BAD_POS]
        r[name] += [("-", [*base, 1000.0, b]) for b in BAD_POS]
    r["centre_time"] += [("-", [*empty, 1000.0])] + [("-", [*base, b]) for b in BAD_POS]
    return r


def partition_rows() -> dict[str, list[tuple[str, Args]]]:
    """Return the rows of the partition module."""
    r = {}
    bad3 = {0: BAD_POS, 1: BAD_POS, 2: BAD_POS}
    r["mass_law_normal"] = [("-", a) for a in ML_NORMAL + _bad([10.0, 100.0, 413.3], bad3)]
    dif = [[*a, t] for a in ML_NORMAL for t in ANGLES]
    dif += _bad([10.0, 100.0, 413.3, 1.0], {**bad3, 3: [0.0, 2.0, NAN, -1.0]})
    r["mass_law_diffuse"] = [("-", a) for a in dif]
    bad5 = {0: BAD_POS, 1: BAD_POS, 2: BAD_POS, 3: BAD_POS, 4: [-0.1, 1.0, NAN]}
    r["critical_frequency"] = [("-", a) for a in CRITICAL + _bad(CRITICAL[0], bad5)]
    return r


# ---- the generator ---------------------------------------------------------------------------


@dataclass
class Typ:
    """A fixture type: numpy float64 or float32."""

    d: type
    eps: float = field(init=False)
    max: float = field(init=False)
    tiny: float = field(init=False)

    def __post_init__(self) -> None:
        """Set the constants of the type."""
        info = np.finfo(self.d)
        self.eps, self.max, self.tiny = float(info.eps), float(info.max), float(info.tiny)

    def r(self, v: float) -> float:
        """Return v rounded to the type, as an exact float64."""
        with np.errstate(over="ignore"):
            return float(self.d(v))

    @property
    def is_f32(self) -> bool:
        """Return True for float32."""
        return self.d is np.float32


@dataclass
class Row:
    """One fixture row."""

    function: str
    variant: str
    args: Args
    error: str = "-"
    o: mp.mpf | None = None
    scale: mp.mpf | None = None
    k: int | None = None
    x: float | None = None


@dataclass
class Gen:
    """The rows of one fixture file and the counts of its header."""

    typ: Typ
    rows: list[Row] = field(default_factory=list)
    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    s_rows: int = 0
    mirror_err: dict[tuple[str, str], float] = field(default_factory=dict)
    dropped: int = 0
    x_dropped: int = 0
    near_edge: int = 0
    curves: dict[tuple[mp.mpf, ...], list[mp.mpf]] = field(default_factory=dict)

    def scale(self, spec: Spec, o: mp.mpf, variant: str, am: list[mp.mpf]) -> mp.mpf:
        """Return the scale of a value row (the kinds of the file header)."""
        if spec.scale == "exact":
            return mp.mpf(0)
        if spec.scale == "rel":
            return abs(o)
        if spec.scale == "dbsig":
            return abs(o) + 20 / mp.ln(10)
        sc = abs(o)
        for i, ai in enumerate(am):
            if ai == 0:
                continue

            def fi(t: mp.mpf, i: int = i) -> mp.mpf:
                aa = list(am)
                aa[i] = t
                return spec.o(variant, aa)

            try:
                sc += abs(ai * mp.diff(fi, ai))
            except F.NoValueError:
                continue
        if spec.scale == "tau":
            sc += 10 / mp.ln(10)
        return sc

    def near_range_edge(self, fname: str, variant: str, am: list[mp.mpf]) -> bool:
        """Return True when a decay row has a curve point near the ends of its range."""
        if fname not in {"decay_time", "decay_time_between"}:
            return False
        if fname == "decay_time":
            ends = {"EarlyDecay": (0, -10), "T20": (-5, -25), "T30": (-5, -35)}[variant]
        else:
            ends = (am[5], am[6])
        key = tuple(am[:4])
        if key not in self.curves:
            self.curves[key] = F.edc(F.tail_sums_closed(am[:4]))
        curve = self.curves[key]
        margin = 64 * self.typ.eps * 20
        return any(abs(c - e) < margin for c in curve[1:] for e in ends)

    def skip(self, fname: str, variant: str, am: list[mp.mpf]) -> bool:
        """Return True for a row whose result a rounding can move to another integer or set."""
        if fname == "band_index":
            return F.edge_distance(int(am[0]), am[1]) < 1024 * self.typ.eps
        return self.near_range_edge(fname, variant, am)

    def add_value(self, fname: str, spec: Spec, variant: str, ar: Args) -> None:
        """Compute and add one row at the rounded inputs ar (a value or an error)."""
        bad = spec.check(variant, ar)
        if bad is not None:
            self.rows.append(Row(fname, variant, ar, f"InvalidInput:{bad}"))
            return
        am = [mp.mpf(v) for v in ar]
        if self.skip(fname, variant, am):
            self.near_edge += 1
            return
        try:
            o = spec.o(variant, am)
        except F.NoValueError:
            self.rows.append(Row(fname, variant, ar, "NoValue"))
            return
        if not mp.isfinite(o) or abs(o) > self.typ.max or (
                spec.small == "novalue" and 0 < abs(o) < self.typ.tiny):
            self.rows.append(Row(fname, variant, ar, "NoValue"))
            return
        if 0 < abs(o) < self.typ.tiny:
            self.dropped += 1
            return
        sc = self.scale(spec, o, variant, am)
        self.route_s(fname, spec, variant, am, (o, sc))
        self.measure_mirror(fname, variant, ar, o, sc)
        self.rows.append(Row(fname, variant, ar, o=o, scale=sc, x=self.route_x(fname, spec,
                                                                                variant, ar,
                                                                                (o, sc))))

    def route_s(self, fname: str, spec: Spec, variant: str, am: list[mp.mpf],
                oracle: tuple[mp.mpf, mp.mpf]) -> None:
        """Stop when route S differs from route O."""
        if spec.s is None:
            return
        o, sc = oracle
        s = spec.s(variant, am)
        d = abs(o - s) / max(abs(o), abs(sc), mp.mpf(10) ** -300)
        if d > S_TOL:
            msg = f"{fname} {variant} {am}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.s_diff = max(self.s_diff, d)
        self.s_rows += 1

    def measure_mirror(self, fname: str, variant: str, ar: Args, o: mp.mpf, sc: mp.mpf) -> None:
        """Record the error of the float mirror in units of eps * scale."""
        mv = M.mirror(fname, self.typ.d, variant, ar)
        if not math.isfinite(mv):
            msg = f"{fname} {variant} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit_err = self.typ.eps * float(sc)
        diff = abs(float(mp.mpf(mv) - o))
        if unit_err > 0:
            e = diff / unit_err
        elif diff == 0:
            e = 0.0
        else:
            msg = f"{fname} {variant} {ar}: exact row, the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        key = (fname, variant if fname in {"band_edges", "frequency_weighting",
                                           "decay_time"} else "-")
        self.mirror_err[key] = max(self.mirror_err.get(key, 0.0), e)

    def route_x(self, fname: str, spec: Spec, variant: str, ar: Args,
                oracle: tuple[mp.mpf, mp.mpf]) -> float | None:
        """Return the route X value, or None (no route X, or dropped)."""
        if fname not in F.ROUTE_X:
            return None
        o, sc = oracle
        xv = F.x_value(fname, variant, ar)
        if xv is None:
            return None
        if math.isfinite(xv) and abs(xv - float(o)) <= spec.xtol * max(float(sc), 1.0):
            return xv
        self.x_dropped += 1
        return None

    def run(self, specs: dict[str, Spec], rows: dict[str, list[tuple[str, Args]]]) -> None:
        """Compute every row, then set the tolerance factors."""
        TYPE_PI["half"] = self.typ.r(math.pi) / 2
        for fname, spec in specs.items():
            for variant, args in rows[fname]:
                self.add_value(fname, spec, variant, [self.typ.r(v) for v in args])
        for row in self.rows:
            if row.o is None:
                continue
            key = (row.function, row.variant if (row.function, row.variant) in self.mirror_err
                   else "-")
            k = 16
            while k < 4 * self.mirror_err[key]:
                k *= 2
            row.k = k


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float, or '-' for None."""
    return "-" if v is None else repr(float(v))


def header(gen: Gen, n_rows: int, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    worst: dict[str, tuple[float, str]] = {}
    for (name, variant), e in gen.mirror_err.items():
        if e > worst.get(name, (-1.0, ""))[0]:
            worst[name] = (e, variant)
    kind = "f32" if gen.typ.is_f32 else "f64"
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
        f" mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
        f" acoustics 0.2.6; date {date}"),
        f"# file: {kind} values of every function of the plan; {n_rows} rows",
        ("# eps = 2^-52 (f64 file) or 2^-23 (f32 file); every argument of the f32 file is an f32"
        " value and the oracle is computed at these values; an oracle value is the nearest"
        f" binary64 value; route O: mpmath {mp.__version__} at {DIGITS} digits"),
        ("# columns: args are the numeric arguments in the order of the signature, ';' between"
        " them, a slice spread out (fraction and index of the band functions are integers);"
        " the decay and clarity rows start with the test signal ma;mb;w;n, then the numeric"
        " arguments (schroeder_decay: the sample index of out); variant: '-', the band field"
        " (band_edges), the weighting (frequency_weighting) or the decay range (decay_time)"),
        ("# test signal: h_i = sqrt(10^(-6 i / ma) + w 10^(-6 i / mb)), i = 0 .. n - 1, computed"
        " in f64 and rounded to the type; the oracle uses the exact h_i^2"),
        ("# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>; o: the oracle"
        " value ('-' for an error row); o_dec: 30 digits"),
        ("# route O check: |y - o| <= k * eps * scale. scale: |o| + sum of |a * do/da| over the"
        " numeric arguments a (the rounding of an input) for most functions; |o| for the band"
        " frequencies, decay_time, decay_time_between, definition and centre_time; |o| +"
        " 20 / ln 10 for schroeder_decay and clarity (the rounding of the two energies); the"
        " first kind + 10 / ln 10 for mass_law_diffuse (the rounding of tau); 0 (exact) for"
        " band_index and exceedance_level"),
        ("# k: the smallest power of two >= 4 * (largest error of the float mirror of the stated"
        " method in this type, tools/oracle/mirror.py, in units of eps * scale) per function"
        " (and per variant for band_edges, frequency_weighting and decay_time), at least 16"),
        ("# x (route X): the package acoustics 0.2.6 (decibel, iec_61260_1_2014, iec_61672_1_2013,"
        " room with attenuation 0) or numpy float64 of the textbook form; '-': none, or dropped"
        " (farther than xtol * max(scale, 1) from o: xtol 1e-6, 2e-3 for the weightings, whose"
        " package constants differ in the 4th decimal); check |y - x| <= k * eps * scale"
        " + |x - o|"),
        (f"# largest relative difference of routes O and S: {mp.nstr(gen.s_diff, 3)} over"
        f" {gen.s_rows} rows"),
        "# largest error of the float mirror per function (units of eps * scale; variant): "
        + ", ".join(f"{n} {e:.1f} ({v})" for n, (e, v) in sorted(worst.items())),
        (f"# rows not written: value below the smallest normal value of the type: {gen.dropped};"
        f" band_index within 1024 eps of a band edge or decay rows within 64 eps * 20 dB of a"
        f" range end: {gen.near_edge}; x values dropped: {gen.x_dropped}"),
    ]


def write(typ: Typ, date: str) -> tuple[str, int]:
    """Write one fixture file and return its name and row count."""
    gen = Gen(typ)
    gen.run(build_specs(), value_rows())
    out = []
    for row in gen.rows:
        o = row.o
        args = ";".join(text(a) for a in row.args) if row.args else "-"
        out.append("\t".join([
            row.function, row.variant, args, row.error,
            "-" if o is None else repr(float(o)), "-" if o is None else mp.nstr(o, 30),
            "-" if o is None else repr(float(row.scale)), "-" if o is None else str(row.k),
            text(row.x)]))
    name = "values_f32.tsv" if typ.is_f32 else "values.tsv"
    lines = [*header(gen, len(out), date), "\t".join(COLUMNS), *out]
    (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{name}: {len(out)} rows; O-S {mp.nstr(gen.s_diff, 3)}; dropped {gen.dropped};"
          f" near edge {gen.near_edge}; x dropped {gen.x_dropped}")
    return name, len(out)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    FIX.mkdir(parents=True, exist_ok=True)
    files = [write(Typ(np.float64), date), write(Typ(np.float32), date)]
    m = [("# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a"
         " source file). Written by tools/oracle/gen_fixtures.py; checked by"
         " tools/check_fixtures.py.")]
    m += [f"{hashlib.sha256((FIX / n).read_bytes()).hexdigest()}  {c}  tests/fixtures/{n}"
          for n, c in files]
    m += [f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in SOURCES]
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
