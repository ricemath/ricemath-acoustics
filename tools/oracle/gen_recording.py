"""Write tests/data/recording.tsv (row ACOUSTICS-BAND-LEVELS-OF-A-RECORDING-RS).

The references are mpmath at 50 digits (route O, no crate code is used). Run: python3 -I tools/oracle/gen_recording.py --date YYYY-MM-DD
"""

import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
importlib.import_module("scipy.signal")
ORACLE = pathlib.Path(__file__).resolve().parent
DATA = ORACLE.parents[1] / "tests" / "data"


def samples(n: int, fs: int) -> list[float]:
    """Return a deterministic test signal: two tones and an offset ramp (float64 values)."""
    return [math.sin(2 * math.pi * 1000 * i / fs) + 0.5 * math.sin(2 * math.pi * 2500 * i / fs)
            + 0.01 * (i % 7) for i in range(n)]


def db(q: float) -> float:
    """Return 10 log10 of q."""
    return 10 * mp.log10(q)


def line(*fields: object) -> str:
    """Return one tab-separated row."""
    return "\t".join(str(f) for f in fields)


def sig_args(x: list[float]) -> str:
    """Return the samples as repr values."""
    return ";".join(repr(v) for v in x)


def band_rows() -> list[str]:
    """Return the rows of the band functions."""
    out = []
    out += [
        line("band_bank_levels", f"{e!r};{count};{ref!r}",
             mp.nstr(db(mp.mpf(e) / count / mp.mpf(ref) ** 2), 40), "-")
        for e, count, ref in ((4.0, 4, 1.0), (1e-6, 1000, 20e-6), (123.5, 7, 0.5))
    ]
    return out


def accumulate_rows() -> list[str]:
    """Return rows of band_bank_accumulate: one band-pass from scipy at explicit edges.

    Route O runs the printed coefficients in mpmath at 50 digits (direct form II transposed).
    """
    out = []
    fs = 48000
    for order, cal in ((1, 1.0), (2, 2.5), (4, 1.0)):
        sos = scipy.signal.butter(order, [700.0, 1400.0], "bandpass", fs=fs, output="sos")
        coefs = [float(c) for c in sos.ravel()]
        x = samples(200, fs)
        energy = mp.mpf(0)
        state = [[mp.mpf(0), mp.mpf(0)] for _ in range(order)]
        for v in x:
            y = mp.mpf(cal) * mp.mpf(v)
            for k in range(order):
                b0, b1, b2, a0, a1, a2 = (mp.mpf(c) for c in coefs[6 * k:6 * k + 6])
                w = (b0 * y + state[k][0]) / a0
                state[k][0] = b1 * y - a1 * w + state[k][1]
                state[k][1] = b2 * y - a2 * w
                y = w
            energy += y * y
        out.append(line("band_bank_accumulate",
                        f"{order};{cal!r};{';'.join(repr(c) for c in coefs)};{sig_args(x)}",
                        mp.nstr(energy, 40), "-"))
    return out


def total_rows() -> list[str]:
    """Return the rows of the Z-weighted total, the series and the energy."""
    out = []
    ref = mp.mpf(20e-6)
    for fs in (8000, 48000):
        x = samples(300, fs)
        for cal in (1.0, 0.003):
            total = mp.fsum((mp.mpf(cal) * v) ** 2 for v in x)
            out.extend((
                line("weighted_energy_accumulate", f"{cal!r};{sig_args(x)}",
                     mp.nstr(total, 40), "-"),
                line("recording_total_level", f"{fs};{cal!r};{20e-6!r};{sig_args(x)}",
                     mp.nstr(db(total / len(x) / ref**2), 40), "-"),
            ))
            for tau in (0.125, 1.0):
                g = -mp.expm1(-1 / (mp.mpf(fs) * mp.mpf(tau)))
                m = mp.mpf(0)
                for v in x:
                    m += g * ((mp.mpf(cal) * v) ** 2 - m)
                out.append(line("recording_level_series",
                                f"{fs};{cal!r};{tau!r};{1.0!r};{sig_args(x)}",
                                mp.nstr(db(m), 40), "-"))
    return out


def helper_rows() -> list[str]:
    """Return the rows of the calibration and band index functions."""
    out = []
    for known in (1.0, 0.2):
        for fs in (8000, 48000):
            x = samples(300, fs)
            rms = mp.sqrt(mp.fsum(mp.mpf(v) ** 2 for v in x) / len(x))
            out.append(line("calibration_factor", f"{known!r};{sig_args(x)}",
                            mp.nstr(mp.mpf(known) / rms, 40), "-"))
    out += [
        line("calibration_level_u", f"{c!r};{u!r}",
             mp.nstr(20 / mp.log(10) * mp.mpf(u) / mp.mpf(c), 40), "-")
        for c, u in ((1.0, 0.01), (2.0, 0.5), (0.1, 0.0))
    ]
    return out


def main(date: str) -> None:
    """Write the data file."""
    lines = [
        "# generator: tools/oracle/gen_recording.py version 1",
        (f"# python {platform.python_version()}, mpmath {mp.__version__},"
         f" numpy {np.__version__}, scipy {scipy.__version__}; date {date}"),
        "# O: mpmath 50 digits; X: scipy.signal.butter(order, edges, 'bandpass', output='sos')",
        "# bound: |y-o| <= 1e-9 max(1, |o|) (f64); x: |x-o| <= 1e-6 max(1, |o|)",
        "# args: see the test; samples are repr floats",
        "function\targs\to\tx",
        *band_rows(),
        *accumulate_rows(),
        *total_rows(),
        *helper_rows(),
    ]
    (DATA / "recording.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        main(parser.parse_args().date)
