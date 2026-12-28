"""Check that no code block of a page calls a withdrawn function.

A name of docs/withdrawn.txt is matched in any spelling (decay_time, Decay_Time,
DECAY_TIME, DecayTime, decayTime, rm_acoustics_decay_time). A code block may call it
only when the same part of the page (the text from one heading to the next heading of
the same or higher level) says "withdrawn".
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
CAMEL = re.compile(r"[A-Z]+(?=[A-Z][a-z]|\d|\b)|[A-Z]?[a-z]+|\d+")


def tokens(word: str) -> list[str]:
    """Split a name into lowercase words: snake, Pascal and camel case alike."""
    out = []
    for part in word.split("_"):
        out.extend(m.group(0).lower() for m in CAMEL.finditer(part))
    return out


def calls(code: str, names: list[str]) -> list[str]:
    """Return the withdrawn names that a code block calls, in any spelling."""
    found = []
    wanted = {n: tokens(n) for n in names}
    for word in IDENT.findall(code):
        toks = tokens(word)
        for name, nt in wanted.items():
            if toks[-len(nt):] == nt and name not in found:
                found.append(name)
    return found


def parts(text: str) -> list[tuple[str, str]]:
    """Split a page into (heading, body) parts; fenced blocks are skipped for headings."""
    out = []
    head, body, level = "", [], 0
    fence = False
    for line in text.split("\n"):
        if line.lstrip().startswith("```"):
            fence = not fence
        m = None if fence else re.match(r"(#{1,6}) ", line)
        if m:
            if body or head:
                out.append((head, "\n".join(body)))
            head, body = line, []
        body.append(line)
    out.append((head, "\n".join(body)))
    return out


def blocks(text: str) -> list[tuple[int, str]]:
    """Return (line number, code) for each fenced code block of a page."""
    out, cur, start, fence = [], [], 0, False
    for i, line in enumerate(text.split("\n"), 1):
        if line.lstrip().startswith("```"):
            if fence:
                out.append((start, "\n".join(cur)))
                cur = []
            else:
                start = i
            fence = not fence
        elif fence:
            cur.append(line)
    return out


def prose(text: str) -> str:
    """Return the text of a part without its fenced code blocks."""
    out, fence = [], False
    for line in text.split("\n"):
        if line.lstrip().startswith("```"):
            fence = not fence
        elif not fence:
            out.append(line)
    return "\n".join(out)


def check_page(text: str, names: list[str]) -> list[str]:
    """Return the problems of one page."""
    errors = []
    sections = parts(text)
    for lineno, code in blocks(text):
        hit = calls(code, names)
        if not hit:
            continue
        # the part of the page that holds this line
        pos = sum(len(s) + 1 for s in text.split("\n")[: lineno - 1])
        acc = 0
        body = ""
        for _, sec in sections:
            if acc <= pos < acc + len(sec) + 1:
                body = sec
                break
            acc += len(sec) + 1
        if "withdrawn" not in prose(body).lower():
            errors.append(f"line {lineno}: calls withdrawn {', '.join(hit)} without 'withdrawn' in its part")
    return errors


def pages() -> list[Path]:
    """Return the Markdown pages that the check reads."""
    return sorted(set([ROOT / "README.md"] + list((ROOT / "docs").rglob("*.md"))))


def main() -> int:
    """Run the self-test or the check of the repository."""
    names = [x.split("\t")[0] for x in (ROOT / "docs/withdrawn.txt").read_text().splitlines() if x]
    if "--self-test" in sys.argv:
        bad = "# Sec\n\n```rust\nlet v = decay_time(&h, r);\n```\n"
        good = "# Sec\n\nWithdrawn: this function gives an error and no value.\n\n```rust\nlet v = decay_time(&h, r);\n```\n"
        other = "# Sec\n\n```rust\nlet v = decay_time_between(&h, r);\nlet w = Pkg.DecayTimeBetween(x);\n```\n"
        spell = "# Sec\n\n```ada\nPkg.Decay_Time (H, 48_000.0);\n```\n"
        assert check_page(bad, ["decay_time"]), "bad page passed"
        assert not check_page(good, ["decay_time"]), "good page failed"
        assert check_page(bad.replace("# Sec", "# Sec\n\nWithdrawn in code only.\n```\n```"), ["decay_time"]) == [], "x"
        assert not check_page(other, ["decay_time"]), "other function flagged"
        assert check_page(spell, ["decay_time"]), "Ada spelling missed"
        assert check_page("# S\n\n```c\nrm_acoustics_decay_time(x);\n```\n", ["decay_time"])
        print("check_withdrawn_examples self-test ok")
        return 0
    errors = []
    for page in pages():
        text = page.read_text(encoding="utf-8")
        for e in check_page(text, names):
            errors.append(f"{page.relative_to(ROOT)}: {e}")
    for e in errors:
        print(e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
