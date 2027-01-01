"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists the functions that language has not written yet.
The lists only become shorter: --write updates changed languages and removes empty lists.
When the folder does not exist, --write creates it with the current gaps.
--exports compares the header with the names in the compiled C library.
"""

import re
import subprocess
import sys
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path
from shutil import which
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Read validated gap lists, one file for each language."""
    if path.with_suffix(".txt").exists():
        message = (
            "tools/language_gaps.txt is obsolete: take the version of the base "
            "(when absent, git rm tools/language_gaps.txt), then run "
            "python3 -I tools/check_language_functions.py --write; never join both sides"
        )
        raise ValueError(message)
    gaps: set[tuple[str, str]] = set()
    if not path.exists():
        return gaps
    for file in sorted(path.iterdir()):
        if file.suffix != ".txt" or file.stem not in LANGUAGES or not file.is_file():
            message = f"{file.name}: unknown language gap file"
            raise ValueError(message)
        lines = file.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0] != GAP_HEADER.rstrip("\n"):
            message = f"{file.name}: missing language gap header"
            raise ValueError(message)
        names = lines[1:]
        if names != sorted(set(names)) or any(not WORD.fullmatch(n) for n in names):
            message = f"{file.name}: expected sorted, unique function names, one per line"
            raise ValueError(message)
        gaps |= {(file.stem, name) for name in names}
    return gaps


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Update only changed language lists; existing lists only become shorter."""
    before = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= before
    path.mkdir(parents=True, exist_ok=True)
    languages = {x for x, _ in before | now} | {file.stem for file in path.iterdir()}
    for language in sorted(languages):
        old = {n for x, n in before if x == language}
        new = {n for x, n in now if x == language}
        file = path / f"{language}.txt"
        if not new:
            file.unlink(missing_ok=True)
        elif old != new:
            file.write_text(GAP_HEADER + "".join(n + "\n" for n in sorted(new)), encoding="utf-8")


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    gap_self_test()
    return out


def gap_self_test() -> None:
    """Given two languages, check isolated, shrinking gap files and strict validation."""
    with TemporaryDirectory() as folder:
        root = Path(folder)
        path = root / GAPS
        pairs = {("go", "alpha"), ("java", "alpha"), ("go", "beta")}
        write_gaps(path, pairs, [])
        assert read_gaps(path) == pairs
        assert sorted(p.name for p in path.iterdir()) == ["go.txt", "java.txt"]
        assert (path / "go.txt").read_text().splitlines()[1:] == ["alpha", "beta"]
        java = path / "java.txt"
        before = java.read_bytes(), java.stat().st_mtime_ns
        remaining = pairs - {("go", "alpha")}
        assert "go: alpha is there: run --write" in check(remaining, [], pairs)
        write_gaps(path, remaining | {("go", "new"), ("ada", "new")}, [])
        assert read_gaps(path) == remaining
        assert (java.read_bytes(), java.stat().st_mtime_ns) == before
        go = path / "go.txt"
        before_go = go.read_bytes(), go.stat().st_mtime_ns
        write_gaps(path, remaining, [])
        assert (go.read_bytes(), go.stat().st_mtime_ns) == before_go
        write_gaps(path, {("go", "beta")}, [])
        assert not java.exists()
        write_gaps(path, remaining, [])
        assert not java.exists()  # An absent file must not reintroduce a removed gap.
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        write_gaps(path, pairs, [])
        assert not list(path.iterdir())
        (path / "go.txt").write_text(GAP_HEADER, encoding="utf-8")
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        assert "go: new is absent" in check({("go", "new")}, [], read_gaps(path))
        invalid_gap_self_test(path)
        path.rmdir()
        write_gaps(path, pairs, [("go", "*", "provided by the caller")])
        assert read_gaps(path) == {("java", "alpha")}
        gap_merge_self_test(root)


def invalid_gap_self_test(path: Path) -> None:
    """Given an unknown file or the old list, both reading and writing must fail."""
    for name, contents in (
        ("unknown.txt", GAP_HEADER + "alpha\n"),
        ("go.csv", GAP_HEADER + "alpha\n"),
        ("go.txt", "alpha\n"),
        ("go.txt", GAP_HEADER + "alpha\nalpha\n"),
        ("go.txt", GAP_HEADER + "beta\nalpha\n"),
        ("go.txt", GAP_HEADER + "alpha: java\n"),
    ):
        bad = path / name
        bad.write_text(contents, encoding="utf-8")
        for action in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
            try:
                action()
            except ValueError:
                pass
            else:
                message = f"accepted invalid gap file: {name}"
                raise AssertionError(message)
        bad.unlink()
    legacy = path.with_suffix(".txt")
    legacy.write_text("alpha: go\n", encoding="utf-8")
    for action in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
        try:
            action()
        except ValueError as error:
            message = str(error)
        else:
            message = "accepted the old gap list"
            raise AssertionError(message)
        assert "git rm tools/language_gaps.txt" in message
        assert "python3 -I tools/check_language_functions.py --write" in message
    legacy.unlink()


def gap_merge_self_test(root: Path) -> None:
    """Given independent language completions, Git merges both gap removals cleanly."""
    if which("git") is None:
        print("self-test: skipped gap merge: git is absent")
        return
    repo = root / "merge"
    repo.mkdir()

    def git(*args: str) -> str:
        """Run Git only inside the disposable self-test repository."""
        command = [
            "git",
            "-c",
            "user.name=Gap test",
            "-c",
            "user.email=gap@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
            *args,
        ]
        return vars(subprocess)["run"](
            command,
            cwd=repo,
            capture_output=True,
            text=True,
            check=True,
            timeout=10,
        ).stdout.strip()

    git("init", "-q")
    path = repo / GAPS
    pairs = {("go", "alpha"), ("java", "alpha"), ("go", "beta"), ("java", "beta")}
    write_gaps(path, pairs, [])
    git("add", ".")
    git("commit", "-qm", "Initial gaps")
    base = git("rev-parse", "HEAD")
    git("checkout", "-qb", "first", base)
    write_gaps(path, pairs - {("go", "alpha")}, [])
    git("add", ".")
    git("commit", "-qm", "Complete Go alpha")
    git("checkout", "-qb", "second", base)
    write_gaps(path, pairs - {("java", "alpha")}, [])
    git("add", ".")
    git("commit", "-qm", "Complete Java alpha")
    git("merge", "--no-edit", "first")
    assert read_gaps(path) == {("go", "beta"), ("java", "beta")}


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    command = ["nm", "--dynamic", "--defined-only", "--format=posix", library]
    done = vars(subprocess)["run"](command, capture_output=True, text=True, check=True)
    there = {x.split()[0] for x in done.stdout.splitlines() if x.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        try:
            if mode == "--write":
                write_gaps(gap_file, lost, rows)
            errors = check(lost, rows, read_gaps(gap_file))
        except ValueError as error:
            sys.exit(str(error))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
