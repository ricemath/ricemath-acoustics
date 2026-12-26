"""Check that the job `emulated` of the release workflow gives every `cross test` step its settings file.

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


def job_lines(text):
    """Return the lines of the job JOB (from its key up to the next job key)."""
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        if re.match(r"^  " + JOB + r":\s*$", line):
            start = index
            break
    if start is None:
        raise ValueError(f"no job {JOB}")
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if re.match(r"^  \S", lines[index]):
            end = index
            break
    return lines[start:end]


def job_env_value(lines, key):
    """Return the value of KEY in the job-level env block, or None."""
    in_env = False
    for line in lines:
        if re.match(r"^    env:\s*$", line):
            in_env = True
            continue
        if in_env:
            if re.match(r"^    \S", line) or (line.strip() and not line.startswith("      ")):
                break
            match = re.match(r"^      " + key + r":\s*(.*?)\s*$", line)
            if match:
                return match.group(1).strip("'\"")
    return None


def matrix_targets(lines):
    """Return the targets listed under `target:` in the job matrix."""
    targets = []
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


def check(workflow_text, settings_text):
    """Return a list of problems; an empty list means the rules hold."""
    problems = []
    try:
        lines = job_lines(workflow_text)
    except ValueError as error:
        return [str(error)]
    value = job_env_value(lines, "CROSS_CONFIG")
    if value is None:
        problems.append(f"job {JOB} has no CROSS_CONFIG in env")
    elif value != SETTINGS_REF:
        problems.append(f"job {JOB} CROSS_CONFIG must be {SETTINGS_REF}, not {value}")

    cross_lines = [index for index, line in enumerate(lines) if re.search(r"\bcross test\b", line)]
    if not cross_lines:
        problems.append(f"job {JOB} has no cross test step")
    binfmt_lines = [index for index, line in enumerate(lines) if "tonistiigi/binfmt" in line]
    if cross_lines and (not binfmt_lines or binfmt_lines[0] > cross_lines[0]):
        problems.append("the binfmt step must come before the first cross test")

    targets = matrix_targets(lines)
    if not targets:
        problems.append(f"job {JOB} has no matrix target list")
    try:
        settings = tomllib.loads(settings_text)
    except tomllib.TOMLDecodeError as error:
        return problems + [f"{SETTINGS} is not valid TOML: {error}"]
    tables = settings.get("target", {})
    for target in targets:
        if target not in tables or not isinstance(tables[target], dict):
            problems.append(f"{SETTINGS} has no table for target {target}")
        elif target in NATIVE_TARGETS and tables[target].get("runner") != "native":
            problems.append(f"target {target} needs runner = \"native\" in {SETTINGS}")
    return problems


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

NEW_WORKFLOW = OLD_WORKFLOW.replace(
    "    runs-on: ubuntu-24.04\n",
    "    runs-on: ubuntu-24.04\n    env:\n      CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml\n",
)

GOOD_SETTINGS = """[target.i686-unknown-linux-gnu]
[target.s390x-unknown-linux-gnu]
runner = "native"
[target.powerpc64le-unknown-linux-gnu]
runner = "native"
"""

NO_RUNNER_SETTINGS = GOOD_SETTINGS.replace('runner = "native"\n[target.powerpc64le', "[target.powerpc64le")


def self_test():
    cases = [
        ("old text without CROSS_CONFIG fails", OLD_WORKFLOW, GOOD_SETTINGS, False),
        ("new text with CROSS_CONFIG passes", NEW_WORKFLOW, GOOD_SETTINGS, True),
        ("missing native runner fails", NEW_WORKFLOW, NO_RUNNER_SETTINGS, False),
        ("missing target table fails", NEW_WORKFLOW, "[target.i686-unknown-linux-gnu]\n", False),
        ("binfmt after cross test fails", NEW_WORKFLOW.replace(
            "      - name: Install QEMU handlers and cross\n        run: |\n"
            "          docker run --privileged --rm tonistiigi/binfmt --install all\n"
            "          cargo install cross --locked\n"
            "      - run: cross test --release --locked --target ${{ matrix.target }}\n",
            "      - run: cross test --release --locked --target ${{ matrix.target }}\n"
            "      - run: docker run --privileged --rm tonistiigi/binfmt --install all\n",
        ), GOOD_SETTINGS, False),
    ]
    for label, workflow, settings, expect_ok in cases:
        ok = not check(workflow, settings)
        if ok != expect_ok:
            sys.exit(f"check_cross_settings self-test: {label} (problems: {check(workflow, settings)})")
    print("check_cross_settings self-test: ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return
    problems = check(WORKFLOW.read_text(encoding="utf-8"), SETTINGS.read_text(encoding="utf-8"))
    if problems:
        sys.exit("cross settings: " + "; ".join(problems))
    print("cross settings: every cross test step has its settings file")


if __name__ == "__main__":
    main()
