"""Generate reference rows for level_sum_and_distance from mpmath only, never crate code."""

import argparse
import pathlib

import mpmath as mp

CASES = [
    ([85, 88, 80], 1, 10),
    ([70, 70], 2, 1),
    ([60], 1, 1),
    ([61.5, 74.25, 74.25, 50], 3, 17),
    ([-10, 5.5, 5.5], 0.5, 200),
]


COLUMNS = ["function", "levels", "reference_distance", "distance", "level_sum", "attenuation",
           "level", "loudest", "above_loudest"]


def reference(levels: list, ref: float, dist: float) -> dict:
    """Return the five fields, at 50 digits, from the definitions."""
    energy = mp.fsum(mp.power(10, mp.mpf(x) / 10) for x in levels)
    total = 10 * mp.log10(energy)
    att = 20 * mp.log10(mp.mpf(dist) / mp.mpf(ref))
    top = max(levels)
    return {
        "level_sum": total, "attenuation": att, "level": total - att,
        "loudest": levels.index(top), "above_loudest": total - mp.mpf(top),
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
                "level_sum_and_distance", ";".join(repr(float(x)) for x in levels),
                repr(float(ref)), repr(float(dist)),
                *(mp.nstr(r[k], 20) for k in ("level_sum", "attenuation", "level")),
                str(r["loudest"]), mp.nstr(r["above_loudest"], 20)]))
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
