"""Generate independent noise-dose rows; run with oracle Python -I and --date YYYY-MM-DD."""

import argparse
import importlib
import math
import pathlib
import platform
import runpy

import numpy as np

# The oracle dependency is loaded at runtime, like the other optional oracle packages.
mp = importlib.import_module("mpmath")
HERE = pathlib.Path(__file__).resolve().parent
DB = runpy.run_path(str(HERE / "formulas.py"))["db_from_ratio_o"]
LEX, DOSE, TIME, TWA = "daily_exposure_level", "noise_dose", "allowed_duration", "dose_to_twa"
DATA = HERE.parents[1] / "tests" / "data"


CASES = {}
for kind in (np.float64, np.float32):
    rows = []
    high = 380 if kind == np.float32 else 3500
    for i in range(40):
        q, n = 3 + i % 3, 1 + i % 20
        top = high if i % 9 == 0 else 20 + i * 2
        levels = [max(0, top - j * q) for j in range(n)]
        times = [0.125 * (1 + j % 7) for j in range(n)]
        lc = top - (i % 5) * q
        rows += [
            (LEX, [levels, times, 8], "-"),
            (DOSE, [levels, times, lc, 8, q, top - 2 * q], "-"),
            (TIME, [top, lc, 8, q], "-"),
            (TWA, [10 ** ((i - 20) / 4), lc, q], "-"),
        ]
    # Textbook powers overflow here, while the final exposure level is finite.
    rows += [
        (LEX, [[high, 85], [0, 8], 8], "-"),
        (LEX, [[high, 0], [1, 1], 8], "-"),
        (DOSE, [[high, 85], [0, 8], 85, 8, 3, 80], "-"),
        (DOSE, [[85], [8], 85, 8, 3, 85], "-"),
        (DOSE, [[85], [8], 85, 8, 3, 86], "NoValue"),
        (DOSE, [[high], [8], 0, 8, 3, 0], "NoValue"),
        (TIME, [high, 0, 8, 3], "-"),
    ]
    bases = {
        LEX: [[85], [8], 8],
        DOSE: [[85], [8], 85, 8, 3, 80],
        TIME: [85, 85, 8, 3],
        TWA: [100, 85, 3],
    }
    names = {
        LEX: ["levels", "durations", "reference_duration"],
        DOSE: [
            "levels",
            "durations",
            "criterion_level",
            "criterion_duration",
            "exchange_rate",
            "threshold",
        ],
        TIME: ["level", "criterion_level", "criterion_duration", "exchange_rate"],
        TWA: ["dose", "criterion_level", "exchange_rate"],
    }
    for fn, base in bases.items():
        for at, name in enumerate(names[fn]):
            bads = [float("nan"), float("inf"), -float("inf")]
            if name in ("durations", "dose"):
                bads += [-1]
            if name.endswith("duration") or name == "exchange_rate":
                bads += [0, -1]
            for bad in bads:
                args = base.copy()
                args[at] = [bad] if isinstance(base[at], list) else bad
                rows.append((fn, args, f"InvalidInput:{name}"))
        if fn in (LEX, DOSE):
            for levels, times in (([], []), ([85], []), ([], [8]), ([85, 80], [8])):
                rows.append((fn, [levels, times, *base[2:]], "InvalidInput:durations"))
            rows.append((fn, [[85], [0], *base[2:]], "NoValue"))
    rows.append((TWA, [0, 85, 3], "NoValue"))
    CASES[kind] = rows


