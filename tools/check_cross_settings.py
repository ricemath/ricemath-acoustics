"""Check that the job `emulated` of the release workflow gives every `cross test` step its settings.

Rules (standard library only, offline):
- the job `emulated` has CROSS_CONFIG in its env, and it names .github/cross.toml;
- that file exists and is valid TOML;
- every target of the job's matrix has a table [target.<name>] in the file;
- the targets that run natively (s390x and powerpc64le) have runner = "native";
- the binfmt step (tonistiigi/binfmt) comes before the first `cross test` line.

Run with --self-test to check that each rule accepts and rejects the right text.
"""

import pathlib
import re
import sys
import tomllib

WORKFLOW = pathlib.Path(".github/workflows/release-ci.yml")
SETTINGS = pathlib.Path(".github/cross.toml")
JOB = "emulated"
NATIVE_TARGETS = ("s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu")
SETTINGS_REF = "${{ github.workspace }}/.github/cross.toml"
TARGET_ITEM = re.compile(r"^\s*-\s+([A-Za-z0-9_]+-[A-Za-z0-9_.-]+)\s*$")
CROSS_TEST = re.compile(r"\bcross test\b")
JOB_KEY = re.compile(r"^  \S")


def job_lines(text: str) -> list[str]:
    """Return the lines of the job JOB, from its key up to the next job key."""
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if re.match(r"^  " + JOB + r":\s*$", line)]
    if not starts:
        return []
    start = starts[0]
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if JOB_KEY.match(lines[index]):
            end = index
            break
    return lines[start:end]


def job_env_value(lines: list[str], key: str) -> str | None:
    """Return the value of KEY in the job-level env block, or None."""
    in_env = False
    for line in lines:
        if re.match(r"^    env:\s*$", line):
            in_env = True
            continue
        if in_env:
            if line.strip() and not line.startswith("      "):
                break
            match = re.match(r"^      " + key + r":\s*(.*?)\s*$", line)
            if match:
                return match.group(1).strip("'\"")
    return None


def matrix_targets(lines: list[str]) -> list[str]:
    """Return the targets listed under `target:` in the job matrix."""
    targets: list[str] = []
    in_list = False
    for line in lines:
        if re.match(r"^\s*target:\s*$", line):
            in_list = True
            continue
        if in_list:
            match = TARGET_ITEM.match(line)
            if match:
                targets.append(match.group(1))
            elif line.strip():
                break
    return targets


def workflow_problems(lines: list[str]) -> list[str]:
    """Return the problems of the job's env, cross steps and binfmt order."""
    problems: list[str] = []
    value = job_env_value(lines, "CROSS_CONFIG")
    if value is None:
        problems.append(f"job {JOB} has no CROSS_CONFIG in env")
    elif value != SETTINGS_REF:
        problems.append(f"job {JOB} CROSS_CONFIG must be {SETTINGS_REF}")
    cross = [i for i, line in enumerate(lines) if CROSS_TEST.search(line)]
    if not cross:
        problems.append(f"job {JOB} has no cross test step")
    binfmt = [i for i, line in enumerate(lines) if "tonistiigi/binfmt" in line]
    if cross and (not binfmt or binfmt[0] > cross[0]):
        problems.append("the binfmt step must come before the first cross test")
    if not matrix_targets(lines):
        problems.append(f"job {JOB} has no matrix target list")
    return problems


def settings_problems(targets: list[str], settings_text: str) -> list[str]:
    """Return the problems of the settings file for the matrix TARGETS."""
    try:
        settings = tomllib.loads(settings_text)
    except tomllib.TOMLDecodeError as error:
        return [f"{SETTINGS} is not valid TOML: {error}"]
    tables = settings.get("target", {})
    problems: list[str] = []
    for target in targets:
        table = tables.get(target)
        if not isinstance(table, dict):
            problems.append(f"{SETTINGS} has no table for target {target}")
        elif target in NATIVE_TARGETS and table.get("runner") != "native":
            problems.append(f'target {target} needs runner = "native" in {SETTINGS}')
    return problems


def check(workflow_text: str, settings_text: str) -> list[str]:
    """Return a list of problems; an empty list means the rules hold."""
    lines = job_lines(workflow_text)
    if not lines:
        return [f"no job {JOB}"]
    problems = workflow_problems(lines)
    return problems + settings_problems(matrix_targets(lines), settings_text)


OLD_WORKFLOW = """name: release-ci
jobs:
  emulated:
    name: emulated ${{ matrix.target }}
    runs-on: ubuntu-24.04
    strategy:
      matrix:
        target:
          - i686-unknown-linux-gnu
          - s390x-unknown-linux-gnu
          - powerpc64le-unknown-linux-gnu
    steps:
      - name: Install QEMU handlers and cross
        run: |
          docker run --privileged --rm tonistiigi/binfmt --install all
          cargo install cross --locked
      - run: cross test --release --locked --target ${{ matrix.target }}
"""

ENV_BLOCK = "    env:\n      CROSS_CONFIG: " + SETTINGS_REF + "\n"

NEW_WORKFLOW = OLD_WORKFLOW.replace("    runs-on: ubuntu-24.04\n", "    runs-on: ubuntu-24.04\n" + ENV_BLOCK)

BINFMT_AFTER_CROSS = NEW_WORKFLOW.replace(
    "          docker run --privileged --rm tonistiigi/binfmt --install all\n", ""
).replace(
    "      - run: cross test --release --locked --target ${{ matrix.target }}\n",
    "      - run: cross test --release --locked --target ${{ matrix.target }}\n"
    "      - run: docker run --privileged --rm tonistiigi/binfmt --install all\n",
)

GOOD_SETTINGS = """[target.i686-unknown-linux-gnu]
[target.s390x-unknown-linux-gnu]
runner = "native"
[target.powerpc64le-unknown-linux-gnu]
runner = "native"
"""

NO_RUNNER_SETTINGS = GOOD_SETTINGS.replace(
    'runner = "native"\n[target.powerpc64le', "[target.powerpc64le"
)

CASES = [
    ("old text without CROSS_CONFIG fails", OLD_WORKFLOW, GOOD_SETTINGS, False),
    ("new text with CROSS_CONFIG passes", NEW_WORKFLOW, GOOD_SETTINGS, True),
    ("missing native runner fails", NEW_WORKFLOW, NO_RUNNER_SETTINGS, False),
    ("missing target table fails", NEW_WORKFLOW, "[target.i686-unknown-linux-gnu]\n", False),
    ("binfmt after cross test fails", BINFMT_AFTER_CROSS, GOOD_SETTINGS, False),
]


def self_test() -> str:
    """Return an error message, or an empty string when every case behaves."""
    for label, workflow, settings, expect_ok in CASES:
        problems = check(workflow, settings)
        if (not problems) != expect_ok:
            return f"check_cross_settings self-test: {label} (problems: {problems})"
    return ""


def main() -> None:
    """Run the self-test with --self-test, otherwise check the repository files."""
    if "--self-test" in sys.argv:
        error = self_test()
        if error:
            sys.exit(error)
        print("check_cross_settings self-test: ok")
        return
    problems = check(WORKFLOW.read_text(encoding="utf-8"), SETTINGS.read_text(encoding="utf-8"))
    if problems:
        message = "cross settings: " + "; ".join(problems)
        sys.exit(message)
    print("cross settings: every cross test step has its settings file")


if __name__ == "__main__":
    main()
