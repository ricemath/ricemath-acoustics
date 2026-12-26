"""Check docs/withdrawn.txt.

Each name exists in src/, its rustdoc starts with "Withdrawn:"
and links the page.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def doc_start(lines: list[str], idx: int) -> tuple[str, str]:
    """Return the first rustdoc line and the rustdoc block above line idx."""
    j = idx - 1
    while j >= 0 and (
        lines[j].startswith("#[")
        or (lines[j].startswith("//") and not lines[j].startswith("///"))
    ):
        j -= 1
    k = j
    while k >= 0 and lines[k].startswith("///"):
        k -= 1
    block = lines[k + 1 : j + 1]
    return (block[0] if block else ""), "\n".join(block)


def check(names: list[str], sources: list[str]) -> list[str]:
    """Return the problems found for the names against the source texts."""
    errors = []
    lines = [x for text in sources for x in text.split("\n")]
    for name in names:
        pat = rf"pub fn {re.escape(name)}\b"
        idx = [i for i, x in enumerate(lines) if re.match(pat, x)]
        if not idx:
            errors.append(f"{name}: not found in src/")
            continue
        first, block = doc_start(lines, idx[0])
        if not first.startswith("/// Withdrawn:"):
            errors.append(f"{name}: rustdoc does not start with 'Withdrawn:'")
        if "docs/WITHDRAWN.md" not in block:
            errors.append(f"{name}: rustdoc has no link to docs/WITHDRAWN.md")
    listed = set(names)
    for i, line in enumerate(lines):
        m = re.match(r"pub fn (\w+)", line)
        if m and m.group(1) not in listed:
            first, _ = doc_start(lines, i)
            if first.startswith("/// Withdrawn:"):
                name = m.group(1)
                errors.append(f"{name}: has 'Withdrawn:', not in docs/withdrawn.txt")
    return errors


def main() -> int:
    """Run the self-test or the check of the repository."""
    if "--self-test" in sys.argv:
        good = (
            "/// Withdrawn: x. See [p](../docs/WITHDRAWN.md).\n"
            "// c\npub fn f() {}"
        )
        bad = "/// Plain.\npub fn f() {}"
        assert not check(["f"], [good])
        assert len(check(["f"], [bad])) == 2
        assert "g: not found in src/" in check(["g"], [good])
        stray = "/// Withdrawn: x.\npub fn s() {}"
        assert check(["f"], [good, stray]) == [
            "s: has 'Withdrawn:', not in docs/withdrawn.txt"
        ]
        print("check_withdrawn self-test ok")
        return 0
    rows = (ROOT / "docs/withdrawn.txt").read_text().splitlines()
    names = [x.split("\t")[0] for x in rows if x]
    files = sorted((ROOT / "src").glob("**/*.rs"))
    sources = [p.read_text() for p in files]
    errors = check(names, sources)
    for e in errors:
        print(e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
