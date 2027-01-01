"""Supplemental independent filter and edge references from the existing oracle mathematics."""

import importlib
import itertools
from types import ModuleType


def filters(mp: ModuleType, name: str, a: list) -> object:
    """Evaluate a selected output component using high precision oracle definitions."""
    wf = importlib.import_module("gen_weighting_filters")
    if name == "band_filter":
        bf = importlib.import_module("gen_band_filters")
        return bf.design(mp.mpf, int(a[0]), int(a[1]), int(a[2]), a[3])[0][0][0]
    if name == "weighting_filter":
        weight = "ACZ"[int(a[0])]
        if weight == "Z":
            return mp.mpf(1)
        sections = wf.design(weight, a[1], mp)
        target = wf.FORMULAS["weighting_o"](weight, mp.mpf(1000))
        gain = mp.power(10, (target - wf.response(sections, 1000, a[1])) / 20)
        return sections[0][0] * gain
    if name == "sos_response_db":
        return wf.response([a[2:8]], a[0], a[1])
    if name == "sos_filter":
        b0, b1, b2, _, a1, a2 = a[:6]
        previous, older, y, last = mp.mpf(0), mp.mpf(0), mp.mpf(0), mp.mpf(0)
        for x in a[6:]:
            value = b0 * x + b1 * previous + b2 * older - a1 * y - a2 * last
            older, previous, last, y = previous, x, y, value
        return y
    wb = importlib.import_module("gen_weighted_bands")
    weight, fraction, index = "ACZ"[int(a[0])], int(a[1]), int(a[2])
    values = [level + wb.weighting(weight, wb.centre(fraction, index + i))
              for i, level in enumerate(a[3:])]
    return values[-1] if name == "weighted_band_levels" else (
        10 * mp.log10(sum(mp.power(10, v / 10) for v in values)))


def rows(mp: ModuleType, _np: ModuleType, dtype: type, oracle: ModuleType) -> list[str]:
    """Emit fresh computed references; retain the canonical coefficient/response bounds."""
    fresh = importlib.import_module("fresh_points")
    output = []

    def emit(name: str, variant: str, args: list, reference: tuple, *, k: int) -> None:
        value, scale = reference
        output.append("\t".join([dtype.__name__, name, variant,
                                 ";".join(format(v, ".17g") for v in args),
                                 mp.nstr(value, 17), mp.nstr(scale, 17), str(k), "-"]))

    for step in range(20):
        rate = float(dtype(32000 + 713 * step))
        cases = {
            "band_filter": ("band_filters", [3, step % 7 - 3, 1 + step % 4, rate]),
            "weighting_filter": ("weighting_filters", [step % 3, rate]),
            "sos_response_db": ("weighting_filters", [137 + step * 83, rate,
                                                     0.4, 0.2, 0.1, 1, -0.3, 0.15]),
            "sos_filter": ("weighting_filters", [0.4, 0.2, 0.1, 1, -0.3, 0.15,
                                                0.3 + step / 20, -0.1, 0.7]),
            "weighted_band_levels": ("weighted_bands", [step % 3, 3, step % 9 - 4,
                                                       51 + step / 7, 63, 48]),
            "weighted_total_level": ("weighted_bands", [step % 3, 3, step % 9 - 4,
                                                       51 + step / 7, 63, 48]),
        }
        for name, (table, inputs) in cases.items():
            args = [float(dtype(v)) for v in inputs]
            value = filters(mp, name, [mp.mpf(v) for v in args])
            # Canonical filter tables use max(1, |o|), including coefficient outputs.
            if name == "band_filter":
                # This table stores both precisions in k64/k32 columns.
                source = (fresh.ROOT / "tests/data/band_filters.tsv").read_text()
                column = 7 if dtype.__name__ == "float32" else 6
                k = max(int(c[column]) for line in source.splitlines()
                        if not line.startswith("#") and (c := line.split("\t"))[column].isdigit())
            else:
                k = fresh.ext_bound(table, name, dtype)
            emit(name, "-", args, (value, max(1, abs(value))), k=k)
    specs = oracle.build_specs()
    for name, variant in [("exact_centre_frequency", "-"), ("band_edges", "lower"),
                          ("band_edges", "centre"), ("band_edges", "upper")]:
        for b, x in itertools.product(range(1, 5), range(-2, 3)):
            args = [float(b), float(x)]
            value = specs[name].o(variant, [mp.mpf(v) for v in args])
            emit(name, variant, args, (value, abs(value)), k=16)
    for step in range(20):
        rate = float(dtype(1000 + 137 * step))
        # The sole sample is centred at half a sample period, independently of amplitude.
        value = 1 / (2 * mp.mpf(rate))
        emit("prop_centre_single", "-", [1 + step / 10, rate], (value, abs(value)), k=16)
    return output
