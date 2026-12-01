"""Generate room field references independently of the crate (mpmath, 60 digits)."""

import argparse
import importlib
import math
import pathlib
import platform
import types
from collections.abc import Iterator
from importlib.metadata import version

import numpy as np

Scalar = np.float32 | np.float64
FloatType = type[np.float32] | type[np.float64]

NAMES = {
    "room_constant": ["absorption_area", "mean_coefficient"],
    "critical_distance": ["directivity", "room_constant"],
    "direct_reverberant_level": ["power_level", "directivity", "distance", "room_constant"],
    "schroeder_frequency": ["reverberation_time", "volume", "speed"],
}
PACKED_HEADER = "function\tcases: variant|args|error|o|o_dec|scale|k|x (one case per cell)"
BASE = [[40, 0.5], [2, 80], [90, 2, 2, 80], [1, 100, 343]]


def textbook(name: str, a: list[Scalar] | np.ndarray, lib: types.ModuleType) -> Scalar:
    """Evaluate the defining equations using the chosen independent backend."""
    if name == "room_constant":
        return a[0] / (1 - a[1])
    if name == "critical_distance":
        return lib.sqrt(a[0] * a[1] / (16 * lib.pi))
    if name == "direct_reverberant_level":
        return a[0] + 10 * lib.log10(a[1] / (4 * lib.pi * a[2] ** 2) + 4 / a[3])
    return lib.sqrt(a[2] ** 3 * a[0] / (4 * lib.log(10) * a[1]))


def mirror(name: str, a: list[Scalar], t: FloatType) -> Scalar:
    """Mirror the specified finite-precision method, without calling Rust."""
    one, two, four, ten, pi = (t(v) for v in (1, 2, 4, 10, np.pi))
    if name == "room_constant":
        return a[0] / (one - a[1])
    if name == "critical_distance":
        return (np.sqrt(a[0]) / (four * np.sqrt(pi))) * np.sqrt(a[1])
    if name == "direct_reverberant_level":
        d = np.log(a[1]) - np.log(four) - np.log(pi) - two * np.log(a[2])
        r = np.log(four) - np.log(a[3])
        return a[0] + (ten / np.log(ten)) * (max(d, r) + np.log1p(np.exp(min(d, r) - max(d, r))))
    result = a[2] * np.sqrt(a[2]) * np.sqrt(a[0]) / np.sqrt(a[1]) / (two * np.sqrt(np.log(ten)))
    if np.isfinite(result) and result > 0:
        return result
    return np.exp(
        (t(3) * np.log(a[2]) + np.log(a[0]) - np.log(a[1]) - np.log(four * np.log(ten))) / two
    )


def cases(name: str, base: list[float], t: FloatType) -> Iterator[list[float]]:
    """Cover room scales, every invalid argument, precedence, and result overflow."""
    for i in range(30):
        u = i / 29
        yield {
            "room_constant": [10 ** (3 * u), 0.95 * u],
            "critical_distance": [1 + 7 * u, 10 ** (4 * u)],
            "direct_reverberant_level": [30 + 90 * u, 1 + 7 * u, 10 ** (-1 + 3 * u), 10 ** (4 * u)],
            "schroeder_frequency": [0.1 + 4.9 * u, 10 ** (1 + 4 * u), 300 + 60 * u],
        }[name]
    for j in range(len(base)):
        bad_values = [-1, float("nan"), float("inf"), -float("inf"), 0]
        if name == "room_constant" and j == 1:
            bad_values[-1] = 1
        for bad in bad_values:
            a = base.copy()
            a[j] = bad
            yield a
    yield [-1] * len(base)
    maximum = float(np.finfo("f4" if t is np.float32 else "f8").max)
    yield {
        "room_constant": [maximum, 0.5],
        "critical_distance": [maximum, maximum],
        "direct_reverberant_level": [90, 1, float(np.finfo("f4" if t is np.float32 else "f8").tiny), maximum],
        "schroeder_frequency": [maximum, 1, maximum],
    }[name]

    if name == "schroeder_frequency":
        yield [1, maximum**0.75, maximum**0.75]


def row(name: str, values: list[float], t: FloatType, mp: types.ModuleType) -> list[str]:
    """Compute route O, its sensitivity scale, mirror bound and route X."""
    a = [t(v) for v in values]
    error = next(
        (
            f"InvalidInput:{n}"
            for n, v in zip(NAMES[name], a, strict=True)
            if not np.isfinite(v) or (not 0 <= v < 1 if n == "mean_coefficient" else v <= 0)
        ),
        "-",
    )
    fields = [name, "default", ";".join(repr(float(v)) for v in a), error]
    if error != "-":
        return fields + ["-"] * 5
    exact = [mp.mpf(float(v)) for v in a]
    o = textbook(name, exact, mp)
    if o > float(np.finfo("f4" if t is np.float32 else "f8").max):
        fields[3] = "NoValue"
        return fields + ["-"] * 5
    scale = abs(o) + sum(
        abs(v * mp.diff(lambda x, j=j: textbook(name, [*exact[:j], x, *exact[j + 1 :]], mp), v))
        for j, v in enumerate(exact)
    )
    y = float(mirror(name, a, t))
    assert math.isfinite(y)
    ratio = abs(mp.mpf(y) - o) / (mp.mpf(float(np.finfo("f4" if t is np.float32 else "f8").eps)) * scale)
    k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * ratio)))))
    x = float(textbook(name, np.array(a, dtype=np.float64), np))
    # Textbook overflow is not an independent finite check.
    x_field = repr(x) if math.isfinite(x) and abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * scale else "-"
    return [*fields, repr(float(o)), mp.nstr(o, 60), repr(float(scale)), str(k), x_field]


def main() -> None:
    """Write both type-specific tables; generation does not load crate code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date")
    parser.add_argument("--repack", action="store_true", help="Repack existing generated cases unchanged")
    args = parser.parse_args()
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(exist_ok=True)
    if args.repack:
        for path in target.glob("room_field*.tsv"):
            lines = path.read_text(encoding="utf-8").splitlines()
            header = [line for line in lines if line.startswith("#")]
            records = [line.split("\t") for line in lines if not line.startswith("#")][1:]
            packed = ["\t".join([name, *("|".join(r[1:]) for r in records if r[0] == name)])
                      for name in NAMES]
            path.write_text("\n".join([*header, PACKED_HEADER, *packed]) + "\n", encoding="utf-8")
        return
    if not args.date:
        parser.error("--date is required when generating values")
    mp = importlib.import_module("mpmath")
    for t, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [
            (f"# gen_room_field.py 1.0; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {version('scipy')}; date {args.date}; dps 60"),
            ("# bound: |y-o| <= k eps scale; scale = |o| + sum |a do/da|; "
            "inputs rounded to target type"),
            ("# k is a power of two >=16 and >=4 times numpy mirror error/(eps scale); "
            "X is numpy float64 textbook form"),
            PACKED_HEADER,
        ]
        with mp.workdps(60), np.errstate(all="ignore"):
            for name, base in zip(NAMES, BASE, strict=True):
                lines.append("\t".join([name, *("|".join(row(name, a, t, mp)[1:])
                                               for a in cases(name, base, t))]))
        (target / f"room_field{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
