"""Make the PHP files from the C headers (standard library only).

Reads capi/include/ricemath_acoustics.h and capi/include/ricemath_acoustics_uncertain.h and writes:
  php/src/declarations.h   the C declarations for FFI::cdef (no preprocessor lines, each type once)
  php/src/Acoustics.php    one static method for each C function
  php/tests/calls.php      one call of each method (used by the coverage test)
and the function table of php/README.md. Use --check to compare without writing.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = [
    ROOT / "capi/include/ricemath_acoustics.h",
    ROOT / "capi/include/ricemath_acoustics_uncertain.h",
]
SRC = ROOT / "php/src"
FUNCTIONS = ROOT / "docs/pages/functions.md"
README = ROOT / "php/README.md"
START = "<!-- functions-table:start -->"
END = "<!-- functions-table:end -->"
NOTE = "DO NOT EDIT. Made by tools/gen_php.py from the C headers."
PROTO = re.compile(r"^([\w ]+?\s*\**)\s*(rm_acoustics_\w+)\(([^)]*)\);", re.MULTILINE)
SCALAR = {"double": "float", "float": "float", "int32_t": "int", "uint32_t": "int", "size_t": "int"}
STRUCTS = {
    "rm_measured": "Measured",
    "rm_measured_f32": "Measured",
    "rm_measured_out": "MeasuredResult",
    "rm_measured_out_f32": "MeasuredResult",
    "rm_acoustics_band": "Band",
    "rm_acoustics_band_f32": "Band",
}


def strip(text: str) -> str:
    """Remove comments, preprocessor lines and extern blocks."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [x for x in text.splitlines() if not x.lstrip().startswith("#")]
    text = "\n".join(lines)
    return re.sub(r'extern "C" \{|^\}\s*$', "", text, flags=re.MULTILINE)


def read_headers() -> tuple[list[str], list[tuple[str, str, list[tuple[str, str]]]]]:
    """Return the typedef lines and the prototypes (return type, name, parameters)."""
    types: list[str] = []
    protos = []
    for header in HEADERS:
        text = strip(header.read_text(encoding="utf-8"))
        for m in re.finditer(r"typedef struct \{[^}]*\} \w+;", text):
            line = " ".join(m.group(0).split())
            if line not in types:
                types.append(line)
        for m in PROTO.finditer(text):
            params = []
            for p in " ".join(m.group(3).split()).split(","):
                p = p.strip()
                if p and p != "void":
                    m2 = re.match(r"(.*?)\s*(\*?)\s*(\w+)$", p)
                    params.append((m2.group(1).strip() + m2.group(2), m2.group(3)))
            protos.append((" ".join(m.group(1).split()), m.group(2), params))
    return types, protos


def declarations(types: list[str], protos: list) -> str:
    """The text of declarations.h."""
    lines = [f"/* {NOTE} */", "/* Run python3 -I tools/gen_php.py to make this file again. */", ""]
    lines += types
    for ret, name, params in protos:
        plist = ", ".join(f"{x[:-1]} *{n}" if x.endswith("*") else f"{x} {n}" for x, n in params)
        lines.append(f"{ret} {name}({plist or 'void'});")
    return "\n".join(lines) + "\n"


def camel(name: str) -> str:
    """snake_case to camelCase."""
    first, *rest = name.split("_")
    return first + "".join(w[:1].upper() + w[1:] for w in rest)


def ctype(t: str) -> str:
    """The base C type of a parameter type."""
    return t.replace("const", "").replace("*", "").strip()


def arity(protos: list, name: str) -> int:
    """Number of measured inputs of a propagate function, from its `_u` sibling."""
    sibling = name.replace("_propagate", "_u")
    for _, n, params in protos:
        if n == sibling:
            return sum(1 for t, _ in params if ctype(t) in ("rm_measured", "rm_measured_f32"))
    raise SystemExit(f"gen_php: no sibling for {name}")


def length(c: str, short: str, v: str) -> str:
    """The C length of a buffer. A sos or state buffer counts rows of 6 or 2 (4 for segment powers) scalars."""
    divisor = 6 if c == "sos" else (4 if short == "segment_powers" else 2) if c == "state" else 1
    return f"intdiv(count(${v}), {divisor})" if divisor > 1 else f"count(${v})"


