#!/usr/bin/env python3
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
    "@file:Suppress(\"unused\")\n\n"
    "package com.ricemath.acoustics.kotlin\n\n"
)
TYPES = {
    "double": "Double", "float": "Float", "int": "Int", "void": "Unit", "String": "String",
    "double[]": "DoubleArray", "float[]": "FloatArray", "int[]": "IntArray",
    "double[][]": "Array<DoubleArray>?", "Measured": "Measured", "MeasuredResult": "MeasuredResult",
    "Band": "Band", "BandF32": "BandF32", "AcousticsException.Kind": "ErrorKind",
}
DEFAULTS = {"correlation": "null"}
METHOD = re.compile(
    r"((?:/\*\*(?:(?!\*/).)*?\*/)\s*)public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*\{", re.S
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
    return "\n".join(out + [" */"])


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
        "typealias BandF32 = com.ricemath.acoustics.Acoustics.BandF32\n",
        "/** A value with a standard deviation. Use a zero standard deviation for an exact value.\n"
        " * @param value the number\n * @param stdDev the standard deviation, zero or more */\n"
        "fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)\n",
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


def main() -> int:
    """Write or check the files."""
    files = render(JAVA.read_text(encoding="utf-8"))
    check = "--check" in sys.argv
    bad = 0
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
