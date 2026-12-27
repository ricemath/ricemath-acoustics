"""Generate scalar MATLAB wrappers and MEX adapters from the public C header."""
import argparse
import difflib
import importlib.util
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_SPEC = importlib.util.spec_from_file_location(
    "measured_part", Path(__file__).with_name("measured_part.py"))
if _SPEC is None or _SPEC.loader is None:
    raise ImportError
_MODULE = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_MODULE)
measured_bindings = _MODULE.measured_bindings
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
SCALARS = {"double": ("d", "double"), "int32_t": ("i", "int32_t"), "uint32_t": ("u", "uint32_t"),
           "size_t": ("u", "size_t")}
# Nothing is deferred: the nine recording and loudness calls have their own gateway file.
NOT_YET: frozenset[str] = frozenset()
# These return a record of several results; the single functions that it joins are in this language.
RECORD_RESULT = frozenset({"level_sum_and_distance"})
# Recording and loudness calls: MATLAB inputs, kinds and the extra help line of each.
RECORDING = {
    "band_bank_design": ("fraction, first_index, order, sample_rate, band_count",
                         "% Output sos: band_count*order rows of six scalars.\n"),
    "band_bank_accumulate": ("order, sos, state, samples, calibration, energy",
                             ("% Use [energy, err, state]; state is one row of two scalars "
                             "per SOS row.\n")),
    "recording_band_levels": (("fraction, first_index, order, samples, sample_rate, calibration, "
                               "reference, band_count"),
                              "% Output: one level in dB per band.\n"),
    "weighted_energy_accumulate": ("sos, state, samples, calibration, energy",
                                   "% sos may be empty; use [energy, err, state] to continue.\n"),
    "recording_total_level": ("weighting, samples, sample_rate, calibration, reference",
                              "% Output: weighted total level in dB.\n"),
    "recording_level_series": (("weighting, samples, sample_rate, calibration, reference, "
                               "time_constant"),
                               "% Output: one level in dB for each sample.\n"),
    "channel_weights": ("layout", "% Output: one weight for each channel of the layout.\n"),
    "segment_powers": ("samples, weights, sample_rate, state",
                       ("% samples: one column for each channel; "
                       "use [powers, err, state] to continue.\n")),
    "programme_loudness": ("layout, samples, sample_rate",
                           "% samples: one column for each channel of the layout.\n"),
}
def wrapper(name: str, help_text: str, usage: str, helps: tuple[str, str, str]) -> str:
    """Return the text of one wrapper file; helps is input, output and shape help."""
    input_help, output_help, shape_help = helps
    return (f"function [result, err, state] = {name}({usage}, varargin)\n% {help_text}\n"
            f"% Usage: result = ricemath.acoustics.{name}({usage})\n"
            + input_help + shape_help
            + f"% Outputs: {output_help}; units described in the first help line.\n"
            "% [result, err, state]: C error struct (or []), SOS state; one output throws.\n"
            f"% {COPYRIGHT}\n\n"
            f"    [result, err, state] = ricemath_acoustics_call(nargout, '{name}', "
            f"{usage}, varargin{{:}});\nend\n")
