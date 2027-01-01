"""Generate supplemental O/X samples with the repository oracle, never the crate."""

import argparse
import datetime as dt
import importlib
import itertools
import pathlib
import sys
from collections.abc import Callable
from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]

FACTORS = [1.0137, 0.9863, 1.0719, 0.9281, 1.1213, 0.8787, 1.0031, 0.9969, 1.2347, 0.8123,
           1.0503, 0.9497, 1.3311, 0.7071, 1.0007, 0.9993]
# Fresh point counts of docs/sverif/dod.md D2 (the default is 20).
COUNTS = {"speed_of_sound_air": 10, "air_density": 10, "characteristic_impedance_air": 10,
          "wavelength": 10, "exact_centre_frequency": 10, "band_edges": 10, "band_index": 50,
          "exposure_level_from_leq": 10, "schroeder_decay": 10, "decay_time": 10,
          "decay_time_between": 10, "clarity": 10, "definition": 10, "centre_time": 10,
          "critical_frequency": 10}
BAND_FRACTIONS = [1, 2, 3, 6, 12, 24]


def _candidates(function: str, candidates: list) -> list:
    """Perturb continuous inputs, keeping integer band arguments integral."""
    result = []
    for step, factor in enumerate(FACTORS):
        for variant, original in candidates:
            args = list(original)
            if not args:
                continue
            if function in {"exact_centre_frequency", "band_edges"}:
                args[:2] = [BAND_FRACTIONS[step % 6], args[1] + 1 + step]
            else:
                args[1 if function == "band_index" else 0] *= factor
            result.append((variant, args))
    return result


def specs_poles(mp: ModuleType) -> list:
    """Read the existing oracle's derived analog pole frequencies."""
    formulas = importlib.import_module("formulas")
    return [mp.mpf(p) for p in formulas.weighting_poles()]


def _switch_points(function: str, specs: dict, mp: ModuleType, np: ModuleType,
                   dtype: type) -> list:
    """Return points at a pole or a regime switch and 1 ulp on each side of it."""
    def around(value: float) -> list[float]:
        x = dtype(value)
        return [float(np.nextafter(x, dtype(-np.inf))), float(x),
                float(np.nextafter(x, dtype(np.inf)))]

    centres: list = []
    if function in {"db_from_power_ratio", "db_from_amplitude_ratio"}:
        centres = [("-", 0, [1.0])]  # sign switch of the logarithm
    elif function in {"power_ratio_from_db", "amplitude_ratio_from_db"}:
        centres = [("-", 0, [0.0])]
    elif function == "band_index":  # the lower band edge is the switch of the index
        for b, x in itertools.product([1, 3, 12], [-3, 0, 4]):
            edge = specs["band_edges"].o("lower", [mp.mpf(b), mp.mpf(x)])
            centres.append(("-", 1, [b, float(edge)]))
    elif function == "db_difference":  # pole at total = background
        centres = [("-", 0, [90.0, 90.0]), ("-", 0, [3.0, 3.0])]
    elif function in {"a_weighting", "c_weighting"}:
        centres = [("-", 0, [float(p)]) for p in
                   (mp.mpf(1), mp.mpf(1000), *specs_poles(mp))]
    out = []
    for variant, index, args in centres:
        for value in around(args[index]):
            point = list(args)
            point[index] = value
            out.append((variant, point))
    return out

# Inputs of the D4 property tests of tests/sverif.rs (weighting_scan, decay_grid,
# partition_grid); the rows are named prop_* and only those tests read them.
DECAY_CASES = [(0.5, 1000.0, 3000), (1.2, 8000.0, 64000), (2.0, 2000.0, 24000)]
DECAY_RANGES = {"EarlyDecay": (0, -10), "T20": (-5, -25), "T30": (-5, -35)}
MASS_LAW_CASES = [(m, f, 413.0) for m in (200.0, 500.0, 1000.0) for f in (1000.0, 2000.0, 4000.0)]


