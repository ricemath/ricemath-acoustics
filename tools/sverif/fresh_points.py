"""Generate supplemental O/X samples with the repository oracle, never the crate."""

import argparse
import datetime as dt
import importlib
import itertools
import pathlib
import sys
from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]

def _candidates(function: str, candidates: list) -> list:
    """Perturb continuous inputs, keeping integer band arguments integral."""
    result = []
    for (variant, original), factor in itertools.product(
        candidates, [1.0137, 0.9863, 1.0719, 0.9281, 1.1213, 0.8787]
    ):
        args = list(original)
        if not args:
            continue
        if function in {"exact_centre_frequency", "band_edges"}:
            args[:2] = [7, args[1] + 1]
        else:
            args[1 if function == "band_index" else 0] *= factor
        result.append((variant, args))
    return result

def _rows(oracle: ModuleType, mp: ModuleType, dtype: type, filename: str,
          *, route_x: bool) -> list[str]:
    """Reject existing rounded inputs and retain the original per-function bounds."""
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
        for variant, values in _candidates(function, candidates):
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
            if count == 6:
                break
        if count < 3:
            message = f"SKIPPED: insufficient fresh points for {function}"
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
            lines.extend(_rows(oracle, mp, dtype, filename, route_x=version != "none"))
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
