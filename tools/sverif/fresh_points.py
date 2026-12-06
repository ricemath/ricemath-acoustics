"""Generate supplemental route O/X points; never call the Rust implementation."""

import argparse
import datetime
import importlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main():
    """Perturb valid oracle inputs, rejecting collisions after each type rounding."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=pathlib.Path)
    options = parser.parse_args()
    if options.upstream_src:
        sys.path.insert(0, str(options.upstream_src))
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    try:
        mp = importlib.import_module("mpmath")
        np = importlib.import_module("numpy")
        oracle = importlib.import_module("gen_fixtures")
    except ModuleNotFoundError as error:
        raise SystemExit(f"SKIPPED: fresh O/X generation needs {error.name}") from error
    mp.mp.dps = 60
    specs = oracle.build_specs()
    lines = [f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} "
             f"mpmath {mp.__version__} upstream {oracle.F.ACOUSTICS_VERSION}",
             "type\tfunction\tvariant\targs\to\tscale\tk\tx"]
    for dtype, filename in [(np.float64, "values.tsv"), (np.float32, "values_f32.tsv")]:
        table = [line.split("\t") for line in (ROOT / "tests/fixtures" / filename)
                 .read_text().splitlines() if not line.startswith("#")]
        columns, rows = table[0], table[1:]
        col = {name: columns.index(name) for name in columns}
        key = lambda args: tuple(float(dtype(value)) for value in args)
        occupied = {(r[col["function"]], r[col["variant"]], key(r[col["args"]].split(";")))
                    for r in rows if r[col["args"]] != "-"}
        gen = oracle.Gen(oracle.Typ(dtype))
        for function, candidates in oracle.value_rows().items():
            count = 0
            bound = max(int(r[col["k"]]) for r in rows
                        if r[col["function"]] == function and r[col["k"]] != "-")
            for variant, original in candidates:
                for factor in [1.0137, 0.9863, 1.0719, 0.9281, 1.1213, 0.8787]:
                    args = list(original)
                    index = 1 if function == "band_index" else 0
                    if function in {"exact_centre_frequency", "band_edges"}:
                        args[0] = 7
                        args[1] += 1
                    else:
                        args[index] *= factor
                    args = [float(dtype(value)) for value in args]
                    point = function, variant, key(args)
                    if point in occupied or specs[function].check(variant, args):
                        continue
                    try:
                        exact_args = [mp.mpf(value) for value in args]
                        value = specs[function].o(variant, exact_args)
                        scale = gen.scale(specs[function], value, variant, exact_args)
                    except (oracle.F.NoValueError, ValueError, OverflowError):
                        continue
                    if not mp.isfinite(value) or abs(value) > gen.typ.max:
                        continue
                    upstream = gen.route_x(function, specs[function], variant, args, (value, scale))
                    lines.append("\t".join([dtype.__name__, function, variant,
                                           ";".join(format(v, ".17g") for v in args),
                                           mp.nstr(value, 17), mp.nstr(scale, 17), str(bound),
                                           "-" if upstream is None else format(upstream, ".17g")]))
                    occupied.add(point)
                    count += 1
                    if count == 6:
                        break
                if count == 6:
                    break
            if count < 3:
                raise SystemExit(f"SKIPPED: insufficient fresh points for {function}")
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