def floating(fn: str, a: list, k: type, *, textbook: bool = False) -> np.floating:
    """Numpy float mirror; route X instead uses unscaled textbook float64 forms."""
    two, ten = k(2), k(10)
    if fn in (LEX, DOSE):
        levels, times = (np.array(v, dtype=k) for v in a[:2])
        if textbook:
            if fn == LEX:
                return ten * np.log10(np.sum(times * np.power(ten, levels / ten)) / a[2])
            lc, tc, q, threshold = a[2:]
            mask = levels >= threshold
            return k(100) * np.sum(times[mask] / (tc * np.power(two, -(levels[mask] - lc) / q)))
        mask = times > 0
        origin, step, tc = k(0), ten, k(1)
        if fn == DOSE:
            origin, tc, q, threshold = a[2:]
            step = q / np.log10(two)
            mask &= levels >= threshold
        e = (levels[mask] - origin) / step + np.log10(times[mask])
        largest = max(e)
        total = k(0)
        for v in e:
            total += np.power(ten, v - largest)
        log = largest + np.log10(total)
        return (
            ten * (log - np.log10(a[2])) if fn == LEX else np.power(ten, two + log - np.log10(tc))
        )
    if fn == TIME:
        level, lc, tc, q = a
        return (
            tc * np.power(two, -(level - lc) / q)
            if textbook
            else np.power(ten, np.log10(tc) - (level - lc) / q * np.log10(two))
        )
    d, lc, q = a
    return (
        lc + q * np.log2(d / k(100)) if textbook else lc + q * (np.log10(d) - two) / np.log10(two)
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(50), np.errstate(all="ignore"):
        for kind in (np.float64, np.float32):
            lines = [
                "# generator: tools/oracle/gen_noise_dose.py version 1",
                (
                    f"# python {platform.python_version()}; mpmath {mp.__version__};"
                    f" numpy {np.__version__}; date {date}"
                ),
                "# O: mpmath 50 digits; X: numpy float64 textbook forms; invalid X dropped",
                "# bound: |y-o| <= k eps scale; scale: |o| plus an upper bound on sum |a do/da|",
                ("# threshold is a selector, excluded from derivatives; "
                 "durations: same units as Tc/T0"),
                "# k: power of two >= 4 times numpy mirror error / (eps scale), at least 16",
                "# args: semicolon-separated arguments; slices comma-separated, empty slice _",
                "function\tvariant\targs\terror\to\tscale\tk\tx",
            ]
            for i, (fn, args, error) in enumerate(CASES[kind]):
                a = [[kind(v) for v in x] if isinstance(x, list) else kind(x) for x in args]
                encoded = [
                    (",".join(repr(float(v)) for v in x) or "_")
                    if isinstance(x, list)
                    else repr(float(x))
                    for x in a
                ]
                tail = [error, "-", "-", "-", "-"]
                if error == "-":
                    exact: list = [
                        [mp.mpf(float(v)) for v in x] if isinstance(x, list) else mp.mpf(float(x))
                        for x in a
                    ]
                    if fn in (LEX, DOSE):
                        levels, times = exact[:2]
                        if fn == LEX:
                            energy = sum(
                                t * mp.power(10, level / 10)
                                for level, t in zip(levels, times, strict=True)
                            )
                            o = DB(energy / exact[2], 10)
                            scale = abs(o) + sum(abs(level) for level in levels) + 20 / mp.log(10)
                        else:
                            lc, tc, q, threshold = exact[2:]
                            o = 100 * sum(
                                t / tc * mp.power(2, (level - lc) / q)
                                for level, t in zip(levels, times, strict=True)
                                if level >= threshold
                            )
                            spread = max(abs(level - lc) for level in levels)
                            condition = sum(abs(level) for level in levels) + abs(lc) + spread
                            scale = abs(o) * (3 + condition * mp.log(2) / q)
                    elif fn == TIME:
                        level, lc, tc, q = exact
                        o = tc * mp.power(2, -(level - lc) / q)
                        scale = abs(o) * (
                            2 + (abs(level) + abs(lc) + abs(level - lc)) * mp.log(2) / q
                        )
                    else:
                        d, lc, q = exact
                        shift = q * mp.log(d / 100, 2)
                        o = lc + shift
                        scale = abs(lc + shift) + abs(lc) + abs(shift) + q / mp.log(2)
                    if abs(o) > float(np.finfo(kind).max) or (
                        fn in (TIME, DOSE) and kind(float(o)) == 0
                    ):
                        tail[0] = "NoValue"
                    else:
                        mirror = floating(fn, a, kind)
                        units = float(
                            abs(mp.mpf(float(mirror)) - o) / (float(np.finfo(kind).eps) * scale)
                        )
                        bound = max(16, 2 ** math.ceil(math.log2(max(1, 4 * units))))
                        wide = [
                            [float(v) for v in x] if isinstance(x, list) else float(x) for x in a
                        ]
                        x = floating(fn, wide, np.float64, textbook=True)
                        valid_x = (
                            np.isfinite(x) and abs(mp.mpf(float(x)) - o) <= mp.mpf("1e-6") * scale
                        )
                        tail = [
                            "-",
                            repr(float(o)),
                            repr(float(scale)),
                            str(bound),
                            repr(float(x)) if valid_x else "-",
                        ]
                lines.append("\t".join([fn, str(i), ";".join(encoded), *tail]))
            suffix = "_f32" if kind == np.float32 else ""
            (DATA / f"noise_dose{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
