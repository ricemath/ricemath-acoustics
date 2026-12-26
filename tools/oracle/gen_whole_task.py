"""Generate reference rows for level_sum_and_distance from mpmath only, never crate code."""

import argparse
import pathlib

import mpmath as mp

CASES: list[tuple[list[float], float, float]] = [
    ([85.0, 88.0, 80.0], 1.0, 10.0),
    ([70.0, 70.0], 2.0, 1.0),
    ([60.0], 1.0, 1.0),
    ([61.5, 74.25, 74.25, 50.0], 3.0, 17.0),
    ([-10.0, 5.5, 5.5], 0.5, 200.0),
]


COLUMNS = ["function", "levels", "reference_distance", "distance", "level_sum", "attenuation",
           "level", "loudest", "above_loudest"]


FIELDS = ("level_sum", "attenuation", "level", "loudest", "above_loudest")


def reference(levels: list[float], ref: float, dist: float) -> dict[str, str]:
    """Return the five fields, at 50 digits, from the definitions."""
    energy = mp.fsum(mp.power(10, mp.mpf(x) / 10) for x in levels)
    total = 10 * mp.log10(energy)
    att = 20 * mp.log10(mp.mpf(dist) / mp.mpf(ref))
    top = max(levels)
    return {
        "level_sum": str(mp.nstr(total, 20)), "attenuation": str(mp.nstr(att, 20)),
        "level": str(mp.nstr(total - att, 20)), "loudest": str(levels.index(top)),
        "above_loudest": str(mp.nstr(total - mp.mpf(top), 20)),
    }


def main() -> None:
    """Write tests/data/whole_task.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    out = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "whole_task.tsv"
    lines = [
        "# generator: tools/oracle/gen_whole_task.py version 1",
        f"# mpmath {mp.__version__}; date {args.date}; dps 50",
        "# bound: |y-o| <= 1e-9 max(1, |o|)",
        "\t".join(COLUMNS),
    ]
    with mp.workdps(50):
        for levels, ref, dist in CASES:
            r = reference(levels, ref, dist)
            lines.append("\t".join([
                "level_sum_and_distance", ";".join(repr(x) for x in levels),
                repr(ref), repr(dist),
                *(r[k] for k in FIELDS)]))
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