def _fixture_k(rows: list, col: dict, function: str) -> int:
    """Return the largest k of the canonical fixture rows of one function."""
    return max(int(r[col["k"]]) for r in rows
               if r[col["function"]] == function and r[col["k"]] != "-")


def _property_rows(libs: tuple[ModuleType, ModuleType, ModuleType], dtype: type,
                   rows: list, col: dict) -> list[tuple]:
    """Return route O rows for the D4.12 maximum, the D4.23 decays and the D4.28 quadrature."""
    oracle, mp, np = libs
    specs, gen, out = oracle.build_specs(), oracle.Gen(oracle.Typ(dtype)), []
    weighting = specs["frequency_weighting"]
    for name in "ACZ":
        def w(f: object, name: str = name) -> object:  # an mpmath number; mpmath has no stubs
            return oracle.F.weighting_o(name, f)
        grid = [mp.power(10, mp.mpf(-3) + mp.mpf(9) * s / 900) for s in range(901)]
        start = max(grid, key=lambda f: mp.mpf(w(f)))  # mp.mpf: an orderable mpmath real
        top = start if name == "Z" else mp.findroot(lambda f, w=w: mp.diff(w, f), start)
        arg = float(dtype(float(top)))  # the maximum is taken at a representable frequency
        value = w(mp.mpf(arg))
        out.append(("prop_weighting_max", name, [arg], value,
                    gen.scale(weighting, value, name, [mp.mpf(arg)]),
                    _fixture_k(rows, col, "frequency_weighting")))
    for t, fs, n in DECAY_CASES:
        h = [mp.mpf(float(dtype(float(mp.power(10, -3 * mp.mpf(i) / (mp.mpf(t) * fs))))))
             for i in range(n)]
        tails, acc = [mp.mpf(0)] * n, mp.mpf(0)
        for i in range(n - 1, -1, -1):
            acc += h[i] * h[i]
            tails[i] = acc
        curve = [10 * mp.log10(e / tails[0]) for e in tails]
        for variant, (start, end) in DECAY_RANGES.items():
            value = oracle.F.decay_time_o(curve, mp.mpf(fs), mp.mpf(start), mp.mpf(end))
            out.append(("prop_decay_exponential", variant, [t, fs, float(n)], value, abs(value),
                        _fixture_k(rows, col, "decay_time")))
    half = dtype(np.pi / 2)
    if float(half) > float(mp.pi / 2):
        half = np.nextafter(half, dtype(0))
    for m, f, z in MASS_LAW_CASES:
        args = [m, f, z, float(half)]
        exact = [mp.mpf(v) for v in args]
        value = oracle.F.mass_law_diffuse_s(*exact)  # the field-incidence quadrature
        out.append(("prop_mass_law_field", "-", args, value,
                    gen.scale(specs["mass_law_diffuse"], value, "-", exact),
                    _fixture_k(rows, col, "mass_law_diffuse")))
    return out


