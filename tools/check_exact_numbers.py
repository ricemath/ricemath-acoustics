# Exact fractions round once; cited marks measured values, exact-ok marks limits or constant tables.
"""Check Rust decimal tokens without interpreting comments, strings or test modules."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = Path(__file__).resolve().parent.parent
SCOPE = Path("tools/exact_scope.txt")
DIGITS = r"[0-9][0-9_]*"
NUMBER = (
    r"0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?"
    rf"|{DIGITS}(?:\.(?:{DIGITS}|(?![.\w])))?"
    rf"(?:[eE][+-]?{DIGITS})?(?:_?(?:f32|f64|[iu](?:8|16|32|64|128|size)))?"
)
TOKEN = re.compile(
    r"(?P<test>^[ \t]*#\[cfg\(test\)\][ \t]*$)"
    r"|(?P<comment>//[^\n]*)"
    r"|(?P<block>/\*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<identifier>[^\W\d]\w*)"
    rf"|(?P<number>{NUMBER})"
    r"|(?P<range>\.\.=?)"
    r"|(?P<other>[\s\S])",
    re.MULTILINE,
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


class Token(NamedTuple):
    """A significant Rust token or line comment with its source line."""

    kind: str
    text: str
    line: int


def block_end(text: str, start: int) -> int:
    """Skip a Rust block comment, including nested block comments."""
    depth = 1
    cursor = start
    while depth:
        match = re.search(r"/\*|\*/", text[cursor:])
        if match is None:
            return len(text)
        cursor += match.end()
        depth += 1 if match[0] == "/*" else -1
    return cursor


def token_end(text: str, match: re.Match[str]) -> int:
    """Find the end of a token that can contain nested or raw text."""
    if match.lastgroup == "block":
        return block_end(text, match.end())
    if match.lastgroup == "raw":
        terminator = '"' + match["hashes"]
        end = text.find(terminator, match.end())
        return len(text) if end < 0 else end + len(terminator)
    return match.end()


def tokens(text: str) -> Iterator[Token]:
    """Yield code tokens and line comments, stopping at a test-module attribute."""
    cursor = 0
    line = 1
    while cursor < len(text):
        match = TOKEN.match(text, cursor)
        assert match is not None
        kind = match.lastgroup or "other"
        if kind == "test":
            return
        end = token_end(text, match)
        if kind != "block" and not match[0].isspace():
            yield Token(kind, match[0], line)
        line += text.count("\n", cursor, end)
        cursor = end


def decimal_is_exact(literal: str) -> bool:
    """Test the exact decimal value, without converting it to a binary float."""
    value = re.sub(r"_?f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def decimal_tokens(items: list[Token]) -> Iterator[Token]:
    """Select decimal literals while excluding integer tokens and tuple fields."""
    previous = ""
    for item in items:
        if item.kind == "comment":
            continue
        if (
            item.kind == "number"
            and previous != "."
            and not item.text.startswith(("0x", "0o", "0b"))
            and re.search(r"\.|[eE][+-]?[0-9]|f(?:32|64)$", item.text)
        ):
            yield item
        previous = item.text


def marked_lines(items: list[Token], path: str) -> tuple[set[int], list[str]]:
    """Apply marks only from the start of actual Rust line comments."""
    active: set[str] = set()
    allowed: set[int] = set()
    errors: list[str] = []
    for item in items:
        if active:
            allowed.add(item.line)
        if item.kind != "comment":
            continue
        comment = item.text[2:].strip()
        if comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
            continue
        match = MARK.fullmatch(comment)
        if match is None:
            continue
        if not match[3].strip():
            errors.append(f"{path}:{item.line}: mark {match[1]}{match[2] or ''}: needs text")
            continue
        allowed.add(item.line)
        if match[2]:
            active.add(match[1])
    return allowed, errors


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for non-exact decimal literals in Rust text."""
    items = list(tokens(text))
    allowed, errors = marked_lines(items, path)
    errors.extend(
        f"{path}:{item.line}: literal {item.text} is not exact; use a fraction or mark"
        for item in decimal_tokens(items)
        if item.line not in allowed and not decimal_is_exact(item.text)
    )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List the required accepted forms and lexical edge cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000; 0usize; 1_isize; 2u128",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* 0.1 /* nested 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "1.0;\n#[cfg(test)]\n0.3",
        "1.0;\n    #[cfg(test)]   \n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\x30'; '\\u{0030}'; b'0';",
        'br##"0.3 " 0.1"##; cr#"0.2"#;',
        '"escaped \\" 0.1"; "multiline\n0.3";',
        "0x1e3_u64 + 0o7_u8 + 0b1_usize; 1. + 2.f();",
        (
            "// cited-begin: source\n0.1\n// exact-ok-begin: table\n0.2\n"
            "// exact-ok-end\n0.3\n// cited-end"
        ),
    )


def failing_cases() -> tuple[str, ...]:
    """List the required refused forms and attempts to hide literals in code."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-end\n0.1",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-end\n0.1",
        "// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.1",
        "0.1; // cited:   ",
        "// exact-ok-begin:   ",
        '"// cited: fake"; 0.1',
        "/* // cited: fake */ 0.1",
        '"#[cfg(test)]";\n0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
        "'a'; 0.1",
        "fn f<'a>() { 0.1; }",
        "1..0.1",
        "1..=0.1",
        'r##"0.3"##; 0.1',
        '"0.3"; 0.1',
    )


def self_test() -> None:
    """Check every required form and verify a diagnostic's path, line and literal."""
    for text in passing_cases():
        errors = check_text(text, "case.rs")
        assert not errors, (text, errors)
    for text in failing_cases():
        assert check_text(text, "case.rs"), text
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "case.rs") == [expected]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check every nonempty scope entry, rejecting missing or unreadable files."""
    errors: list[str] = []
    for entry in (root / SCOPE).read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: scope path is not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run the in-memory tests or check the repository's declared scope."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
