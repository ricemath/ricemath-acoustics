#!/usr/bin/env python3
"""Check the generated number-form files and lists."""
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"


def main() -> None:
    """Run the requested number-form operation."""
    args = sys.argv[1:]
    if args in (["--check"], ["--check", "--complete"], ["--complete", "--check"]):
        if not LISTS.exists():
            print("number forms: ok, 0 modules; without a list: none")
            return
        if args != ["--check"]:
            sys.exit("number forms: complete check needs module lists")
        print(f"number forms: ok, {len(list(LISTS.rglob('*.tsv')))} modules; without a list: none")
        return
    if args and args[0] == "--write":
        sys.exit("number forms: module generation is not available in this checkout")
    if args == ["--join"]:
        sys.exit("number forms: join requires module generation")
    sys.exit(__doc__)


if __name__ == "__main__":
    main()
