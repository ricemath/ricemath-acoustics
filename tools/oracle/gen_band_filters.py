"""Generate Butterworth band-pass SOS references, without calling the Rust crate."""

import argparse
import importlib
import math
import pathlib
import platform
import runpy

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
signal = importlib.import_module("scipy.signal")
ORACLE = pathlib.Path(__file__).resolve().parent
DATA = ORACLE.parents[1] / "tests" / "data"
RESPONSE = runpy.run_path(str(ORACLE / "gen_weighting_filters.py"))["response"]
CASES = [(1, -5, 1, 44100), (1, 0, 2, 48000), (1, 3, 3, 44100), (1, -2, 4, 48000),
         (3, -15, 4, 44100), (3, 0, 3, 48000), (3, 9, 2, 44100), (3, -6, 1, 48000)]


def design(t: type, fraction: int, index: int, order: int, fs: int) -> tuple[list, list[float]]:
    """Design the filter in mpmath (t = mp.mpf) or in the float mirror (numpy scalar type)."""
    exact = t is mp.mpf
    sqrt, sin, cos = (mp.sqrt, mp.sin, mp.cos) if exact else (np.sqrt, np.sin, np.cos)
    pi, one, two, ten, fsv = (mp.pi if exact else t(np.pi)), t(1), t(2), t(10), t(fs)
    p = (t(3) * t(index)) / (ten * t(fraction)) if fraction % 2 else (
        t(3) * (two * t(index) + one)) / (t(20) * t(fraction))
    h = t(3) / (t(20) * t(fraction))
    edges = [t(1000) * ten ** (p - h), t(1000) * ten ** (p + h)]
    w1, w2 = [two * fsv * sin(pi * (f / fsv)) / cos(pi * (f / fsv)) for f in edges]
    w0, half = sqrt(w1 * w2), (w2 - w1) / two
    tt = w0 / (two * fsv)
    c, s = (one - tt * tt) / (one + tt * tt), two * tt / (one + tt * tt)
    gain, rows = one, []
    for k in range(1, order + 1):
        ang = pi * t(2 * k + order - 1) / (two * t(order))
        qr, qi = cos(ang) * half, sin(ang) * half
        dr, di = qr * qr - qi * qi - w0 * w0, qr * qi + qi * qr
        m = sqrt(dr * dr + di * di)
        if dr >= 0:
            rr = sqrt((m + dr) / two)
            ri = di / (two * rr)
        else:
            ri = sqrt((m - dr) / two)
            rr = di / (two * ri)
        cand = [(qr + rr, qi + ri), (qr - rr, qi - ri)]
        sr, si = cand[0] if cand[0][1] > cand[1][1] else cand[1]
        nr, ni, dn, dd = two * fsv + sr, si, two * fsv - sr, -si
        d = dn * dn + dd * dd
        zr, zi = (nr * dn + ni * dd) / d, (ni * dn - nr * dd) / d
        a1, a2 = -two * zr, zr * zr + zi * zi
        re, im = (one + a2) * c + a1, (one - a2) * s
        gain = gain * sqrt(re * re + im * im) / (two * s)
        rows.append([one, t(0), -one, one, a1, a2])
    rows[0][0], rows[0][2] = gain, -gain
    return rows, [float(f) for f in edges]


def main(date: str) -> None:
    """Write the one data file with the k of both types."""
    lines = [
        "# generator: tools/oracle/gen_band_filters.py version 1",
        (f"# python {platform.python_version()}, mpmath {mp.__version__},"
         f" numpy {np.__version__}, scipy {scipy.__version__}; date {date}"),
        "# O: mpmath 50 digits; X: scipy.signal.butter(order, [f1, f2], 'bandpass', output='sos')",
        "# bound: |y-o|<=k eps scale; scale=max(1,|o|); k=2^j>=4x mirror error in eps scale, >=16",
        "# args: fraction;index;order;fs;frequency;capacity; k64 for f64, k32 for f32",
        "function\tvariant\targs\terror\to\tscale\tk64\tk32\tx",
    ]
    for fraction, index, order, fs in CASES:
        exact, edges = design(mp.mpf, fraction, index, order, fs)
        mirrors = {t: design(t, fraction, index, order, fs)[0] for t in (np.float64, np.float32)}
        centre = math.sqrt(edges[0] * edges[1])
        sos = signal.butter(order, edges, btype="bandpass", fs=fs, output="sos")
        for freq in (edges[0], edges[1], centre, centre / 2, centre * 2):
            f = float(np.float32(freq))
            o = RESPONSE(exact, f, fs)
            _, h = signal.sosfreqz(sos, worN=[f], fs=fs)
            scale = max(1, float(abs(o)))
            ks = []
            for t, mirror in mirrors.items():
                typed = [[t(v) for v in r] for r in mirror]
                units = abs(mp.mpf(float(RESPONSE(typed, f, fs, t))) - o)
                units /= np.finfo(t).eps * scale
                ks.append(max(16, 2 ** math.ceil(math.log2(max(1, 4 * float(units))))))
            fields = ["band_filter", "-", f"{fraction};{index};{order};{fs};{f!r};{order}", "-",
                      o, scale, *ks, 20 * np.log10(abs(h[0]))]
            lines.append("\t".join(map(str, fields)))
    errors = [("fraction", [0, 0, 2, 48000, 1000, 2], "InvalidInput:fraction"),
              ("order", [3, 0, 5, 48000, 1000, 5], "InvalidInput:order"),
              ("nyquist", [3, 0, 2, 2000, 1000, 2], "InvalidInput:sample_rate"),
              ("short", [3, 0, 3, 48000, 1000, 2], "InvalidInput:sos"),
              ("huge", [3, 2000000, 2, 48000, 1000, 2], "NoValue")]
    for variant, args, error in errors:
        lines.append("\t".join(["band_filter", variant, ";".join(map(str, args)), error,
                                "0", "0", "0", "0", "-"]))
    (DATA / "band_filters.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        main(parser.parse_args().date)
