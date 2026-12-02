"""Generate room modes references from mpmath (50 digits) and numpy, never crate code."""

import argparse
import math
import pathlib
import platform
import types
from importlib.metadata import version

import mpmath as mp
import numpy as np

Scalar = np.float32 | np.float64
FloatType = type[np.float32] | type[np.float64]
NAMES = ["rectangular_mode_frequency", "mode_count", "modal_density", "mean_free_path",
         "fitzroy_reverberation_time"]
BASE = [[7, 5, 3, 1, 2, 3, 343], [105, 142, 60, 500, 343],
        [105, 142, 60, 500, 343], [105, 142], [105, 30, 42, 70, .2, .3, .4, 343]]
PARAMS = [["lengths"] * 3 + ["orders"] * 3 + ["speed"],
          ["volume", "area", "edge_length", "frequency", "speed"],
          ["volume", "area", "edge_length", "frequency", "speed"], ["volume", "area"],
          ["volume"] + ["areas"] * 3 + ["coefficients"] * 3 + ["speed"]]


def formula(i: int, a: list, lib: types.ModuleType, t: FloatType | None = None) -> Scalar:
    """Independent defining forms; the typed numpy path mirrors stable arithmetic."""
    c = (lambda x: x) if t is None else t
    pi, four = lib.pi if t is None else t(np.pi), c(4)
    if i == 0:
        if t is None:
            return a[6] / 2 * lib.sqrt(sum((a[j+3] / a[j])**2 for j in range(3)))
        b = [(a[6] / a[j]) * (a[j+3] * c(.5)) for j in range(3)]
        high = max(b)
        return high * np.sqrt(sum(((v / high)**2 for v in b), c(0)))
    if i in (1, 2):
        v, s, edge, f, speed = a
        q = f / speed
        if i == 1:
            return q * ((c(4/3) * pi * v * q + pi * s / four) * q + edge / c(8))
        return ((four * pi * v * q + pi * s / c(2)) * q + edge / c(8)) / speed
    if i == 3:
        return (a[0] / a[1]) * four
    total = sum(a[1:4], c(0))
    terms = sum((s / total / -lib.log1p(-alpha) for s, alpha in zip(a[1:4], a[4:7], strict=True)
                 if alpha < 1), c(0))
    return (c(24) * lib.log(c(10)) / a[7]) * (a[0] / total) * terms


def cases(i: int) -> list[list[float]]:
    """Cover geometry scales, integer orders, endpoint absorption and named input errors."""
    rows = []
    for j in range(40):
        u, length = j / 39, 10**(-3 + 6*j/39)
        rows.append([
            [length, 2*length, 3*length, j % 51, (j*3+1) % 51, (j*7) % 51, 300+60*u],
            [6*length**3, 22*length**2, 24*length, 1000*u, 300+60*u],
            [6*length**3, 22*length**2, 24*length, 1000*u, 300+60*u],
            [6*length**3, 22*length**2],
            [6*length**3, 4*length**2, 6*length**2, 12*length**2,
             10**(-9+9*u), 10**(-9+8*u), 1 if j % 4 == 0 else .5, 300+60*u],
        ][i])
    if i == 0:
        rows.extend([[7, 5, 3, 0, 0, 0, 343], [1e-30]*3 + [50, 50, 50, 343],
                     [1e30]*3 + [50, 50, 50, 343]])
    if i == 4:
        rows.append([105, 30, 42, 70, 1, 1, 1, 343])
    for j, name in enumerate(PARAMS[i]):
        if name != "orders":
            bad_values = [-1, 0, math.nan, math.inf, -math.inf]
            for bad in bad_values + ([1.1] if name == "coefficients" else []):
                a = BASE[i].copy()
                a[j] = bad
                rows.append(a)
    rows.append([-1 if n != "orders" else 1 for n in PARAMS[i]])
    return rows


def main() -> None:
    """Write type-rounded oracle, float mirror bounds, and independent float64 values."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for t, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        limits = np.finfo(t)
        scipy_version, acoustics_version = version("scipy"), version("acoustics")
        lines = [(f"# gen_room_modes.py 1.0; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy_version}; "
                  f"acoustics {acoustics_version}; date {args.date}; dps 50"),
                 "# bound: |y-o| <= k eps scale; scale = |o|; inputs rounded to target type",
                 ("# k: power of two >=16 and >=4 times numpy mirror error/(eps scale); "
                  "X: numpy float64 defining forms"),
                 "function\tcases: variant|args|error|o|o_dec|scale|k|x (one case per cell)"]
        with mp.workdps(50), np.errstate(all="ignore"):
            for i, name in enumerate(NAMES):
                packed = []
                maximum = float(limits.max)
                overflow = [[1e-30]*3 + [50, 50, 50, maximum],
                            [maximum, 1, 1, 343, 343], [maximum, 1, 1, 343, 1],
                            [maximum, 1], [maximum, 1, 1, 1, 1e-9, 1e-9, 1e-9, 343]][i]
                for row in [*cases(i), overflow]:
                    a = [t(v) for v in row]
                    error = next((f"InvalidInput:{n}" for n, v in zip(PARAMS[i], a, strict=True)
                                  if n != "orders" and (not np.isfinite(v) or
                                  (not 0 < v <= 1 if n == "coefficients" else
                                   v < 0 if n == "frequency" else v <= 0))), "-")
                    if i == 0 and not any(a[3:6]) and error == "-":
                        error = "NoValue"
                    fields = ["default", ";".join(repr(float(v)) for v in a), error]
                    if error != "-":
                        packed.append("|".join(fields + ["-"]*5))
                        continue
                    o = formula(i, [mp.mpf(float(v)) for v in a], mp)
                    if o > maximum:
                        packed.append("|".join([*fields[:2], "NoValue", *["-"]*5]))
                        continue
                    y = float(formula(i, a, np, t))
                    assert math.isfinite(y)
                    ratio = abs(mp.mpf(y)-o)/(float(limits.eps)*abs(o)) if o else 0
                    k = 2**max(4, math.ceil(math.log2(max(1, float(4*ratio)))))
                    x = float(formula(i, [np.float64(v) for v in a], np))
                    packed.append("|".join([*fields, repr(float(o)), mp.nstr(o, 50),
                                                   repr(float(abs(o))), str(k), repr(x)]))
                lines.append("\t".join([name, *packed]))
        target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        (target / f"room_modes{suffix}.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
