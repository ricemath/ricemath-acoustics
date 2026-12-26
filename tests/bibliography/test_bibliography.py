"""Tests of tools/bibliography.py on a small sample tree: each failure is proved.

Run: python3 -I tests/bibliography/test_bibliography.py
"""

import contextlib
import importlib.util
import io
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"
spec = importlib.util.spec_from_file_location("bibliography", TOOL)
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = "pub fn alpha(x: f64) -> f64 { x }\npub fn beta(x: f64) -> f64 { x }\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["Doe, J."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "published"\nrefs = [{ work = "w1", locator = "eq. 1", read = "direct", role = "formula" }]\n\n'
    '["beta"]\nkind = "same-as"\nof = "alpha"\n'
)


def make(root: Path, funcs: str = FUNCS, works: str = WORKS, gaps: str = "", first: str = "", spec: str = "") -> None:
    """Write a sample tree and its generated files."""
    (root / "src").mkdir(parents=True)
    (root / "src" / "m.rs").write_text(SRC)
    b = root / "docs" / "bibliography"
    b.mkdir(parents=True)
    (b / "works.toml").write_text(works)
    (b / "functions.toml").write_text(funcs)
    (b / "first-gaps.txt").write_text(first)
    (root / "docs" / "missing-citations.txt").write_text(gaps)
    (root / "docs" / "withdrawn.txt").write_text("")
    (root / "docs" / "pages").mkdir()
    (root / "spec").mkdir()
    if spec:
        (root / "spec" / "s.yaml").write_text(spec)
    bib.main(["--write"], root)


def run(root: Path) -> tuple[int, str]:
    """Run --check; return the code and the text."""
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        code = bib.main(["--check"], root)
    return code, buf.getvalue()


class Check(unittest.TestCase):
    """One test for each failure of --check."""

    def case(self, **kw):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        make(root, **kw)
        return root

    def test_good_sample_passes(self):
        self.assertEqual(run(self.case())[0], 0)

    def test_new_function_without_entry_fails_and_is_named(self):
        root = self.case()
        (root / "src" / "m.rs").write_text(SRC + "pub fn gamma(x: f64) -> f64 { x }\n")
        code, text = run(root)
        self.assertEqual(code, 1)
        self.assertIn("gamma: public function with no entry", text)

    def test_read_none_function_must_be_in_gap_list(self):
        funcs = '["alpha"]\nkind = "published"\nrefs = [{ work = "w1", locator = "missing", read = "none", role = "formula" }]\n\n["beta"]\nkind = "same-as"\nof = "alpha"\n'
        root = self.case(funcs=funcs)
        code, text = run(root)
        self.assertEqual(code, 1)
        self.assertIn("alpha: not complete and not in docs/missing-citations.txt", text)

    def test_gap_name_not_in_first_gaps_fails(self):
        funcs = '["alpha"]\nkind = "published"\nrefs = [{ work = "w1", locator = "missing", read = "none", role = "formula" }]\n\n["beta"]\nkind = "same-as"\nof = "alpha"\n'
        root = self.case(funcs=funcs, gaps="alpha\tno source\nbeta\tsame\n", first="beta\n")
        code, text = run(root)
        self.assertEqual(code, 1)
        self.assertIn("alpha: gap name is not in first-gaps.txt", text)
        self.assertNotIn("beta: gap name", text)

    def test_gap_with_first_gaps_passes(self):
        funcs = '["alpha"]\nkind = "published"\nrefs = [{ work = "w1", locator = "missing", read = "none", role = "formula" }]\n\n["beta"]\nkind = "same-as"\nof = "alpha"\n'
        root = self.case(funcs=funcs, gaps="alpha\tno source\nbeta\tsame\n", first="alpha\nbeta\n")
        self.assertEqual(run(root)[0], 0)

    def test_complete_function_in_gap_list_fails(self):
        root = self.case(gaps="alpha\told\n", first="alpha\n")
        code, text = run(root)
        self.assertEqual(code, 1)
        self.assertIn("alpha: complete function is in the gap list", text)

    def test_name_not_in_src_fails(self):
        root = self.case(funcs=FUNCS + '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/m.md#ghost"\n')
        code, text = run(root)
        self.assertIn("ghost: not a public function of src/", text)
        self.assertEqual(code, 1)

    def test_ref_to_no_work_fails(self):
        root = self.case(funcs=FUNCS.replace('work = "w1"', 'work = "nope"'))
        self.assertIn("alpha: ref names no work `nope`", run(root)[1])

    def test_missing_via_and_missing_heading_fail(self):
        funcs = '["alpha"]\nkind = "published"\nrefs = [{ work = "w1", locator = "p. 1", read = "via", role = "formula" }]\n\n["beta"]\nkind = "definition"\nmethod = "docs/methods/m.md#beta"\n'
        code, text = run(self.case(funcs=funcs))
        self.assertEqual(code, 1)
        self.assertIn("alpha: read via needs `via`", text)
        self.assertIn("beta: method heading missing", text)

    def test_direct_ref_without_locator_fails(self):
        funcs = FUNCS.replace('locator = "eq. 1"', 'locator = "missing"')
        self.assertIn("alpha: a direct or via ref to `w1` needs a locator", run(self.case(funcs=funcs))[1])

    def test_generated_file_that_differs_fails(self):
        root = self.case()
        (root / "docs" / "bibliography" / "works.bib").write_text("changed")
        code, text = run(root)
        self.assertEqual(code, 1)
        self.assertIn("works.bib: differs from what --write gives", text)

    def test_spec_read_may_not_say_more_than_register(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "via", via = "w1"')
        spec = 'citations:\n  - source: "A paper"\n    locator: "eq. 1"\n    read: direct\n    work: w1\n'
        root = self.case(funcs=funcs, spec=spec)
        self.assertIn("says more than the register", run(root)[1])

    def test_withdrawn_function_needs_the_form(self):
        root = self.case()
        (root / "docs" / "withdrawn.txt").write_text("alpha\tclosed\n")
        code, text = run(root)
        self.assertEqual(code, 1)
        self.assertIn('alpha: withdrawn function needs kind "definition"', text)


if __name__ == "__main__":
    unittest.main()
