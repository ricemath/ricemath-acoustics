"""Check swift/README.md against the example program and its output (standard library only).

Usage: python3 -I tools/check_swift_page.py <file with the output of the example>
The program on the page must equal the example file, the output on the page must equal the given
output, every function of docs/pages/functions.md must have a table line, and the page must not
say that a package is on a package index.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_kotlin import camel

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    """Return 0 when the page is right."""
    if len(sys.argv) != 2:
        print("usage: check_swift_page.py <output file>")
        return 2
    page = (ROOT / "swift/README.md").read_text(encoding="utf-8")
    m = re.search(
        r"```swift\n// swift-tools-version.*?```.*?```swift\n(.*?)```\n+Output:\n+```text\n(.*?)```",
        page,
        re.DOTALL,
    )
    if m is None:
        print("check_swift_page: the page needs a swift block, then 'Output:' and a text block")
        return 1
    program = (ROOT / "swift/Sources/RiceMathAcousticsExample/main.swift").read_text(
        encoding="utf-8"
    )
    bad = []
    if program != m.group(1):
        bad.append(
            "the program on the page is not swift/Sources/RiceMathAcousticsExample/main.swift"
        )
    if Path(sys.argv[1]).read_text(encoding="utf-8") != m.group(2):
        bad.append("the output of the example differs from the page")
    for needle in ("## Release notes", "tree/main/swift", "not in this release", "Swift 6"):
        if needle not in page:
            bad.append(f"the page lacks: {needle}")
    body = re.sub(r"\*\*Languages:\*\*[^\n]*", "", page).lower()
    for word in ("maven central", "packagist", "nuget", "under construction", "package index"):
        if word in body:
            bad.append(f"the page says: {word}")
    functions = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    names = re.findall(r"^### `?(\w+)`?\s*$", functions, re.MULTILINE)
    if not names:
        bad.append("no function in functions.md")
    bad += [f"no table line for {n}" for n in names if f"`Acoustics.{camel(n)}`" not in page]
    for line in bad:
        print(f"check_swift_page: {line}")
    if not bad:
        print(f"check_swift_page: example and output equal the page, {len(names)} table lines")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
