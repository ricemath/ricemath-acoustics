"""Write tests/data/recording.tsv (row ACOUSTICS-BAND-LEVELS-OF-A-RECORDING-RS).

The references are mpmath at 50 digits (route O: the band filters of gen_band_filters.py are
designed and run in mpmath, so no crate code is used) and scipy.signal.butter with sosfilt in
float64 (route X). Run: python3 -I tools/oracle/gen_recording.py --date YYYY-MM-DD
"""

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
DESIGN = runpy.run_path(str(ORACLE / "gen_band_filters.py"))["design"]
# (fraction, index, order, fs): all bands are below fs / 2.
CASES = [(1, 0, 2, 48000), (1, 0, 4, 48000), (3, -2, 3, 44100), (1, 3, 4, 48000), (3, 5, 2, 48000)]
LEVELS = (0.5, 1.0, 20e-6)


def samples(n: int, fs: int) -> list[float]:
    """Return a deterministic test signal: two tones and an offset ramp (float64 values)."""
    return [math.sin(2 * math.pi * 1000 * i / fs) + 0.5 * math.sin(2 * math.pi * 2500 * i / fs)
            + 0.01 * (i % 7) for i in range(n)]


def run_bank(rows: list, x: list[float]) -> list:
    """Run the cascade (transposed direct form II) in mpmath; return the output samples."""
    state = [[mp.mpf(0), mp.mpf(0)] for _ in rows]
    out = []
    for v in x:
        s = mp.mpf(v)
        for r, st in zip(rows, state, strict=True):
            y = r[0] * s + st[0]
            st[0] = r[1] * s - r[4] * y + st[1]
            st[1] = r[2] * s - r[5] * y
            s = y
        out.append(s)
    return out


def energy(rows: list, x: list[float], cal: float) -> mp.mpf:
    """Return the sum of squares of the calibrated filtered samples."""
    return mp.fsum((mp.mpf(cal) * y) ** 2 for y in run_bank(rows, x))


def db(q: mp.mpf) -> mp.mpf:
    """Return 10 log10 of q."""
    return 10 * mp.log10(q)


def line(*fields: object) -> str:
    """Return one tab-separated row."""
    return "\t".join(str(f) for f in fields)


def sig_args(x: list[float]) -> str:
    """Return the samples as repr values."""
    return ";".join(repr(float(v)) for v in x)


def upper_edge(fraction: int, index: int) -> mp.mpf:
    """Return the upper band edge in hertz (base-10 octave ratio, reference 1000 Hz)."""
    if fraction % 2:
        p = mp.mpf(3) * index / (10 * fraction)
    else:
        p = mp.mpf(3) * (2 * index + 1) / (20 * fraction)
    return 1000 * mp.mpf(10) ** (p + mp.mpf(3) / (20 * fraction))


def band_rows() -> list[str]:
    """Return the rows of the band functions."""
    out = []
    for fraction, index, order, fs in CASES:
        rows, edges = DESIGN(mp.mpf, fraction, index, order, fs)
        sos = signal.butter(order, edges, btype="bandpass", fs=fs, output="sos")
        x = samples(240, fs)
        out += [
            line("band_bank_design", f"{fraction};{index};{order};{fs};{sec};{coef}",
                 mp.nstr(rows[sec][coef], 40), "-")
            for sec in range(order) for coef in range(6)
        ]
        for cal, ref in ((1.0, 1.0), (2.5, 20e-6)):
            e = energy(rows, x, cal)
            args = f"{fraction};{index};{order};{fs};{cal!r};{ref!r};{sig_args(x)}"
            xe = float(np.sum((cal * signal.sosfilt(sos, np.array(x))) ** 2))
            level = db(e / len(x) / mp.mpf(ref) ** 2)
            xl = 10 * math.log10(xe / len(x) / ref**2)
            out.append(line("band_bank_accumulate", args, mp.nstr(e, 40), xe))
            out.append(line("recording_band_levels", args, mp.nstr(level, 40), xl))
    out += [
        line("band_bank_levels", f"{e!r};{count};{ref!r}",
             mp.nstr(db(mp.mpf(e) / count / mp.mpf(ref) ** 2), 40), "-")
        for e, count, ref in ((4.0, 4, 1.0), (1e-6, 1000, 20e-6), (123.5, 7, 0.5))
    ]
    return out


def total_rows() -> list[str]:
    """Return the rows of the Z-weighted total, the series and the energy."""
    out = []
    ref = mp.mpf(20e-6)
    for fs in (8000, 48000):
        x = samples(300, fs)
        for cal in (1.0, 0.003):
            total = mp.fsum((mp.mpf(cal) * v) ** 2 for v in x)
            out.append(line("weighted_energy_accumulate", f"{cal!r};{sig_args(x)}",
                            mp.nstr(total, 40), "-"))
            out.append(line("recording_total_level", f"{fs};{cal!r};{20e-6!r};{sig_args(x)}",
                            mp.nstr(db(total / len(x) / ref**2), 40), "-"))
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
    for fraction in (1, 3):
        for fs in (8000, 22050, 44100, 48000, 96000):
            best = max(i for i in range(-60, 40) if upper_edge(fraction, i) < fs / 2)
            out.append(line("highest_band_index", f"{fraction};{fs}", best, "-"))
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
        *total_rows(),
        *helper_rows(),
    ]
    (DATA / "recording.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        main(parser.parse_args().date)
