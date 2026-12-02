"""Generate independent weighted band fixtures from the documented equations."""
import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def weighting(w: str, f: mp.mpf) -> mp.mpf:
    """Route O: documented pole form at the active mpmath precision."""
    poles = (
        20.598997057568145, 107.65264864304628, 737.8622307362899, 12194.21714799801
    )
    f1, f2, f3, f4 = map(mp.mpf, poles)

    def term(x: mp.mpf) -> mp.mpf:
        return 10 * mp.log10(1 + x * x)
    if w == "A":
        return (((2 - 2 * term(f1 / f)) - term(f2 / f)) - term(f3 / f)) - 2 * term(f / f4)
    if w == "C":
        return (mp.mpf("0.062") - 2 * term(f1 / f)) - 2 * term(f / f4)
    return mp.mpf(0)


def centre(b: int, i: int) -> mp.mpf:
    """Return the exact fractional-octave centre."""
    p = mp.mpf(3 * i) / (10 * b) if b % 2 else mp.mpf(3 * (2 * i + 1)) / (20 * b)
    return 1000 * mp.power(10, p)


def mirror_weight(w: str, f: float) -> np.float64:
    """Return the independent numpy textbook weighting mirror."""
    poles = (20.598997057568145, 107.65264864304628, 737.8622307362899, 12194.21714799801)
    f1, f2, f3, f4 = map(np.float64, poles)
    f = np.float64(f)
    def term(x: np.float64) -> np.float64:
        return np.float64(20) * np.log10(np.sqrt(np.float64(1) + x * x))
    if w == "A":
        return ((2 - 2 * term(f1 / f) - term(f2 / f) - term(f3 / f)) - 2 * term(f / f4))
    if w == "C":
        return 0.062 - 2 * term(f1 / f) - 2 * term(f / f4)
    return np.float64(0)


def generate(bits: int, date: str) -> None:
    """Write one type-specific generated table."""
    typ = np.float32 if bits == 32 else np.float64
    eps = np.finfo(typ).eps
    rows = []
    for w in "ACZ":
        for b, n in ((1, 8), (3, 12)):
            levels = [mp.mpf(-24 + (i * 11) % 57) for i in range(n)]
            vals = [levels[i] + weighting(w, centre(b, -20 + i)) for i in range(n)]
            m = max(vals)
            total = m + 10 * mp.log10(sum(mp.power(10, (v-m)/10) for v in vals))
            xvals = [
                typ(float(levels[i])) + mirror_weight(w, float(centre(b, -20 + i)))
                for i in range(n)
            ]
            xm = max(xvals)
            xtotal = xm + typ(10) * np.log10(sum(typ(10) ** ((v-xm)/typ(10)) for v in xvals))
            scale = max(1.0, abs(float(total)), sum(abs(float(v)) for v in vals))
            err = abs(float(xtotal) - float(total))
            k = max(16, 2 ** math.ceil(math.log2(max(1, err / (eps * scale)) * 4)))
            args = f"{b};-20;{n};" + ";".join(str(float(v)) for v in levels)
            rows.append((
                "weighted_total_level", w, args, "-", mp.nstr(total, 17),
                f"{scale:.17g}", str(k), f"{float(xtotal):.17g}"
            ))
            for i, (v, xv) in enumerate(zip(vals, xvals, strict=True)):
                scale1 = max(1.0, abs(float(v)), abs(float(levels[i])))
                band_args = f"{b};{-20+i};1;{float(levels[i])}"
                rows.append((
                    "weighted_band_levels", w, band_args, "-", mp.nstr(v, 17),
                    f"{scale1:.17g}", "16", f"{float(xv):.17g}"
                ))
    head = [
        "# generator: tools/oracle/gen_weighted_bands.py version 1",
        (
            f"# python {platform.python_version()}, mpmath {mp.__version__}, "
            f"numpy {np.__version__}; date {date}"
        ),
        "# O: mpmath 50 digits; X: numpy float64 textbook weighting equations",
        "# bound: |y-o|<=k eps scale; k=2^j>=4x mirror error, >=16",
        "# args: fraction;first_index;count;band levels; variant: A/C/Z",
        "function\tvariant\targs\terror\to\tscale\tk\tx",
    ]
    filename = "weighted_bands_f32.tsv" if bits == 32 else "weighted_bands.tsv"
    content = "\n".join(head + ["\t".join(row) for row in rows]) + "\n"
    (DATA / filename).write_text(content)


def main() -> None:
    """Parse generator options and write both tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 50
    generate(64, args.date)
    generate(32, args.date)


if __name__ == "__main__":
    main()
