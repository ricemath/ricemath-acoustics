"""Write tests/data/time_weighting.tsv and its _f32 twin (row TIME-WEIGHTING-LMAX-LPEAK).

Run from the repository root with the oracle Python (mpmath, numpy, scipy):

    nice -n 10 <python> -I tools/oracle/gen_time_weighting.py --date YYYY-MM-DD

Route O is mpmath at 60 digits, route X is scipy.signal.lfilter in float64, and k comes from
a numpy mirror of the method of the crate in the type of the file.
"""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.signal import lfilter

mp.mp.dps = 60
DATA = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data"
EMS, LMAX, PEAK = "exponential_mean_squares", "max_time_weighted_level", "peak_level"
NAN, INF = float("nan"), float("inf")
RATES, TAUS, REF = (8000.0, 48000.0), (0.125, 1.0), 2e-5


def tone(period: int, amplitude: float) -> list[float]:
    """Return one period of a sine."""
    return [amplitude * math.sin(2 * math.pi * i / period) for i in range(period)]


# (n, start, end, block): p_i = block[i % len(block)] for start <= i < end, else 0.
SIGNALS = [
    (400, 0, 400, tone(8, 1.0)),  # tones
    (2000, 0, 2000, tone(16, 0.02)),
    (1200, 200, 700, tone(10, 3.0)),  # burst
    (1000, 100, 1000, [0.5]),  # step
    (600, 30, 31, [2.0]),  # impulse
]


def pressures(sig: tuple, kind: type) -> list:
    """Return the samples of a signal, rounded to the type."""
    n, start, end, block = sig
    b = [kind(v) for v in block]
    return [b[i % len(b)] if start <= i < end else kind(0) for i in range(n)]


def recursion(p: list, g: object, zero: object) -> list:
    """Return y_n = y_(n-1) + g (p_n^2 - y_(n-1)) in the number type of the inputs."""
    y, out = zero, []
    for v in p:
        y = y + g * (v * v - y)
        out.append(y)
    return out


def routes(fn: str, at: int, inputs: tuple, kind: type) -> tuple:
    """Return (o, scale, x, mirror) of one row; inputs are (fs, tau, ref, signal)."""
    fs, tau, ref, sig = inputs
    p = pressures(sig, kind)
    fs, tau, ref = kind(fs), kind(tau), kind(ref)
    exact = [mp.mpf(float(v)) for v in p]
    wide = np.array([float(v) for v in p])
    peak = max(abs(v) for v in exact)
    mpeak = max(abs(v) for v in p)
    mref, twenty, ten = mp.mpf(float(ref)), kind(20), kind(10)
    if fn == PEAK:
        o = 20 * mp.log10(peak / mref)
        x = 20 * np.log10(np.max(np.abs(wide)) / float(ref))
        mirror = twenty * np.log10(mpeak / ref)
        return o, abs(o) + 20 / mp.log(10), x, mirror
    g = -mp.expm1(-1 / (mp.mpf(float(fs)) * mp.mpf(float(tau))))
    gx = -math.expm1(-1 / (float(fs) * float(tau)))
    gm = -np.expm1(-kind(1) / (fs * tau))
    y = recursion(exact, g, mp.mpf(0))
    yx = lfilter([gx], [1, gx - 1], wide * wide)
    if fn == EMS:
        mirror = recursion(p[: at + 1], gm, kind(0))[at]
        return y[at], max(v * v for v in exact[: at + 1]), yx[at], mirror
    o = 10 * mp.log10(max(y) / mref**2)
    x = 10 * np.log10(np.max(yx) / float(ref) ** 2)
    scaled = recursion([v / mpeak for v in p], gm, kind(0))
    mirror = twenty * np.log10(mpeak / ref) + ten * np.log10(max(scaled))
    return o, abs(o) + 20 / mp.log(10), x, mirror


