"""Write tests/data/loudness.tsv (row ACOUSTICS-PROGRAMME-LOUDNESS-RS).

Route O: the whole chain (filter change of rate, K-weighting, segment powers, windows, gating) in
mpmath at 50 digits. It shares no code with the crate. The 48 kHz filter constants are the facts
of Recommendation ITU-R BS.1770-5 (Annex 1, tables 1 and 2; read: direct), written as decimals.
Run: python3 -I tools/oracle/gen_loudness.py --date YYYY-MM-DD
"""

import argparse
import importlib
import pathlib
import platform

mp = importlib.import_module("mpmath")

SHELF = (
    "1.53512485958697",
    "-2.69169618940638",
    "1.19839281085285",
    "1",
    "-1.69065929318241",
    "0.73248077421585",
)
HIGH_PASS = ("1", "-2", "1", "1", "-1.99004745483398", "0.99007225036621")
WEIGHTS = {0: [1], 1: [1, 1], 2: [1, 1, 1, 0, 1.41, 1.41]}


def pmul(p: list, q: list) -> list:
    """Return the product of two polynomials (lowest power first)."""
    out = [mp.mpf(0)] * (len(p) + len(q) - 1)
    for i, a in enumerate(p):
        for j, b in enumerate(q):
            out[i + j] += a * b
    return out


def psq(d: list, s: mp.mpf) -> mp.mpf:
    """Return |d0 + d1 z + d2 z^2|^2 with s = sin^2(pi f / fs)."""
    return (
        (d[0] + d[1] + d[2]) ** 2 * (1 - s)
        + (d[0] - d[1] + d[2]) ** 2 * s
        - 16 * d[0] * d[2] * s * (1 - s)
    )


def stage(table: tuple, fs: int, kind: str) -> list:
    """Return [b0, b1, b2, 1, a1, a2] of one stage at the sample rate fs.

    The poles are moved to the new rate (a2^k, angle k theta, k = 48000 / fs); the numerator
    is fitted so that the response equals the 48 kHz response at three frequencies.
    """
    t = [mp.mpf(v) for v in table]
    if fs == 48000:
        return [t[0] / t[3], t[1] / t[3], t[2] / t[3], mp.mpf(1), t[4] / t[3], t[5] / t[3]]
    k = mp.mpf(48000) / fs
    m = min(mp.mpf(fs), mp.mpf(48000))
    theta = mp.acos(-t[4] / (2 * mp.sqrt(t[5])))
    anew = [mp.mpf(1), -2 * t[5] ** (k / 2) * mp.cos(k * theta), t[5] ** k]

    def s_of(f: mp.mpf) -> mp.mpf:
        return mp.sin(mp.pi * f / fs) ** 2

    def y_of(f: mp.mpf) -> mp.mpf:
        big = mp.sin(mp.pi * f / 48000) ** 2
        return psq(t[:3], big) / psq(t[3:], big) * psq(anew, s_of(f))

    if kind != "shelf":
        f = mp.mpf("0.45") * m
        g = mp.sqrt(y_of(f)) / (4 * s_of(f))
        return [g, -2 * g, g, mp.mpf(1), anew[1], anew[2]]
    fa, fb = mp.mpf("0.15") * m, mp.mpf("0.45") * m
    y0, ya, yb = y_of(mp.mpf(0)), y_of(fa), y_of(fb)
    sa, sb = s_of(fa), s_of(fb)
    ra = (ya - y0 * (1 - sa)) / sa
    rb = (yb - y0 * (1 - sb)) / sb
    b2sq = (ra - rb) / (4 * (sb - sa))
    b1sq = max(mp.mpf(0), ra - 4 * b2sq * (1 - sa))
    w = (mp.sqrt(y0) + mp.sqrt(b1sq)) / 2
    b0 = (w + mp.sqrt(max(mp.mpf(0), w * w + b2sq))) / 2
    b1 = (mp.sqrt(y0) - mp.sqrt(b1sq)) / 2
    b2 = -b2sq / (4 * b0)
    return [b0, b1, b2, mp.mpf(1), anew[1], anew[2]]


