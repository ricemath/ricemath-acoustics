"""Check the pins of every workflow file under .github/workflows/ (standard library only).

Two rules, both offline (the gate never calls GitHub):
- no file may pin pypa/gh-action-pypi-publish to the retired commit
  aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b, which does not exist in that repository;
- every uses: owner/repo@<ref> line must have a ref of exactly 40 lowercase hex characters.

Run with --self-test to check that each rule accepts and rejects the right text.
"""

import pathlib
import re
import sys

WORKFLOWS = pathlib.Path(".github/workflows")
BAD_PUBLISH_PIN = (
    "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:\s+(\S+)")
REF = re.compile(r"@([^\s#]+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def problems(name: str, text: str) -> list[str]:
    """Return a list of 'file:line: message' strings for one workflow file's text."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PUBLISH_PIN in line:
            found.append(f"{name}:{number}: pins the nonexistent {BAD_PUBLISH_PIN}")
        match = USES.match(line)
        if match:
            ref = REF.search(match.group(1))
            if ref is None or not SHA.match(ref.group(1)):
                found.append(
                    f"{name}:{number}: uses line must pin a 40-hex commit sha: "
                    f"{line.strip()}"
                )
    return found


def self_test() -> int:
    """Run the self-test cases and return the exit status."""
    bad_pin = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: {BAD_PUBLISH_PIN} # v1.14.3\n"
    )
    short_sha = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: actions/checkout@3df4ab1 # v4\n"
    )
    good = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@"
        "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    checks = (
        (bad_pin, True, "bad pin"),
        (short_sha, True, "short sha"),
        (good, False, "correct file"),
    )
    for text, expect_failure, label in checks:
        failed = bool(problems("selftest.yml", text))
        if failed != expect_failure:
            print(f"check_action_pins self-test: {label} gave wrong result",
                  file=sys.stderr)
            return 1
    print("check_action_pins self-test: ok")
    return 0


def main() -> int:
    """Check every workflow file and return the exit status."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    errors = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        errors.extend(problems(str(path), path.read_text(encoding="utf-8")))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_action_pins: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