def method(ret: str, name: str, params: list, protos: list) -> tuple[str, str, str]:
    """Return the PHP method text, the method name and the smoke call."""
    short = name.removeprefix("rm_acoustics_")
    php = camel(short)
    if not params or params[-1][1] != "detail":
        return plain(ret, name, php, params), php, smoke(php, params, [], False)
    params = params[:-1]
    args: list[str] = []  # PHP signature
    pre: list[str] = []
    cargs: list[str] = []
    post: list[str] = []
    outs: list[tuple[str, str]] = []  # (key, php expression)
    docs: list[str] = []
    calls: list[str] = []
    i = 0
    first_array = None
    propagate = short.endswith("_propagate")
    n = arity(protos, name) if propagate else 0
    while i < len(params):
        t, c = params[i]
        v = camel(c)
        base = ctype(t)
        ptr = "*" in t
        const = t.startswith("const")
        has_len = i + 1 < len(params) and params[i + 1][1] == c + "_len"
        if not ptr and base in STRUCTS:
            args.append(f"Measured ${v}")
            pre.append(f"${v}C = $ffi->new('{base}');")
            pre.append(f"${v}C->value = ${v}->value;")
            pre.append(f"${v}C->std_dev = ${v}->stdDev;")
            cargs.append(f"${v}C")
            calls.append("new Measured(1.0, 0.1)")
            docs.append(f"@param Measured ${v} a value with a standard deviation")
        elif not ptr:
            args.append(f"{SCALAR[base]} ${v}")
            cargs.append(f"${v}" if SCALAR[base] == "float" else f"${v}")
            calls.append("1.0" if SCALAR[base] == "float" else "1")
            docs.append(f"@param {SCALAR[base]} ${v} the C parameter `{c}`")
        elif base in STRUCTS and c == "out":
            pre.append(f"$out = $ffi->new('{base}');")
            cargs.append("FFI::addr($out)")
            kind = "MeasuredResult" if base.startswith("rm_measured") else "Band"
            if kind == "Band":
                outs.append(("out", "new Band($out->lower, $out->centre, $out->upper)"))
            else:
                grad = ", Native::read($grad, $n)" if propagate else ""
                outs.append(
                    ("out", f"new MeasuredResult($out->value, $out->std_dev, $out->note{grad})")
                )
        elif c == "out_grad":
            pre.append(f"$grad = $ffi->new('{base}[' . $n . ']');")
            cargs.append("$grad")
        elif propagate and c in ("values", "std_devs"):
            first_array = first_array or v
            args.append(f"array ${v}")
            if c == "values":
                pre.append(f"$n = {n};")
            pre.append(f"Native::expect(${v}, $n, '{c}');")
            pre.append(f"${v}C = Native::array($ffi, '{base}', ${v});")
            cargs.append(f"${v}C")
            calls.append("[" + ", ".join(f"{k + 1}.0" for k in range(n)) + "]")
            docs.append(f"@param array<int, float> ${v} {n} numbers")
        elif propagate and c == "correlation":
            args.append(f"?array ${v} = null")
            pre.append(
                f"${v}C = ${v} === null ? null : Native::array($ffi, '{base}', Native::flat(${v}, $n));"
            )
            cargs.append(f"${v}C")
            calls.append("null")
            docs.append(f"@param array<int, mixed>|null ${v} a matrix, or null for no correlation")
        elif ptr and has_len and c == "out":
            args.append("int $outLen")
            pre.append(f"$out = $ffi->new('{base}[' . max(1, $outLen) . ']');")
            cargs += ["$out", "$outLen"]
            outs.append(("out", "Native::read($out, $outLen)"))
            calls.append("4")
            i += 1
        elif ptr and has_len and c == "scratch":
            pre.append(f"$scratchLen = count(${first_array});")
            pre.append(f"$scratch = $ffi->new('{base}[' . max(1, $scratchLen) . ']');")
            cargs += ["$scratch", "$scratchLen"]
            i += 1
        elif ptr and has_len and const:
            first_array = first_array or v
            args.append(f"array ${v}")
            pre.append(f"${v}C = Native::array($ffi, '{base}', ${v});")
            cargs += [f"${v}C", length(c, short, v)]
            calls.append("[0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625]")
            docs.append(f"@param array<int, float> ${v} numbers")
            i += 1
        elif ptr and has_len:
            first_array = first_array or v
            args.append(f"array &${v}")
            pre.append(f"${v}C = Native::array($ffi, '{base}', ${v});")
            cargs += [f"${v}C", length(c, short, v)]
            post.append(f"${v} = Native::read(${v}C, count(${v}));")
            calls.append("$buf" + str(len(calls)))
            docs.append(f"@param array<int, float> ${v} a buffer that the call changes")
            i += 1
        elif ptr and c in ("out", "written"):
            pre.append(f"${v} = $ffi->new('{base}');")
            cargs.append(f"FFI::addr(${v})")
            outs.append((v, f"${v}->cdata"))
        elif ptr and not const:
            args.append(f"{SCALAR[base]} &${v}")
            pre.append(f"${v}C = $ffi->new('{base}');")
            pre.append(f"${v}C->cdata = ${v};")
            cargs.append(f"FFI::addr(${v}C)")
            post.append(f"${v} = ${v}C->cdata;")
            calls.append("$sca" + str(len(calls)))
        else:
            raise SystemExit(f"gen_php: cannot map {name} {t} {c}")
        i += 1
    if len(outs) == 1:
        result, rtype = outs[0][1], None
    else:
        result = "[" + ", ".join(f"'{k}' => {e}" for k, e in outs) + "]"
        rtype = "array"
    kind0 = outs[0][1] if outs else ""
    if rtype is None:
        if kind0.startswith("new MeasuredResult"):
            rtype = "MeasuredResult"
        elif kind0.startswith("new Band"):
            rtype = "Band"
        elif kind0.startswith("Native::read"):
            rtype = "array"
        else:
            rbase = ctype([t for t, c in params if c == outs[0][0] or camel(c) == outs[0][0]][0])
            rtype = SCALAR[rbase]
    if not outs:
        rtype = "void"
    sig = ", ".join(args)
    body = ["        $ffi = Native::ffi();", *[f"        {x}" for x in pre]]
    body.append("        $detail = $ffi->new('rm_acoustics_error_detail');")
    body.append(f"        $status = $ffi->{name}({', '.join([*cargs, 'FFI::addr($detail)'])});")
    body.append("        Native::check($status, $detail);")
    body += [f"        {x}" for x in post]
    if outs:
        body.append(f"        return {result};")
    doc = f"    /** Calls the C function `{name}`."
    if propagate:
        doc += f" Takes {n} values."
    doc += " @throws AcousticsException when the library rejects an input */"
    text = (
        f"{doc}\n    public static function {php}({sig}): {rtype}\n    {{\n"
        + "\n".join(body)
        + "\n    }\n"
    )
    return text, php, smoke(php, [p for p in params], calls, True)