def design(fs: int) -> list:
    """Return the two K-weighting sections."""
    return [stage(SHELF, fs, "shelf"), stage(HIGH_PASS, fs, "high_pass")]


def seg_len(fs: int) -> int:
    """Return round(0.1 fs) (half up)."""
    return int(mp.floor(mp.mpf(fs) / 10 + mp.mpf(1) / 2))


def signal(fs: int, nch: int, f: float, amps: list, gains: list) -> list:
    """Return the channels: amp_c gain[i // seg] sin(2 pi (f + 137 c) i / fs)."""
    seg = seg_len(fs)
    return [
        [
            mp.mpf(amps[c])
            * mp.mpf(gains[i // seg])
            * mp.sin(2 * mp.pi * (mp.mpf(f) + 137 * c) * i / fs)
            for i in range(seg * len(gains))
        ]
        for c in range(nch)
    ]


def segments(fs: int, layout: int, chans: list) -> list:
    """Return the segment powers of the K-weighted channels."""
    sos = design(fs)
    seg = seg_len(fs)
    w = WEIGHTS[layout]
    n = len(chans[0]) // seg
    acc = [mp.mpf(0)] * n
    for ch, g in zip(chans, w, strict=True):
        if g == 0:
            continue
        st = [[mp.mpf(0), mp.mpf(0)] for _ in sos]
        for i, v in enumerate(ch[: n * seg]):
            s = v
            for r, q in zip(sos, st, strict=True):
                y = r[0] * s + q[0]
                q[0] = r[1] * s - r[4] * y + q[1]
                q[1] = r[2] * s - r[5] * y
                s = y
            acc[i // seg] += mp.mpf(g) * s * s
    return [a / seg for a in acc]


def loud(p: mp.mpf) -> mp.mpf:
    """Return the loudness of a power."""
    return -mp.mpf("0.691") + 10 * mp.log10(p)


def window(segs: list, w: int, idx: int) -> mp.mpf:
    """Return the loudness of the window of w segments that starts at idx."""
    return loud(mp.fsum(segs[idx : idx + w]) / w)


def integrated(segs: list) -> mp.mpf:
    """Return the gated loudness."""
    blocks = [mp.fsum(segs[j : j + 4]) / 4 for j in range(len(segs) - 3)]
    kept = [z for z in blocks if loud(z) > -70]
    rel = loud(mp.fsum(kept) / len(kept)) - 10
    kept = [z for z in kept if loud(z) > rel]
    return loud(mp.fsum(kept) / len(kept))


def line(*fields: object) -> str:
    """Return one tab-separated row."""
    return "\t".join(str(f) for f in fields)


def lst(values: list) -> str:
    """Return a list as semicolon-separated reprs."""
    return ";".join(repr(v) for v in values)


def num(v: mp.mpf) -> str:
    """Return a number with 40 digits."""
    return mp.nstr(v, 40)


# (fs, layout, f, amps, gains per segment)
CHAINS = [
    (48000, 1, 997.0, [0.5, 0.25], [1, 1, 1, 0.01, 0.01, 0.01, 0.01, 1, 0.5, 0.5, 1, 1]),
    (44100, 0, 1500.0, [0.3], [0.001, 1, 1, 0.5, 0.0001, 0.0001, 0.0001, 0.0001, 1, 1]),
    (8000, 2, 300.0, [0.5, 0.5, 0.2, 0.9, 0.3, 0.3], [1, 0.1, 1, 1, 0.3, 0.3, 1]),
    (96000, 0, 997.0, [1.0], [1, 1, 1, 1, 1]),
]


def chain_rows() -> list[str]:
    """Return the rows of the segment powers and the programme loudness."""
    out = []
    for fs, layout, f, amps, gains in CHAINS:
        nch = len(WEIGHTS[layout])
        chans = signal(fs, nch, f, amps, gains)
        segs = segments(fs, layout, chans)
        head = f"{fs};{layout};{f!r};{lstf(amps)};{lstf(gains)}"
        out.extend(
            line("segment_powers", f"{head};{idx}", num(segs[idx]), "-")
            for idx in (0, len(gains) - 1)
        )
        out.append(line("programme_loudness", head, num(integrated(segs)), "-"))
    return out


def lstf(values: list) -> str:
    """Return floats as ':' separated reprs (one field of the argument list)."""
    return ":".join(repr(float(v)) for v in values)


def segment_list(n: int) -> list:
    """Return a deterministic list of segment powers with quiet and silent stretches."""
    out = []
    for i in range(n):
        p = mp.mpf("0.02") * (1 + mp.sin(mp.mpf(i) / 3) / 2)
        if 10 <= i < 16:
            p = p / 1000
        if 22 <= i < 26:
            p = mp.mpf("1e-9")
        out.append(float(p))
    return out


def list_rows() -> list[str]:
    """Return the rows of the window functions, the gating and the helpers."""
    out = []
    segs = segment_list(40)
    mps = [mp.mpf(v) for v in segs]
    out.extend(
        line("windowed_loudness", f"{w};{idx};{lst(segs)}", num(window(mps, w, idx)), "-")
        for w, idx in ((2, 5), (4, 0), (4, 36), (7, 12))
    )
    out.extend(
        line("momentary_loudness_series", f"{idx};{lst(segs)}", num(window(mps, 4, idx)), "-")
        for idx in (0, 12, 36)
    )
    out.extend(
        line("short_term_loudness_series", f"{idx};{lst(segs)}", num(window(mps, 30, idx)), "-")
        for idx in (0, 10)
    )
    out.append(line("integrated_loudness", lst(segs), num(integrated(mps)), "-"))
    out.append(line("integrated_loudness", lst(segs[:9]), num(integrated(mps[:9])), "-"))
    out.extend(
        line("loudness_from_power", repr(p), num(loud(mp.mpf(p))), "-") for p in (0.5, 1e-7, 3.25)
    )
    out.extend(
        line(
            "loudness_from_power_u",
            f"{p!r};{u!r}",
            num(10 / mp.log(10) * mp.mpf(u) / mp.mpf(p)),
            "-",
        )
        for p, u in ((1.0, 0.1), (0.02, 0.003), (4.0, 0.0))
    )
    for layout, wts in WEIGHTS.items():
        out += [
            line("channel_weights", f"{layout};{k}", num(mp.mpf(w)), "-") for k, w in enumerate(wts)
        ]
    out += [
        line("segment_length", repr(float(fs)), seg_len(fs), "-")
        for fs in (8000, 22050, 44100, 48000, 96000, 11)
    ]
    for fs in (48000, 44100, 8000, 96000, 11025, 22050, 192000):
        sos = design(fs)
        out += [
            line("k_weighting_design", f"{fs};{s};{c}", num(sos[s][c]), "-")
            for s in range(2)
            for c in range(6)
        ]
    return out


def main(date: str) -> None:
    """Write the data file."""
    lines = [
        "# generator: tools/oracle/gen_loudness.py version 1",
        f"# python {platform.python_version()}, mpmath {mp.__version__}; date {date}",
        "# O: mpmath 50 digits, whole chain; no X route data (the crate has no scipy twin)",
        "# bound: |y-o| <= 1e-9 max(1, |o|) (f64)",
        "# args: lists with ':' inside a field are the amplitudes and gains of a synthetic signal",
        "function\targs\to\tx",
        *chain_rows(),
        *list_rows(),
    ]
    out = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "loudness.tsv"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        main(parser.parse_args().date)
