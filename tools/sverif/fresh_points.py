"""Generate supplemental O/X samples with the repository oracle, never the crate."""

import argparse
import datetime as dt
import importlib
import itertools
import pathlib
import sys
from types import ModuleType
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from mpmath.ctx_mp_python import mpnumeric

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
        centres = [("-", 0, [1000.0])]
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
        def w(f: "mpnumeric", name: str = name) -> "mpnumeric":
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
        count = 0
        bound = max(int(r[col["k"]]) for r in rows
                    if r[col["function"]] == function and r[col["k"]] != "-")
        target = COUNTS.get(function, 20)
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

def main() -> None:
    """Load optional oracle dependencies and write only computed references."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=pathlib.Path)
    options = parser.parse_args()
    if options.upstream_src:
        sys.path.insert(0, str(options.upstream_src))
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    try:
        mp, np, oracle = [importlib.import_module(name)
                          for name in ("mpmath", "numpy", "gen_fixtures")]
    except ModuleNotFoundError as error:
        message = f"SKIPPED: fresh O/X generation needs {error.name}"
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
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
