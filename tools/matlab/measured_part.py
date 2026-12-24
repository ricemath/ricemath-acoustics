"""Measured (uncertain) call table for the MATLAB gateway; imported by gen_mex.py."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PATTERN = (r"^int32_t rm_acoustics_(\w+?)_u\((.*), rm_measured_out \*out, "
           r"rm_acoustics_error_detail \*detail\);$")


def measured_bindings() -> tuple[str, str]:
    """Return adapter text and table entries for the f64 measured calls of the C header."""
    header = (ROOT / "capi/include/ricemath_acoustics_uncertain.h").read_text()
    adapters, entries = [], []
    for name, params in re.findall(PATTERN, header, re.MULTILINE):
        items = [p.rsplit(" ", 1) for p in params.split(", ")]
        selector = items[0][0] == "int32_t"
        lead = "selector, " if selector else ""
        adapters.append(
            f"static int32_t prop_{name}(int32_t selector, const double *v, const double *s, "
            "rm_measured_out *o, double *g, rm_acoustics_error_detail *d) {\n"
            "    (void)selector;\n"
            f"    return rm_acoustics_{name}_propagate({lead}v, s, NULL, o, g, d);\n}}\n")
        labels = ", ".join(f'"{label}"' for _, label in items)
        entries.append(f'    {{"{name}", {len(items)}, {int(selector)}, {{{labels}}}, '
                       f"prop_{name}}},")
    return "\n".join(adapters), "\n".join(entries)