def plain(ret: str, name: str, php: str, params: list) -> str:
    """A function without a detail argument."""
    sig = ", ".join(f"{SCALAR[ctype(t)]} ${camel(c)}" for t, c in params)
    call = ", ".join(f"${camel(c)}" for _, c in params)
    doc = f"    /** Calls the C function `{name}`. */"
    if "char" in ret:
        body = f"        $r = Native::ffi()->{name}({call});\n        return is_string($r) ? $r : FFI::string($r);"
        rtype = "string"
    else:
        body = f"        return Native::ffi()->{name}({call});"
        rtype = "int"
    return f"{doc}\n    public static function {php}({sig}): {rtype}\n    {{\n{body}\n    }}\n"


def smoke(php: str, params: list, calls: list[str], has_detail: bool) -> str:
    """One call of a method for the coverage test."""
    if not has_detail:
        plain_args = ", ".join("1.0" if SCALAR[ctype(t)] == "float" else "1" for t, _ in params)
        return f"    '{php}' => fn () => Acoustics::{php}({plain_args}),"
    bufs = []
    shown = list(calls)
    for c in calls:
        if c.startswith("$buf"):
            bufs.append(f"{c} = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];")
        elif c.startswith("$sca"):
            bufs.append(f"{c} = 0.0;")
    if bufs:
        return (
            f"    '{php}' => function () {{ {' '.join(bufs)} "
            f"return Acoustics::{php}({', '.join(shown)}); }},"
        )
    return f"    '{php}' => fn () => Acoustics::{php}({', '.join(shown)}),"


