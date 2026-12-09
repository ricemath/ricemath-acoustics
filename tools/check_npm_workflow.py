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


def split_jobs(lines):
    """Return a list of (job name, first line number, [(line number, text), ...])."""
    jobs = []
    current = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), number, [])
            jobs.append(current)
        elif current is not None:
            current[2].append((number, line))
    return jobs


def check_text(text, name="npm.yml"):
    """Return a list of error strings; empty when the workflow obeys every rule."""
    lines = text.split("\n")
    errors = []

    def fail(number, message):
        errors.append(f"{name}:{number}: {message}")

    tag_lines = [(n, l) for n, l in enumerate(lines, 1) if TAG_ANY.match(l)]
    if not any(TAG_TRIGGER.match(l) for _, l in tag_lines):
        number = tag_lines[0][0] if tag_lines else 1
        fail(number, "tag pattern must be npm-v* (tags: ['npm-v*'])")
    if not VERSION_CHECK.search(text) or not PACKAGE_VERSION.search(text):
        fail(1, "tag/version check is missing (tag must be npm-v + package.json version)")

    dry_run_found = False
    for job_name, job_line, body in split_jobs(lines):
        job_text = "\n".join(text for _, text in body)
        job_if = next((t for _, t in body if re.match(r"^    if:", t)), None)
        # Tag only: the job if: names the tag condition and has no alternative (||) that admits
        # a manual run.
        tag_only = (
            job_if is not None and "github.ref_type == 'tag'" in job_if and "||" not in job_if
        )
        has_env = re.search(r"^    environment:\s*npm\s*$|^    environment:\n\s+name:\s*npm\s*$",
                            job_text, re.M) is not None
        for number, line in body:
            if PUBLISH.search(line) and DRY_RUN.search(line):
                dry_run_found = True
            if PUBLISH.search(line) and not DRY_RUN.search(line):
                if not tag_only:
                    fail(number, f"job {job_name}: npm publish without --dry-run can run on workflow_dispatch")
                if not has_env:
                    fail(number, f"job {job_name}: npm publish has no environment: npm")

    if not dry_run_found:
        fail(1, "a manual run must run npm publish --dry-run")

    for number, line in enumerate(lines, 1):
        if USES.match(line) and not PIN.match(line):
            fail(number, "action must be pinned by a 40-character commit sha with a version comment")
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


def mutate(old, new):
    if old not in GOOD:
        raise ValueError(f"self-test mutation target missing: {old!r}")
    return GOOD.replace(old, new, 1)


CASES = (
    ("good file passes", GOOD, None),
    (
        "publish without --dry-run on workflow_dispatch",
        mutate("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
               "    if: github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'"),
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
        mutate("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
               "actions/checkout@v4"),
        "action must be pinned by a 40-character commit sha",
    ),
    (
        "manual run has no dry run",
        mutate("npm publish --dry-run --access public", "echo skipped"),
        "a manual run must run npm publish --dry-run",
    ),
)


def self_test():
    failed = 0
    for label, text, expected in CASES:
        errors = check_text(text, "self-test")
        if expected is None:
            ok = not errors
        else:
            ok = any(expected in e and re.search(r":\d+: ", e) for e in errors)
        if not ok:
            failed += 1
            print(f"self-test FAILED: {label}: {errors}")
    if failed:
        return 1
    print(f"self-test ok: {len(CASES)} cases")
    return 0


def main(argv):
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
