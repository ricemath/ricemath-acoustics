"""Make the Swift files from the C headers (standard library only).

Reads capi/include/ricemath_acoustics.h and capi/include/ricemath_acoustics_uncertain.h and writes:
  swift/Sources/RiceMathAcoustics/Acoustics.swift          one static function for each C function
  swift/tests/RiceMathAcousticsTests/CallsList.swift       one call of each function (coverage test)
  swift/tests/RiceMathAcousticsTests/ReplayDispatch.swift  one replay call of each plain function
and the function table of swift/README.md. Use --check to compare without writing.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_kotlin import camel
from gen_php import OUT_STRUCTS, STRUCTS, Param, Proto, ctype, fail, read_headers

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "swift/Sources/RiceMathAcoustics"
TESTS = ROOT / "swift/tests/RiceMathAcousticsTests"
FUNCTIONS = ROOT / "docs/pages/functions.md"
README = ROOT / "swift/README.md"
START = "<!-- functions-table:start -->"
END = "<!-- functions-table:end -->"
NOTE = "DO NOT EDIT. Made by tools/gen_swift.py from the C headers."
REGEN = "Run python3 -I tools/gen_swift.py to make this file again."
SW = {
    "double": "Double",
    "float": "Float",
    "int32_t": "Int32",
    "uint32_t": "UInt32",
    "size_t": "Int",
}
SMOKE_VALUES = "0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625"


def struct_types(base: str) -> tuple[str, str]:
    """Return the Swift input type and result type of a measured struct."""
    if base.endswith("_f32"):
        return "MeasuredFloat", "MeasuredResultFloat"
    return "Measured", "MeasuredResult"


@dataclass
class Build:
    """The parts of one Swift function."""

    short: str
    single: bool
    first_array: str = ""
    sig: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    cargs: list[str] = field(default_factory=list)
    post: list[str] = field(default_factory=list)
    outs: list[tuple[str, str, str]] = field(default_factory=list)  # label, expression, type
    smoke_pre: list[str] = field(default_factory=list)
    smoke_args: list[str] = field(default_factory=list)
    replay_pre: list[str] = field(default_factory=list)
    replay_args: list[str] = field(default_factory=list)
    has_float: bool = False

    @property
    def propagate(self) -> bool:
        """Tell if the function is a propagate form."""
        return self.short.endswith("_propagate")


def scalar_literal(sw: str) -> str:
    """Return a smoke value of a scalar type."""
    return f"{sw}(1.0)" if sw in ("Double", "Float") else f"{sw}(1)"


def length(c: str, short: str, v: str) -> str:
    """Return the C length of a buffer; a sos or state buffer counts rows."""
    divisor = 1
    if c == "sos":
        divisor = 6
    elif c == "state":
        divisor = 4 if short == "segment_powers" else 2
    return f"{v}.count / {divisor}" if divisor > 1 else f"{v}.count"


def add_measured(b: Build, v: str, base: str, _c: str) -> None:
    """Add a measured input (a struct passed by value)."""
    inp, _ = struct_types(base)
    b.has_float = b.has_float or inp == "MeasuredFloat"
    b.sig.append(f"{v}: {inp}")
    b.cargs.append(f"{base}(value: {v}.value, std_dev: {v}.stdDev)")
    sw = "Float" if inp == "MeasuredFloat" else "Double"
    b.smoke_args.append(f"{v}: {inp}(value: {sw}(1.0), stdDev: {sw}(0.1))")


def add_scalar(b: Build, v: str, base: str, c: str) -> None:
    """Add a scalar input."""
    sw = SW[base]
    b.has_float = b.has_float or sw == "Float"
    b.sig.append(f"{v}: {sw}")
    b.cargs.append(v)
    b.smoke_args.append(f"{v}: {scalar_literal(sw)}")
    getter = {"Double": "d", "Float": "f", "Int32": "i32", "UInt32": "u32", "Int": "int"}[sw]
    b.replay_args.append(f'{v}: a.{getter}("{c}")')


def add_struct_out(b: Build, base: str) -> None:
    """Add a struct result (measured result or band)."""
    b.pre.append(f"var out = {base}()")
    b.cargs.append("&out")
    if "band" in base:
        t = "BandFloat" if base.endswith("_f32") else "Band"
        b.outs.append(("out", f"{t}(lower: out.lower, centre: out.centre, upper: out.upper)", t))
        return
    _, t = struct_types(base)
    grad = ", gradient: Native.read(gradC, n)" if b.propagate else ""
    b.outs.append(("out", f"{t}(value: out.value, stdDev: out.std_dev, note: out.note{grad})", t))


def add_propagate_array(b: Build, c: str, v: str, base: str, n: int) -> None:
    """Add the values or std_devs list of a propagate call."""
    sw = SW[base]
    b.has_float = b.has_float or sw == "Float"
    b.sig.append(f"{v}: [{sw}]")
    if c == "values":
        b.pre.append(f"let n = {n}")
    b.pre += [
        f'try Native.expect({v}.count, n, "{v}")',
        f"let {v}C = Native.copy({v})",
        f"defer {{ {v}C.deallocate() }}",
    ]
    b.cargs.append(f"{v}C")
    b.smoke_args.append(f"{v}: [" + ", ".join(f"{sw}({k + 1}.0)" for k in range(n)) + "]")


def add_correlation(b: Build, v: str, base: str) -> None:
    """Add the optional correlation matrix of a propagate call."""
    sw = SW[base]
    b.sig.append(f"{v}: [[{sw}]]? = nil")
    b.pre += [
        (
            f"let {v}C: UnsafeMutablePointer<{sw}>? = "
            f"try {v}.map {{ Native.copy(try Native.flat($0, n)) }}"
        ),
        f"defer {{ {v}C?.deallocate() }}",
    ]
    b.cargs.append(f"{v}C")


def add_out_buffer(b: Build, base: str) -> None:
    """Add the `out` buffer: the caller gives its size and gets a list."""
    sw = SW[base]
    b.sig.append("outLen: Int")
    b.pre += [
        '_ = try Native.size(outLen, "out")',
        f"let outC = Native.buffer(outLen, {sw}(0))",
        "defer { outC.deallocate() }",
    ]
    b.cargs += ["outC", "outLen"]
    b.outs.append(("out", "Native.read(outC, outLen)", f"[{sw}]"))
    b.smoke_args.append("outLen: 4")
    b.replay_args.append("outLen: a.outLen")


def add_scratch(b: Build, base: str) -> None:
    """Add the scratch buffer: the wrapper makes it as long as the first list."""
    sw = SW[base]
    b.pre += [
        f"let scratchLen = {b.first_array}.count",
        f"let scratchC = Native.buffer(scratchLen, {sw}(0))",
        "defer { scratchC.deallocate() }",
    ]
    b.cargs += ["scratchC", "scratchLen"]


def add_list(b: Build, c: str, v: str, base: str, *, const: bool) -> None:
    """Add a list input (const) or a list that the call changes (inout)."""
    sw = SW[base]
    b.has_float = b.has_float or sw == "Float"
    b.first_array = b.first_array or v
    b.sig.append(f"{v}: [{sw}]" if const else f"{v}: inout [{sw}]")
    b.pre += [f"let {v}C = Native.copy({v})", f"defer {{ {v}C.deallocate() }}"]
    b.cargs += [f"{v}C", length(c, b.short, v)]
    getter = {"Double": "dl", "Float": "fl", "UInt32": "u32l"}[sw]
    if const:
        b.smoke_args.append(
            f"{v}: [{sw}]([{SMOKE_VALUES}].map {{ {sw}($0) }})"
            if sw != "UInt32"
            else f"{v}: [UInt32(1), 2, 3]"
        )
        b.replay_args.append(f'{v}: a.{getter}("{c}")')
    else:
        b.post.append(f"{v} = Native.read({v}C, {v}.count)")
        b.smoke_pre.append(f"var {v} = [{sw}]([{SMOKE_VALUES}].map {{ {sw}($0) }})")
        b.smoke_args.append(f"{v}: &{v}")
        b.replay_pre.append(f'var {v} = try a.{getter}("{c}")')
        b.replay_args.append(f"{v}: &{v}")


def add_pointer(b: Build, c: str, v: str, base: str) -> None:
    """Add a pointer to one number: a result, or a value that the call changes."""
    sw = SW[base]
    if c in ("out", "written"):
        b.pre.append(f"var {v} = {sw}()")
        b.cargs.append(f"&{v}")
        b.outs.append((v, v, sw))
    else:
        b.sig.append(f"{v}: inout {sw}")
        b.cargs.append(f"&{v}")
        b.smoke_pre.append(f"var {v} = {sw}(0)")
        b.smoke_args.append(f"{v}: &{v}")
        b.replay_pre.append(f'var {v} = try a.{ {"Double": "d", "Float": "f"}[sw] }("{c}")')
        b.replay_args.append(f"{v}: &{v}")


def add_param(b: Build, params: list[Param], i: int, n: int) -> int:
    """Add parameter i; return the number of parameters used."""
    t, c = params[i]
    v = camel(c)
    base = ctype(t)
    has_len = i + 1 < len(params) and params[i + 1][1] == c + "_len"
    const = t.startswith("const")
    if "*" not in t:
        (add_measured if base in STRUCTS else add_scalar)(b, v, base, c)
    elif base in OUT_STRUCTS:
        add_struct_out(b, base)
    elif c == "out_grad":
        sw = SW[base]
        b.pre += [f"let gradC = Native.buffer(n, {sw}(0))", "defer { gradC.deallocate() }"]
        b.cargs.append("gradC")
    elif b.propagate and c in ("values", "std_devs"):
        add_propagate_array(b, c, v, base, n)
    elif b.propagate and c == "correlation":
        add_correlation(b, v, base)
    elif has_len and c == "out":
        add_out_buffer(b, base)
    elif has_len and c == "scratch":
        add_scratch(b, base)
    elif has_len:
        add_list(b, c, v, base, const=const)
    else:
        add_pointer(b, c, v, base)
    return 2 if has_len else 1


def arity(protos: list[Proto], name: str) -> int:
    """Return the number of measured inputs of a propagate function, from its `_u` sibling."""
    sibling = name.replace("_propagate", "_u")
    for _, n, params in protos:
        if n == sibling:
            return sum(1 for t, _ in params if ctype(t) in STRUCTS)
    fail(f"gen_swift: no sibling for {name}")
    return 0


def result_type(outs: list[tuple[str, str, str]]) -> tuple[str, str]:
    """Return the return expression and the return type."""
    if not outs:
        return "", "Void"
    if len(outs) == 1:
        return outs[0][1], outs[0][2]
    expr = "(" + ", ".join(f"{k}: {e}" for k, e, _ in outs) + ")"
    return expr, "(" + ", ".join(f"{k}: {t}" for k, _, t in outs) + ")"


def call_text(sw_name: str, args: list[str]) -> str:
    """Return the call expression."""
    return f"Acoustics.{sw_name}({', '.join(args)})"


@dataclass
class Func:
    """One generated function."""

    c_name: str
    sw_name: str
    text: str
    smoke: str
    replay: str
    plain: bool
    sig: str


def build(ret: str, name: str, params: list[Param], protos: list[Proto]) -> Func:
    """Return the Swift function for one C prototype."""
    short = name.removeprefix("rm_acoustics_")
    single = "_f32" in short
    if not params or params[-1][1] != "detail":
        return plain_function(ret, name, short, params)
    params = params[:-1]
    b = Build(short, single)
    n = arity(protos, name) if b.propagate else 0
    i = 0
    while i < len(params):
        i += add_param(b, params, i, n)
    expr, rtype = result_type(b.outs)
    sw_name = camel(short.replace("_f32", ""))
    if single and not b.has_float:
        sw_name += "F32"
    cargs = ", ".join([*b.cargs, "&detail"])
    body = [f"        {x}" for x in b.pre]
    body += ["        var detail = rm_acoustics_error_detail()"]
    body += [f"        let status = {name}({cargs})"]
    body += ["        try Native.check(status, detail)", *[f"        {x}" for x in b.post]]
    if b.outs:
        body.append(f"        return {expr}")
    head = f"    /// Calls the C function `{name}`. Throws `AcousticsError` on a rejected input.\n"
    head += f"    public static func {sw_name}({', '.join(b.sig)}) throws -> {rtype} {{\n"
    text = head + "\n".join(body) + "\n    }\n"
    call = call_text(sw_name, b.smoke_args)
    smoke = "\n".join([*[f"            {x}" for x in b.smoke_pre], f"            _ = try {call}"])
    plain = not b.propagate and not short.endswith("_u") and not short.endswith("_u_f32")
    replay = replay_case(b, sw_name, plain=plain)
    return Func(name, sw_name, text, smoke, replay, plain, ", ".join(b.sig))


def replay_case(b: Build, sw_name: str, *, plain: bool) -> str:
    """Return the replay case of a plain function: it returns the result as a list of Double."""
    if not plain:
        return ""
    short = b.short.replace("_f32", "")
    call = call_text(sw_name, b.replay_args)
    lines = [f"            {x}" for x in b.replay_pre]
    if short in ("band_filter", "weighting_filter"):
        lines.append(f"            let r = try {call}")
        lines.append("            return sos.prefix(r * 6).map { Double($0) }")
    elif short == "sos_filter":
        lines.append(f"            let r = try {call}")
        lines.append("            return Replay.nums(r) + Replay.nums(state)")
    elif not b.outs:
        lines += [f"            try {call}", "            return []"]
    else:
        lines.append(f"            let r = try {call}")
        if len(b.outs) > 1:
            lines.append(
                "            return " + " + ".join(f"Replay.nums(r.{k})" for k, _, _ in b.outs)
            )
        else:
            lines.append("            return Replay.nums(r)")
    return "\n".join(lines)


def plain_function(ret: str, name: str, short: str, params: list[Param]) -> Func:
    """Return a function without a detail argument."""
    sig = ", ".join(f"{camel(c)}: {SW[ctype(t)]}" for t, c in params)
    call = ", ".join(camel(c) for _, c in params)
    sw_name = camel(short)
    doc = f"    /// Calls the C function `{name}`.\n"
    if "char" in ret:
        text = f"{doc}    public static func {sw_name}({sig}) -> String {{\n"
        text += f"        Native.string({name}({call}))\n    }}\n"
    else:
        text = f"{doc}    public static func {sw_name}({sig}) -> Int32 {{\n"
        text += f"        {name}({call})\n    }}\n"
    args = ", ".join(f"{camel(c)}: {scalar_literal(SW[ctype(t)])}" for t, c in params)
    smoke = f"            _ = Acoustics.{sw_name}({args})"
    return Func(name, sw_name, text, smoke, "", plain=False, sig=sig)


def header(extra: str = "") -> str:
    """Return the first lines of a generated file."""
    return f"// {NOTE}\n// {REGEN}\n\n{extra}"


def render() -> dict[Path, str]:
    """Return file path to text."""
    _, protos = read_headers()
    funcs = [build(r, n, p, protos) for r, n, p in protos]
    seen: dict[str, str] = {}
    for f in funcs:
        key = f.sw_name + "(" + ",".join(re.findall(r": (?:inout )?([^,]+)", f.sig)) + ")"
        if key in seen:
            fail(f"gen_swift: {f.c_name} and {seen[key]} have the same Swift signature")
        seen[key] = f.c_name
    api = (
        header("import CRiceMathAcoustics\n\n")
        + "/// The sound functions of the C library. Each function calls one C function.\n"
        + "public enum Acoustics {\n"
        + "\n".join(f.text for f in funcs)
        + "}\n"
    )
    calls = (
        header("import RiceMathAcoustics\n\n")
        + "/// One call of each function. The coverage test reads this file and runs the calls.\n"
        + "enum Calls {\n    static let names: [String] = [\n"
        + "".join(f'        "{f.c_name}",\n' for f in funcs)
        + "    ]\n\n    /// Runs the call of one function; false when there is none.\n"
        + "    static func run(_ name: String) throws -> Bool {\n        switch name {\n"
        + "".join(
            f'        case "{f.c_name}":\n{f.smoke}\n            return true\n' for f in funcs
        )
        + "        default:\n            return false\n        }\n    }\n}\n"
    )
    replay = (
        header("import RiceMathAcoustics\n\n")
        + "/// One replay call of each plain function. Name: the C name without `rm_acoustics_`.\n"
        + "enum ReplayDispatch {\n"
        + "    static func run(_ name: String, _ a: ReplayArgs) throws -> [Double]? {\n"
        + "        switch name {\n"
        + "".join(
            f'        case "{f.c_name.removeprefix("rm_acoustics_")}":\n{f.replay}\n'
            for f in funcs
            if f.plain and f.replay
        )
        + "        default:\n            return nil\n        }\n    }\n}\n"
    )
    return {
        SRC / "Acoustics.swift": api,
        TESTS / "CallsList.swift": calls,
        TESTS / "ReplayDispatch.swift": replay,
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
                fail(f"gen_swift: bad input line for {name}")
                continue
            out.append((m.group(1), m.group(2)))
        return out
    if inline:
        return [(a, b) for a, b in re.findall(r"`(\w+)`: (.*?)(?= `\w+`:|$)", inline.group(1))]
    fail(f"gen_swift: no inputs for {name}")
    return []


def table() -> str:
    """Return one table line for each function of docs/pages/functions.md."""
    text = FUNCTIONS.read_text(encoding="utf-8")
    path = SRC / "Acoustics.swift"
    code = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = ["| Function | Inputs | Result | What it does |", "| --- | --- | --- | --- |"]
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        name = camel(parts[i].strip("` "))
        body = parts[i + 1]
        words = re.search(r"\*\*In plain words:\*\*[ \t]*\n*([^\n]+)", body)
        result = re.search(r"\*\*Result:\*\*[ \t]*\n*([^\n]+)", body)
        if not (words and result) or f"func {name}(" not in code:
            fail(f"gen_swift: no table line for {name}")
            continue
        cells = []
        for iname, desc in inputs_of(name, body):
            first = re.split(r"(?<=[a-z)])\. ", desc, maxsplit=1)[0].rstrip(".")
            cells.append(f"`{camel(iname)}`: " + first)
        row = [
            f"`Acoustics.{name}`",
            "<br>".join(cells),
            result.group(1).rstrip("."),
            words.group(1),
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
                print(f"gen_swift: {path.relative_to(ROOT)} is not current")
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
            print("gen_swift: the table of swift/README.md is not current")
            bad += 1
        elif not check:
            README.write_text(new, encoding="utf-8")
    if check and not bad:
        print("gen_swift: files are current")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
