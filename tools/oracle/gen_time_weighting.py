"""Write tests/data/time_weighting.tsv and its _f32 twin (row TIME-WEIGHTING-LMAX-LPEAK).

Run: nice -n 10 <oracle python> -I tools/oracle/gen_time_weighting.py --date YYYY-MM-DD
"""

import argparse
import importlib
import itertools
import math
import pathlib
import platform
import runpy

import mpmath as mp
import numpy as np

# Loaded by name, as formulas.py does: only the oracle Python has scipy.
scipy = importlib.import_module("scipy")
lfilter = importlib.import_module("scipy.signal").lfilter
HERE = pathlib.Path(__file__).resolve().parent
DATA = HERE.parent.parent / "tests" / "data"
DB = runpy.run_path(str(HERE / "formulas.py"))["db_from_ratio_o"]
EMS, LMAX, PEAK = "exponential_mean_squares", "max_time_weighted_level", "peak_level"
NAN, INF = float("nan"), float("inf")
RATES, TAUS, REF = (8000.0, 48000.0), (0.125, 1.0), 2e-5
# (n, start, end, block): p_i = block[i % len(block)] for start <= i < end, else 0.
SIGNALS = [
    (n, start, end, [a * math.sin(2 * math.pi * i / m) for i in range(m)])
    for n, start, end, m, a in ((400, 0, 400, 8, 1.0), (2000, 0, 2000, 16, 0.02),
                                (1200, 200, 700, 10, 3.0))  # tones and a burst
] + [(1000, 100, 1000, [0.5]), (600, 30, 31, [2.0])]  # step, impulse


def pressures(sig: tuple, kind: type) -> list:
    """Return the samples of a signal, rounded to the type."""
    n, start, end, block = sig
    b = [kind(v) for v in block]
    return [b[i % len(b)] if start <= i < end else kind(0) for i in range(n)]


def routes(fn: str, at: int, inputs: tuple, kind: type) -> tuple:
    """Return (o, scale, x, mirror) of one row; inputs are (fs, tau, ref, signal)."""
    p = pressures(inputs[3], kind)
    fs, tau, ref = (kind(v) for v in inputs[:3])
    exact = [mp.mpf(float(v)) for v in p]
    wide = np.array(p, dtype=np.float64)
    mpeak = max(abs(v) for v in p)
    mref = mp.mpf(float(ref))
    if fn == PEAK:
        o = DB(max(abs(v) for v in exact) / mref, 20)
        x = 20 * np.log10(np.max(np.abs(wide)) / float(ref))
        return o, abs(o) + 20 / mp.log(10), x, kind(20) * np.log10(mpeak / ref)
    g = -mp.expm1(-1 / (mp.mpf(float(fs)) * mp.mpf(float(tau))))
    gx = -math.expm1(-1 / (float(fs) * float(tau)))
    gm = -np.expm1(-kind(1) / (fs * tau))
    # Lmax mirrors the crate: the samples are scaled by the peak before squaring.
    mirrored = p[: at + 1] if fn == EMS else [v / mpeak for v in p]
    y, ym = (
        list(itertools.accumulate(s, lambda a, v, h=h: a + h * (v * v - a), initial=z))[1:]
        for s, h, z in ((exact, g, mp.mpf(0)), (mirrored, gm, kind(0)))
    )
    yx = lfilter([gx], [1, gx - 1], wide * wide)
    if fn == EMS:
        return y[at], max(v * v for v in exact[: at + 1]), yx[at], ym[at]
    o = DB(max(y) / mref**2, 10)
    x = 10 * np.log10(np.max(yx) / float(ref) ** 2)
    mirror = kind(20) * np.log10(mpeak / ref) + kind(10) * np.log10(max(ym))
    return o, abs(o) + 20 / mp.log(10), x, mirror


def table() -> list[tuple]:
    """Return all rows as (function, at, (fs, tau, ref, signal), error or "-")."""
    rows = []
    for sig, fs, tau in itertools.product(SIGNALS, RATES, TAUS):
        rows += [(EMS, at, (fs, tau, REF, sig), "-")
                 for at in (sig[1] + 1, sig[0] // 2, sig[0] - 1)]
        rows += [(LMAX, 0, (fs, tau, ref, sig), "-") for ref in (REF, 1.0)]
    rows += [(PEAK, 0, (8000.0, 0.125, ref * m, sig), "-") for sig, ref, m in
             itertools.product(SIGNALS, (REF, 1.0, 1e-3), (1.0, 2.0, 7.0, 0.3))]
    # Error rows.
    ok, zero = (4, 0, 4, [1.0]), (4, 0, 4, [0.0])
    empty, nan, inf = (0, 0, 0, [1.0]), (4, 0, 4, [1.0, NAN]), (4, 0, 4, [INF])
    rows += [(fn, 0, (8.0, 1.0, 1.0, s), "InvalidInput:pressures")
             for fn in (EMS, LMAX, PEAK) for s in (empty, nan, inf)]
    for fn, bad in itertools.product((EMS, LMAX), (0.0, -1.0, NAN, INF)):
        rows.extend((
            (fn, 0, (bad, 1.0, 1.0, ok), "InvalidInput:sample_rate"),
            (fn, 0, (8.0, bad, 1.0, ok), "InvalidInput:time_constant"),
        ))
    rows += [(EMS, size, (8.0, 1.0, 1.0, ok), "InvalidInput:out") for size in (0, 3)]
    for fn in (LMAX, PEAK):
        rows += [(fn, 0, (8.0, 1.0, bad, ok), "InvalidInput:reference")
                 for bad in (0.0, -1.0, NAN, INF)]
        rows.append((fn, 0, (8.0, 1.0, 1.0, zero), "NoValue"))
    return rows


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
    for fn, at, inputs, error in table():
        n, start, end, block = inputs[3]
        args = [repr(float(kind(v))) for v in inputs[:3]] + [str(n), str(start), str(end)]
        args += [repr(float(kind(v))) for v in block]
        tail = [error, "-", "-", "-", "-"]
        if error == "-":
            o, scale, x, mirror = routes(fn, at, inputs, kind)
            err = float(abs(mp.mpf(float(mirror)) - o))
            units = err / (eps * float(scale)) if scale else 0.0
            k = max(16, 2 ** math.ceil(math.log2(max(4 * units, 1))))
            tail = ["-", repr(float(o)), repr(float(scale)), str(k), repr(float(x))]
        variant = str(at) if fn == EMS else "-"
        lines.append("\t".join([fn, variant, ";".join(args), *tail]))
    (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Write the time weighting data.")
    parser.add_argument("--date", required=True)
    DATE = parser.parse_args().date
    with mp.workdps(60):
        for suffix, KIND in (("", np.float64), ("_f32", np.float32)):
            write(f"time_weighting{suffix}.tsv", KIND, DATE)
