"""Generate humid air fixture tables with independent mpmath and numpy routes."""

import argparse
import datetime as dt
import pathlib

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = (
    "molar_mass_humid_air",
    "heat_capacity_ratio_humid_air",
    "speed_of_sound_humid_air",
    "humid_air_density",
)
AIR = mp.mpf("0.0289645")
WATER = mp.mpf("0.01801528")
GAS = mp.mpf("8.314462618")


def oracle(fn: str, args: list[mp.mpf]) -> mp.mpf:
    """Calculate exact route O result at current mpmath precision."""
    fraction = args[-1]
    mass = AIR + fraction * (WATER - AIR)
    gamma = 1 + 2 / (5 + fraction)
    if fn == FUNCTIONS[0]:
        return mass
    if fn == FUNCTIONS[1]:
        return gamma
    if fn == FUNCTIONS[2]:
        return mp.sqrt(gamma * GAS * args[0] / mass)
    return args[1] * mass / (GAS * args[0])


def mirror(dtype: type, fn: str, args: list[float | np.floating]) -> np.floating:
    """Calculate the stated mixture method in the selected numpy float type."""
    cast = dtype
    fraction = cast(args[-1])
    mass = cast(cast(float(AIR)) + fraction * cast(float(WATER - AIR)))
    gamma = cast(cast(1) + cast(2) / cast(cast(5) + fraction))
    if fn == FUNCTIONS[0]:
        return mass
    if fn == FUNCTIONS[1]:
        return gamma
    if fn == FUNCTIONS[2]:
        return cast(np.sqrt(cast(gamma * cast(float(GAS)) * cast(args[0]) / mass)))
    return cast(cast(args[1] * mass) / cast(cast(float(GAS)) * cast(args[0])))


def derivative_scale(fn: str, args: list[mp.mpf], out: mp.mpf) -> mp.mpf:
    """Return |o| plus the sum of first-order argument rounding sensitivities."""
    fraction = args[-1]
    mass = AIR + fraction * (WATER - AIR)
    gamma = 1 + 2 / (5 + fraction)
    if fn == FUNCTIONS[0]:
        return abs(out) + abs(fraction * (WATER - AIR))
    if fn == FUNCTIONS[1]:
        return abs(out) + abs(fraction * (-2 / (5 + fraction) ** 2))
    if fn == FUNCTIONS[2]:
        h_sensitivity = out * fraction * (
            1 / (gamma * (5 + fraction) ** 2) - (WATER - AIR) / (2 * mass)
        )
        return abs(out) + abs(h_sensitivity) + abs(out / 2)
    return abs(out) + abs(out * fraction * (WATER - AIR) / mass) + 2 * abs(out)


def argument_sets(fn: str) -> list[list[mp.mpf]]:
    """Return domain-spanning arguments and invalid fraction rows."""
    rows = []
    fractions = [0, 0.01, 0.2, 0.5, 0.9, 1]
    temperatures = [200] if fn in FUNCTIONS[:2] else [200, 293.15, 400]
    pressures = [50_000] if fn in FUNCTIONS[:2] else [50_000, 101_325, 200_000]
    for fraction in fractions:
        for temperature in temperatures:
            for pressure in pressures:
                if fn in FUNCTIONS[:2]:
                    rows.append([mp.mpf(str(fraction))])
                elif fn == FUNCTIONS[2]:
                    rows.append([mp.mpf(str(temperature)), mp.mpf(str(fraction))])
                else:
                    rows.append(
                        [mp.mpf(str(temperature)), mp.mpf(str(pressure)), mp.mpf(str(fraction))]
                    )
    if fn in FUNCTIONS[:2]:
        rows.extend([[mp.mpf("-0.01")], [mp.mpf("1.01")]])
    elif fn == FUNCTIONS[2]:
        rows.extend(
            [[mp.mpf("200"), mp.mpf("-0.01")], [mp.mpf("200"), mp.mpf("1.01")]]
        )
    else:
        rows.extend(
            [
                [mp.mpf("200"), mp.mpf("50000"), mp.mpf("-0.01")],
                [mp.mpf("200"), mp.mpf("50000"), mp.mpf("1.01")],
            ]
        )
    return rows


def records(dtype: type) -> list[tuple[str, str, str, str, str, str, str, str]]:
    """Build fixture rows from oracle and float mirror outputs."""
    rows = []
    for fn in FUNCTIONS:
        for args in argument_sets(fn):
            if args[-1] < 0 or args[-1] > 1:
                rows.append((fn, "-", "-", "InvalidInput:vapour_fraction", "-", "-", "-", "-"))
                continue
            exact = oracle(fn, args)
            rounded_args = [dtype(str(value)) for value in args]
            result = mirror(dtype, fn, rounded_args)
            scale = derivative_scale(fn, args, exact)
            eps = mp.mpf(str(np.finfo(dtype).eps))
            ratio = abs(mp.mpf(str(float(result))) - exact) / (eps * scale)
            k = max(16, 2 ** int(mp.ceil(mp.log(max(mp.mpf(1), ratio * 4), 2))))
            x = mirror(np.float64, fn, [np.float64(float(value)) for value in args])
            rows.append(
                (
                    fn,
                    "-",
                    ";".join(mp.nstr(value, 17) for value in args),
                    "-",
                    mp.nstr(exact, 18),
                    mp.nstr(scale, 18),
                    str(int(k)),
                    repr(float(x)),
                )
            )
    return rows


def write(path: pathlib.Path, dtype: type, date: str) -> None:
    """Write one generated TSV table."""
    header = [
        (
            f"# generator gen_humid_air.py v1; mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {scipy.__version__}; date {date}; precision 60 digits"
        ),
        (
            "# bound: |y-o| <= k eps scale; scale includes |o| and first-order input rounding "
            "sensitivity; X is numpy float64"
        ),
        "function\tvariant\targs\terror\to\tscale\tk\tx",
    ]
    lines = ["\t".join(row) for row in records(dtype)]
    path.write_text("\n".join(header + lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write f64 and f32 fixture tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    args = parser.parse_args()
    mp.mp.dps = 60
    write(ROOT / "tests/data/humid_air.tsv", np.float64, args.date)
    write(ROOT / "tests/data/humid_air_f32.tsv", np.float32, args.date)


if __name__ == "__main__":
    main()
