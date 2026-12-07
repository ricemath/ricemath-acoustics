# Copyright (c) 2026 Kevin J. Rice
"""Print the same lines as the C example, in the same formats."""

import sys

import ricemath_acoustics as ra

EXPECTED_STATUS = 513


def _show(value: float, digits: int) -> str:
    """Format one number the way printf `%.*g` prints the C example."""
    return format(value, f".{digits}g")


def main() -> None:
    """Write the seven example lines and stop on an unexpected error code."""
    levels = [90.0, 90.0]
    ranked = [20.0, 80.0, 40.0]
    total = ra.db_sum(levels)
    speed = ra.speed_of_sound_air(293.15)
    band = ra.band_edges(3, 0)
    sabine = ra.sabine_reverberation_time(100.0, 20.0, 343.0, 0.0)
    # The binding copies this array. The C function reorders its own buffer, largest first.
    level = ra.exceedance_level(ranked, 50.0)
    ordered = sorted(ranked, reverse=True)
    narrow = ra.db_sum_f32(levels)
    sys.stdout.write(f"db_sum: {_show(total, 15)}\n")
    sys.stdout.write(f"speed_of_sound_air: {_show(speed, 15)}\n")
    sys.stdout.write(
        f"band_edges: {_show(band.lower, 15)} {_show(band.centre, 15)} {_show(band.upper, 15)}\n",
    )
    sys.stdout.write(f"sabine_reverberation_time: {_show(sabine, 15)}\n")
    sys.stdout.write(
        "exceedance_level: "
        f"{_show(level, 15)}; sorted: {_show(ordered[0], 15)} "
        f"{_show(ordered[1], 15)} {_show(ordered[2], 15)}\n",
    )
    sys.stdout.write(f"db_sum_f32: {_show(narrow, 6)}\n")
    try:
        ra.air_density(300.0, -1.0)
    except ra.AcousticsError as error:
        sys.stdout.write(
            f"air_density: code={error.status} kind={error.kind} {error.kind_name} "
            f"position={error.position} field={error.name}\n",
        )
        if error.status != EXPECTED_STATUS:
            raise SystemExit(1) from error
    else:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