def render() -> dict[Path, str]:
    """File to text."""
    types, protos = read_headers()
    parts = []
    names = []
    smokes = []
    for ret, name, params in protos:
        text, php, call = method(ret, name, params, protos)
        parts.append(text)
        names.append(php)
        smokes.append(call)
    cls = (
        f"<?php\n// {NOTE}\n// Run python3 -I tools/gen_php.py to make this file again.\n\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\Acoustics;\n\nuse FFI;\n\n"
        "/** The sound functions of the C library. Each method calls one C function. */\n"
        "final class Acoustics\n{\n    private function __construct()\n    {\n    }\n\n"
        + "\n".join(parts)
        + "}\n"
    )
    calls = (
        f"<?php\n// {NOTE}\n// Run python3 -I tools/gen_php.py to make this file again.\n\n"
        "declare(strict_types=1);\n\nuse RiceMath\\Acoustics\\Acoustics;\nuse RiceMath\\Acoustics\\Measured;\n\n"
        "/** One call of each method. The coverage test reads this list; calls.php runs it. */\n"
        "return [\n" + "\n".join(smokes) + "\n];\n"
    )
    return {
        SRC / "declarations.h": declarations(types, protos),
        SRC / "Acoustics.php": cls,
        ROOT / "php/tests/calls_list.php": calls,
    }


def table() -> str:
    """One table line for each function of docs/pages/functions.md."""
    text = FUNCTIONS.read_text(encoding="utf-8")
    php = (
        (SRC / "Acoustics.php").read_text(encoding="utf-8")
        if (SRC / "Acoustics.php").is_file()
        else ""
    )
    rows = ["| Function | Inputs | Result | What it does |", "| --- | --- | --- | --- |"]
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        name = camel(parts[i].strip("` "))
        body = parts[i + 1]
        plain_words = re.search(r"\*\*In plain words:\*\*[ \t]*\n*([^\n]+)", body)
        result = re.search(r"\*\*Result:\*\*[ \t]*\n*([^\n]+)", body)
        inputs = re.search(r"\*\*Inputs:\*\*[ \t]*\n((?:- [^\n]*\n?)+)", body)
        inline = re.search(r"\*\*Inputs:\*\*[ \t]+([^\n]+)", body)
        if not (plain_words and result and (inputs or inline)) or f"function {name}(" not in php:
            raise SystemExit(f"gen_php: no table line for {name}")
        if inputs:
            items = [
                re.match(r"- `(\w+)`: (.*)", x).groups()
                for x in inputs.group(1).strip().splitlines()
            ]
        else:
            items = re.findall(r"`(\w+)`: (.*?)(?= `\w+`:|$)", inline.group(1))
        cells = []
        for iname, desc in items:
            first = re.split(r"(?<=[a-z)])\. ", desc, maxsplit=1)[0].rstrip(".")
            cells.append(f"`${camel(iname)}`: " + first)
        row = [
            f"`Acoustics::{name}`",
            "<br>".join(cells),
            result.group(1).rstrip("."),
            plain_words.group(1),
        ]
        rows.append("| " + " | ".join(c.replace("|", "/") for c in row) + " |")
    return "\n".join(rows)


def main() -> int:
    """Write or check the files."""
    files = render()
    check = "--check" in sys.argv
    bad = 0
    for path, text in files.items():
        if check:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"gen_php: {path.relative_to(ROOT)} is not current")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if README.is_file() and START in README.read_text(encoding="utf-8"):
        now = README.read_text(encoding="utf-8")
        head, _, rest = now.partition(START)
        _, _, tail = rest.partition(END)
        new = f"{head}{START}\n{table()}\n{END}{tail}"
        if check and new != now:
            print("gen_php: the table of php/README.md is not current")
            bad += 1
        elif not check:
            README.write_text(new, encoding="utf-8")
    if check and not bad:
        print("gen_php: files are current")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
