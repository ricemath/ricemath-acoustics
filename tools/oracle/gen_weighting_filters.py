"""Generate digital weighting filter references, without calling the Rust crate."""

import argparse
import importlib
import math
import pathlib
import platform
import runpy
from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
signal = importlib.import_module("scipy.signal")
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
FORMULAS = runpy.run_path(str(pathlib.Path(__file__).with_name("formulas.py")))
MIRROR = runpy.run_path(str(pathlib.Path(__file__).with_name("mirror.py")))
Num = Any  # an mpmath number or a float; the mpmath factories are not types


def response(rows: list, f: float, fs: int, t: type | None = None) -> float:
    """Evaluate route O in complex arithmetic or mirror real arithmetic in the type."""
    if t is None:
        z = mp.exp(-2j * mp.pi * mp.mpf(f) / fs)
        h = mp.fprod((b0 + b1 * z + b2 * z**2) / (a0 + a1 * z + a2 * z**2)
                     for b0, b1, b2, a0, a1, a2 in rows)
        return 20 * mp.log10(abs(h))
    w = t(2) * t(np.pi) * (t(f) / t(fs))
    c, s = np.cos(w), np.sin(w)
    result = t(0)
    for r in rows:
        norms = []
        for b0, b1, b2 in (r[:3], r[3:]):
            re, im = (b0 + b2) * c + b1, (b0 - b2) * s
            norms.append(re * re + im * im)
        result = result + t(10) * (np.log10(norms[0]) - np.log10(norms[1]))
    return result


def power(d: list, s: Num) -> Num:
    """Return the squared size of d0 + d1 z + d2 z^2 with s = sin^2(pi f / fs)."""
    return ((d[0] + d[1] + d[2]) ** 2 * (1 - s) + (d[0] - d[1] + d[2]) ** 2 * s
            - 16 * d[0] * d[2] * s * (1 - s))


def design(weight: str, fs: int, lib: Num) -> list:
    """Design the sections before the gain; lib is mpmath (route O) or math (f64 mirror)."""
    pi = lib.pi
    poles = FORMULAS["weighting_poles"]()
    f1, f2, f3, f4 = [mp.mpf(x) if lib is mp else float(x) for x in poles]
    fs_ = lib.mpf(fs) if lib is mp else float(fs)
    p1, p2, p3, p4 = [lib.exp(-2 * pi * f / fs_) for f in (f1, f2, f3, f4)]
    low, d1 = [1, -2, 1], [1, -2 * p1, p1 * p1]
    d2, d4 = [1, -(p2 + p3), p2 * p3], [1, -2 * p4, p4 * p4]
    lows = [(low, d1)] + ([(low, d2)] if weight == "A" else [])
    m = min(fs_, 48000)

    def s_of(f: Num) -> Num:
        return lib.sin(pi * f / fs_) ** 2

    def y(f: Num) -> Num:
        s = s_of(f)

        def h(c: Num) -> Num:
            return f * f / (f * f + c * c)
        c = h(f1) ** 2 / (1 + (f / f4) ** 2) ** 2
        if weight == "A":
            c *= h(f2) * h(f3)
        lo = 1
        for num, den in lows:
            lo *= power(num, s) / power(den, s)
        return c / lo * power(d4, s)

    lim = (fs_ ** 2 * (1 - p1) ** 2 / (4 * pi ** 2 * f1 ** 2)) ** 2
    if weight == "A":
        lim *= (fs_ ** 2 * (1 - p2) * (1 - p3) / (4 * pi ** 2 * f2 * f3)) ** 2
    y0 = lim * (1 - p4) ** 4
    fa, fb = 0.32 * m, 0.45 * m
    sa, sb = s_of(fa), s_of(fb)
    ra = (y(fa) - y0 * (1 - sa)) / sa
    rb = (y(fb) - y0 * (1 - sb)) / sb
    b2c = (ra - rb) / (4 * (sb - sa))
    b1c = max(0, ra - 4 * b2c * (1 - sa))
    w = (lib.sqrt(y0) + lib.sqrt(b1c)) / 2
    b0 = (w + lib.sqrt(max(0, w * w + b2c))) / 2
    b1 = (lib.sqrt(y0) - lib.sqrt(b1c)) / 2
    b2 = -b2c / (4 * b0)
    rows = [low + d1] + ([low + d2] if weight == "A" else []) + [[b0, b1, b2, *d4]]
    return [[lib.mpf(v) if lib is mp else float(v) for v in r] for r in rows]


# Largest allowed difference from the curve (dB) from 10 Hz to min(20000, 0.45 fs).
LIMITS = {8000: 0.10, 16000: 0.15, 22050: 0.17, 32000: 0.20, 44100: 0.21, 48000: 0.21,
          96000: 0.002, 192000: 0.002}


