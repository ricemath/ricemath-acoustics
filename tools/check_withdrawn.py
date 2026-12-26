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
    return errors


Z_NAMES = {"weighting_filter", "recording_total_level", "recording_level_series"}
BODY_OK = re.compile(
    r"^(let _ = .*;|withdrawn\(\)|withdrawn\(\)\.map_err\(UncertainError::from\))$"
)


def body_of(lines: list[str], name: str) -> list[str]:
    """Return the code lines of the body of `pub fn name`, comments removed."""
    pat = rf"pub fn {re.escape(name)}\b"
    start = next(i for i, x in enumerate(lines) if re.match(pat, x))
    end = next(i for i in range(start, len(lines)) if lines[i] == "}")
    body = []
    for x in lines[start:end]:
        code = x.split("//")[0].strip()
        if code:
            body.append(code)
    return body


def check_bodies(names: list[str], sources: list[str]) -> list[str]:
    """Return the names whose body holds a numeric constant or a branch.

    A function that always refuses holds only `let _ = ...;` and `withdrawn()`.
    The functions that keep the weighting Z hold no numeric literal.
    """
    errors = []
    lines = [x for text in sources for x in text.split("\n")]
    for name in names:
        try:
            body = body_of(lines, name)
        except StopIteration:
            continue
        # The signature lines end at the first line that holds the opening brace.
        brace = next((i for i, x in enumerate(body) if x.endswith("{")), 0)
        for x in body[brace + 1 :]:
            if re.search(r"(?<![\w\"\[])\d", re.sub(r'"[^"]*"', '""', x)):
                errors.append(f"{name}: numeric constant in the body: {x}")
            if name not in Z_NAMES and not BODY_OK.match(x):
                errors.append(f"{name}: body is not a plain refusal: {x}")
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
        assert check(["g"], [good]) == ["g: not found in src/"]
        clean = "pub fn f() {\n    let _ = x;\n    withdrawn()\n}"
        dirty = "pub fn f() {\n    if x { 2.0 } else { 3.0 }\n}"
        assert not check_bodies(["f"], [clean])
        assert len(check_bodies(["f"], [dirty])) == 2
        print("check_withdrawn self-test ok")
        return 0
    rows = (ROOT / "docs/withdrawn.txt").read_text().splitlines()
    names = [x.split("\t")[0] for x in rows if x]
    files = sorted((ROOT / "src").glob("**/*.rs"))
    sources = [p.read_text() for p in files]
    errors = check(names, sources) + check_bodies(names, sources)
    for e in errors:
        print(e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
