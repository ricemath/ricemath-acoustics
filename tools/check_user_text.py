"""Check that the text a user reads has no internal names.

Pages for users must not show the names of tasks, the words "plan row", or the
names of private work files. The site copies the citations of spec/ and the doc
comments of src/, so those are checked too.

Checked: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator,
note) and the doc comments of src/.

Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/, docs/sources/. Names such as RM-...-OK are real COBOL names.
The key "row:" of a spec file stays: no page shows it.

Usage:
  python3 -I tools/check_user_text.py          check the repository
  python3 -I tools/check_user_text.py --self-test
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable, Iterator

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. Each entry: file name and the reason.
WORK_NOTES = {
    "factory-progress.md": "factory run log for the maintainers; no page links to it",
}

CITATION_KEYS = ("source", "via", "read", "locator", "note")

# "plan row" or "plan rows", in any case.
PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
# A task name: ACOUSTICS- and at least three more words in capitals, joined by "-".
TASK_NAME = re.compile(r"(?<![\w-])ACOUSTICS(?:-[A-Z0-9]+){3,}")
# "Row " or "task " before a word in capitals that starts with ACOUSTICS-.
ROW_WORD = re.compile(r"\b(?:Row|Task|task) +`?ACOUSTICS-[A-Z0-9-]*")

RULES = (
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (ROW_WORD, "row or task before a task name"),
)

Failure = tuple[str, int, str, str]
Numbered = tuple[int, str]


def scan_lines(lines: Iterable[Numbered], where: str) -> Iterator[Failure]:
    """Yield (where, line_number, text, rule) for each bad line."""
    for number, text in lines:
        for pattern, rule in RULES:
            if pattern.search(text):
                yield where, number, text.strip(), rule


def prose_lines(text: str) -> Iterator[Numbered]:
    """Yield (number, line) for lines outside fenced code blocks."""
    fenced = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, line


def doc_comment_lines(text: str) -> Iterator[Numbered]:
    """Yield (number, comment text) for //! and /// lines, outside fenced code blocks."""
    fenced = False
    for number, line in enumerate(text.splitlines(), 1):
        stripped = line.lstrip()
        if not stripped.startswith(("//!", "///")):
            continue
        body = stripped[3:]
        if body.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, body


def citation_lines(text: str) -> Iterator[Numbered]:
    """Yield (number, line) for the citation fields of a spec file.

    A field is its key line plus any more-indented lines under it (block scalars).
    """
    keys = "|".join(CITATION_KEYS)
    key_pattern = re.compile(rf"^(\s*)(?:-\s+)?({keys}):(.*)$")
    field_indent = None
    for number, line in enumerate(text.splitlines(), 1):
        if field_indent is not None:
            if line.strip() == "" or len(line) - len(line.lstrip()) > field_indent:
                yield number, line
                continue
            field_indent = None
        match = key_pattern.match(line)
        if match:
            field_indent = len(match.group(1))
            yield number, match.group(3)


def markdown_targets() -> list[tuple[Path, str]]:
    """Return the list of (path, kind) to read. kind is 'prose', 'doc' or 'citation'."""
    targets = [(ROOT / name, "prose") for name in ("README.md", "CHANGELOG.md")]
    targets += [(p, "prose") for p in sorted(ROOT.glob("*/README.md"))]
    for p in sorted((ROOT / "docs").glob("*.md")):
        if p.name not in WORK_NOTES:
            targets.append((p, "prose"))
    targets += [
        (p, "prose")
        for folder in ("docs/pages", "docs/guide", "docs/validation")
        for p in sorted((ROOT / folder).rglob("*"))
        if p.is_file()
    ]
    for p in sorted((ROOT / "spec").glob("*.yaml")):
        targets.append((p, "citation"))
    for p in sorted((ROOT / "src").rglob("*.rs")):
        targets.append((p, "doc"))
    return targets


def check_repository() -> list[Failure]:
    """Return every failure in the repository, in file order."""
    failures: list[Failure] = []
    for path, kind in markdown_targets():
        if not path.exists():
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        where = str(path.relative_to(ROOT))
        if kind == "prose":
            lines: Iterable[Numbered] = prose_lines(text)
        elif kind == "citation":
            lines = citation_lines(text)
        else:
            lines = doc_comment_lines(text)
        failures.extend(scan_lines(lines, where))
    return failures


def report(failures: list[Failure]) -> None:
    """Print one line per failure: file, line, rule and text."""
    for where, number, text, rule in failures:
        print(f"{where}:{number}: {rule}: {text}")


def self_test() -> int:
    """Check that the rules fail on internal names and pass on real names."""
    cases = [
        # each case: the text, its kind, and whether the rules should fail on it
        ("This is the plan row for the work.", "prose", True),
        ("Each plan rows must match.", "prose", True),
        ("The task ACOUSTICS-BAND-PASS-FILTERS-BUTTERWORTH-SOS is done.", "prose", True),
        ("See ACOUSTICS-PROGRAMME-LOUDNESS-RS for the rule.", "prose", True),
        ("Row ACOUSTICS-SVERIF-FIX-R2-4 covers this.", "prose", True),
        ("task `ACOUSTICS-WEIGHTED-BAND-SPECTRUM-TOTAL` covers this.", "prose", True),
        ("The COBOL name RM-ACOUSTICS-OK is real.", "prose", False),
        ("Use RM-ACOUSTICS-ERROR-DETAIL in the call.", "prose", False),
        ("The specification is in spec/loudness.yaml.", "prose", False),
        (
            (
                "//! The specification is in spec/loudness.yaml and the tests are in "
                "tests/loudness.rs."
            ),
            "doc",
            False,
        ),
        ("//! Row: `ACOUSTICS-PROGRAMME-LOUDNESS-RS`.", "doc", True),
    ]
    ok = True
    for text, kind, should_fail in cases:
        lines = doc_comment_lines(text) if kind == "doc" else prose_lines(text)
        failed = bool(list(scan_lines(lines, "self-test")))
        if failed != should_fail:
            ok = False
            print(f"self-test: wrong result for {text!r}: failed={failed}")
    spec_text = (
        "source: plan row\nnote: |\n  ACOUSTICS-WEIGHTED-BAND-SPECTRUM-TOTAL\n"
        "row: ACOUSTICS-PROGRAMME-LOUDNESS-RS\n"
    )
    spec_failed = bool(list(scan_lines(citation_lines(spec_text), "self-test")))
    if not spec_failed:
        ok = False
        print("self-test: citation fields were not checked")
    if not ok:
        return 1
    print("self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the repository and report failures."""
    if "--self-test" in argv:
        return self_test()
    failures = check_repository()
    if failures:
        report(failures)
        print(f"check_user_text: {len(failures)} line(s) with internal names")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
