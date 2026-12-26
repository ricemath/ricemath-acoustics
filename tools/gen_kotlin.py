"""Make the Kotlin wrapper files from the Java sources (standard library only).

Reads java/src/main/java/com/ricemath/acoustics/Acoustics.java and writes the files of the
Kotlin package com.ricemath.acoustics.kotlin. The wrappers call the Java methods and nothing else.
Use --check to compare the files on disk with the output without writing.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/acoustics/Acoustics.java"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/acoustics/kotlin"
HEADER = (
    "// DO NOT EDIT. Made by tools/gen_kotlin.py from the Java sources.\n"
    "// Run python3 -I tools/gen_kotlin.py to make this file again.\n\n"
    '@file:Suppress("unused")\n\n'
    "package com.ricemath.acoustics.kotlin\n\n"
)
TYPES = {
    "double": "Double", "float": "Float", "int": "Int", "void": "Unit", "String": "String",
    "double[]": "DoubleArray", "float[]": "FloatArray", "int[]": "IntArray",
    "double[][]": "Array<DoubleArray>?", "Measured": "Measured", "MeasuredResult": "MeasuredResult",
    "Band": "Band", "BandF32": "BandF32",
    "LevelAtDistance": "LevelAtDistance",
    "LevelAtDistanceF32": "LevelAtDistanceF32", "AcousticsException.Kind": "ErrorKind",
}
ACOUSTICS_CLASS = "com.ricemath.acoustics.Acoustics"
LEVEL_F32_ALIAS = f"typealias LevelAtDistanceF32 = {ACOUSTICS_CLASS}.LevelAtDistanceF32\n"
DEFAULTS = {"correlation": "null"}
METHOD = re.compile(
    r"((?:/\*\*(?:(?!\*/).)*?\*/)\s*)public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL
)


def kdoc(raw: str) -> str:
    """Turn a Javadoc block into a KDoc block."""
    body = re.sub(r"^\s*/\*\*|\*/\s*$", "", raw.strip())
    lines = [re.sub(r"^\s*\*? ?", "", x).rstrip() for x in body.splitlines()]
    text = " ".join(x for x in lines if x and not x.startswith("@"))
    tags = []
    for x in lines:
        if x.startswith("@"):
            tags.append(x)
        elif tags and x:
            tags[-1] += " " + x
    out = ["/**", f" * {text}"] if text else ["/**"]
    out += [f" * {t}" for t in tags]
    return "\n".join([*out, " */"])


def methods(src: str) -> list[tuple[str, str, str, list[tuple[str, str]]]]:
    """Each public static method: doc, return type, name, parameters."""
    found = []
    for doc, ret, name, params in METHOD.findall(src):
        plist = []
        for p in " ".join(params.split()).split(","):
            if p.strip():
                typ, pname = p.strip().rsplit(" ", 1)
                plist.append((typ, pname))
        found.append((doc, ret, name, plist))
    return found


def render(src: str) -> dict[str, str]:
    """Return file name to text."""
    body = [
        "import com.ricemath.acoustics.Acoustics as JavaAcoustics\n",
        "typealias Measured = com.ricemath.acoustics.Measured",
        "typealias MeasuredResult = com.ricemath.acoustics.MeasuredResult",
        "typealias AcousticsException = com.ricemath.acoustics.AcousticsException",
        "typealias ErrorKind = com.ricemath.acoustics.AcousticsException.Kind",
        "typealias Band = com.ricemath.acoustics.Acoustics.Band",
        "typealias BandF32 = com.ricemath.acoustics.Acoustics.BandF32",
        "typealias LevelAtDistance = com.ricemath.acoustics.Acoustics.LevelAtDistance",
        LEVEL_F32_ALIAS,
        (
            "/** A value with a standard deviation."
            " Use a zero standard deviation for an exact value.\n"
            " * @param value the number\n * @param stdDev the standard deviation, zero or more */\n"
            "fun measured(value: Double, stdDev: Double = 0.0): Measured ="
            " Measured(value, stdDev)\n"
        ),
    ]
    for doc, ret, name, params in methods(src):
        ps = []
        for typ, pname in params:
            kt = TYPES[typ]
            default = f" = {DEFAULTS[pname]}" if pname in DEFAULTS and kt.endswith("?") else ""
            ps.append(f"{pname}: {kt}{default}")
        args = ", ".join(p for _, p in params)
        r = TYPES[ret]
        body.append(
            f"{kdoc(doc)}\nfun {name}({', '.join(ps)}): {r} =\n    JavaAcoustics.{name}({args})\n"
        )
    return {"Acoustics.kt": HEADER + "\n".join(body)}


FUNCTIONS = ROOT / "docs/pages/functions.md"
README = ROOT / "kotlin/README.md"
START = "<!-- functions-table:start -->"
END = "<!-- functions-table:end -->"


def camel(name: str) -> str:
    """snake_case to camelCase."""
    first, *rest = name.split("_")
    return first + "".join(w[:1].upper() + w[1:] for w in rest)


def table() -> str:
    """One table line for each function of docs/pages/functions.md."""
    text = FUNCTIONS.read_text(encoding="utf-8")
    acoustics_kt = OUT / "Acoustics.kt"
    kotlin = acoustics_kt.read_text(encoding="utf-8") if acoustics_kt.is_file() else ""
    wfile = ROOT / "docs/withdrawn.txt"
    rows_w = wfile.read_text(encoding="utf-8").splitlines()
    withdrawn = {x.split("\t")[0] for x in rows_w if x.strip()}
    rows = ["| Function | Inputs | Result | What it does |", "| --- | --- | --- | --- |"]
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        name = camel(parts[i].strip("` "))
        body = parts[i + 1]
        if "**Available in:** Rust now" in body and f"fun {name}(" not in kotlin:
            continue
        plain = re.search(r"\*\*In plain words:\*\*[ \t]*\n*([^\n]+)", body)
        result = re.search(r"\*\*Result:\*\*[ \t]*\n*([^\n]+)", body)
        inputs = re.search(r"\*\*Inputs:\*\*[ \t]*\n((?:- [^\n]*\n?)+)", body)
        inline = re.search(r"\*\*Inputs:\*\*[ \t]+([^\n]+)", body)
        if not (plain and result and (inputs or inline)) or f"fun {name}(" not in kotlin:
            message = f"gen_kotlin: no table line for {name}"
            raise SystemExit(message)
        cells = []
        if inputs:
            items = []
            for x in inputs.group(1).strip().splitlines():
                m = re.match(r"- `(\w+)`: (.*)", x)
                if m is None:
                    message = f"gen_kotlin: bad input line for {name}"
                    raise SystemExit(message)
                items.append(m.groups())
        elif inline:
            items = re.findall(r"`(\w+)`: (.*?)(?= `\w+`:|$)", inline.group(1))
        else:
            message = f"gen_kotlin: no inputs for {name}"
            raise SystemExit(message)
        for iname, desc in items:
            first = re.split(r"(?<=[a-z)])\. ", desc, maxsplit=1)[0].rstrip(".")
            cells.append(f"`{camel(iname)}`: " + first)
        mark = ""
        if parts[i].strip("` ") in withdrawn:
            mark = " (withdrawn, see [docs/WITHDRAWN.md](../docs/WITHDRAWN.md))"
        row = [f"`{name}`{mark}", "<br>".join(cells), result.group(1).rstrip("."), plain.group(1)]
        rows.append("| " + " | ".join(c.replace("|", "/") for c in row) + " |")
    return "\n".join(rows)


def sync_readme(text: str) -> str:
    """Return the page text with the table block made again."""
    head, _, rest = text.partition(START)
    _, _, tail = rest.partition(END)
    return f"{head}{START}\n{table()}\n{END}{tail}"


def main() -> int:
    """Write or check the files."""
    files = render(JAVA.read_text(encoding="utf-8"))
    check = "--check" in sys.argv
    bad = 0
    if not check:
        for name, text in files.items():
            (OUT / name).parent.mkdir(parents=True, exist_ok=True)
            (OUT / name).write_text(text, encoding="utf-8")
    if README.is_file() and START in README.read_text(encoding="utf-8"):
        now = README.read_text(encoding="utf-8")
        new = sync_readme(now)
        if check and new != now:
            print("gen_kotlin: the table of kotlin/README.md is not current")
            bad += 1
        elif not check:
            README.write_text(new, encoding="utf-8")
    for name, text in files.items():
        path = OUT / name
        if check:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"gen_kotlin: {path.relative_to(ROOT)} is not current")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if check and not bad:
        print("gen_kotlin: files are current")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
