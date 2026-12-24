"""Generate the COBOL measured copybooks and test program from the C headers; use --check to verify.

Reads capi/include/ricemath_acoustics_uncertain.h (the in-scope list, the input names and the
order). Writes cobol/copy/ricemath-measured-data.cpy, cobol/copy/ricemath-measured.cpy and
cobol/test/check_measured.cob. Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_acoustics_uncertain.h"
DATA = ROOT / "cobol/copy/ricemath-measured-data.cpy"
PROC = ROOT / "cobol/copy/ricemath-measured.cpy"
TEST = ROOT / "cobol/test/check_measured.cob"
CALL = re.compile(r"int32_t rm_acoustics_(\w+?)_u\(([^)]*)\);")
TEMPLATES = Path(__file__).resolve().parent / "cobol_measured"


FREE = ">>SOURCE FORMAT IS FREE\n"
FIXED = ">>SOURCE FORMAT IS FIXED\n"


def template(name: str) -> str:
    """Return the fixed text of a generated file."""
    return (TEMPLATES / name).read_text()


def functions() -> list[tuple[str, list[tuple[str, str]]]]:
    """Return (name, [(kind, parameter name)]) of every double measured call, kind m or int."""
    found = []
    for name, args in CALL.findall(HEADER.read_text()):
        if name.endswith("_f32"):
            continue
        params = []
        for arg in args.split(","):
            words = arg.split()
            if words[0] == "rm_measured":
                params.append(("m", words[1]))
            elif words[0] == "int32_t":
                params.append(("int", words[1]))
        found.append((name, params))
    return found


def cob(name: str) -> str:
    """Return the COBOL word of a C name."""
    return name.upper().replace("_", "-")


def paragraph(name: str, params: list[tuple[str, str]]) -> list[str]:
    """Return the -U paragraph of one function."""
    ints = [p for t, p in params if t == "int"]
    lines = [
        f"      *> {name}: inputs in order: " + ", ".join(p for _, p in params),
        f"       {cob(name)}-U.",
        f'           CALL "rm_acoustics_{name}_propagate" USING',
    ]
    if ints:
        lines.append("               BY VALUE RM-U-INT-1")
    lines += [
        "               BY REFERENCE RM-U-VALUES RM-U-STD-DEVS",
        "               BY VALUE RM-U-CORR-PTR",
        "               BY REFERENCE RM-U-OUT RM-U-GRADIENT RM-ACOUSTICS-ERROR-DETAIL",
        "               RETURNING RM-U-STATUS",
        "           END-CALL",
        "           IF RM-U-STATUS = RM-ACOUSTICS-OK",
        "               PERFORM RM-U-DECODE-NOTE",
        "               EVALUATE RM-U-NOTE-POS",
    ]
    for i, (_, p) in enumerate(params, 1):
        lines.append(f'                   WHEN {i} MOVE "{p}" TO RM-U-INPUT-NAME')
    lines += ["               END-EVALUATE", "           END-IF."]
    return lines


def render_proc() -> str:
    """Return the text of the procedure copybook."""
    out = [template("proc_top.cpy").rstrip("\n")]
    for name, params in functions():
        out += paragraph(name, params)
    return FREE + "\n".join(out) + "\n" + FIXED


def render_test() -> str:
    """Return the text of the test program."""
    usable = [(n, p) for n, p in functions() if all(t == "m" for t, _ in p)]
    out = [template("test_top.cob").rstrip("\n")]
    for name, params in usable:
        vals = " ".join(f"RM-U-VALUE({i})" for i in range(1, len(params) + 1))
        out += [
            f'               WHEN "{name}"',
            f"                   PERFORM {cob(name)}-U",
            f'                   CALL "rm_acoustics_{name}" USING',
            f"                       BY VALUE {vals}",
            "                       BY REFERENCE PLAIN-OUT RM-ACOUSTICS-ERROR-DETAIL",
            "                       RETURNING PLAIN-STATUS",
            "                   END-CALL",
        ]
    out.append(template("test_bottom.cob").rstrip("\n"))
    return FREE + "\n".join(out) + "\n"


def main() -> int:
    """Write the files, or with --check compare them."""
    if sys.argv[1:] not in ([], ["--check"]):
        print(
            "usage: python3 -I tools/gen_cobol_measured.py [--check]", file=sys.stderr
        )
        return 2
    files = [
        (DATA, FREE + template("data.cpy") + FIXED),
        (PROC, render_proc()),
        (TEST, render_test()),
    ]
    if sys.argv[1:] == ["--check"]:
        stale = [p for p, text in files if not p.exists() or p.read_text() != text]
        for p in stale:
            print(f"{p.relative_to(ROOT)} is not current; run the generator")
        return 1 if stale else 0
    for p, text in files:
        p.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
