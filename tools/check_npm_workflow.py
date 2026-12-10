"""Check .github/workflows/npm.yml with plain text rules (standard library only).

Rules:
  - a step that runs `npm publish` without `--dry-run` must sit in a job that runs only on a
    tag (github.ref_type == 'tag'), so it cannot run on workflow_dispatch;
  - such a job must use `environment: npm`;
  - the tag pattern must be `npm-v*`;
  - the tag/version check (npm-v + the package.json version) must be present;
  - a manual run must run `npm publish --dry-run`;
  - every uses: line must pin an action by a 40-character commit sha, with a version comment.

Usage:
  python3 tools/check_npm_workflow.py [FILE]   (default .github/workflows/npm.yml)
  python3 tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/npm.yml")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = re.compile(r"--dry-run\b")
USES = re.compile(r"^\s*(?:-\s+)?uses:")
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # \S.*$"
)
TAG_TRIGGER = re.compile(r"^    tags:\s*\[\s*'npm-v\*'\s*\]\s*$")
TAG_ANY = re.compile(r"^    tags:")
VERSION_CHECK = re.compile(r"\"\$\{GITHUB_REF_NAME\}\" = \"npm-v\$\{v\}\"")
PACKAGE_VERSION = re.compile(r"require\('\./wasm/js/package\.json'\)\.version")
ENVIRONMENT = re.compile(
    r"^    environment:\s*npm\s*$|^    environment:\n\s+name:\s*npm\s*$",
    re.MULTILINE,
)
TAG_CONDITION = "github.ref_type == 'tag'"

Numbered = tuple[int, str]
Job = tuple[str, int, list[Numbered]]


def split_jobs(lines: list[str]) -> list[Job]:
    """Return (job name, job line, [(line number, text), ...]) for each job."""
    jobs: list[Job] = []
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            jobs.append((match.group(1), number, []))
        elif jobs and in_jobs:
            jobs[-1][2].append((number, line))
    return jobs


def is_tag_only(body: list[Numbered]) -> bool:
    """Return True when the job-level if: admits only a tag run."""
    job_if = next((text for _, text in body if re.match(r"^    if:", text)), None)
    return job_if is not None and TAG_CONDITION in job_if and "||" not in job_if


def check_trigger(lines: list[str], name: str) -> list[str]:
    """Check the tag pattern of on.push."""
    tag_lines = [(n, line) for n, line in enumerate(lines, 1) if TAG_ANY.match(line)]
    if any(TAG_TRIGGER.match(line) for _, line in tag_lines):
        return []
    number = tag_lines[0][0] if tag_lines else 1
    return [f"{name}:{number}: tag pattern must be npm-v* (tags: ['npm-v*'])"]


def check_version(text: str, name: str) -> list[str]:
    """Check that the tag/version check is present."""
    if VERSION_CHECK.search(text) and PACKAGE_VERSION.search(text):
        return []
    return [f"{name}:1: tag/version check is missing (tag must be npm-v + package.json version)"]


def check_jobs(lines: list[str], name: str) -> tuple[list[str], bool]:
    """Check every npm publish line. Return the errors and whether a dry run was found."""
    errors: list[str] = []
    dry_run_found = False
    for job_name, _job_line, body in split_jobs(lines):
        job_text = "\n".join(text for _, text in body)
        has_env = ENVIRONMENT.search(job_text) is not None
        tag_only = is_tag_only(body)
        for number, line in body:
            if not PUBLISH.search(line):
                continue
            if DRY_RUN.search(line):
                dry_run_found = True
                continue
            if not tag_only:
                errors.append(
                    f"{name}:{number}: job {job_name}: npm publish without --dry-run "
                    "can run on workflow_dispatch"
                )
            if not has_env:
                errors.append(
                    f"{name}:{number}: job {job_name}: npm publish has no environment: npm"
                )
    return errors, dry_run_found


def check_pins(lines: list[str], name: str) -> list[str]:
    """Check that every uses: line pins an action by a full commit sha."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        if USES.match(line) and not PIN.match(line):
            errors.append(
                f"{name}:{number}: action must be pinned by a 40-character commit sha "
                "with a version comment"
            )
    return errors


def check_text(text: str, name: str = "npm.yml") -> list[str]:
    """Return a list of error strings; empty when the workflow obeys every rule."""
    lines = text.split("\n")
    errors = check_trigger(lines, name)
    errors += check_version(text, name)
    publish_errors, dry_run_found = check_jobs(lines, name)
    errors += publish_errors
    if not dry_run_found:
        errors.append(f"{name}:1: a manual run must run npm publish --dry-run")
    errors += check_pins(lines, name)
    return errors


GOOD = """on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag matches the package.json version
        if: github.ref_type == 'tag'
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          test "${GITHUB_REF_NAME}" = "npm-v${v}"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def mutate(old: str, new: str) -> str:
    """Return GOOD with one replacement; fail loudly if the target text is missing."""
    if old not in GOOD:
        raise ValueError("self-test mutation target missing: " + repr(old))
    return GOOD.replace(old, new, 1)


CASES = (
    ("good file passes", GOOD, None),
    (
        "publish without --dry-run on workflow_dispatch",
        mutate(
            "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
            "    if: github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'",
        ),
        "npm publish without --dry-run can run on workflow_dispatch",
    ),
    (
        "publish job has no environment npm",
        mutate("    environment: npm\n", ""),
        "npm publish has no environment: npm",
    ),
    (
        "tag pattern not npm-v*",
        mutate("tags: ['npm-v*']", "tags: ['v*']"),
        "tag pattern must be npm-v*",
    ),
    (
        "tag/version check missing",
        mutate('test "${GITHUB_REF_NAME}" = "npm-v${v}"', 'echo "${GITHUB_REF_NAME}"'),
        "tag/version check is missing",
    ),
    (
        "action not pinned by sha",
        mutate(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
            "actions/checkout@v4",
        ),
        "action must be pinned by a 40-character commit sha",
    ),
    (
        "manual run has no dry run",
        mutate("npm publish --dry-run --access public", "echo skipped"),
        "a manual run must run npm publish --dry-run",
    ),
)


def self_test() -> int:
    """Run each case: the good file must pass, each bad file must fail with its rule."""
    failed = 0
    for label, text, expected in CASES:
        errors = check_text(text, "self-test")
        if expected is None:
            ok = not errors
        else:
            ok = any(expected in error and re.search(r":\d+: ", error) for error in errors)
        if not ok:
            failed += 1
            print(f"self-test FAILED: {label}: {errors}")
    if failed:
        return 1
    print(f"self-test ok: {len(CASES)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Check the --self-test mode or the workflow file named on the command line."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOW
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        print(f"check_npm_workflow: {error}", file=sys.stderr)
        return 1
    errors = check_text(text, str(path))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"npm workflow ok: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
