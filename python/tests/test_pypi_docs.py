# Copyright (c) 2026 Kevin J. Rice
"""Checks of the documents that the PyPI sidebar links: files, links, URLs and examples."""

from __future__ import annotations

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-acoustics/blob/main/"
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
EXAMPLE_DOCS = (DOCS[0], DOCS[2])
URLS = {
    "Install": DOCS[0],
    "Wheels": DOCS[1],
    "Python notes": DOCS[2],
    "Changelog": "CHANGELOG.md",
}


def require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def read(name: str) -> str:
    """Return the text of a file of the repository."""
    return (ROOT / name).read_text(encoding="utf-8")


def blocks(name: str) -> list[str]:
    """Return the Python blocks of a document that must run."""
    found = re.findall(r"^```python\n(.*?)^```$", read(name), re.MULTILINE | re.DOTALL)
    return [code for code in found if code.split("\n", 1)[0] != "# not run"]


@pytest.mark.parametrize("name", DOCS)
def test_document_has_a_title_and_good_links(name: str) -> None:
    """The document starts with a title and each relative link names a file."""
    text = read(name)
    require(text.startswith("# "), f"{name}: no title")
    for link in re.findall(r"\]\(\s*([^)\s]+)", text):
        if link.startswith(("https://", "#")):
            continue
        target = (ROOT / name).parent / link.split("#")[0]
        require(target.is_file(), f"{name}: broken link {link}")


@pytest.mark.parametrize("name", DOCS)
def test_document_has_no_repository_work_text(name: str) -> None:
    """The document names no work branch, no work role and no placeholder path."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(word not in read(name), f"{name}: {word!r}")


def test_urls_and_readme_links() -> None:
    """The metadata and the PyPI page link the documents on the main branch."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    for key, name in URLS.items():
        require(urls.get(key) == BASE + name, f"urls[{key!r}] = {urls.get(key)!r}")
        require((ROOT / name).is_file(), f"no file {name}")
    readme = read("python/README.md")
    for name in DOCS:
        require(f"]({BASE}{name})" in readme, f"README does not link {name}")


@pytest.mark.parametrize("name", EXAMPLE_DOCS)
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Each Python block runs alone without an error."""
    codes = blocks(name)
    require(codes, f"{name}: no Python block")
    for number, code in enumerate(codes):
        script = tmp_path / f"block_{number}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script), run_name="__main__")
