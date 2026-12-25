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
MIN_EXAMPLES = 65
PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
PROJECT = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))[
    "project"
]


def require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def blocks() -> list[tuple[str, str]]:
    """Every fenced block of the page, as (language, text), in page order."""
    return re.findall(r"^```(\w+)\n(.*?)^```$", README, re.DOTALL | re.MULTILINE)


def test_every_example_prints_the_output_on_the_page(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Each Python block prints the text of the block after it."""
    found = blocks()
    count = 0
    for number, (language, code) in enumerate(found):
        if language != "python":
            continue
        following = found[number + 1] if number + 1 < len(found) else ("", "")
        require(
            following[0] == "text",
            f"python block {number} has no output block: {code!r}",
        )
        script = tmp_path / f"example_{number}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script), run_name="__main__")
        printed = capsys.readouterr().out
        require(
            printed == following[1],
            f"printed {printed!r}, page has {following[1]!r}",
        )
        count += 1
    require(count >= MIN_EXAMPLES, f"only {count} examples")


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
    wanted = ["Install", "Quick start", "Functions", "Numbers with a known spread"]
    wanted += ["Errors", "Number types"]
    wanted += ["Accuracy", "Release notes", "Help"]
    require(headings == wanted, f"headings = {headings}")
    require("pip install pyrmathacoustics" in README, "no pip command")
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    require(links, "no link")
    relative = [link for link in links if not link.startswith(("https://", "#"))]
    require(not relative, f"links without https: {relative}")
    for name in re.findall(r"^### `(\w+)`$", README, re.MULTILINE):
        require(f"](#{name})" in README, f"no index link for {name}")
    require(
        README.rstrip().endswith("<!-- user-page -->"),
        "footer is not the end of the page",
    )
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(word not in README, f"{word!r} is in the README")