def cases() -> list[tuple]:
    """Return the value rows as (function, at, fs, tau, ref, signal)."""
    rows = []
    for sig in SIGNALS:
        n, start = sig[0], sig[1]
        for fs in RATES:
            for tau in TAUS:
                rows += [(EMS, at, fs, tau, REF, sig) for at in (start + 1, n // 2, n - 1)]
                rows += [(LMAX, 0, fs, tau, ref, sig) for ref in (REF, 1.0)]
        rows += [(PEAK, 0, 8000.0, 0.125, ref * m, sig)
                 for ref in (REF, 1.0, 1e-3) for m in (1.0, 2.0, 7.0, 0.3)]
    return rows


def errors() -> list[tuple]:
    """Return the error rows as (function, variant, fs, tau, ref, signal, error)."""
    ok, zero = (4, 0, 4, [1.0]), (4, 0, 4, [0.0])
    empty, nan, inf = (0, 0, 0, [1.0]), (4, 0, 4, [1.0, NAN]), (4, 0, 4, [INF])
    rows = []
    for fn in (EMS, LMAX, PEAK):
        rows += [(fn, 0, 8.0, 1.0, 1.0, s, "InvalidInput:pressures") for s in (empty, nan, inf)]
    for fn in (EMS, LMAX):
        for bad in (0.0, -1.0, NAN, INF):
            rows.append((fn, 0, bad, 1.0, 1.0, ok, "InvalidInput:sample_rate"))
            rows.append((fn, 0, 8.0, bad, 1.0, ok, "InvalidInput:time_constant"))
    rows += [(EMS, size, 8.0, 1.0, 1.0, ok, "InvalidInput:out") for size in (0, 3)]
    for fn in (LMAX, PEAK):
        rows += [(fn, 0, 8.0, 1.0, bad, ok, "InvalidInput:reference")
                 for bad in (0.0, -1.0, NAN, INF)]
        rows.append((fn, 0, 8.0, 1.0, 1.0, zero, "NoValue"))
    return rows


def text(v: float) -> str:
    """Return the shortest round-trip text of a float."""
    return repr(float(v))


def row(fn: str, variant: int, inputs: tuple, kind: type, tail: list[str]) -> str:
    """Return one line; inputs are (fs, tau, ref, signal), rounded to the type."""
    fs, tau, ref, (n, start, end, block) = inputs
    args = [text(kind(v)) for v in (fs, tau, ref)] + [str(n), str(start), str(end)]
    args += [text(kind(v)) for v in block]
    return "\t".join([fn, str(variant) if fn == EMS else "-", ";".join(args), *tail])


def write(name: str, kind: type, date: str) -> None:
    """Write one data file."""
    eps = float(np.finfo(kind).eps)
    lines = [
        "# generator: tools/oracle/gen_time_weighting.py",
        (f"# python {platform.python_version()}, mpmath {mp.__version__},"
         f" numpy {np.__version__}, scipy {scipy.__version__}; date {date}"),
        "# route o: mpmath at 60 digits; route x: scipy.signal.lfilter in float64",
        "# bound: |y - o| <= k eps scale; scale: max p^2 up to n (y_n), |o| + 20 / ln 10 (levels);",
        "# k: the power of two >= 4 x the error of the numpy mirror in the type, at least 16",
        ("# args: fs;time_constant;reference;n;start;end;block...;"
         " p_i = block[i % len] for start <= i < end, else 0"),
        "# variant: the index n of y_n (in an InvalidInput:out row, the length of out)",
        "function\tvariant\targs\terror\to\tscale\tk\tx",
    ]
    for fn, at, fs, tau, ref, sig in cases():
        o, scale, x, mirror = routes(fn, at, (fs, tau, ref, sig), kind)
        scale = float(scale)
        err = float(abs(mp.mpf(float(mirror)) - o))
        units = err / (eps * scale) if scale else 0.0
        k = max(16, 2 ** math.ceil(math.log2(max(4 * units, 1))))
        tail = ["-", text(o), text(scale), str(k), text(x)]
        lines.append(row(fn, at, (fs, tau, ref, sig), kind, tail))
    for fn, at, fs, tau, ref, sig, error in errors():
        lines.append(row(fn, at, (fs, tau, ref, sig), kind, [error, "-", "-", "-", "-"]))
    (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    for fn in (EMS, LMAX, PEAK):
        mine = [line.split("\t") for line in lines if line.startswith(fn + "\t")]
        print(name, fn, len(mine), sum(f[3] != "-" for f in mine),
              max(int(f[6]) for f in mine if f[3] == "-"))


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser(description="Write the time weighting data.")
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    DATA.mkdir(exist_ok=True)
    write("time_weighting.tsv", np.float64, date)
    write("time_weighting_f32.tsv", np.float32, date)


if __name__ == "__main__":
    main()
