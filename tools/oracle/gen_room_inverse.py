"""Generate inverse room formula references from mpmath and numpy, never crate code."""

import argparse
import importlib
import math
import pathlib
import platform
from importlib.metadata import version

import numpy as np
from scipy.optimize import brentq

NAMES = ["sabine_absorption_area", "eyring_mean_coefficient"]
PARAMS = [
    ["volume", "reverberation_time", "speed", "attenuation"],
    ["volume", "surface_area", "reverberation_time", "speed", "attenuation"],
]


def formula(i: int, a: list, lib: object) -> object:
    """Independent closed inverse formulas."""
    volume = a[0]
    if i == 0:
        time, speed, attenuation = a[1:]
        return (24 * lib.log(10) * volume) / (speed * time) - 4 * attenuation * volume
    surface, time, speed, attenuation = a[1:]
    q = (24 * lib.log(10) * volume) / (speed * time) - 4 * attenuation * volume
    return -lib.expm1(-q / surface)


def forward(i: int, a: list, absorption: float) -> float:
    """Independent forward room equation used by route X."""
    volume = a[0]
    if i == 0:
        _, speed, attenuation = a[1:]
        return 55.262042231857095 * volume / (
            speed * (absorption + 4 * attenuation * volume)
        )
    surface, _, speed, attenuation = a[1:]
    return 55.262042231857095 * volume / (
        speed * (surface * -np.log1p(-absorption) + 4 * attenuation * volume)
    )


def residual_sabine(z: float, a: list) -> float:
    """Residual of independent forward Sabine equation."""
    return forward(0, a, z) - a[1]


def residual_eyring(z: float, a: list) -> float:
    """Residual of independent forward Eyring equation."""
    return forward(1, a, z) - a[2]


def cases(i: int) -> list[list[float]]:
    """Build nominal and named error inputs."""
    rows = []
    for j in range(12):
        u = j / 11
        volume, time, speed = 30 * 1000**u, 0.3 * (8 / 0.3)**u, 343.0
        attenuation = 0.0 if i == 1 else (0.001 + 0.009 * u)
        surface = 300 * volume**(2 / 3)
        if i == 0:
            rows.append([volume, time, speed, attenuation])
        else:
            # Construct inverse from a known coefficient across the requested domain.
            alpha = 10 ** (-6 + (math.log10(0.95) + 6) * u)
            q = -surface * math.log1p(-alpha)
            target = 55.262042231857095 * volume / (speed * (q + 4 * attenuation * volume))
            rows.append([volume, surface, target, speed, attenuation])
    return rows


def main() -> None:
    """Write both typed reference tables and route X values."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp = importlib.import_module("mpmath")
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        limits = np.finfo(dtype)
        versions = {
            "Python": platform.python_version(), "mpmath": mp.__version__, "numpy": np.__version__,
            "scipy": version("scipy"), "acoustics": version("acoustics"),
        }
        lines = [
            "# gen_room_inverse.py 1.0; " + "; ".join(f"{k} {v}" for k, v in versions.items())
            + f"; date {args.date}; dps 50", "# bound: |y-o| <= k eps |o|; rounded inputs",
            "# k: power of two >=16, >=4 times numpy mirror error/(eps |o|); X: numpy float64",
            "function\tcases: variant|args|error|o|o_dec|scale|k|x (one case per cell)",
        ]
        with mp.workdps(50), np.errstate(all="ignore"):
            for i, name in enumerate(NAMES):
                packed = []
                rows = cases(i)
                rows += [[-1 if j == k else v for j, v in enumerate(rows[0])]
                         for k in range(len(PARAMS[i]))]
                rows += [[rows[0][0], *(rows[0][1:-1]), 1.0],
                         [rows[0][0], *(rows[0][1:-1]), 0.01 if i == 0 else 1.0]]
                if i == 0:
                    rows[-2] = [rows[0][0], 0.1, rows[0][2], 1.0]
                    rows[-1] = [rows[0][0], 1.0, rows[0][2], 1.0]
                else:
                    rows[-2] = [rows[0][0], rows[0][1], 0.1, rows[0][3], 1.0]
                    rows[-1] = [rows[0][0], rows[0][1], 1.0, rows[0][3], 1.0]
                for row in rows:
                    a = [dtype(v) for v in row]
                    error = next(
                        (f"InvalidInput:{n}" for n, v in zip(PARAMS[i], a, strict=True)
                         if not np.isfinite(v) or (v < 0 if n == "attenuation" else v <= 0)), "-")
                    if error == "-":
                        oracle_args = [mp.mpf(float(v)) for v in a]
                        o = formula(i, oracle_args, mp)
                        if o < 0:
                            error = "NoValue"
                        else:
                            maximum = float(limits.max)
                            if o > maximum or not mp.isfinite(o):
                                error = "NoValue"
                    fields = ["default", ";".join(repr(float(v)) for v in a), error]
                    if error != "-":
                        packed.append("|".join([*fields, *["-"] * 5]))
                        continue
                    y = float(formula(i, a, np))
                    ratio = abs(mp.mpf(y) - o) / (float(limits.eps) * abs(o)) if o else 0
                    k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * ratio)))))
                    x_args = [np.float64(v) for v in a]
                    if i == 0:
                        x = brentq(residual_sabine, 1e-15, max(y * 2, 1e-14), args=(x_args,))
                    else:
                        x = brentq(residual_eyring, 1e-15, 1 - 1e-15, args=(x_args,))
                    packed.append("|".join([
                        *fields,
                        repr(float(o)),
                        mp.nstr(o, 50),
                        repr(float(abs(o))),
                        str(k),
                        repr(float(x)),
                    ]))
                lines.append("\t".join([name, *packed]))
        target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        (target / f"room_inverse{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