def _rows(libs: tuple[ModuleType, ModuleType, ModuleType], dtype: type, filename: str,
          *, route_x: bool) -> list[str]:
    """Reject existing rounded inputs and retain the original per-function bounds."""
    oracle, mp, np = libs
    table = [line.split("\t") for line in (ROOT / "tests/fixtures" / filename)
             .read_text().splitlines() if not line.startswith("#")]
    col = {name: table[0].index(name) for name in table[0]}
    rows, specs, output = table[1:], oracle.build_specs(), []
    occupied = {(r[col["function"]], r[col["variant"]],
                 tuple(float(dtype(v)) for v in r[col["args"]].split(";")))
                for r in rows if r[col["args"]] != "-"}
    gen = oracle.Gen(oracle.Typ(dtype))
    for function, candidates in oracle.value_rows().items():
        if function == "decay_time":
            continue  # withdrawn: do not evaluate or regenerate reference values
        count = 0
        bound = max(int(r[col["k"]]) for r in rows
                    if r[col["function"]] == function and r[col["k"]] != "-")
        target = COUNTS.get(function, 20)
        target = max(20, target)
        switches = _switch_points(function, specs, mp, np, dtype)
        for variant, values in switches + _candidates(function, candidates):
            args = tuple(float(dtype(value)) for value in values)
            point = function, variant, args
            if point in occupied or specs[function].check(variant, list(args)):
                continue
            try:
                exact = [mp.mpf(value) for value in args]
                value = specs[function].o(variant, exact)
                scale = gen.scale(specs[function], value, variant, exact)
            except (oracle.F.NoValueError, ValueError, OverflowError):
                continue
            if (not mp.isfinite(value) or abs(value) > gen.typ.max
                    or 0 < abs(value) < gen.typ.tiny):  # underflow is not a fresh O point
                continue
            upstream = (gen.route_x(function, specs[function], variant, list(args), (value, scale))
                        if route_x else None)
            output.append("\t".join([dtype.__name__, function, variant,
                                     ";".join(format(v, ".17g") for v in args),
                                     mp.nstr(value, 17), mp.nstr(scale, 17), str(bound),
                                     "-" if upstream is None else format(upstream, ".17g")]))
            occupied.add(point)
            count += 1
            if count >= target + len(switches):
                break
        if count < target:
            message = f"SKIPPED: {count} fresh points for {function}, D2 asks {target}"
            raise SystemExit(message)
    for function, variant, args, value, scale, k in _property_rows(libs, dtype, rows, col):
        output.append("\t".join([dtype.__name__, function, variant,
                                 ";".join(format(v, ".17g") for v in args),
                                 mp.nstr(value, 17), mp.nstr(scale, 17), str(k), "-"]))
    return output

AIR, WATER, GAS = "0.0289645", "0.01801528", "8.314462618"


def _humid(mp: ModuleType, fn: str, a: list) -> object:
    """Spec formula of spec/humid_air.yaml (mixture molar mass and heat capacity ratio)."""
    mass = mp.mpf(AIR) + a[-1] * (mp.mpf(WATER) - mp.mpf(AIR))
    gamma = 1 + 2 / (5 + a[-1])
    return {"molar_mass_humid_air": lambda: mass,
            "heat_capacity_ratio_humid_air": lambda: gamma,
            "speed_of_sound_humid_air": lambda: mp.sqrt(gamma * mp.mpf(GAS) * a[0] / mass),
            "humid_air_density": lambda: a[1] * mass / (mp.mpf(GAS) * a[0])}[fn]()


def _levels(mp: ModuleType, fn: str, a: list) -> object:
    """Spec formulas of spec/noise_dose.yaml and spec/time_weighting.yaml."""
    if fn == "daily_exposure_level":
        n = (len(a) - 1) // 2
        energy = sum(t * mp.power(10, x / 10) for x, t in zip(a[:n], a[n:2 * n], strict=True))
        return 10 * mp.log10(energy / a[-1])
    if fn == "noise_dose":
        n = (len(a) - 4) // 2
        lc, tc, q, threshold = a[-4:]
        return 100 * sum(t / tc * mp.power(2, (x - lc) / q)
                         for x, t in zip(a[:n], a[n:2 * n], strict=True) if x >= threshold)
    if fn == "allowed_duration":
        return a[2] * mp.power(2, -(a[0] - a[1]) / a[3])
    if fn == "dose_to_twa":
        return a[1] + a[2] * mp.log(a[0] / 100, 2)
    if fn == "peak_level":
        return 20 * mp.log10(max(abs(p) for p in a[:-1]) / a[-1])
    k = 3 if fn == "max_time_weighted_level" else 2
    g, y, top = -mp.expm1(-1 / (a[-k] * a[-k + 1])), mp.mpf(0), mp.mpf(0)
    for p in a[:-k]:
        y += g * (p * p - y)
        top = max(top, y)
    return y if k == 2 else 10 * mp.log10(top / a[-1] ** 2)


