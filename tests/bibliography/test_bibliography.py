"""Tests of tools/bibliography.py on a small sample tree: each failure is proved.

Run: python3 -I tests/bibliography/test_bibliography.py
"""

import contextlib
import importlib.util
import io
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"
_SPEC = importlib.util.spec_from_file_location("bibliography", TOOL)
assert _SPEC is not None
assert _SPEC.loader is not None
bib = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(bib)

SRC = "pub fn alpha(x: f64) -> f64 { x }\npub fn beta(x: f64) -> f64 { x }\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["Doe, J."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
ALPHA = 'refs = [{{ work = "w1", locator = "{loc}", read = "{read}", role = "formula" }}]'
BETA = '["beta"]\nkind = "same-as"\nof = "alpha"\n'


def alpha(loc: str = "eq. 1", read: str = "direct", work: str = "w1") -> str:
    """Return the entry of alpha."""
    ref = ALPHA.format(loc=loc, read=read).replace("w1", work)
    return f'["alpha"]\nkind = "published"\n{ref}\n\n'


def make(root: Path, funcs: str, **kw: str) -> None:
    """Write a sample tree and its generated files."""
    (root / "src").mkdir(parents=True)
    (root / "src" / "m.rs").write_text(SRC)
    b = root / "docs" / "bibliography"
    b.mkdir(parents=True)
    (b / "works.toml").write_text(WORKS)
    (b / "functions.toml").write_text(funcs)
    (b / "first-gaps.txt").write_text(kw.get("first", ""))
    (root / "docs" / "missing-citations.txt").write_text(kw.get("gaps", ""))
    (root / "docs" / "withdrawn.txt").write_text(kw.get("withdrawn", ""))
    (root / "docs" / "pages").mkdir()
    (root / "spec").mkdir()
    if "spec" in kw:
        (root / "spec" / "s.yaml").write_text(kw["spec"])
    bib.main(["--write"], root)


def run(funcs: str = "", edit: Callable[[Path], None] | None = None, **kw: str) -> tuple[int, str]:
    """Make a tree, apply edit, run --check; return the code and the text."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        make(root, funcs or alpha() + BETA, **kw)
        if edit:
            edit(root)
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = bib.main(["--check"], root)
    return code, buf.getvalue()


def test_good_sample_passes() -> None:
    """A complete sample passes."""
    assert run()[0] == 0


def test_new_function_without_entry_fails_and_is_named() -> None:
    """Given a new public function with no entry, the check fails and names it."""

    def edit(root: Path) -> None:
        (root / "src" / "m.rs").write_text(SRC + "pub fn gamma(x: f64) -> f64 { x }\n")

    code, text = run(edit=edit)
    assert code == 1
    assert "gamma: public function with no entry" in text


def test_generated_forms_inherit_the_plain_citation() -> None:
    """Given generated forms, when checking citations, then only plain functions need entries."""

    def edit(root: Path) -> None:
        folder = root / "src" / "generated"
        folder.mkdir()
        (folder / "m.rs").write_text(
            "pub fn alpha_f32(x: f32) -> f32 { x }\n"
            "pub fn alpha_ratio(x: i32) -> f64 { f64::from(x) }\n"
        )

    assert run(edit=edit)[0] == 0


def test_handwritten_form_still_needs_its_own_citation() -> None:
    """Given a handwritten form, when it has no entry, then the check still rejects it."""

    def edit(root: Path) -> None:
        (root / "src" / "m.rs").write_text(SRC + "pub fn alpha_ratio(x: f64) -> f64 { x }\n")

    code, text = run(edit=edit)
    assert code == 1
    assert "alpha_ratio: public function with no entry" in text


def test_read_none_function_must_be_in_gap_list() -> None:
    """Given a read-none function that is not in the gap list, the check fails."""
    code, text = run(alpha("missing", "none") + BETA)
    assert code == 1
    assert "alpha: not complete and not in docs/missing-citations.txt" in text


def test_gap_name_not_in_first_gaps_fails() -> None:
    """Given a gap name that is not in first-gaps.txt, the check fails."""
    funcs = alpha("missing", "none") + BETA
    code, text = run(funcs, gaps="alpha\tno source\nbeta\tsame\n", first="beta\n")
    assert code == 1
    assert "alpha: gap name is not in first-gaps.txt" in text
    assert "beta: gap name" not in text


def test_gap_with_first_gaps_passes() -> None:
    """Given gap names in first-gaps.txt, the check passes."""
    funcs = alpha("missing", "none") + BETA
    assert run(funcs, gaps="alpha\tno source\nbeta\tsame\n", first="alpha\nbeta\n")[0] == 0


def test_complete_function_in_gap_list_fails() -> None:
    """Given a complete function in the gap list, the check fails."""
    code, text = run(gaps="alpha\told\n", first="alpha\n")
    assert code == 1
    assert "alpha: complete function is in the gap list" in text


def test_name_not_in_src_fails() -> None:
    """Given an entry for a name that src/ lacks, the check fails."""
    ghost = '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#ghost"\n'
    text = run(alpha() + BETA + ghost)[1]
    assert "ghost: not a public function of src/" in text


def test_ref_to_no_work_fails() -> None:
    """Given a ref that names no work, the check fails."""
    assert "alpha: ref names no work `nope`" in run(alpha(work="nope") + BETA)[1]


def test_missing_via_and_missing_heading_fail() -> None:
    """Given read via with no via key and a missing heading, the check fails."""
    beta = '["beta"]\nkind = "definition"\nmethod = "docs/methods/m.md#beta"\n'
    code, text = run(alpha("p. 1", "via") + beta)
    assert code == 1
    assert "alpha: read via needs `via`" in text
    assert "beta: method heading missing" in text


def test_direct_ref_without_locator_fails() -> None:
    """Given a direct ref with no locator, the check fails."""
    text = run(alpha("missing", "direct") + BETA)[1]
    assert "alpha: a direct or via ref to `w1` needs a locator" in text


def test_generated_file_that_differs_fails() -> None:
    """Given a doc comment that was changed by hand, the check fails."""

    def edit(root: Path) -> None:
        path = root / "src" / "m.rs"
        path.write_text(path.read_text().replace("/// ", "/// x ", 1))

    code, text = run(edit=edit)
    assert code == 1
    assert "m.rs: differs from what --write gives" in text


def test_made_files_are_written_not_compared() -> None:
    """Given a changed works.bib, the check passes and writes the file again."""

    def edit(root: Path) -> None:
        (root / "docs" / "bibliography" / "works.bib").write_text("changed")

    code, _ = run(edit=edit)
    assert code == 0


def test_spec_read_may_not_say_more_than_register() -> None:
    """Given a spec read that is stronger than the register, the check fails."""
    funcs = alpha("eq. 1", "via").replace("}]", ', via = "w1" }]') + BETA
    spec = 'citations:\n  - source: "A paper"\n    read: direct\n    work: w1\n'
    assert "says more than the register" in run(funcs, spec=spec)[1]


def test_withdrawn_function_needs_the_form() -> None:
    """Given a withdrawn name with a wrong entry, the check fails."""
    code, text = run(withdrawn="alpha\tclosed\n")
    assert code == 1
    assert 'alpha: withdrawn function needs kind "definition"' in text


def main() -> int:
    """Run each test; return 1 when one fails."""
    failed = 0
    for name, fn in sorted(globals().items()):
        if name.startswith("test_") and callable(fn):
            try:
                fn()
            except AssertionError:
                failed += 1
                print(f"FAIL {name}")
    print(f"bibliography tests: {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
