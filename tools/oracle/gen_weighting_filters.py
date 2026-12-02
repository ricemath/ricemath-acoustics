"""Generate digital weighting filter references, without calling the Rust crate."""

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
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
FORMULAS = runpy.run_path(str(pathlib.Path(__file__).with_name("formulas.py")))


def response(rows: list, f: float, fs: int, t: type | None = None) -> float:
    """Evaluate route O in complex arithmetic or mirror real arithmetic in the type."""
    if t is None:
        z = mp.exp(-2j * mp.pi * mp.mpf(f) / fs)
        h = mp.mpf(1)
        for b0, b1, b2, a0, a1, a2 in rows:
            h *= (b0 + b1 * z + b2 * z**2) / (a0 + a1 * z + a2 * z**2)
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

    records = []
    poles = FORMULAS["weighting_poles"]()
    for weight in ("A", "C"):
        for rate in (8000, 44100, 48000, 96000):
            designs = []
            for kind in (mp.mpf, t):
                one, two, ten = kind(1), kind(2), kind(10)
                pi = mp.pi if kind is mp.mpf else kind(np.pi)
                log = mp.log10 if kind is mp.mpf else np.log10
                p1, p2, p3, p4 = [
                    (one - pi * kind(float(f)) / kind(rate))
                    / (one + pi * kind(float(f)) / kind(rate))
                    for f in poles
                ]
                pairs = [(p1, p1, -two), (p4, p4, two)]
                if weight == "A":
                    pairs.insert(1, (p2, p3, -two))
                rows = [[one, z, one, one, -(p + q), p * q] for p, q, z in pairs]
                analog = FORMULAS["weighting_o"](weight, mp.mpf(1000))
                backend = None if kind is mp.mpf else kind
                if backend is not None:
                    # Mirror the rounded analog normalization and operation order.
                    terms = [
                        ten * log(one + v * v)
                        for v in [kind(float(f)) / kind(1000) for f in poles[:3]]
                        + [kind(1000) / kind(float(poles[3]))]
                    ]
                    analog = kind(0.062) - two * terms[0] - two * terms[3]
                    if weight == "A":
                        analog = (
                            two - two * terms[0] - terms[1] - terms[2] - two * terms[3]
                        )
                gain = ten ** (
                    (analog - response(rows, 1000, rate, backend)) / kind(20)
                )
                rows[0][:3] = [b * gain for b in rows[0][:3]]
                designs.append(rows)
            exact, mirror = designs
            records.extend(
                ("weighting_filter", weight, [rate, i, j, 3], "-", o, mirror[i][j], "-")
                for i, row in enumerate(exact)
                for j, o in enumerate(row)
            )
            analog_poles = (
                -2
                * np.pi
                * np.array(
                    [float(poles[0])] * 2
                    + ([float(f) for f in poles[1:3]] if weight == "A" else [])
                    + [float(poles[3])] * 2
                )
            )
            z, p, gain = signal.bilinear_zpk(
                np.zeros(4 if weight == "A" else 2), analog_poles, 1, fs=rate
            )
            _, at_ref = signal.freqz_zpk(z, p, gain, worN=[1000], fs=rate)
            target = float(response(exact, 1000, rate))
            gain *= 10 ** (target / 20) / abs(at_ref[0])
            for frequency in np.geomspace(10, 0.45 * rate, 30):
                f = t(frequency)
                o = response(exact, float(f), rate)
                _, x = signal.freqz_zpk(z, p, gain, worN=[float(f)], fs=rate)
                records.append(
                    (
                        "sos_response_db",
                        weight,
                        [rate, float(f), 0, 3],
                        "-",
                        o,
                        response(mirror, float(f), rate, t),
                        20 * np.log10(abs(x[0])),
                    )
                )
    records.extend(
        (fn, "A", args, error, 0, 0, "-")
        for bad in (0, -1, float("nan"), float("inf"))
        for fn, args, error in (
            ("weighting_filter", [bad, 0, 0, 3], "InvalidInput:sample_rate"),
            ("sos_response_db", [48000, bad, 0, 3], "InvalidInput:frequency"),
        )
    )
    records.extend(
        (
            "weighting_filter",
            "A",
            [rate, 0, 0, 3],
            "InvalidInput:sample_rate",
            0,
            0,
            "-",
        )
        for rate in (1, 2000)
    )
    records.extend(
        (
            "weighting_filter",
            weight,
            [48000, 0, 0, capacity],
            "InvalidInput:sos",
            0,
            0,
            "-",
        )
        for weight, capacity in (("A", 2), ("C", 1))
    )
    records.extend(
        ("sos_response_db", "A", [48000, f, 0, 3], "InvalidInput:frequency", 0, 0, "-")
        for f in (24000, 48000)
    )
    records.extend(
        ("sos_filter", variant, [48000, 0, 0, 3], f"InvalidInput:{variant}", 0, 0, "-")
        for variant in ("sos", "state", "out", "input")
    )
    records.extend(
        (fn, variant, [48000, 1000, 0, 3], "NoValue", 0, 0, "-")
        for fn, variant in (("sos_filter", "overflow"), ("sos_response_db", "zero"))
    )
    for fn, variant, args, error, o, mirrored, x in records:
        scale = max(1, float(abs(o)))
        units = float(abs(mp.mpf(float(mirrored)) - o)) / (
            float(np.finfo(t).eps) * scale
        )
        k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * units))))
        lines.append(
            "\t".join(
                map(
                    str,
                    [
                        fn,
                        variant,
                        ";".join(map(str, args)),
                        error,
                        float(o),
                        scale,
                        k,
                        x,
                    ],
                )
            )
        )
    name = "weighting_filters" + ("_f32" if t == np.float32 else "") + ".tsv"
    (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        date = parser.parse_args().date
        for kind in (np.float64, np.float32):
            write(kind, date)