def check_limits() -> None:
    """Assert that route O stays within the limits of the table against weighting_o."""
    for weight in ("A", "C"):
        for rate, limit in LIMITS.items():
            rows = design(weight, rate, mp)
            gain = 10 ** ((FORMULAS["weighting_o"](weight, mp.mpf(1000))
                           - response(rows, 1000, rate)) / 20)
            rows[0][:3] = [b * gain for b in rows[0][:3]]
            top = min(20000, 0.45 * rate)
            worst = max(abs(response(rows, float(f), rate)
                            - FORMULAS["weighting_o"](weight, mp.mpf(float(f))))
                        for f in np.geomspace(10, top, 200))
            assert worst <= limit, (weight, rate, float(worst), limit)


def write(t: type, date: str) -> None:
    """Write one type-specific table, with measured power-of-two bounds."""
    lines = [
        "# generator: tools/oracle/gen_weighting_filters.py version 2",
        (f"# python {platform.python_version()}, mpmath {mp.__version__},"
         f" numpy {np.__version__}, scipy {scipy.__version__}; date {date}"),
        "# O: mpmath 50 digits; X: scipy.signal.sosfreqz of the exact sections",
        "# bound: |y-o|<=k eps scale; scale=max(1,|o|); k=2^j>=4x mirror error in eps scale, >=16",
        "# args: fs;frequency or section;coefficient;capacity; variant: weighting/error case",
        "function\tvariant\targs\terror\to\tscale\tk\tx",
    ]
    records = []
    check_limits()
    for weight in ("A", "C"):
        for rate in (8000, 44100, 48000, 96000):
            designs = []
            for kind in (mp.mpf, t):
                backend = None if kind is mp.mpf else kind
                rows = design(weight, rate, mp if backend is None else math)
                analog = (FORMULAS["weighting_o"](weight, mp.mpf(1000)) if backend is None
                          else MIRROR["weighting"](np.float64, weight, np.float64(1000)))
                one_k = response(rows, 1000, rate, None if backend is None else np.float64)
                gain = 10 ** ((analog - one_k) / 20)
                rows[0][:3] = [b * gain for b in rows[0][:3]]
                if backend is not None:
                    rows = [[t(v) for v in r] for r in rows]
                designs.append(rows)
            exact, mirror = designs
            records.extend(("weighting_filter", weight, [rate, i, j, 3], "-", o, mirror[i][j], "-")
                           for i, row in enumerate(exact) for j, o in enumerate(row))
            sos_x = np.array([[float(v) for v in r] for r in exact])
            for frequency in np.geomspace(10, 0.45 * rate, 30):
                f = t(frequency)
                o = response(exact, float(f), rate)
                _, x = signal.sosfreqz(sos_x, worN=[float(f)], fs=rate)
                records.append(("sos_response_db", weight, [rate, float(f), 0, 3], "-", o,
                                response(mirror, float(f), rate, t), 20 * np.log10(abs(x[0]))))
    # Error cases use the same table format as numerical rows.
    errors = [(fn, "A", args, f"InvalidInput:{name}")
              for bad in (0, -1, float("nan"), float("inf")) for fn, args, name in (
                  ("weighting_filter", [bad, 0, 0, 3], "sample_rate"),
                  ("sos_response_db", [48000, bad, 0, 3], "frequency"))]
    errors += [("weighting_filter", "A", [fs, 0, 0, 3], "InvalidInput:sample_rate")
               for fs in (1, 2000)]
    errors += [("weighting_filter", w, [48000, 0, 0, cap], "InvalidInput:sos")
               for w, cap in (("A", 2), ("C", 1))]
    errors += [("sos_response_db", "A", [48000, f, 0, 3], "InvalidInput:frequency")
               for f in (24000, 48000)]
    errors += [("sos_filter", v, [48000, 0, 0, 3], f"InvalidInput:{v}")
               for v in ("sos", "state", "out", "input")]
    errors += [(fn, v, [48000, 1000, 0, 3], "NoValue")
               for fn, v in (("sos_filter", "overflow"), ("sos_response_db", "zero"))]
    records.extend((*case, 0, 0, "-") for case in errors)
    for fn, variant, args, error, o, mirrored, x in records:
        scale = max(1, float(abs(o)))
        numeric = mirrored.item() if isinstance(mirrored, np.floating) else mirrored
        units = abs(mp.mpf(numeric) - o) / (np.finfo(t).eps * scale)
        k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * units))))
        fields = [fn, variant, ";".join(map(str, args)), error, o, scale, k, x]
        lines.append("\t".join(map(str, fields)))
    name = "weighting_filters" + ("_f32" if t == np.float32 else "") + ".tsv"
    (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        date = parser.parse_args().date
        for kind in (np.float64, np.float32):
            write(kind, date)
