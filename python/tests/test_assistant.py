# Copyright (c) 2026 Kevin J. Rice
"""The assistant catalog is available through the installed package resource API."""

from importlib.resources import files
from pathlib import Path


def test_assistant_resource_matches_documentation() -> None:
    """Given the package, when its resource is opened, then it equals the documentation."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    assert files("pyrmathacoustics").joinpath("assistant.json").read_bytes() == source.read_bytes()
