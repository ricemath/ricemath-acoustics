"""Write the R functions, C wrappers and help pages from the C header.

Run from the repository root: python3 -I r/tools/gen_r.py [--check]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROTO = re.compile(r"/\* ((?:(?!\*/).)*) \*/\nint32_t rm_acoustics_(\w+)\(([^;]*)\);")
ENUMS = {"weighting": '"A", "C", "Z"', "range": '"EarlyDecay", "T20", "T30"'}
BANDS = ["lower", "centre", "upper"]
# Arrays the caller does not give: the R function makes them.
OUTPUTS = ("out", "scratch")
# Output slots of each function that writes an array (in rows).
OUT_LEN = {
    "schroeder_decay": "impulse_len",
    "decay_time": "impulse_len",
    "decay_time_between": "impulse_len",
    "exponential_mean_squares": "pressures_len",
    "weighted_band_levels": "band_levels_len",
    "sos_filter": "input_len",
    "weighting_filter": "16",
    "band_filter": "(order > 0 && order <= 1024 ? order : 1)",
}
ROW = {"sos": 6, "state": 2}


# Calibration uncertainty is outside this row.
NOT_YET = frozenset({"calibration_level_u"})
# Work buffers made by the R call, indexed by function and C parameter.
BUFFERS = {
    "band_bank_design": {"sos": "band_count * order"},
    "recording_band_levels": {"sos": "band_count * order", "state": "band_count * order",
                              "out": "band_count"},
    "recording_total_level": {"sos": "16", "state": "16"},
    "recording_level_series": {"sos": "16", "state": "16", "out": "samples_n"},
    "channel_weights": {"weights": "6"},
    "k_weighting_design": {"out": "12"},
    "segment_powers": {"out": "frames"},
    "programme_loudness": {"segments": "samples_n"},
    "windowed_loudness": {"out": "segments_n"},
    "momentary_loudness_series": {"out": "segments_n"},
    "short_term_loudness_series": {"out": "segments_n"},
    "band_bank_levels": {"out": "energy_n"},
}
STREAMING = {"sos_filter": "out", "band_bank_accumulate": "energy",
             "weighted_energy_accumulate": "energy", "segment_powers": "out"}


def parse(header: str) -> list[dict]:
    """One entry for each f64 function; the f32 one has the same parameters."""
    found = []
    for doc, name, params in PROTO.findall(header):
        if name in NOT_YET:
            continue
        args = []
        for p in params.split(","):
            m = re.fullmatch(r"\s*(const )?([\w]+) (\*?)(\w+)\s*", p)
            if m is None:
                raise ValueError(f"Unsupported C parameter: {p}")
            args.append({"const": bool(m[1]), "type": m[2], "ptr": bool(m[3]), "name": m[4]})
        found.append({"name": name, "doc": doc, "args": args[:-1]})
    return found


def uncertain_names() -> set[str]:
    """Names of the functions that have a `_propagate` export for uncertain inputs."""
    text = (ROOT / "capi/include/ricemath_acoustics_uncertain.h").read_text()
    found = re.findall(r"rm_acoustics_(\w+)_propagate\(", text)
    return {n for n in found if not n.endswith("_f32")}


def uncertain_form(fn: dict, names: set[str]) -> tuple[list[dict], list[dict]] | None:
    """Return (integer inputs, real inputs) when the function takes uncertain scalars."""
    if fn["name"] not in names:
        return None
    given = inputs(fn)
    ints = [a for a in given if a["type"] in ("int32_t", "uint32_t") and not a["ptr"]]
    reals = [a for a in given if a["type"] == "double" and not a["ptr"]]
    if len(ints) + len(reals) != len(given) or given[: len(ints)] != ints:
        return None
    return ints, reals


def inputs(fn: dict) -> list[dict]:
    """Return the parameters that the R caller gives."""
    skip = [a["name"] + "_len" for a in fn["args"]]
    given = [
        a for a in fn["args"]
        if a["name"] not in skip and a["name"] not in OUTPUTS
        and a["name"] != "written" and a["name"] not in BUFFERS.get(fn["name"], {})
        and not (a["name"] == "sos" and not a["const"])
    ]
    if fn["name"] in ("band_bank_design", "recording_band_levels"):
        given.append({"name": "band_count", "type": "uint32_t", "ptr": False})
    return given


def _scalar_output(fn: dict, n: str, t: str, name: str, *, single: bool) -> tuple[str, str] | None:
    """Return the declaration and result of a by-reference output, or None for a vector."""
    if t.startswith("rm_acoustics_band"):
        return (f"    {t} out = {{0, 0, 0}};", "rm_band(out.lower, out.centre, out.upper)")
    designs = ("weighting_filter", "band_filter", "band_bank_design", "channel_weights")
    if n == "out" and fn["name"] in designs:
        suffix = "f32" if single else "f64"
        result = (f"rm_vector_{suffix}(weights, out)" if fn["name"] == "channel_weights"
                  else f"rm_rows_{suffix}(sos, sos_n)" if fn["name"] == "band_bank_design"
                  else f"rm_rows_{suffix}(sos, out)")
        return ("    size_t out = 0;", result)
    if n == "out" and fn["name"] == "level_sum_and_distance":
        return (f"    {t} out = {{0}};",
                ("rm_distance(out.level_sum, out.attenuation, out.level, "
                 "out.loudest, out.above_loudest)"))
    array = fn["name"] in OUT_LEN or n in BUFFERS.get(fn["name"], {})
    if n == "out" and (not array or "decay_time" in name):
        return (f"    {t} out = 0;", "Rf_ScalarReal((double)out)")
    return None


def _c_argument(fn: dict, a: dict, given: list[str], lengths: dict[str, str],
                *, single: bool) -> tuple[list[str], str, str | None]:
    """Render one C argument and track its array length and optional result."""
    n: str = a["name"]
    t: str = a["type"]
    if single:
        renames = {
            "double": "float",
            "rm_acoustics_band": "rm_acoustics_band_f32",
            "rm_acoustics_level_at_distance": "rm_acoustics_level_at_distance_f32",
        }
        t = renames.get(t, t)
    if n == "written":
        return ["    size_t written = 0;"], "&written", None
    base = n[:-4] if n.endswith("_len") else None
    if base and any(x["name"] == base for x in fn["args"]):
        return [], lengths[base], None
    if n in given and not a["ptr"]:
        return [f"    {t} {n} = ({t})Rf_asReal(r_{n});"], n, None
    row = 4 if n == "state" and fn["name"] == "segment_powers" else ROW.get(n, 1)
    if n in given:
        body = [
            f"    size_t {n}_n = (size_t)XLENGTH(r_{n});",
            f"    {t} *{n} = ({t} *)R_alloc({n}_n + 1, sizeof({t}));",
            f"    for (size_t i = 0; i < {n}_n; i++) {n}[i] = ({t})REAL(r_{n})[i];",
        ]
        lengths[n] = f"{n}_n / {row}" if row > 1 else f"{n}_n"
        return body, n, None
    name = fn["name"] + ("_f32" if single else "")
    scalar = _scalar_output(fn, n, t, name, single=single)
    if scalar:
        return [scalar[0]], "&out", scalar[1]
    length = BUFFERS.get(fn["name"], {}).get(n, OUT_LEN.get(fn["name"], "1"))
    length = length.replace("_len", "_n")
    body = [
        f"    size_t {n}_n = (size_t)({length});",
        f"    {t} *{n} = ({t} *)R_alloc({n}_n * {row} + 1, sizeof({t}));",
    ]
    lengths[n] = f"{n}_n"
    suffix = "f32" if single else "f64"
    result = f"rm_vector_{suffix}(out, out_n)" if n == "out" else None
    return body, n, result


def c_wrapper(fn: dict, *, single: bool) -> str:
    """Return the .Call wrapper of one C function."""
    name = fn["name"] + ("_f32" if single else "")
    given = [a["name"] for a in inputs(fn)]
    body, call, result = [], [], None
    lengths = {}
    if "band_count" in given:
        body.append("    size_t band_count = (size_t)Rf_asReal(r_band_count);")
    for a in fn["args"]:
        declarations, argument, output = _c_argument(fn, a, given, lengths, single=single)
        body.extend(declarations)
        call.append(argument)
        if output is not None:
            result = output
    returns = c_return(fn, result, single=single)
    params = ", ".join(f"SEXP r_{n}" for n in given)
    head = f"static SEXP w_{name}({params}) {{"
    lines = [head, *body, "    rm_acoustics_error_detail detail;",
             f"    int32_t code = rm_acoustics_{name}({', '.join(call)}, &detail);",
             "    if (code != RM_ACOUSTICS_OK) return rm_failure(code, &detail);",
             *returns, "}"]
    return "\n".join(lines) + "\n"


def c_return(fn: dict, result: str | None, *, single: bool) -> list[str]:
    """Build the return value and protect both arrays of a streaming result."""
    suffix = "f32" if single else "f64"
    if any(a["name"] == "written" for a in fn["args"]):
        result = f"rm_vector_{suffix}(out, written)"
    if fn["name"] == "k_weighting_design":
        result = f"rm_rows_{suffix}(out, 2)"
    if fn["name"] in STREAMING:
        output = STREAMING[fn["name"]]
        length = "written" if fn["name"] == "segment_powers" else f"{output}_n"
        return [f"    SEXP value = PROTECT(rm_vector_{suffix}({output}, {length}));",
                   f"    SEXP updated = PROTECT(rm_vector_{suffix}(state, state_n));",
                   "    SEXP answer = rm_success(rm_filtered(value, updated));",
                   "    UNPROTECT(2);", "    return answer;"]
    if result is None:
        raise ValueError(f"No return value for {fn['name']}")
    return [f"    return rm_success({result});"]


def c_propagate(fn: dict, ints: list[dict], *, single: bool) -> str:
    """Return the .Call wrapper of one `_propagate` function: value, std_dev, note and gradient."""
    name = fn["name"] + ("_f32" if single else "")
    t = "float" if single else "double"
    params = ", ".join(
        [f"SEXP r_{a['name']}" for a in ints] + ["SEXP r_values", "SEXP r_sds", "SEXP r_corr"]
    )
    pre = "".join(f"{a['name']}, " for a in ints)
    decl = "".join(
        f"    {a['type']} {a['name']} = ({a['type']})Rf_asReal(r_{a['name']});\n" for a in ints
    )
    return (
        f"static SEXP w_{name}_propagate({params}) {{\n{decl}"
        "    size_t n = (size_t)XLENGTH(r_values);\n"
        f"    {t} *values = ({t} *)R_alloc(n + 1, sizeof({t}));\n"
        f"    {t} *sds = ({t} *)R_alloc(n + 1, sizeof({t}));\n"
        f"    {t} *grad = ({t} *)R_alloc(n + 1, sizeof({t}));\n"
        "    for (size_t i = 0; i < n; i++) {\n"
        f"        values[i] = ({t})REAL(r_values)[i];\n"
        f"        sds[i] = ({t})REAL(r_sds)[i];\n"
        "    }\n"
        f"    {t} *corr = NULL;\n"
        "    if (XLENGTH(r_corr) == (R_xlen_t)(n * n) && n > 0) {\n"
        f"        corr = ({t} *)R_alloc(n * n, sizeof({t}));\n"
        f"        for (size_t i = 0; i < n * n; i++) corr[i] = ({t})REAL(r_corr)[i];\n"
        "    }\n"
        f"    rm_measured_out{'_f32' if single else ''} out = {{0, 0, 0}};\n"
        "    rm_acoustics_error_detail detail;\n"
        f"    int32_t code = rm_acoustics_{name}_propagate("
        f"{pre}values, sds, corr, &out, grad, &detail);\n"
        "    if (code != RM_ACOUSTICS_OK) return rm_failure(code, &detail);\n"
        "    double *g = (double *)R_alloc(n + 1, sizeof(double));\n"
        "    for (size_t i = 0; i < n; i++) g[i] = (double)grad[i];\n"
        "    return rm_propagated((double)out.value, (double)out.std_dev, out.note, g, n);\n"
        "}\n"
    )


C_HEAD = """/* Generated by r/tools/gen_r.py. Do not edit by hand. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_acoustics_uncertain.h"

static SEXP rm_success(SEXP value) {
    PROTECT(value);
    SEXP list = PROTECT(Rf_allocVector(VECSXP, 1));
    SET_VECTOR_ELT(list, 0, value);
    UNPROTECT(2);
    return list;
}

static SEXP rm_failure(int32_t code, const rm_acoustics_error_detail *detail) {
    SEXP list = PROTECT(Rf_allocVector(VECSXP, 4));
    SET_VECTOR_ELT(list, 1, Rf_mkString(rm_acoustics_error_kind_name(code)));
    SET_VECTOR_ELT(list, 2, Rf_mkString(detail->field));
    SET_VECTOR_ELT(list, 3, Rf_mkString(detail->reason));
    UNPROTECT(1);
    return list;
}

static SEXP rm_propagated(double value, double sd, int32_t note, const double *grad, size_t n) {
    SEXP list = PROTECT(Rf_allocVector(VECSXP, 1));
    SEXP v = PROTECT(Rf_allocVector(REALSXP, 3 + (R_xlen_t)n));
    REAL(v)[0] = value;
    REAL(v)[1] = sd;
    REAL(v)[2] = (double)note;
    for (size_t i = 0; i < n; i++) REAL(v)[3 + i] = grad[i];
    SET_VECTOR_ELT(list, 0, v);
    UNPROTECT(2);
    return list;
}

static SEXP rm_band(double lower, double centre, double upper) {
    const char *names[] = {"lower", "centre", "upper", ""};
    SEXP v = PROTECT(Rf_mkNamed(REALSXP, names));
    REAL(v)[0] = lower;
    REAL(v)[1] = centre;
    REAL(v)[2] = upper;
    UNPROTECT(1);
    return v;
}

static SEXP rm_distance(double sum, double attenuation, double level,
                        size_t loudest, double above) {
    const char *names[] = {"level_sum", "attenuation", "level", "loudest", "above_loudest", ""};
    SEXP v = PROTECT(Rf_mkNamed(REALSXP, names));
    REAL(v)[0] = sum;
    REAL(v)[1] = attenuation;
    REAL(v)[2] = level;
    REAL(v)[3] = (double)loudest;
    REAL(v)[4] = above;
    UNPROTECT(1);
    return v;
}

static SEXP rm_filtered(SEXP out, SEXP state) {
    PROTECT(out);
    PROTECT(state);
    const char *names[] = {"out", "state", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, out);
    SET_VECTOR_ELT(list, 1, state);
    UNPROTECT(3);
    return list;
}
"""

C_TYPED = """
static SEXP rm_vector_{s}(const {t} *x, size_t n) {{
    SEXP v = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) REAL(v)[i] = (double)x[i];
    UNPROTECT(1);
    return v;
}}

static SEXP rm_rows_{s}(const {t} *x, size_t rows) {{
    SEXP m = PROTECT(Rf_allocMatrix(REALSXP, (int)rows, 6));
    for (size_t i = 0; i < rows; i++)
        for (size_t j = 0; j < 6; j++) REAL(m)[i + j * rows] = (double)x[i * 6 + j];
    UNPROTECT(1);
    return m;
}}
"""


def c_source(fns: list[dict]) -> str:
    """Return the whole C file."""
    names = uncertain_names()
    out = [C_HEAD, C_TYPED.format(s="f64", t="double"), C_TYPED.format(s="f32", t="float")]
    table = []
    for fn in fns:
        for single in (False, True):
            name = fn["name"] + ("_f32" if single else "")
            out.append("\n" + c_wrapper(fn, single=single))
            table.append(f'    {{"{name}", (DL_FUNC)&w_{name}, {len(inputs(fn))}}},')
            form = uncertain_form(fn, names)
            if form:
                out.append("\n" + c_propagate(fn, form[0], single=single))
                table.append(
                    f'    {{"{name}_propagate", (DL_FUNC)&w_{name}_propagate, {len(form[0]) + 3}}},'
                )
    out.append("""
static SEXP w_version(void) {
    return Rf_mkString(rm_acoustics_version());
}

static const R_CallMethodDef calls[] = {
""" + "\n".join(table) + """
    {"version", (DL_FUNC)&w_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathacoustics(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
""")
    return "".join(out)


def convert(a: dict, fn: str = "") -> str:
    """Return the R expression that checks and converts one input."""
    n = a["name"]
    checks = {
        ("weighted_energy_accumulate", "energy"): '.rm_number(energy, "energy")',
        ("segment_powers", "state"): '.rm_rows(state, 4L, "state")',
    }
    special = checks.get((fn, n))
    if n == "band_count":
        special = ".rm_count(band_count, order)"
    if a["type"] == "size_t":
        special = f'.rm_size({n}, "{n}")'
    if special:
        return special
    if n in ENUMS:
        return f'.rm_code({n}, c({ENUMS[n]}), "{n}")'
    if a["type"] in ("uint32_t", "int32_t"):
        kind = "uint" if a["type"] == "uint32_t" else "int"
        check = f".rm_{kind}s" if a["ptr"] else f".rm_{kind}"
        return f'{check}({n}, "{n}")'
    if n in ROW:
        return f'.rm_rows({n}, {ROW[n]}L, "{n}")'
    return f'.rm_vector({n}, "{n}")' if a["ptr"] else f'.rm_number({n}, "{n}")'


def r_source(fns: list[dict]) -> str:
    """Return the R functions."""
    out = ["# Generated by r/tools/gen_r.py. Do not edit by hand.\n"]
    names = uncertain_names()
    for fn in fns:
        name, given = fn["name"], inputs(fn)
        form = uncertain_form(fn, names)
        guard = ""
        if form:
            ints, reals = form
            objs = " || ".join(f"is.object({a['name']})" for a in reals)
            pre = ", ".join(f"{a['name']} = {convert(a)}" for a in ints)
            names_r = ", ".join(f'"{a["name"]}"' for a in reals)
            vals = ", ".join(a["name"] for a in reals)
            guard = (
                f"  if ({objs}) {{\n"
                f'    return(.rm_uncertain("{name}", list({pre}), c({names_r}), list({vals}),\n'
                f"                         single, C_{name}_propagate, C_{name}_f32_propagate,\n"
                "                         parent.frame()))\n  }\n"
            )
        sig = ", ".join([a["name"] for a in given] + ["single = FALSE"])
        args = ", ".join(convert(a, name) for a in given)
        target, after = "", ""
        if name in STREAMING:
            target = "res <- "
            width = 4 if name == "segment_powers" else 2
            rename = '  names(res)[1L] <- "energy"\n' if STREAMING[name] == "energy" else ""
            after = (f"  res$state <- matrix(res$state, ncol = {width}L, byrow = TRUE)\n"
                     f"{rename}  res\n")
        out.append(
            f"\n{name} <- function({sig}) {{\n{guard}"
            f"  args <- list({args})\n"
            f"  {target}.rm_check(if (isTRUE(single)) do.call(.Call, c(list(C_{name}_f32), args))\n"
            f"            else do.call(.Call, c(list(C_{name}), args)))\n{after}}}\n"
        )
    return "".join(out)


def rd_text(text: str) -> str:
    """Escape text for an Rd file."""
    return text.replace("\\", "\\\\").replace("%", "\\%").replace("{", "\\{").replace("}", "\\}")


def manuals(fns: list[dict], plain: dict[str, str]) -> dict[str, str]:
    """One help page for each function."""
    pages = {}
    for fn in fns:
        name, names = fn["name"], [a["name"] for a in inputs(fn)]
        doc: str = fn["doc"]
        title = rd_text(doc.rstrip("."))
        items = "".join(f"\\item{{{n}}}{{The input {rd_text(n)}.}}\n" for n in names)
        usage = ", ".join([*names, "single = FALSE"])
        pages[name] = (
            f"% Generated by r/tools/gen_r.py. Do not edit by hand.\n\\name{{{name}}}\n"
            f"\\alias{{{name}}}\n\\title{{{title}}}\n"
            f"\\description{{{rd_text(plain.get(name, doc))}}}\n"
            f"\\usage{{\n{name}({usage})\n}}\n\\arguments{{\n{items}"
            "\\item{single}{TRUE to calculate in single precision.}\n}\n"
            f"\\value{{{title}.}}\n"
        )
    pages["version"] = (
        "\\name{version}\n\\alias{version}\n\\title{Library version}\n"
        "\\description{The version of the C library.}\n\\usage{\nversion()\n}\n"
        "\\value{A text.}\n"
    )
    return pages


def files() -> dict[str, str]:
    """All generated files, by path under r/."""
    fns = parse((ROOT / "capi/include/ricemath_acoustics.h").read_text())
    doc = (ROOT / "docs/pages/functions.md").read_text()
    parts = re.split(r"^### (.+)$", doc, flags=re.MULTILINE)
    plain = {}
    for i in range(1, len(parts), 2):
        m = re.search(r"\*\*In plain words:\*\* *([^\n]+)", parts[i + 1])
        if m:
            plain[parts[i].strip("` ")] = m[1]
    # R-specific buffer shapes and returned fields live on the R page.
    sections = re.split(r"^### (.+)$", (ROOT / "r/README.md").read_text(), flags=re.MULTILINE)
    for i in range(1, len(sections), 2):
        description = re.search(r"```r\n.*?```\n\n([^\n]+)", sections[i + 1], re.DOTALL)
        if description and sections[i] in BUFFERS.keys() | STREAMING.keys() | {
            "level_sum_and_distance", "loudness_from_power", "loudness_from_power_u",
            "highest_band_index", "calibration_factor", "segment_length", "integrated_loudness",
        }:
            plain[sections[i]] = description[1]
    exports = [f["name"] for f in fns] + ["version"]
    out = {
        "src/wrappers.c": c_source(fns),
        "R/functions.R": r_source(fns),
        "NAMESPACE": "# Generated by r/tools/gen_r.py. Do not edit by hand.\n"
        'useDynLib(ricemathacoustics, .registration = TRUE, .fixes = "C_")\n'
        + "".join(f"export({n})\n" for n in exports),
    }
    out.update({f"man/{n}.Rd": t for n, t in manuals(fns, plain).items()})
    return out


def main() -> int:
    """Write the files, or check that they are current."""
    stale = []
    for rel, text in files().items():
        path = ROOT / "r" / rel
        if "--check" in sys.argv:
            if not path.is_file() or path.read_text() != text:
                stale.append(rel)
        else:
            path.write_text(text)
    for rel in stale:
        print(f"gen_r: r/{rel} is not current; run python3 -I r/tools/gen_r.py")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main())
