"""Check the user pages: function sections, plain words, Languages line, footer, banned text."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-acoustics/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = re.split(
    ";",
    "Rust|README.md;Go|go/README.md;Python|python/README.md;"
    "JavaScript and TypeScript|wasm/js/README.md;C|docs/c-api.md;R|#r;Perl|docs/perl.md;"
    "Java|#java;Ada|#ada;Kotlin|#kotlin;Fortran|#fortran;MATLAB and Octave|#matlab;"
    "C# and .NET|#csharp;Excel|#excel;PHP|#php;Swift|#swift;Visual Basic|#vb",
)


def _link(item: str) -> str:
    """Markdown link of one entry of the Languages line."""
    name, path = item.split("|")
    if path.startswith("#"):
        return f"[{name} (under construction)]({U}{path[1:]})"
    return f"[{name}]({B}{path})"


LANGUAGES = "**Languages:** " + " | ".join(_link(i) for i in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice,"
    " who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    *("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture"),
    *("route O", "route X", "not yet published", "names no overlap"),
]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PAGES += ["docs/*.md", "docs/pages/*.md"]
NO_NOTES = ("functions.md", "under-construction.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*\n*([^\n]+)")


def norm(name: str) -> str:
    """Compare names without case, without underscore and without a Go New prefix."""
    name = name.replace("_", "").lower()
    return name[3:] if name.startswith("new") and len(name) > 3 else name


def root_functions(lib: str) -> list[str]:
    """Names re-exported as functions at the crate root (lower-case, from `pub use`)."""
    names = []
    for block in re.findall(r"^pub use [\w:]+::\{?([^;]*?)\};", lib, re.MULTILINE | re.DOTALL):
        names += [n.strip() for n in block.split(",") if n.strip()]
    return [n for n in names if n[:1].islower()]


def sections(text: str) -> dict[str, str]:
    """Map function header to its text, from the ### headers."""
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    return {parts[i].strip("` "): parts[i + 1] for i in range(1, len(parts), 2)}


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check that each function has a section with an In plain words paragraph."""
    errors = []
    secs = {norm(k): v for k, v in sections(text).items()}
    for n in names:
        sec = secs.get(norm(n))
        if sec is None:
            errors.append(f"functions.md: no section for {n}")
        elif not PLAIN.search(sec):
            errors.append(f"functions.md: no In plain words paragraph for {n}")
    return errors


def check_page(name: str, text: str, ref: dict[str, str], names: list[str]) -> list[str]:
    """Check one page with the user-page line; ref maps a function to its plain words."""
    errors = []
    body = text.partition("\n## Technical notes")[0]
    if LANGUAGES not in text:
        errors.append(f"{name}: Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{name}: footer is missing or changed")
    if Path(name).name not in NO_NOTES and "## Release notes" not in text:
        errors.append(f"{name}: ## Release notes is missing")
    for b in BANNED:
        if b in body:
            errors.append(f"{name}: banned text '{b}'")
    return errors + check_names(name, body, ref, names)


def omitted_names(body: str) -> set[str]:
    """Names that a Not in this language line leaves out."""
    omitted: set[str] = set()
    for line in body.splitlines():
        if line.startswith("Not in this language:"):
            omitted |= {norm(x.strip(" `.")) for x in line.split(":", 1)[1].split(",")}
    return omitted


def check_names(name: str, body: str, ref: dict[str, str], names: list[str]) -> list[str]:
    """Check the plain words of each documented function and the omitted ones."""
    errors = []
    omitted = omitted_names(body)
    secs = {norm(k): v for k, v in sections(body).items()}
    for n in names:
        key = norm(n)
        m = PLAIN.search(secs[key]) if key in secs else None
        if key in secs and (not m or m.group(1).strip() != ref[key]):
            errors += [f"{name}: plain words of {n} differ from functions.md"]
        elif key not in secs and key not in omitted:
            errors += [f"{name}: no section for {n} and no Not in this language line"]
    return errors


def page_errors(root: Path, names: list[str], ref: dict[str, str]) -> list[str]:
    """Check each user page under root."""
    errors: list[str] = []
    seen: set[str] = set()
    for pat in PAGES:
        for p in sorted(root.glob(pat)):
            rel = p.relative_to(root).as_posix()
            if rel in seen or not p.is_file():
                continue
            seen.add(rel)
            text = p.read_text()
            if MARK not in text:
                continue
            doc = bool(re.search(r"^### ", text, re.MULTILINE)) or "Not in this language:" in text
            use = names if doc and rel != "docs/pages/functions.md" else []
            errors += check_page(rel, text, ref, use)
    return errors


def run(root: Path) -> list[str]:
    """Return the faults of all pages under root."""
    root = Path(root)
    names = root_functions((root / "src/lib.rs").read_text())
    fx = (root / "docs/pages/functions.md").read_text()
    ref = {}
    for k, v in sections(fx).items():
        m = PLAIN.search(v)
        if m:
            ref[norm(k)] = m.group(1).strip()
    return check_functions(fx, names) + page_errors(root, names, ref)


REF = {"foobar": "One.", "baz": "Two."}
NAMES = ["foo_bar", "baz"]


def faults(text: str, names: list[str] | None = None) -> str:
    """All faults of a test page, as one string."""
    return " ".join(check_page("p.md", text, REF, names or []))


def self_test_page() -> None:
    """Self-test of the page checks."""
    page = f"## Release notes\n\n{GOOD}\nNot in this language: x\n\n{LANGUAGES}\n\n{FOOTER}\n"
    assert faults(page, NAMES) == ""
    assert "differ" in faults(page.replace("Two.", "Changed."), NAMES)
    other = page.replace("### baz", "### other")
    assert "no section" in faults(other, NAMES)
    assert faults(other + "Not in this language: Baz\n", NAMES) == ""
    assert "footer" in faults(page.replace("justanyone.com", "x"))
    assert "Languages" in faults(page.replace("**Languages:**", "L"))
    assert "Release notes" in faults(page.replace("## Release", "## R"))
    assert "banned" in faults(page + "see PLAN.md\n")
    assert faults(page + "\n## Technical notes\nPLAN.md\n") == ""
    assert check_page("functions.md", page.replace("## Release notes", "## N"), REF, []) == []


GOOD = "### foo_bar\n\n**In plain words:** One.\n\n### baz\n\n**In plain words:** Two.\n"
LIB = "pub use a::{foo_bar, baz};\npub use types::{Band};\n"


def self_test() -> None:
    """Run the self-test: each fault case must give an error."""
    assert root_functions(LIB) == ["foo_bar", "baz"], root_functions(LIB)
    assert norm("NewFooBar") == norm("foo_bar") == norm("fooBar")
    assert check_functions(GOOD, ["foo_bar", "baz"]) == []
    assert check_functions("### baz\n**In plain words:** x\n", ["foo_bar", "baz"])
    assert check_functions("### foo_bar\n### baz\n**In plain words:** x\n", ["foo_bar", "baz"])
    self_test_page()
    with tempfile.TemporaryDirectory() as d:
        r = Path(d)
        (r / "src").mkdir()
        (r / "docs/pages").mkdir(parents=True)
        (r / "src/lib.rs").write_text(LIB)
        (r / "docs/pages/functions.md").write_text(GOOD + "\n" + LANGUAGES + "\n\n" + FOOTER + "\n")
        assert run(r) == [], run(r)
        (r / "docs/pages/functions.md").write_text("### foo_bar\n")
        assert run(r)
    print("check_pages self-test ok")


def main() -> int:
    """Run the checks, or the self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errors = run(Path(__file__).resolve().parent.parent)
    for e in errors:
        print(e)
    if errors:
        return 1
    print("check_pages: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
