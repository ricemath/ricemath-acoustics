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
    "JavaScript and TypeScript|wasm/js/README.md;C|docs/c-api.md;R|r/README.md;Perl|docs/perl.md;"
    "Java|java/README.md;Ada|docs/ada.md;Kotlin|kotlin/README.md;Fortran|fortran/README.md;"
    "MATLAB and Octave|docs/matlab.md;"
    "C# and .NET|csharp/README.md;Excel|docs/excel.md;PHP|php/README.md;Swift|swift/README.md;"
    "Visual Basic|vb/README.md;COBOL|cobol/README.md",
)


def _link(item: str) -> str:
    """Markdown link of one entry of the Languages line."""
    name, path = item.split("|")
    if path.startswith("#"):
        return f"[{name} (under construction)]({U}{path[1:]})"
    return f"[{name}]({B}{path})"


LANGUAGES = "**Languages:** " + " | ".join(_link(i) for i in _LANGS)
# README.md keeps the older line until the task that owns it merges.
OLD_LANGUAGES = LANGUAGES.replace(
    _link("Fortran|fortran/README.md"), _link("Fortran|#fortran")
).replace(_link("Excel|docs/excel.md"), _link("Excel|#excel"))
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
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md"]
PAGES += ["cobol/README.md", "java/README.md", "csharp/README.md", "fortran/README.md"]
PAGES += ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
# These pages must name every function of docs/pages/functions.md:
# a section or a Not in this language line.
FULL_PAGES = ("cobol/README.md", "csharp/README.md", "fortran/README.md")
PAGES += ["docs/*.md", "docs/pages/*.md", "docs/guide/numbers-with-an-uncertainty.md"]
NO_NOTES = ("functions.md", "under-construction.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*\n*([^\n]+)")
REGISTRY_ABSENCE = re.compile(
    r"\b(?:not|isn't|is not)\s+(?:yet\s+)?(?:on|in)\s+"
    r"(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def registry_absence_errors(name: str, text: str) -> list[str]:
    """Reject user-facing prose that says a package is absent from a registry."""
    errors = []
    fenced = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if fenced or line.lstrip().startswith("|"):
            continue
        if REGISTRY_ABSENCE.search(line):
            errors.append(f"{name}:{number}: package registry absence claim")
    return errors


def norm(name: str) -> str:
    """Compare names without case, without underscore and without a Go New prefix."""
    name = name.replace("_", "").lower()
    return name[3:] if name.startswith("new") and len(name) > 3 else name


def root_functions(lib: str) -> list[str]:
    """Names re-exported as functions at the crate root (lower-case, from `pub use`)."""
    names = []
    for block in re.findall(r"^pub use [\w:]+::\{?([^;]*?)\};", lib, re.MULTILINE | re.DOTALL):
        names += [n.strip() for n in block.split(",") if n.strip()]
    # Generated forms follow the documentation of their plain function.
    folder = Path(__file__).resolve().parents[1] / "src/generated"
    generated = "\n".join(p.read_text() for p in folder.glob("*.rs"))
    forms = set(re.findall(r"^pub fn (\w+)", generated, re.MULTILINE))
    return [n for n in names if n[:1].islower() and n not in forms]


def sections(text: str) -> dict[str, str]:
    """Map function header to its text, from the ### headers."""
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    return {parts[i].strip("` "): parts[i + 1] for i in range(1, len(parts), 2)}


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check that each function has a section with an In plain words paragraph."""
    secs = {norm(k): v for k, v in sections(text).items()}
    miss = [f"functions.md: no section for {n}" for n in names if norm(n) not in secs]
    bad = [n for n in names if norm(n) in secs and not PLAIN.search(secs[norm(n)])]
    return miss + [f"functions.md: no In plain words paragraph for {n}" for n in bad]


def check_page(name: str, text: str, ref: dict[str, str], names: list[str]) -> list[str]:
    """Check one page with the user-page line; ref maps a function to its plain words."""
    body = text.partition("\n## Technical notes")[0]
    errors = [f"{name}: banned text '{b}'" for b in BANNED if b in body]
    errors += registry_absence_errors(name, text)
    if LANGUAGES not in text and not (name == "README.md" and OLD_LANGUAGES in text):
        errors += [f"{name}: Languages line is missing or changed"]
    if FOOTER not in text:
        errors += [f"{name}: footer is missing or changed"]
    if Path(name).name not in NO_NOTES and "## Release notes" not in text:
        errors += [f"{name}: ## Release notes is missing"]
    return errors + check_names(name, body, ref, names)


def omitted_names(body: str) -> set[str]:
    """Names that a Not in this language line leaves out."""
    lines = [x for x in body.splitlines() if x.startswith("Not in this language:")]
    return {norm(x.strip(" `.")) for ln in lines for x in ln.split(":", 1)[1].split(",")}


def check_names(name: str, body: str, ref: dict[str, str], names: list[str]) -> list[str]:
    """Check the plain words of each documented function and the omitted ones."""
    errors: list[str] = []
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
    """Check each user page under root; a full page must name every function of ref."""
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
            if rel in FULL_PAGES:
                use = list(ref)
            errors += check_page(rel, text, ref, use)
    return errors


def run(root: Path) -> list[str]:
    """Return the faults of all pages under root."""
    names = root_functions((root / "src/lib.rs").read_text())
    fx = (root / "docs/pages/functions.md").read_text()
    plain = {norm(k): PLAIN.search(v) for k, v in sections(fx).items()}
    ref = {k: m.group(1).strip() for k, m in plain.items() if m}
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
    assert faults(page, NAMES) == ""
    assert "differ" in faults(page.replace("Two.", "Changed."), NAMES)
    other = page.replace("### baz", "### other")
    assert "no section" in faults(other, NAMES)
    assert faults(other + "Not in this language: Baz\n", NAMES) == ""
    assert "footer" in faults(page.replace("justanyone.com", "x"))
    assert "Languages" in faults(page.replace("**Languages:**", "L"))
    assert "Release notes" in faults(page.replace("## Release", "## R"))
    assert "banned" in faults(page + "see PLAN.md\n")
    assert registry_absence_errors("example.md", "The package is not on NuGet yet.") == [
        "example.md:1: package registry absence claim"
    ]
    assert not registry_absence_errors("example.md", "Install with `dotnet add package X`.\n")
    assert "no section for baz" in faults(page.replace("### baz", "### z") + "\n", NAMES)
    page = "## Release notes\n\n" + LANGUAGES + "\n\n" + FOOTER
    assert "no section for baz" in faults(page, NAMES)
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
        assert not run(r), run(r)
        (r / "csharp").mkdir()
        full = f"## Release notes\n{GOOD}\n{LANGUAGES}\n\n{FOOTER}\n"
        (r / "csharp/README.md").write_text(full)
        assert not run(r), run(r)
        (r / "csharp/README.md").write_text(full.replace("### baz", "### other"))
        assert "no section for baz" in " ".join(run(r))
        other = full.replace("### baz", "### other")
        (r / "csharp/README.md").write_text(other + "\nNot in this language: `baz`.\n")
        assert not run(r), run(r)
        bare = "## Release notes\n\n" + LANGUAGES + "\n\n" + FOOTER + "\n"
        (r / "csharp/README.md").write_text(bare)
        assert "no section for baz" in " ".join(run(r))
        (r / "csharp/README.md").unlink()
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
