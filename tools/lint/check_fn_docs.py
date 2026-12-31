"""Check that every public function in src/**/*.rs keeps its rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the
function returns a Result. Prints file:line and the missing sections, exits 1
when any is missing. Standard library only. Run with: python3 -I tools/lint/check_fn_docs.py
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FN_RE = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
HEADING_RE = re.compile(r"^\s*///\s*#+\s*(.+?)\s*$")


def signature(lines: list[str], start: int) -> str:
    """Return the text of the signature from the `fn` line up to the body or semicolon."""
    parts = []
    for line in lines[start:start + 40]:
        parts.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    text = " ".join(parts)
    return text.split("{")[0]


def doc_block(lines: list[str], start: int) -> list[str]:
    """Return the `///` lines directly above the item, skipping attributes."""
    i = start - 1
    while i >= 0 and lines[i].strip().startswith("#["):
        i -= 1
    block = []
    while i >= 0 and lines[i].strip().startswith("///"):
        block.append(lines[i])
        i -= 1
    return block


def check_file(path: Path) -> list[tuple[int, str, list[str]]]:
    """Return (line, name, missing sections) for each faulty public function."""
    lines = path.read_text(encoding="utf-8").splitlines()
    faults = []
    in_tests = False
    for idx, line in enumerate(lines):
        if line.strip().startswith("#[cfg(test)]"):
            in_tests = True
        if in_tests:
            continue
        match = FN_RE.match(line)
        if not match:
            continue
        sig = signature(lines, idx)
        headings = set()
        for doc in doc_block(lines, idx):
            h = HEADING_RE.match(doc)
            if h:
                headings.add(h.group(1).lower())
        need = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:\w+::)*Result\b", sig):
            need.append("Errors")
        missing = [n for n in need if n.lower() not in headings]
        if missing:
            faults.append((idx + 1, match.group(1), missing))
    return faults


def main() -> int:
    """Run the check over src and return the exit code."""
    bad = 0
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # The generator writes form docs from the plain function.
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue
        for lineno, name, missing in check_file(path):
            rel = path.relative_to(ROOT)
            print(f"{rel}:{lineno}: pub fn {name} lacks rustdoc section(s): {', '.join(missing)}")
            bad += 1
    if bad:
        print(f"{bad} public function(s) with missing sections")
        return 1
    print("check_fn_docs: all public functions have their rustdoc sections")
    return 0


if __name__ == "__main__":
    sys.exit(main())
