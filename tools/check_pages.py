#!/usr/bin/env python3
"""Check the user pages: function sections, plain words, Languages line, footer, banned text."""
import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-acoustics/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
    ("R (under construction)", U + "r"), ("Perl", B + "docs/perl.md"),
    ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave (under construction)", U + "matlab"),
    ("C# and .NET (under construction)", U + "csharp"), ("Excel (under construction)", U + "excel"),
    ("PHP (under construction)", U + "php"), ("Swift (under construction)", U + "swift"),
    ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
NO_NOTES = ("functions.md", "under-construction.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*\n*([^\n]+)")


def norm(name):
    name = name.replace("_", "").lower()
    return name[3:] if name.startswith("new") and len(name) > 3 else name


def root_functions(lib):
    """Names re-exported as functions at the crate root (lower-case, from `pub use`)."""
    names = []
    for block in re.findall(r"^pub use [\w:]+::\{?([^;]*?)\};", lib, re.M | re.S):
        names += [n.strip() for n in block.split(",") if n.strip()]
    return [n for n in names if n[:1].islower()]


def sections(text):
    """Map function header to its text, from the ### headers."""
    parts = re.split(r"^### (.+)$", text, flags=re.M)
    return {parts[i].strip("` "): parts[i + 1] for i in range(1, len(parts), 2)}


def check_functions(text, names):
    errors = []
    secs = {norm(k): v for k, v in sections(text).items()}
    for n in names:
        sec = secs.get(norm(n))
        if sec is None:
            errors.append(f"functions.md: no section for {n}")
        elif not PLAIN.search(sec):
            errors.append(f"functions.md: no In plain words paragraph for {n}")
    return errors


def check_page(name, text, ref, names):
    """Check one page that has the user-page line; ref maps function to its plain words."""
    errors = []
    body, _, tech = text.partition("\n## Technical notes")
    if LANGUAGES not in text:
        errors.append(f"{name}: Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{name}: footer is missing or changed")
    if Path(name).name not in NO_NOTES and "## Release notes" not in text:
        errors.append(f"{name}: ## Release notes is missing")
    for b in BANNED:
        if b in body:
            errors.append(f"{name}: banned text '{b}'")
    omitted = set()
    for line in body.splitlines():
        if line.startswith("Not in this language:"):
            omitted |= {norm(x.strip(" `.")) for x in line.split(":", 1)[1].split(",")}
    secs = {norm(k): v for k, v in sections(body).items()}
    for n in names:
        key = norm(n)
        if key in secs:
            m = PLAIN.search(secs[key])
            if not m or m.group(1).strip() != ref[key]:
                errors.append(f"{name}: plain words of {n} differ from functions.md")
        elif key not in omitted:
            errors.append(f"{name}: no section for {n} and no Not in this language line")
    return errors


def run(root):
    root = Path(root)
    names = root_functions((root / "src/lib.rs").read_text())
    fx = (root / "docs/pages/functions.md").read_text()
    errors = check_functions(fx, names)
    ref = {}
    for k, v in sections(fx).items():
        m = PLAIN.search(v)
        if m:
            ref[norm(k)] = m.group(1).strip()
    seen = set()
    for pat in PAGES:
        for p in sorted(root.glob(pat)):
            rel = p.relative_to(root).as_posix()
            if rel in seen or not p.is_file():
                continue
            seen.add(rel)
            text = p.read_text()
            if MARK in text:
                documented = [n for n in names if rel != "docs/pages/functions.md"]
                if re.search(r"^### ", text, re.M) or "Not in this language:" in text:
                    errors += check_page(rel, text, ref, documented)
                else:
                    errors += check_page(rel, text, ref, [])
    return errors


def self_test():
    import tempfile
    lib = "pub use a::{foo_bar, baz};\npub use types::{Band};\n"
    assert root_functions(lib) == ["foo_bar", "baz"], root_functions(lib)
    assert norm("NewFooBar") == norm("foo_bar") == norm("fooBar")
    good = "### foo_bar\n\n**In plain words:** One.\n\n### baz\n\n**In plain words:** Two.\n"
    assert check_functions(good, ["foo_bar", "baz"]) == []
    assert check_functions("### baz\n**In plain words:** x\n", ["foo_bar", "baz"])
    assert check_functions("### foo_bar\n### baz\n**In plain words:** x\n", ["foo_bar", "baz"])
    ref = {"foobar": "One.", "baz": "Two."}
    page = ("## Release notes\n\n" + good + "\nNot in this language: x\n\n" + LANGUAGES + "\n\n" + FOOTER + "\n")
    assert check_page("p.md", page, ref, ["foo_bar", "baz"]) == []
    bad = page.replace("**In plain words:** Two.", "**In plain words:** Changed.")
    assert any("differ" in e for e in check_page("p.md", bad, ref, ["foo_bar", "baz"]))
    assert any("no section" in e for e in check_page("p.md", page.replace("### baz", "### other"), ref, ["foo_bar", "baz"]))
    assert check_page("p.md", page.replace("### baz", "### other") + "Not in this language: Baz\n", ref, ["foo_bar", "baz"]) == []
    assert any("footer" in e for e in check_page("p.md", page.replace("justanyone.com", "x"), ref, []))
    assert any("Languages" in e for e in check_page("p.md", page.replace("**Languages:**", "Langs"), ref, []))
    assert any("Release notes" in e for e in check_page("p.md", page.replace("## Release notes", "## Notes"), ref, []))
    assert any("banned" in e for e in check_page("p.md", page + "see PLAN.md\n", ref, []))
    assert check_page("p.md", page + "\n## Technical notes\nPLAN.md\n", ref, []) == []
    assert check_page("functions.md", page.replace("## Release notes", "## N"), ref, []) == []
    with tempfile.TemporaryDirectory() as d:
        r = Path(d)
        (r / "src").mkdir()
        (r / "docs/pages").mkdir(parents=True)
        (r / "src/lib.rs").write_text(lib)
        (r / "docs/pages/functions.md").write_text(good + "\n" + LANGUAGES + "\n\n" + FOOTER + "\n")
        assert run(r) == [], run(r)
        (r / "docs/pages/functions.md").write_text("### foo_bar\n")
        assert run(r)
    print("check_pages self-test ok")


def main():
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
