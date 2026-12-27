"""Check vb/README.md against the example program and its output (standard library only).

Usage: python3 -I tools/check_vb_page.py <file with the output of the example>
The program on the page must equal vb/example/Program.vb, the output on the page must equal the given
output, the page must say that VBA is not covered, and it must not say that a package is on a package index.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCKS = re.compile(r"```vb\n(.*?)```\n+Output:\n+```text\n(.*?)```", re.DOTALL)
NEEDLES = (
    "## Release notes",
    "tree/main/vb",
    "VBA in Office",
    "docs/excel.md",
    "csharp/src/RiceMath.Acoustics.csproj",
)
BANNED = (
    "maven central",
    "packagist",
    "nuget",
    "under construction",
    "swift package index",
)


def problems(page: str, output: str) -> list[str]:
    """Return the problems of the page."""
    found = BLOCKS.search(page)
    if found is None:
        return ["the page needs a vb block, then 'Output:' and a text block"]
    bad = []
    if (ROOT / "vb/example/Program.vb").read_text(encoding="utf-8") != found.group(1):
        bad.append("the program on the page is not the example program")
    if output != found.group(2):
        bad.append("the output of the example differs from the page")
    bad += [f"the page lacks: {n}" for n in NEEDLES if n not in page]
    body = re.sub(r"\*\*Languages:\*\*[^\n]*", "", page).lower()
    return bad + [f"the page says: {w}" for w in BANNED if w in body]


def main() -> int:
    """Return 0 when the page is right."""
    if len(sys.argv) != 2:
        print("usage: check_vb_page.py <output file>")
        return 2
    page = (ROOT / "vb/README.md").read_text(encoding="utf-8")
    bad = problems(page, Path(sys.argv[1]).read_text(encoding="utf-8"))
    for line in bad:
        print(f"check_vb_page: {line}")
    if not bad:
        print("check_vb_page: example and output equal the page")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
