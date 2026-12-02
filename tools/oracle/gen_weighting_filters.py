"""Generate digital weighting filter references, without calling the Rust crate."""

import argparse
import importlib
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

scipy = importlib.import_module("scipy")
signal = importlib.import_module("scipy.signal")
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
POLES = (20.598997057568145, 107.65264864304628, 737.8622307362899, 12194.21714799801)


def design(weight: str, fs: object, t: type, operations: tuple) -> list:
    """Bilinear sections and normalization."""
    pi, log, power, response = operations
    one, two, ten = t(1), t(2), t(10)
    poles = []
    for f in POLES:
        q = pi * t(f) / fs
        poles.append((one - q) / (one + q))
    p1, p2, p3, p4 = poles
    pairs = [(p1, p1, -two), (p4, p4, two)]
    if weight == "A":
        pairs.insert(1, (p2, p3, -two))
    rows = [[one, z, one, one, -(p + q), p * q] for p, q, z in pairs]
    f = t(1000)

    def term(v: object) -> object:
        return ten * log(one + v * v)

    analog = t(0.062) - two * term(t(POLES[0]) / f) - two * term(f / t(POLES[3]))
    if weight == "A":
        analog = (
            ((two - two * term(t(POLES[0]) / f)) - term(t(POLES[1]) / f))
            - term(t(POLES[2]) / f)
            - two * term(f / t(POLES[3]))
        )
    gain = power((analog - response(rows, f, fs)) / t(20))
    rows[0][:3] = [b * gain for b in rows[0][:3]]
    return rows


def mp_response(rows: list, f: object, fs: object) -> object:
    """Route O: evaluate the complex transfer function at 50 digits."""
    z = mp.exp(-2j * mp.pi * f / fs)
    h = mp.mpf(1)
    for b0, b1, b2, a0, a1, a2 in rows:
        h *= (b0 + b1 * z + b2 * z**2) / (a0 + a1 * z + a2 * z**2)
    return 20 * mp.log10(abs(h))


def mirror_response(rows: list, f: object, fs: object, t: type) -> object:
    """Mirror the real arithmetic used by the library, including rounding."""
    w = t(2) * t(np.pi) * (f / fs)
    c, s = np.cos(w), np.sin(w)

    def norm(b0: object, b1: object, b2: object) -> object:
        re, im = (b0 + b2) * c + b1, (b0 - b2) * s
        return re * re + im * im

    result = t(0)
    for r in rows:
        result = result + t(10) * (np.log10(norm(*r[:3])) - np.log10(norm(*r[3:])))
    return result


def write(t: type, date: str) -> None:
    """Write one type-specific table, with measured power-of-two bounds."""
    lines = [
        "# generator: tools/oracle/gen_weighting_filters.py version 1",
        (
            f"# python {platform.python_version()}, mpmath {mp.__version__},"
            f" numpy {np.__version__}, scipy {scipy.__version__}; date {date}"
        ),
        "# O: mpmath 50 digits; X: scipy.signal.bilinear_zpk and freqz_zpk, normalized at 1000 Hz",
        (
            "# bound: |y-o| <= k eps scale; scale=max(1,|o|);"
            " k=2^j >=4x numpy mirror error in eps scale, >=16"
        ),
        "# args: fs;frequency or section;coefficient;capacity; variant: weighting/error case",
        "function\tvariant\targs\terror\to\tscale\tk\tx",
    ]

    def add(
        fn: str, variant: str, args: list, values: tuple = (0, 0, "-"), error: str = "-"
    ) -> None:
        o, mirror, x = values
        scale = max(1, float(abs(o)))
        units = float(abs(mp.mpf(float(mirror)) - o)) / (float(np.finfo(t).eps) * scale)
        k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * units))))
        lines.append(
            "\t".join(
                map(str, [fn, variant, ";".join(map(str, args)), error, float(o), scale, k, x])
            )
        )

    for weight in ("A", "C"):
        for rate in (8000, 44100, 48000, 96000):
            exact = design(
                weight, mp.mpf(rate), mp.mpf, (mp.pi, mp.log10, lambda v: 10**v, mp_response)
            )
            mirror = design(
                weight,
                t(rate),
                t,
                (
                    t(np.pi),
                    np.log10,
                    lambda v: np.power(t(10), v),
                    lambda r, f, fs: mirror_response(r, f, fs, t),
                ),
            )
            for i, row in enumerate(exact):
                for j, o in enumerate(row):
                    add("weighting_filter", weight, [rate, i, j, 3], (o, mirror[i][j], "-"))
            analog_poles = (
                -2
                * np.pi
                * np.array(
                    [POLES[0]] * 2 + (list(POLES[1:3]) if weight == "A" else []) + [POLES[3]] * 2
                )
            )
            z, p, gain = signal.bilinear_zpk(
                np.zeros(4 if weight == "A" else 2), analog_poles, 1, fs=rate
            )
            _, at_ref = signal.freqz_zpk(z, p, gain, worN=[1000], fs=rate)
            target = float(mp_response(exact, 1000, rate))
            gain *= 10 ** (target / 20) / abs(at_ref[0])
            for frequency in np.geomspace(10, 0.45 * rate, 30):
                f = t(frequency)
                o = mp_response(exact, mp.mpf(float(f)), rate)
                _, x = signal.freqz_zpk(z, p, gain, worN=[float(f)], fs=rate)
                add(
                    "sos_response_db",
                    weight,
                    [rate, float(f), 0, 3],
                    (o, mirror_response(mirror, f, t(rate), t), 20 * np.log10(abs(x[0]))),
                )
    error_rows(add)
    name = "weighting_filters" + ("_f32" if t == np.float32 else "") + ".tsv"
    (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


def error_rows(add: object) -> None:
    """Emit domain and buffer failures."""
    for bad in (0, -1, float("nan"), float("inf")):
        add("weighting_filter", "A", [bad, 0, 0, 3], error="InvalidInput:sample_rate")
        add("sos_response_db", "A", [48000, bad, 0, 3], error="InvalidInput:frequency")
    for rate in (1, 2000):
        add("weighting_filter", "A", [rate, 0, 0, 3], error="InvalidInput:sample_rate")
    for weight, capacity in (("A", 2), ("C", 1)):
        add("weighting_filter", weight, [48000, 0, 0, capacity], error="InvalidInput:sos")
    for frequency in (24000, 48000):
        add("sos_response_db", "A", [48000, frequency, 0, 3], error="InvalidInput:frequency")
    for variant, error in (("sos", "sos"), ("state", "state"), ("out", "out"), ("input", "input")):
        add("sos_filter", variant, [48000, 0, 0, 3], error=f"InvalidInput:{error}")
    for variant in ("overflow", "zero"):
        fn = "sos_filter" if variant == "overflow" else "sos_response_db"
        add(fn, variant, [48000, 1000, 0, 3], error="NoValue")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        date = parser.parse_args().date
        for kind in (np.float64, np.float32):
            write(kind, date)
