# Copyright (c) 2026 Kevin J. Rice
"""Checks of the PyPI page: its sections, its functions, its examples, its links and the metadata."""

from __future__ import annotations

import re
import runpy
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import pytest

DESCRIPTION_LIMIT = 120
PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
STUB = (PYTHON / "pyrmathacoustics" / "__init__.pyi").read_text(encoding="utf-8")
PROJECT = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]
SECTIONS = ["Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy"]
SECTIONS += ["Release notes", "Help"]
FIELDS = ["**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**"]
FIELDS += ["**Example:**", "**Method:**"]
EXAMPLE = re.compile(r"```python\n((?:(?!```).)*)```\n\s*This prints:\n\s*```text\n((?:(?!```).)*)```", re.DOTALL)


def require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def test_sections_come_in_the_order_of_the_page() -> None:
    """The page starts with the title and has the sections in order."""
    require(README.startswith("# pyrmathacoustics\n"), "wrong first line")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    require(headings == SECTIONS, f"headings = {headings}")
    require("pip install pyrmathacoustics" in README, "no pip command")
    require("<!-- user-page -->" in README, "no user-page line")


def test_each_function_has_a_full_section() -> None:
    """Each public function of the stub has a section with all its fields."""
    names = [n for n in re.findall(r"^def (\w+)\(", STUB, re.MULTILINE) if not n.endswith("_f32")]
    require(len(names) >= 63, f"only {len(names)} functions in the stub")
    parts = dict(re.findall(r"^### `(\w+)`\n(.*?)(?=^### |^## )", README, re.MULTILINE | re.DOTALL))
    for name in names:
        require(name in parts, f"no section for {name}")
        for field in FIELDS:
            require(field in parts[name], f"{name}: no {field}")
        require(f"def {name}(" in parts[name], f"{name}: no signature")
        require(f"[`{name}`](#{name})" in README, f"{name}: not in the index")
        if f"def {name}_f32(" in STUB:
            require(f"`{name}_f32`" in parts[name], f"{name}: no _f32 form")


def test_every_example_prints_the_output_of_the_page(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Each Python block that has an output block runs and prints that output."""
    found = EXAMPLE.findall(README)
    require(len(found) >= 60, f"only {len(found)} examples")
    for number, (code, expected) in enumerate(found):
        script = tmp_path / f"example_{number}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script), run_name="__main__")
        printed = capsys.readouterr().out
        require(printed == expected, f"printed {printed!r}, page has {expected!r}")


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """The metadata takes the page from the file and has the links, keywords and classifiers."""
    require(PROJECT["readme"] == "README.md", f"readme = {PROJECT['readme']!r}")
    keys = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    require(keys <= set(PROJECT["urls"]), f"urls = {sorted(PROJECT['urls'])}")
    require(len(PROJECT["description"]) <= DESCRIPTION_LIMIT, "description is too long")
    require(len(PROJECT["keywords"]) >= 5, "too few keywords")
    require(not any(c.startswith("License ::") for c in PROJECT["classifiers"]), "licence classifier")


def test_links_are_absolute_and_no_work_text_remains() -> None:
    """Each link is absolute or in the page, and no repository work text is in the page."""
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    require(links, "no link")
    relative = [link for link in links if not link.startswith(("https://", "#"))]
    require(not relative, f"links without https: {relative}")
    anchors = set(re.findall(r"^### `(\w+)`", README, re.MULTILINE))
    for link in links:
        if link.startswith("#"):
            require(link[1:] in anchors, f"no section for {link}")
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes layer", "pyo3"):
        require(word not in README, f"{word!r} is in the README")
