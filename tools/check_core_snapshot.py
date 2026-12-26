"""Check the vendored ricemath-core copy against its SNAPSHOT file.

Usage: tools/check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       tools/check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked
file is refused, and the message names the file. Python standard library only.
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def _read_expected(snap):
    expected = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                expected[parts[2]] = parts[1]
    return expected


def _check_listed(folder, expected):
    problems = []
    for path, digest in sorted(expected.items()):
        full = os.path.join(folder, path)
        if os.path.islink(full):
            problems.append(f"{path}: is a link")
        elif not os.path.isfile(full):
            problems.append(f"{path}: missing")
        elif hashlib.sha256(Path(full).read_bytes()).hexdigest() != digest:
            problems.append(f"{path}: changed")
    return problems


def _check_extra(folder, expected):
    problems = []
    for dirpath, dirnames, filenames in os.walk(folder):
        for name in dirnames + filenames:
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel in expected or rel == "SNAPSHOT":
                continue
            if os.path.islink(full):
                problems.append(f"{rel}: is a link")
            elif os.path.isfile(full):
                problems.append(f"{rel}: extra")
    return problems


def check(folder):
    """Return a list of problem texts; empty when the folder matches SNAPSHOT."""
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return ["SNAPSHOT: missing"]
    expected = _read_expected(snap)
    return _check_listed(folder, expected) + _check_extra(folder, expected)


def self_test():
    work = os.path.join(ROOT, "target", "core_snapshot_selftest")
    shutil.rmtree(work, ignore_errors=True)
    shutil.copytree(DEFAULT, work)
    try:
        assert check(work) == [], "clean copy must pass"
        target = os.path.join(work, "src", "measured.rs")
        with open(target, "ab") as fh:
            fh.write(b" ")
        assert check(work) == ["src/measured.rs: changed"], "changed byte"
        shutil.copyfile(os.path.join(DEFAULT, "src", "measured.rs"), target)
        with open(os.path.join(work, "extra.txt"), "w", encoding="utf-8") as fh:
            fh.write("x")
        assert check(work) == ["extra.txt: extra"], "extra file"
        Path(work, "extra.txt").unlink()
        Path(work, "src", "dual.rs").unlink()
        assert check(work) == ["src/dual.rs: missing"], "missing file"
        os.symlink(target, os.path.join(work, "src", "dual.rs"))
        assert check(work) == ["src/dual.rs: is a link"], "linked file"
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