def slice_binding(name: str, params: list[str], *,
                  single: bool = False) -> tuple[str, str, list[str], str]:
    """Return adapter text, table entry, MATLAB input names and the input kinds."""
    spec, usage, call, output, scratch = "", [], [], "s", ""
    items = [re.match(r"(.+?) ?(\*?)(\w+)$", p).groups() for p in params]
    real = "float" if single else "double"
    data_field = "f" if single else "p"
    position = 0
    while position < len(items):
        kind, star, label = items[position]
        position += 1
        index = len(spec)
        if label in ("out", "written") and kind == "size_t" and star:
            call.append("written")
        elif label == "out":
            vector = position < len(items) and items[position][2] == "out_len"
            output = "V" if vector else "s"
            call.append("out, out_len" if vector else "out")
            position += vector
        elif label == "scratch":
            where = spec.index("v")
            scratch = f"    {real} *scratch = mxCalloc(a[{where}].n + 1, sizeof({real}));\n"
            call.append(f"scratch, a[{where}].n")
            position += 1
        elif label == "sos" and not kind.startswith("const"):
            output = "S"
            call.append("out, out_len")
            position += 1
        elif star:
            code = ("m" if label == "sos" else "t" if label == "state"
                    else "o" if "uint32" in kind else "v")
            width = {"m": " / 6", "t": " / 2"}.get(code, "")
            data = "u" if code == "o" else data_field
            call.append(f"a[{index}].{data}, a[{index}].n{'' if code == 'o' else width}")
            spec += code
            usage.append(label)
            position += 1
        else:
            code, ctype = SCALARS[kind]
            call.append(f"({ctype})a[{index}].p[0]")
            if single and ctype == "double":
                call[-1] = call[-1].replace("(double)", "(float)")
            spec += code
            usage.append(label)
    suffix = "_f32" if single else ""
    body = (f"static int32_t call_{name}{suffix}(const Vec *a, {real} *out, size_t out_len, "
            "size_t *written, "
            "rm_acoustics_error_detail *detail) {\n"
            "    (void)a; (void)out; (void)out_len; (void)written;\n"
            + scratch + f"    const int32_t status = rm_acoustics_{name}{suffix}("
            f"{', '.join(call)}, detail);\n"
            + ("    mxFree(scratch);\n" if scratch else "") + "    return status;\n}\n")
    if single:
        body = body.replace("\n", " ").rstrip() + "\n"
    return body, f'    {{"{name}", "{spec}", \'{output}\', call_{name}}},', usage, spec
def recording_file(name: str, help_text: str) -> str:
    """Return the wrapper text of one recording or loudness call."""
    usage, extra = RECORDING[name]
    kinds = ("samples", "state", "sos")
    inputs = "".join(f"% Input {p}: {'real matrix' if p in kinds else 'dimensionless'}.\n"
                     for p in usage.split(", "))
    return wrapper(name, help_text, usage,
                   (inputs + extra, "real column vector, matrix or scalar",
                    "% Optional final scalar is not used here.\n"))


def slice_entry(name: str, help_text: str, params: list[str]) -> tuple[str, str, str]:
    """Return adapters, table entry and wrapper text of a call with vector inputs."""
    adapter, entry, usage, spec = slice_binding(name, params[:-1])
    adapter += slice_binding(name, params[:-1], single=True)[0]
    entry = entry.replace(f"call_{name}}}", f"call_{name}, call_{name}_f32}}")
    vectors = "".join(f"% Input {p}: real {'matrix' if k in 'mt' else 'vector'}.\n"
                      if k in "vmto" else f"% Input {p}: dimensionless scalar.\n"
                      for p, k in zip(usage, spec, strict=True))
    text = wrapper(name, help_text, ", ".join(usage),
                   (vectors, "real column vector, matrix or scalar",
                    ("% Real vectors (may be empty); "
                    "optional final scalar selects buffer capacity.\n")))
    return adapter, entry, text


UNITS = {"temperature": "K", "pressure": "Pa", "speed": "m/s", "frequency": "Hz",
         "impedance": "rayl", "surface_mass": "kg/m^2", "limit_angle": "radians",
         "thickness": "m", "young_modulus": "Pa", "density": "kg/m^3", "volume": "m^3",
         "absorption_area": "m^2", "surface_area": "m^2", "room_constant": "m^2",
         "area": "m^2", "edge_length": "m", "distance": "m", "attenuation": "1/m",
         **dict.fromkeys(("level", "total", "background", "leq", "criterion_level",
                          "exchange_rate", "power_level"), "dB"),
         **dict.fromkeys(("duration", "criterion_duration", "reverberation_time"), "s")}


def scalar_adapter(
    name: str, inputs: list[list[str]], output: str, kind: str, *, single: bool
) -> str:
    """Return the C adapter of a scalar call in double or single form."""
    suffix = "_f32" if single else ""
    out_type = output.replace("double", "float") if single else output
    if single and kind == "b":
        out_type += "_f32"
    args = [f"({('float' if single and t == 'double' else t)})a[{i}]"
            for i, (t, _) in enumerate(inputs)]
    values = [f"result.{p}" for p in ("lower", "centre", "upper")] if kind == "b" else ["result"]
    cast = "(double)" if single or kind == "i" else ""
    return (f"static int32_t call_{name}{suffix}(const double *a, double *out, "
            "rm_acoustics_error_detail *detail) {\n"
            f"    {out_type} result = {{0}};\n"
            f"    const int32_t status = rm_acoustics_{name}{suffix}"
            f"({', '.join(args)}, &result, detail);\n"
            + "".join(f"    out[{i}] = {cast}{v};\n" for i, v in enumerate(values))
            + "    return status;\n}\n")


