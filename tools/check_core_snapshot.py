"""Check the vendored ricemath-core copy against its SNAPSHOT file.

Usage: tools/check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       tools/check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked
file is refused, and the message names the file. Python standard library only.
"""
import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def _read_expected(snap: Path) -> dict[str, str]:
    """Read the `file <sha256> <path>` lines of SNAPSHOT."""
    expected: dict[str, str] = {}
    with snap.open(encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                expected[parts[2]] = parts[1]
    return expected


def _check_listed(folder: Path, expected: dict[str, str]) -> list[str]:
    """Report each listed file that is a link, missing or changed."""
    problems = []
    for path, digest in sorted(expected.items()):
        full = folder / path
        if full.is_symlink():
            problems.append(f"{path}: is a link")
        elif not full.is_file():
            problems.append(f"{path}: missing")
        elif hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            problems.append(f"{path}: changed")
    return problems


def _check_extra(folder: Path, expected: dict[str, str]) -> list[str]:
    """Report each file or link that SNAPSHOT does not list."""
    problems = []
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if rel in expected or rel == "SNAPSHOT":
            continue
        if full.is_symlink():
            problems.append(f"{rel}: is a link")
        elif full.is_file():
            problems.append(f"{rel}: extra")
    return problems


def check(folder: Path) -> list[str]:
    """Return a list of problem texts; empty when the folder matches SNAPSHOT."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return ["SNAPSHOT: missing"]
    expected = _read_expected(snap)
    return _check_listed(folder, expected) + _check_extra(folder, expected)


def self_test() -> int:
    """Check the checker on copies below target/."""
    work = ROOT / "target" / "core_snapshot_selftest"
    shutil.rmtree(work, ignore_errors=True)
    shutil.copytree(DEFAULT, work)
    try:
        assert check(work) == [], "clean copy must pass"
        target = work / "src" / "measured.rs"
        with target.open("ab") as fh:
            fh.write(b" ")
        assert check(work) == ["src/measured.rs: changed"], "changed byte"
        shutil.copyfile(DEFAULT / "src" / "measured.rs", target)
        (work / "extra.txt").write_text("x", encoding="utf-8")
        assert check(work) == ["extra.txt: extra"], "extra file"
        (work / "extra.txt").unlink()
        (work / "src" / "dual.rs").unlink()
        assert check(work) == ["src/dual.rs: missing"], "missing file"
        (work / "src" / "dual.rs").symlink_to(target)
        assert check(work) == ["src/dual.rs: is a link"], "linked file"
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one folder."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
