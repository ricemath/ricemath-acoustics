"""Make the PHP files from the C headers (standard library only).

Reads capi/include/ricemath_acoustics.h and capi/include/ricemath_acoustics_uncertain.h and writes:
  php/src/declarations.h   the C declarations for FFI::cdef (no preprocessor lines, each type once)
  php/src/Acoustics.php    one static method for each C function
  php/tests/calls_list.php one call of each method (used by the coverage test)
and the function table of php/README.md. Use --check to compare without writing.
"""

import re
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_kotlin import camel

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
REGEN = "Run python3 -I tools/gen_php.py to make this file again."
PROTO = re.compile(r"^([\w ]+?\s*\**)\s*(rm_acoustics_\w+)\(([^)]*)\);", re.MULTILINE)
SCALAR = {"double": "float", "float": "float", "int32_t": "int", "uint32_t": "int", "size_t": "int"}
STRUCTS = ("rm_measured", "rm_measured_f32")
OUT_STRUCTS = (
    "rm_measured_out",
    "rm_measured_out_f32",
    "rm_acoustics_band",
    "rm_acoustics_band_f32",
)
SMOKE_LIST = "[0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625]"
Param = tuple[str, str]
Proto = tuple[str, str, list[Param]]


def fail(message: str) -> None:
    """Stop with a message."""
    raise SystemExit(message)