def scalar_entry(name: str, help_text: str, params: list[str]) -> tuple[str, str, str]:
    """Return adapters, table entry and wrapper text of a scalar call."""
    if not params[-1].startswith("rm_acoustics_error_detail *"):
        raise ValueError
    inputs = [p.rsplit(" ", 1) for p in params[:-2]]
    output = params[-2].split(" *")[0]
    kind = ("b" if output == "rm_acoustics_band"
            else "i" if output in ("int32_t", "size_t") else "d")
    kinds = "".join({"double": "d", "int32_t": "i", "uint32_t": "u"}[t] for t, _ in inputs)
    adapters = "\n".join(
        scalar_adapter(name, inputs, output, kind, single=s) for s in (False, True)
    )
    entry = f'    {{"{name}", "{kinds}", \'{kind}\', call_{name}, call_{name}_f32}},'
    input_help = "".join(f"% Input {p}: {UNITS.get(p, 'dimensionless')}.\n" for _, p in inputs)
    output_help = "struct fields lower, centre, upper (Hz)" if kind == "b" else "numeric array"
    text = wrapper(name, help_text, ", ".join(p for _, p in inputs),
                   (input_help, output_help,
                    "% Singleton expansion; empty single selects f32 without rounding integers.\n"))
    return adapters, entry, text


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated paths and contents, bound names and deferred signatures."""
    header = (ROOT / "capi/include/ricemath_acoustics.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    adapters, entries, skipped, names, slices = [], [], [], [], []
    pattern = r"/\* ([^\n]+) \*/\nint32_t rm_acoustics_(\w+)\(([^;]+)\);"
    for help_text, name, signature in re.findall(pattern, header):
        if name in NOT_YET:
            skipped.append(name)
            continue
        if name in RECORD_RESULT:
            continue
        path = f"+ricemath/+acoustics/{name}.m"
        names.append(name)
        if name in RECORDING:
            files[path] = recording_file(name, help_text)
            continue
        params = signature.split(", ")
        if any("*" in p or "size_t" in p for p in params[:-2]):
            adapter, entry, files[path] = slice_entry(name, help_text, params)
            slices.append(entry)
        else:
            adapter, entry, files[path] = scalar_entry(name, help_text, params)
            entries.append(entry)
        adapters.append(adapter)
    files["+ricemath/+acoustics/version.m"] = (
        "function result = version()\n% Return the C library version string.\n"
        "% Usage: result = ricemath.acoustics.version()\n% Inputs: none. Outputs: version text.\n"
        f"% {COPYRIGHT}\n\n    result = ricemath_acoustics_call(1, 'version');\nend\n")
    prop_adapters, prop_entries = measured_bindings()
    files["ricemath_acoustics_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n" + "\n".join(adapters)
        + "static const Binding bindings[] = {\n" + "\n".join(entries) + "\n};\n"
        + "static const SliceBinding slice_bindings[] = {\n" + "\n".join(slices) + "\n};\n"
        + prop_adapters + "static const PropBinding prop_bindings[] = {\n" + prop_entries
        + "\n};\n")
    return files, names, skipped
def main() -> int:
    """Write generated files, check their exact contents, or list the interface."""
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--list", action="store_true")
    mode.add_argument("--list-skipped", action="store_true")
    args = parser.parse_args()
    files, names, skipped = generate()
    if args.list or args.list_skipped:
        shown = skipped if args.list_skipped else names
        if shown:
            print("\n".join(shown))
        return 0
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    bad = False
    for name in sorted(files.keys() | stale):
        path = DEST / name
        old = path.read_text() if path.exists() else ""
        new = files.get(name, "")
        if old != new or name in stale or not path.exists():
            bad = True
            if args.check:
                print("".join(difflib.unified_diff(old.splitlines(keepends=True),
                                                 new.splitlines(keepends=True),
                                                 fromfile=str(path), tofile="generated/" + name)))
                print(f"generated file mismatch: {name}")
            elif name in stale:
                path.unlink()
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
    return int(args.check and bad)
if __name__ == "__main__":
    raise SystemExit(main())
