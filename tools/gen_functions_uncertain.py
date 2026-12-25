"""Add one Uncertain form paragraph to each function of docs/pages/functions.md.

Reads the table docs/uncertainty-scope.md. Safe to run again: it replaces its own paragraph.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TAG = "**Uncertain form:**"
ROW = re.compile(r"^\| `(\w+)::(\w+)` \| ([^|]*) \| ([^|]*) \| ([^|]*) \|", re.MULTILINE)


def paragraph(name: str, row: tuple[str, str, str] | None) -> str:
    """Return the Uncertain form paragraph of one function."""
    if row is None or not row[0].startswith("in scope"):
        return (
            f"{TAG} `{name}` takes plain numbers only. "
            "It has no uncertain form and no warning."
        )
    limits, seam = row[1].strip(), row[2].split(";")[0].strip()
    text = (
        f"{TAG} `{name}_u` takes one measured number (value, std_dev) for each input, "
        "in the order of the plain call, and gives the value, its std_dev and an optional warning. "
        f"Limits that give a near_limit warning: {limits}. "
        "The warning names the input when its nominal value plus or minus 2 std_dev "
        "leaves the range. "
    )
    if seam.startswith("none"):
        return text + "Corners and jumps: none, so every output is available."
    return text + (
        f"Corners and jumps: {seam}. Near this place the std_dev is the larger one "
        "with a near_limit warning (a corner). "
        "When the step of the value is large the output is unavailable, "
        "with the reason (a jump)."
    )


def main() -> None:
    """Rewrite functions.md."""
    scope = (ROOT / "docs/uncertainty-scope.md").read_text()
    rows: dict[str, tuple[str, str, str]] = {}
    for m in ROW.finditer(scope):
        rows[m.group(2)] = (m.group(3), m.group(4), m.group(5))
    path = ROOT / "docs/pages/functions.md"
    parts = re.split(r"(?m)^(### .+)$", path.read_text())
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        name, body = parts[i][4:].strip("` "), parts[i + 1]
        body = re.sub(r"\n\*\*Uncertain form:\*\*[^\n]*\n", "\n", body)
        m = re.search(r"\n*(?=^## )", body, re.MULTILINE)
        cut = m.start() if m else len(body.rstrip("\n"))
        text = body[:cut].rstrip("\n") + "\n\n" + paragraph(name, rows.get(name)) + "\n\n"
        out += [parts[i], text + (body[m.end():] if m else "")]
    path.write_text("".join(out))


main()