def strip(text: str) -> str:
    """Remove comments, preprocessor lines and extern blocks."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [x for x in text.splitlines() if not x.lstrip().startswith("#")]
    text = "\n".join(lines)
    return re.sub(r'extern "C" \{|^\}\s*$', "", text, flags=re.MULTILINE)


def parse_params(text: str) -> list[Param]:
    """Split the parameters of a prototype into (type, name)."""
    params = []
    for raw in " ".join(text.split()).split(","):
        item = raw.strip()
        if item and item != "void":
            m = re.match(r"(.*?)\s*(\*?)\s*(\w+)$", item)
            if m is None:
                fail(f"gen_php: bad parameter {item}")
            else:
                params.append((m.group(1).strip() + m.group(2), m.group(3)))
    return params


def read_headers() -> tuple[list[str], list[Proto]]:
    """Return the typedef lines and the prototypes (return type, name, parameters)."""
    types: list[str] = []
    protos: list[Proto] = []
    for header in HEADERS:
        text = strip(header.read_text(encoding="utf-8"))
        for m in re.finditer(r"typedef struct \{[^}]*\} \w+;", text):
            line = " ".join(m.group(0).split())
            if line not in types:
                types.append(line)
        protos += [
            (" ".join(m.group(1).split()), m.group(2), parse_params(m.group(3)))
            for m in PROTO.finditer(text)
        ]
    return types, protos


def declarations(types: list[str], protos: list[Proto]) -> str:
    """Return the text of declarations.h."""
    lines = [f"/* {NOTE} */", f"/* {REGEN} */", "", *types]
    for ret, name, params in protos:
        plist = ", ".join(f"{x[:-1]} *{n}" if x.endswith("*") else f"{x} {n}" for x, n in params)
        lines.append(f"{ret} {name}({plist or 'void'});")
    return "\n".join(lines) + "\n"


def ctype(t: str) -> str:
    """Return the base C type of a parameter type."""
    return t.replace("const", "").replace("*", "").strip()


def arity(protos: list[Proto], name: str) -> int:
    """Return the number of measured inputs of a propagate function, from its `_u` sibling."""
    sibling = name.replace("_propagate", "_u")
    for _, n, params in protos:
        if n == sibling:
            return sum(1 for t, _ in params if ctype(t) in STRUCTS)
    fail(f"gen_php: no sibling for {name}")
    return 0


def length(c: str, short: str, v: str) -> str:
    """Return the C length of a buffer; a sos or state buffer counts rows."""
    divisor = 1
    if c == "sos":
        divisor = 6
    elif c == "state":
        divisor = 4 if short == "segment_powers" else 2
    return f"intdiv(count(${v}), {divisor})" if divisor > 1 else f"count(${v})"


@dataclass
class Build:
    """The parts of one PHP method."""

    short: str
    first_array: str = ""
    args: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    cargs: list[str] = field(default_factory=list)
    post: list[str] = field(default_factory=list)
    outs: list[tuple[str, str, str]] = field(default_factory=list)  # name, expression, PHP type
    calls: list[str] = field(default_factory=list)

    @property
    def propagate(self) -> bool:
        """Tell if the function is a propagate form."""
        return self.short.endswith("_propagate")


def add_measured(b: Build, v: str, base: str) -> None:
    """Add a measured input (a struct passed by value)."""
    b.args.append(f"Measured ${v}")
    b.pre += [
        f"${v}C = $ffi->new('{base}');",
        f"${v}C->value = ${v}->value;",
        f"${v}C->std_dev = ${v}->stdDev;",
    ]
    b.cargs.append(f"${v}C")
    b.calls.append("new Measured(1.0, 0.1)")


def add_scalar(b: Build, v: str, base: str) -> None:
    """Add a scalar input."""
    b.args.append(f"{SCALAR[base]} ${v}")
    b.cargs.append(f"${v}")
    b.calls.append("1.0" if SCALAR[base] == "float" else "1")


def add_struct_out(b: Build, base: str) -> None:
    """Add a struct result (measured result or band)."""
    b.pre.append(f"$out = $ffi->new('{base}');")
    b.cargs.append("FFI::addr($out)")
    if "band" in base:
        b.outs.append(("out", "new Band($out->lower, $out->centre, $out->upper)", "Band"))
        return
    grad = ", Native::read($grad, $n)" if b.propagate else ""
    expression = f"new MeasuredResult($out->value, $out->std_dev, $out->note{grad})"
    b.outs.append(("out", expression, "MeasuredResult"))


def add_propagate_array(b: Build, c: str, v: str, base: str, n: int) -> None:
    """Add the values or std_devs list of a propagate call."""
    b.args.append(f"array ${v}")
    if c == "values":
        b.pre.append(f"$n = {n};")
    b.pre += [f"Native::expect(${v}, $n, '{c}');", f"${v}C = Native::array($ffi, '{base}', ${v});"]
    b.cargs.append(f"${v}C")
    b.calls.append("[" + ", ".join(f"{k + 1}.0" for k in range(n)) + "]")


def add_correlation(b: Build, v: str, base: str) -> None:
    """Add the optional correlation matrix of a propagate call."""
    b.args.append(f"?array ${v} = null")
    flat = f"Native::array($ffi, '{base}', Native::flat(${v}, $n))"
    b.pre.append(f"${v}C = ${v} === null ? null : {flat};")
    b.cargs.append(f"${v}C")
    b.calls.append("null")


def add_out_buffer(b: Build, base: str) -> None:
    """Add the `out` buffer: the caller gives its size and gets a list."""
    b.args.append("int $outLen")
    b.pre.append(f"$out = $ffi->new('{base}[' . max(1, $outLen) . ']');")
    b.cargs += ["$out", "$outLen"]
    b.outs.append(("out", "Native::read($out, $outLen)", "array"))
    b.calls.append("4")


def add_scratch(b: Build, base: str) -> None:
    """Add the scratch buffer: the wrapper makes it as long as the first list."""
    b.pre += [
        f"$scratchLen = count(${b.first_array});",
        f"$scratch = $ffi->new('{base}[' . max(1, $scratchLen) . ']');",
    ]
    b.cargs += ["$scratch", "$scratchLen"]


def add_list(b: Build, c: str, base: str, *, const: bool) -> None:
    """Add a list input (const) or a list that the call changes (by reference)."""
    v = camel(c)
    b.first_array = b.first_array or v
    b.args.append(f"array ${v}" if const else f"array &${v}")
    b.pre.append(f"${v}C = Native::array($ffi, '{base}', ${v});")
    b.cargs += [f"${v}C", length(c, b.short, v)]
    if const:
        b.calls.append(SMOKE_LIST)
    else:
        b.post.append(f"${v} = Native::read(${v}C, count(${v}));")
        b.calls.append(f"$buf{len(b.calls)}")


def add_pointer(b: Build, c: str, base: str, *, const: bool) -> None:
    """Add a pointer to one number: a result, or a value that the call changes."""
    v = camel(c)
    if c in ("out", "written"):
        b.pre.append(f"${v} = $ffi->new('{base}');")
        b.cargs.append(f"FFI::addr(${v})")
        b.outs.append((v, f"${v}->cdata", SCALAR[base]))
    elif not const:
        b.args.append(f"{SCALAR[base]} &${v}")
        b.pre += [f"${v}C = $ffi->new('{base}');", f"${v}C->cdata = ${v};"]
        b.cargs.append(f"FFI::addr(${v}C)")
        b.post.append(f"${v} = ${v}C->cdata;")
        b.calls.append(f"$sca{len(b.calls)}")
    else:
        fail(f"gen_php: cannot map {b.short} {c}")


def add_param(b: Build, params: list[Param], i: int, n: int) -> int:
    """Add parameter i; return the number of parameters used."""
    t, c = params[i]
    v = camel(c)
    base = ctype(t)
    has_len = i + 1 < len(params) and params[i + 1][1] == c + "_len"
    const = t.startswith("const")
    if "*" not in t:
        (add_measured if base in STRUCTS else add_scalar)(b, v, base)
    elif base in OUT_STRUCTS:
        add_struct_out(b, base)
    elif c == "out_grad":
        b.pre.append(f"$grad = $ffi->new('{base}[' . $n . ']');")
        b.cargs.append("$grad")
    elif b.propagate and c in ("values", "std_devs"):
        add_propagate_array(b, c, v, base, n)
    elif b.propagate and c == "correlation":
        add_correlation(b, v, base)
    elif has_len and c == "out":
        add_out_buffer(b, base)
    elif has_len and c == "scratch":
        add_scratch(b, base)
    elif has_len:
        add_list(b, c, base, const=const)
    else:
        add_pointer(b, c, base, const=const)
    return 2 if has_len else 1


def result_text(outs: list[tuple[str, str, str]]) -> tuple[str, str]:
    """Return the return expression and the return type."""
    if not outs:
        return "", "void"
    if len(outs) == 1:
        return outs[0][1], outs[0][2]
    return "[" + ", ".join(f"'{k}' => {e}" for k, e, _ in outs) + "]", "array"


def method(ret: str, name: str, params: list[Param], protos: list[Proto]) -> tuple[str, str, str]:
    """Return the PHP method text, the method name and the smoke call."""
    short = name.removeprefix("rm_acoustics_")
    php = camel(short)
    if not params or params[-1][1] != "detail":
        return plain(ret, name, php, params), php, smoke_plain(php, params)
    params = params[:-1]
    b = Build(short)
    n = arity(protos, name) if b.propagate else 0
    i = 0
    while i < len(params):
        i += add_param(b, params, i, n)
    result, rtype = result_text(b.outs)
    cargs = ", ".join([*b.cargs, "FFI::addr($detail)"])
    body = ["        $ffi = Native::ffi();", *[f"        {x}" for x in b.pre]]
    body += ["        $detail = $ffi->new('rm_acoustics_error_detail');"]
    body += [f"        $status = $ffi->{name}({cargs});"]
    body += ["        Native::check($status, $detail);", *[f"        {x}" for x in b.post]]
    if b.outs:
        body.append(f"        return {result};")
    doc = f"    /** Calls the C function `{name}`."
    doc += f" Takes {n} values." if b.propagate else ""
    doc += " @throws AcousticsException when the library rejects an input */"
    head = f"{doc}\n    public static function {php}({', '.join(b.args)}): {rtype}\n    {{\n"
    return head + "\n".join(body) + "\n    }\n", php, smoke(php, b.calls)


def plain(ret: str, name: str, php: str, params: list[Param]) -> str:
    """Return a function without a detail argument."""
    sig = ", ".join(f"{SCALAR[ctype(t)]} ${camel(c)}" for t, c in params)
    call = ", ".join(f"${camel(c)}" for _, c in params)
    doc = f"    /** Calls the C function `{name}`. */"
    if "char" in ret:
        body = f"$r = Native::ffi()->{name}({call});\n"
        body += "        return is_string($r) ? $r : FFI::string($r);"
        rtype = "string"
    else:
        body = f"return Native::ffi()->{name}({call});"
        rtype = "int"
    return (
        f"{doc}\n    public static function {php}({sig}): {rtype}\n    {{\n        {body}\n    }}\n"
    )


def smoke_plain(php: str, params: list[Param]) -> str:
    """Return one call of a method without a detail argument."""
    args = ", ".join("1.0" if SCALAR[ctype(t)] == "float" else "1" for t, _ in params)
    return f"    '{php}' => fn () => Acoustics::{php}({args}),"


def smoke(php: str, calls: list[str]) -> str:
    """Return one call of a method for the coverage test."""
    inits = []
    for c in calls:
        if c.startswith("$buf"):
            inits.append(f"{c} = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];")
        elif c.startswith("$sca"):
            inits.append(f"{c} = 0.0;")
    args = ", ".join(calls)
    if inits:
        body = f"function () {{ {' '.join(inits)} return Acoustics::{php}({args}); }}"
        return f"    '{php}' => {body},"
    return f"    '{php}' => fn () => Acoustics::{php}({args}),"


def excused(language: str = "PHP") -> set[str]:
    """C functions that docs/language-coverage.md excuses for a language."""
    text = (ROOT / "docs/language-coverage.md").read_text(encoding="utf-8")
    rows = [[c.strip() for c in x.strip("| ").split("|")] for x in text.splitlines()]
    return {r[1] for r in rows if len(r) >= 3 and r[0] == language}


def render() -> dict[Path, str]:
    """Return file path to text."""
    types, protos = read_headers()
    parts = []
    smokes = []
    skip = excused()
    for ret, name, params in protos:
        if name in skip:
            continue
        text, _, call = method(ret, name, params, protos)
        parts.append(text)
        smokes.append(call)
    head = f"<?php\n// {NOTE}\n// {REGEN}\n\ndeclare(strict_types=1);\n\n"
    cls = (
        f"{head}namespace RiceMath\\Acoustics;\n\nuse FFI;\n\n"
        "/** The sound functions of the C library. Each method calls one C function. */\n"
        "final class Acoustics\n{\n    private function __construct()\n    {\n    }\n\n"
        + "\n".join(parts)
        + "}\n"
    )
    calls = (
        f"{head}use RiceMath\\Acoustics\\Acoustics;\nuse RiceMath\\Acoustics\\Measured;\n\n"
        "/** One call of each method. The coverage test reads this list and runs it. */\n"
        "return [\n" + "\n".join(smokes) + "\n];\n"
    )
    return {
        SRC / "declarations.h": declarations(types, protos),
        SRC / "Acoustics.php": cls,
        ROOT / "php/tests/calls_list.php": calls,
    }


def inputs_of(name: str, body: str) -> list[tuple[str, str]]:
    """Return the (name, description) pairs of the Inputs of one function section."""
    block = re.search(r"\*\*Inputs:\*\*[ \t]*\n((?:- [^\n]*\n?)+)", body)
    inline = re.search(r"\*\*Inputs:\*\*[ \t]+([^\n]+)", body)
    if block:
        out: list[tuple[str, str]] = []
        for x in block.group(1).strip().splitlines():
            m = re.match(r"- `(\w+)`: (.*)", x)
            if not m:
                fail(f"gen_php: bad input line for {name}")
                continue
            out.append((m.group(1), m.group(2)))
        return out
    if inline:
        return [(a, b) for a, b in re.findall(r"`(\w+)`: (.*?)(?= `\w+`:|$)", inline.group(1))]
    fail(f"gen_php: no inputs for {name}")
    return []


def build_table(tag: str, code: str, marker: str, label: str, cell: str) -> str:
    """Return one table line for each function of docs/pages/functions.md.

    `marker` is the text that starts a function in the wrapper code, `label` and `cell` are
    format strings for the function column and an input name (each with one `{}`).
    """
    text = FUNCTIONS.read_text(encoding="utf-8")
    rows = ["| Function | Inputs | Result | What it does |", "| --- | --- | --- | --- |"]
    left_out = {camel(x.removeprefix("rm_acoustics_")) for x in excused()}
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        name = camel(parts[i].strip("` "))
        body = parts[i + 1]
        if name in left_out or (
            "**Available in:** Rust now" in body and f"{marker}{name}(" not in code
        ):
            continue
        words = re.search(r"\*\*In plain words:\*\*[ \t]*\n*([^\n]+)", body)
        result = re.search(r"\*\*Result:\*\*[ \t]*\n*([^\n]+)", body)
        if not (words and result) or f"{marker}{name}(" not in code:
            fail(f"{tag}: no table line for {name}")
            continue
        cells = []
        for iname, desc in inputs_of(name, body):
            first = re.split(r"(?<=[a-z)])\. ", desc, maxsplit=1)[0].rstrip(".")
            cells.append(cell.format(camel(iname)) + ": " + first)
        row = [label.format(name), "<br>".join(cells), result.group(1).rstrip("."), words.group(1)]
        rows.append("| " + " | ".join(c.replace("|", "/") for c in row) + " |")
    return "\n".join(rows)


def run(tag: str, files: dict[Path, str], readme: Path, make_table: Callable[[], str]) -> int:
    """Write or check the files and the table of the README (`--check` compares only)."""
    check = "--check" in sys.argv
    bad = 0
    for path, text in files.items():
        if check:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"{tag}: {path.relative_to(ROOT)} is not current")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if readme.is_file() and START in readme.read_text(encoding="utf-8"):
        now = readme.read_text(encoding="utf-8")
        head, _, rest = now.partition(START)
        _, _, tail = rest.partition(END)
        new = f"{head}{START}\n{make_table()}\n{END}{tail}"
        if check and new != now:
            print(f"{tag}: the table of {readme.relative_to(ROOT)} is not current")
            bad += 1
        elif not check:
            readme.write_text(new, encoding="utf-8")
    if check and not bad:
        print(f"{tag}: files are current")
    return 1 if bad else 0


def run_for(
    tag: str, files: dict[Path, str], api: Path, readme: Path, spec: tuple[str, str, str]
) -> int:
    """Write or check the files and the table, for one language."""
    marker, label, cell = spec
    return run(
        tag,
        files,
        readme,
        lambda: build_table(
            tag,
            api.read_text(encoding="utf-8") if api.is_file() else "",
            marker,
            label,
            cell,
        ),
    )


def main() -> int:
    """Write or check the PHP files."""
    spec = ("function ", "`Acoustics::{}`", "`${}`")
    return run_for("gen_php", render(), SRC / "Acoustics.php", README, spec)


if __name__ == "__main__":
    sys.exit(main())