def _room(mp: ModuleType, fn: str, a: list) -> object:
    """Spec formulas of spec/room_field.yaml, spec/room_inverse.yaml, spec/room_modes.yaml."""
    ln10, pi = mp.log(10), mp.pi
    if fn in {"sabine_absorption_area", "eyring_mean_coefficient"}:
        v, time, speed, m = (a[0], a[1], a[2], a[3]) if len(a) == 4 else (a[0], *a[2:])
        area = 24 * ln10 * v / (speed * time) - 4 * m * v
        return area if len(a) == 4 else -mp.expm1(-area / a[1])
    if fn == "fitzroy_reverberation_time":
        total = sum(a[1:4])
        terms = sum(s / total / -mp.log1p(-x) for s, x in zip(a[1:4], a[4:7], strict=True))
        return 24 * ln10 / a[7] * (a[0] / total) * terms
    return {"room_constant": lambda: a[0] / (1 - a[1]),
            "critical_distance": lambda: mp.sqrt(a[0] * a[1] / (16 * pi)),
            "direct_reverberant_level":
                lambda: a[0] + 10 * mp.log10(a[1] / (4 * pi * a[2] ** 2) + 4 / a[3]),
            "schroeder_frequency": lambda: mp.sqrt(a[2] ** 3 * a[0] / (4 * ln10 * a[1])),
            "rectangular_mode_frequency":
                lambda: a[6] / 2 * mp.sqrt(sum((a[j + 3] / a[j]) ** 2 for j in range(3))),
            "mode_count": lambda: (4 * pi * a[0] * a[3] ** 3 / (3 * a[4] ** 3)
                                   + pi * a[1] * a[3] ** 2 / (4 * a[4] ** 2)
                                   + a[2] * a[3] / (8 * a[4])),
            "modal_density": lambda: (4 * pi * a[0] * a[3] ** 2 / a[4] ** 3
                                      + pi * a[1] * a[3] / (2 * a[4] ** 2) + a[2] / (8 * a[4])),
            "mean_free_path": lambda: 4 * a[0] / a[1]}[fn]()


