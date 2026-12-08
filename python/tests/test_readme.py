# Copyright (c) 2026 Kevin J. Rice
"""Checks of the PyPI page: the example of `python/README.md`, its links and the metadata."""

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
PROJECT = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]


def require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def test_example_prints_the_output_of_the_readme(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """The first Python block prints the text of the block after it."""
    match = re.search(r"```python\n(.*?)```\n.*?```text\n(.*?)```", README, re.DOTALL)
    if match is None:
        message = "no python block with an output block"
        raise AssertionError(message)
    code, expected = match.groups()
    require(code == README.split("```python\n")[1].split("```")[0], "not the first python block")
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script), run_name="__main__")
    printed = capsys.readouterr().out
    require(printed == expected, f"printed {printed!r}, README has {expected!r}")


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """The metadata takes the page from the file and has the four links."""
    require(PROJECT["readme"] == "README.md", f"readme = {PROJECT['readme']!r}")
    keys = {"Homepage", "Documentation", "Repository", "Issues"}
    require(keys <= set(PROJECT["urls"]), f"urls = {sorted(PROJECT['urls'])}")
    require(len(PROJECT["description"]) <= DESCRIPTION_LIMIT, "description is too long")


def test_readme_text() -> None:
    """The sections are present, each link is absolute and no repository work text remains."""
    require(README.startswith("# pyrmathacoustics\n"), "wrong first line")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    wanted = ["Install", "Example", "What you can calculate", "Errors and number types"]
    wanted += ["Accuracy", "Rust core", "Licence"]
    require(headings == wanted, f"headings = {headings}")
    require("pip install pyrmathacoustics" in README, "no pip command")
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    require(links, "no link")
    relative = [link for link in links if not link.startswith("https://")]
    require(not relative, f"links without https: {relative}")
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(word not in README, f"{word!r} is in the README")
