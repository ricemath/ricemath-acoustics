# Exact fractions round once; cited marks measured values, exact-ok marks limits or constant tables.
"""Check Rust decimal tokens without interpreting comments, strings or test modules."""

import sys


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for non-exact decimal literals in Rust text."""
    return []


def self_test() -> None:
    """Require rejection of a rounded fraction before implementing the scanner."""
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("fn f() {\n0.3333333333333333;\n}", "case.rs") != [expected]:
        sys.exit("self-test: rounded fraction was not rejected")


if __name__ == "__main__":
    self_test()