# Extension functions: (fixture table, formula, base point, fixed argument indices, valid
# domain, regime switches or range ends as (argument index, centre)).  The fixed arguments
# are integers or selectors and are not perturbed and have no derivative in the scale.
EXTENSIONS = {
    "molar_mass_humid_air": ("humid_air", _humid, [0.31], [], lambda a: 0 <= a[0] <= 1,
                             [(0, 0.0), (0, 1.0)]),
    "heat_capacity_ratio_humid_air": ("humid_air", _humid, [0.27], [],
                                      lambda a: 0 <= a[0] <= 1, [(0, 0.0), (0, 1.0)]),
    "speed_of_sound_humid_air": ("humid_air", _humid, [291.3, 0.013], [],
                                 lambda a: a[0] > 0 and 0 <= a[1] <= 1, [(1, 0.0), (1, 1.0)]),
    "humid_air_density": ("humid_air", _humid, [301.7, 98_710.0, 0.021], [],
                          lambda a: min(a[:2]) > 0 and 0 <= a[2] <= 1, [(2, 0.0), (2, 1.0)]),
    "daily_exposure_level": ("noise_dose", _levels, [87.3, 91.9, 3.7, 2.1, 8.0], [],
                             lambda a: min(a[2:]) > 0, []),
    "noise_dose": ("noise_dose", _levels, [80.0, 93.1, 2.9, 4.3, 90.0, 8.0, 3.0, 80.0], [7],
                   lambda a: min(a[2:4] + a[5:7]) > 0, [(0, 80.0)]),
    "allowed_duration": ("noise_dose", _levels, [90.0, 90.0, 8.0, 5.0], [],
                         lambda a: min(a[2:]) > 0, [(0, 90.0)]),
    "dose_to_twa": ("noise_dose", _levels, [100.0, 85.0, 3.0], [],
                    lambda a: a[0] > 0 and a[2] > 0, [(0, 100.0)]),
    "peak_level": ("time_weighting", _levels, [0.37, -1.3, 0.8, 1.3], [],
                   lambda a: a[-1] > 0, [(3, 1.3), (0, 1.3)]),
    "max_time_weighted_level": ("time_weighting", _levels,
                                [0.5, -1.1, 2.3, 0.7, -0.2, 1.9, 48_000.0, 0.125, 2e-5], [],
                                lambda a: min(a[-3:]) > 0, []),
    "exponential_mean_squares": ("time_weighting", _levels,
                                 [1.5, -0.4, 0.9, 2.2, -1.7, 44_100.0, 1.0], [],
                                 lambda a: min(a[-2:]) > 0, []),
    "room_constant": ("room_field", _room, [41.3, 0.43], [],
                      lambda a: a[0] > 0 and 0 <= a[1] < 1, [(1, 0.0), (1, 1.0)]),
    "critical_distance": ("room_field", _room, [2.3, 81.7], [], lambda a: min(a) > 0, []),
    "direct_reverberant_level": ("room_field", _room, [91.3, 2.0, 1.9, 80.0], [],
                                 lambda a: min(a) > 0, [(2, "critical")]),
    "schroeder_frequency": ("room_field", _room, [1.3, 117.0, 343.2], [],
                            lambda a: min(a) > 0, []),
    "sabine_absorption_area": ("room_inverse", _room, [31.0, 0.7, 343.0, 0.003], [],
                               lambda a: min(a[:3]) > 0 <= a[3], [(1, "sabine")]),
    "eyring_mean_coefficient": ("room_inverse", _room, [117.0, 160.0, 1.1, 343.0, 0.002], [],
                                lambda a: min(a[:4]) > 0 <= a[4], [(2, "eyring")]),
    "rectangular_mode_frequency": ("room_modes", _room, [5.1, 3.7, 2.9, 1.0, 2.0, 1.0, 343.2],
                                   [3, 4, 5], lambda a: min(a[:3] + a[6:]) > 0, []),
    "mode_count": ("room_modes", _room, [210.0, 220.0, 47.0, 125.0, 343.2], [],
                   lambda a: min(a) > 0, []),
    "modal_density": ("room_modes", _room, [190.0, 205.0, 44.0, 250.0, 343.2], [],
                      lambda a: min(a) > 0, []),
    "mean_free_path": ("room_modes", _room, [210.0, 220.0], [], lambda a: min(a) > 0, []),
    "fitzroy_reverberation_time": ("room_modes", _room,
                                   [200.0, 60.0, 50.0, 30.0, 0.1, 0.3, 0.6, 343.2], [],
                                   lambda a: min(a) > 0 and max(a[4:7]) < 1, []),
}


def ext_bound(name: str, function: str, dtype: type) -> int:
    """Largest k of the function in its canonical fixture table of the same type."""
    path = ROOT / "tests/data" / f"{name}{'_f32' if dtype.__name__ == 'float32' else ''}.tsv"
    ks = [16]
    for line in path.read_text().splitlines():
        cells = line.split("\t")
        if line.startswith("#") or cells[0] != function:
            continue
        if "|" in line:  # packed table: one case per cell, k is the seventh field
            ks += [int(c.split("|")[6]) for c in cells[1:] if c.split("|")[6].isdigit()]
        elif cells[6].isdigit():
            ks.append(int(cells[6]))
    return max(ks)


def _ext_centre(mp: ModuleType, base: list, centre: str | float) -> float:
    """Resolve a named regime switch to its point for the base arguments."""
    a = [mp.mpf(v) for v in base]
    if centre == "critical":  # direct field equals reverberant field
        return float(mp.sqrt(a[1] * a[3] / (16 * mp.pi)))
    if centre == "sabine":  # absorption area 0: the end of the valid range
        return float(6 * mp.log(10) / (a[2] * a[3]))
    if centre == "eyring":
        return float(6 * mp.log(10) / (a[3] * a[4]))
    return float(centre)


