"""Check swift/README.md against the example program and its output (standard library only).

Usage: python3 -I tools/check_swift_page.py <file with the output of the example>
The program on the page must equal the example file, the output on the page must equal the given
output, every C export documented in docs/pages/functions.md must have a table line, and the page
must not say that a package is on a package index.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_kotlin import camel
from gen_php import excused, read_headers

ROOT = Path(__file__).resolve().parent.parent
EXAMPLE = ROOT / "swift/Sources/RiceMathAcousticsExample/main.swift"
BLOCKS = re.compile(
    r"```swift\n// swift-tools-version.*?```.*?```swift\n(.*?)```\n+Output:\n+```text\n(.*?)```",
    re.DOTALL,
)
NEEDLES = ("## Release notes", "tree/main/swift", "not in this release", "Swift 6")
BANNED = ("maven central", "packagist", "nuget", "under construction", "package index")


def text_problems(page: str) -> list[str]:
    """Return the problems of the words of the page."""
    bad = [f"the page lacks: {n}" for n in NEEDLES if n not in page]
    body = re.sub(r"\*\*Languages:\*\*[^\n]*", "", page).lower()
    return [*bad, *[f"the page says: {w}" for w in BANNED if w in body]]


def table_problems(page: str) -> tuple[list[str], int]:
    """Return the missing table lines and the number of functions."""
    functions = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    names = re.findall(r"^### `?(\w+)`?\s*$", functions, re.MULTILINE)
    if not names:
        return ["no function in functions.md"], 0
    _, prototypes = read_headers()
    left_out = excused("Swift")
    exports = {
        name.removeprefix("rm_acoustics_") for _, name, _ in prototypes if name not in left_out
    }
    names = [name for name in names if name in exports]
    if not names:
        return ["no documented C export in functions.md"], 0
    return [f"no table line for {n}" for n in names if f"`Acoustics.{camel(n)}`" not in page], len(
        names
    )


def main() -> int:
    """Return 0 when the page is right."""
    if len(sys.argv) != 2:
        print("usage: check_swift_page.py <output file>")
        return 2
    page = (ROOT / "swift/README.md").read_text(encoding="utf-8")
    found = BLOCKS.search(page)
    if found is None:
        print("check_swift_page: the page needs a swift block, then 'Output:' and a text block")
        return 1
    bad = []
    if EXAMPLE.read_text(encoding="utf-8") != found.group(1):
        bad.append("the program on the page is not the example program")
    if Path(sys.argv[1]).read_text(encoding="utf-8") != found.group(2):
        bad.append("the output of the example differs from the page")
    table, count = table_problems(page)
    bad += text_problems(page) + table
    for line in bad:
        print(f"check_swift_page: {line}")
    if not bad:
        print(f"check_swift_page: example and output equal the page, {count} table lines")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