def _ext_points(mp: ModuleType, np: ModuleType, dtype: type, spec: tuple) -> list[list]:
    """Switch points with 1 ulp on each side, then the scaled base points."""
    base, fixed, switches = spec[2], spec[3], spec[5]
    points = []
    for index, centre in switches:
        x = dtype(_ext_centre(mp, base, centre))
        for value in (np.nextafter(x, dtype(-np.inf)), x, np.nextafter(x, dtype(np.inf))):
            point = list(base)
            point[index] = float(value)
            points.append(point)
    free = [i for i in range(len(base)) if i not in fixed]
    for step, original in enumerate(FACTORS * 2):
        factor = original + step / 10000
        point = list(base)
        point[free[step % len(free)]] *= factor
        points.append(point)
    return points


def _ext_scale(mp: ModuleType, function: str, formula: Callable[..., object],
               exact: list, free: list) -> object:
    """Return |o| + sum |a do/da| over the free arguments."""
    value = formula(mp, function, exact)
    scale = mp.fabs(value)
    for i in free:
        def moved(x: object, i: int = i, exact: list = exact) -> object:
            return formula(mp, function, [*exact[:i], x, *exact[i + 1:]])
        scale += mp.fabs(exact[i] * mp.diff(moved, exact[i], direction=1))
    return scale


def _ext_row(mp: ModuleType, np: ModuleType, dtype: type, function: str,
             args: list) -> str | None:
    """One fresh row for the arguments, or None when the point is out of range."""
    name, formula, _, fixed, valid, _ = EXTENSIONS[function]
    if not valid(args):
        return None
    exact = [mp.mpf(v) for v in args]
    value = formula(mp, function, exact)
    if not mp.isfinite(value) or (function in {"sabine_absorption_area",
                                                 "eyring_mean_coefficient"}
                                  and not 0 < value < 1e300):
        return None
    free = [i for i in range(len(args)) if i not in fixed]
    scale = _ext_scale(mp, function, formula, exact, free)
    if abs(value) > np.finfo(dtype).max or 0 < abs(value) < np.finfo(dtype).tiny:
        return None
    bound = ext_bound(name, function, dtype)
    return "\t".join([dtype.__name__, function, "-",
                      ";".join(format(v, ".17g") for v in args),
                      mp.nstr(value, 17), mp.nstr(scale, 17), str(bound), "-"])


def _ext_rows(mp: ModuleType, np: ModuleType, dtype: type, target: int) -> list[str]:
    """Fresh route O rows of the extension functions; scale is |o| + sum |a do/da|."""
    output = []
    for function, spec in EXTENSIONS.items():
        count = 0
        for point in _ext_points(mp, np, dtype, spec):
            row = _ext_row(mp, np, dtype, function, [float(dtype(v)) for v in point])
            if row is None:
                continue
            output.append(row)
            count += 1
            if count >= target + 3 * len(spec[5]):
                break
        if count < target:
            message = f"SKIPPED: {count} fresh points for {function}, D2.28 asks {target}"
            raise SystemExit(message)
    return output


def main() -> None:
    """Load optional oracle dependencies and write only computed references."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=pathlib.Path)
    options = parser.parse_args()
    if options.upstream_src:
        sys.path.insert(0, str(options.upstream_src))
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    sys.path.insert(0, str(ROOT / "tools/sverif"))
    try:
        mp, np, oracle = [importlib.import_module(name)
                          for name in ("mpmath", "numpy", "gen_fixtures")]
    except ModuleNotFoundError as error:
        message = f"MISSING TOOL: {error.name}"
        raise SystemExit(message) from error
    try:
        version = oracle.F.package("acoustics").__version__
    except ModuleNotFoundError:
        version = "none"  # route X needs the package; the x column is then "-"

    with mp.workdps(60):
        lines = [(f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
                 f"mpmath {mp.__version__} upstream {version}"),
                 "type\tfunction\tvariant\targs\to\tscale\tk\tx"]
        for dtype, filename in ((np.float64, "values.tsv"), (np.float32, "values_f32.tsv")):
            lines.extend(_rows((oracle, mp, np), dtype, filename, route_x=version != "none"))
            lines.extend(_ext_rows(mp, np, dtype, 20))
            extra = importlib.import_module("filter_points")
            lines.extend(extra.rows(mp, np, dtype, oracle))  # D5.16: at least 20 points each
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
