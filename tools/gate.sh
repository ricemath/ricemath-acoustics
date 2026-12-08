#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [ "$target" = "$1" ]; then return; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint nm node ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
uses_line='^[[:space:]]*(-[[:space:]]+)?uses:'
pinned_line='^[[:space:]]*(-[[:space:]]+)?uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[[:xdigit:]]{40} # [^[:space:]]+([[:space:]].*)?$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $uses_line ]] && ! [[ "$line" =~ $pinned_line ]]; then
      fail "$workflow: workflow action must use a full commit hash and # TAG: $line"
    fi
  done < "$workflow"
done

step "wheels.yml: py-v* trigger, publish job, trusted publishing (standard-library check)"
python3 -I - <<'PY_WHEELS'
import pathlib
import re
import sys

text = pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()


def fail(message):
    sys.exit("wheels.yml: " + message)


# Triggers: py-v* tag push and workflow_dispatch only.
on_index = lines.index("on:")
trigger = []
for line in lines[on_index + 1:]:
    if line and not line.startswith(" "):
        break
    trigger.append(line.strip())
trigger_text = "\n".join(trigger)
if "tags: ['py-v*']" not in trigger_text:
    fail("the tag trigger must be tags: ['py-v*']")
if re.search(r"'v\*'|\"v\*\"|- v\*", trigger_text):
    fail("a v* tag trigger must not start the workflow")
if "workflow_dispatch" not in trigger_text:
    fail("workflow_dispatch must stay in the triggers")

# Split the jobs: each top-level key of jobs: starts with two spaces and a name.
jobs_index = lines.index("jobs:")
jobs = {}
current = None
for line in lines[jobs_index + 1:]:
    match = re.match(r"^  ([A-Za-z_][A-Za-z0-9_-]*):\s*$", line)
    if match:
        current = match.group(1)
        jobs[current] = []
    elif current is not None:
        jobs[current].append(line)
if "publish" not in jobs:
    fail("no publish job")
build_jobs = [name for name in jobs if name != "publish"]
if not build_jobs:
    fail("no build job")
publish = "\n".join(jobs["publish"])
if not re.search(r"^    needs: (\w+)$", publish, re.M):
    fail("publish needs: the build jobs are missing")
needs = re.search(r"^    needs: (.+)$", publish, re.M).group(1).strip()
needed = [item.strip() for item in needs.strip("[]").split(",")]
if not set(build_jobs) & set(needed) or any(item not in build_jobs for item in needed):
    fail("publish must need the build jobs")
if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
    fail("publish must run only for refs/tags/py-v")
if "runs-on: ubuntu-24.04" not in publish:
    fail("publish must run on ubuntu-24.04")
if "url: https://pypi.org/p/pyrmathacoustics" not in publish or "name: pypi" not in publish:
    fail("publish environment must be pypi with the pyrmathacoustics url")
if "pattern: wheels-*" not in publish or "merge-multiple: true" not in publish:
    fail("publish must download wheels-* artifacts merged into dist")
if "python/pyproject.toml" not in publish or "does not match tag" not in publish:
    fail("publish must check the version against the tag")
if "pyrmathacoustics-*" not in publish:
    fail("publish must check the dist file names")
if "packages-dir: dist" not in publish:
    fail("publish must publish dist with pypa/gh-action-pypi-publish")
if "pypa/gh-action-pypi-publish@" not in publish:
    fail("publish must use pypa/gh-action-pypi-publish")

# id-token: write only in publish.
for name, body in jobs.items():
    if name != "publish" and any("id-token" in line for line in body):
        fail(f"only the publish job may set id-token, found in {name}")
if sum(1 for line in publish.splitlines() if "id-token: write" in line) != 1:
    fail("publish needs id-token: write exactly once")

# Every uses: line is pinned to a 40-hex commit with a version comment.
uses = [line for line in lines if re.match(r"^\s*(-\s+)?uses:", line)]
for line in uses:
    if not re.search(r"@[0-9a-f]{40} # \S+", line):
        fail("uses line not pinned to a 40-hex commit with a version comment: " + line.strip())
print(f"wheels.yml: {len(uses)} pinned uses lines, publish needs {needs}")
PY_WHEELS

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import pathlib
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit("release files: " + message)


try:
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
except (OSError, ValueError) as error:
    sys.exit(f"release files: {error}")

# Read the seed's simple scalar fields without a YAML dependency.
def scalar(key):
    values = re.findall(r"^" + re.escape(key) + r":[ \t]*(.*)$", citation, re.M)
    require(len(values) == 1, f"CITATION.cff needs one {key}")
    return values[0].strip().strip('"')


require(scalar("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = scalar("title")
require(bool(title), "CITATION.cff title must not be empty")
require(scalar("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
for key in ("orcid", "doi", "date-released"):
    values = re.findall(r"^[ \t]*(?:-[ \t]+)?" + key + r":[ \t]*(.*)$", citation, re.M)
    require(all(value.strip() == '""' for value in values), f"CITATION.cff {key} must be absent or an empty string")
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, "release titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json {key} must be an empty string")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
require(all(isinstance(creator, dict) and creator.get("orcid") == "" for creator in creators),
        ".zenodo.json creator orcid must be an empty string")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

LIMIT = 5_000_000
ALLOWED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list outside src/, tests/ and examples/: none.
# A path that ends in "/" would allow each file under that folder.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
except OSError as error:
    sys.exit(f"crates.io package: cannot run cargo: {error}")
if run.returncode != 0:
    sys.exit(f"crates.io package: cargo package --list failed ({run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        sys.exit(f"crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        sys.exit(f"crates.io package: required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY_PACKAGE

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "every public function keeps its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-acoustics-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_acoustics_capi.so | awk '$3 ~ /^rm_acoustics_/ {print $3}' | sort > target/capi/exported
sed -n -E '/^(int32_t |const char \*)/s/^[^(]*(rm_acoustics_[^(]+)\(.*/\1/p' capi/include/ricemath_acoustics.h | sort > target/capi/declared
test -s target/capi/exported && test -s target/capi/declared
diff -u target/capi/exported target/capi/declared
step "C library: header is valid C99 and C++11"
echo '#include "ricemath_acoustics.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
echo '#include "ricemath_acoustics.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-acoustics-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_acoustics_capi.a

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in 'linux arm64' 'darwin arm64' 'windows amd64' 'js wasm' 'linux s390x'; do
  read -r go_os go_arch <<< "$pair"
  (cd go && CGO_ENABLED=0 GOOS="$go_os" GOARCH="$go_arch" go build ./...)
  if [ "$go_arch" = s390x ]; then
    (cd go && CGO_ENABLED=0 GOOS="$go_os" GOARCH="$go_arch" go vet ./...)
  fi
done

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_acoustics_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marked = 1; next } marked && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-acoustics-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm target/wasm/acoustics.wasm
node wasm/tests/check-types.mjs target/wasm/acoustics.wasm
cargo run --offline --locked $J --quiet -p ricemath-acoustics-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/acoustics.wasm target/wasm/fixture_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/acoustics.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marked = 1; next } marked && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

# Mandatory step: it runs before the optional Python steps, which
# .github/workflows/gate-prerequisites.mjs runs alone with a fake cargo.
step "pyo3: rustfmt, clippy and build of python/pyo3 (its own Cargo.lock, outside the workspace)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
test -s target/pyo3/release/lib_native_pyo3.so

step "Python: ruff check and ruff format --check (python/)"
if command -v ruff >/dev/null 2>&1; then
  ruff check --config tools/lint/ruff.toml --select ALL python
  ruff format --config tools/lint/ruff.toml --check python
else
  echo "SKIPPED: ruff is not installed; Python lint"
fi

step "Python: package tests under pytest (ctypes over the C library, and the pyo3 module)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-acoustics-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so" RICEMATH_ACOUSTICS_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so" RICEMATH_ACOUSTICS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

step "Python: wheel build with maturin (pyo3 module and ctypes layer), install in a fresh venv, replay through pyo3"
if command -v maturin >/dev/null 2>&1 && python3 -c 'import pytest' >/dev/null 2>&1; then
  for d in target/wheels target/wheel-venv target/wheel-run python/pyrmathacoustics/_lib; do
    if [ -d "$d" ]; then find "$d" -depth -delete; fi
  done
  cargo build --offline --locked $J --release -p ricemath-acoustics-capi
  python3 python/tools/copy_capi.py
  (cd python && maturin build --release --locked --offline -o ../target/wheels)
  find python/pyrmathacoustics/_lib -depth -delete
  mapfile -t wheels < <(find target/wheels -name 'pyrmathacoustics-0.1.0-cp311-abi3-*.whl')
  [ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one pyrmathacoustics-0.1.0-cp311-abi3-*.whl: ${wheels[*]}"
  python3 -m zipfile -l "${wheels[0]}" | grep -q 'pyrmathacoustics/_native_pyo3\.abi3\.so' \
    || fail "the wheel holds no pyo3 module pyrmathacoustics/_native_pyo3: ${wheels[0]}"
  python3 -m zipfile -l "${wheels[0]}" | grep -q 'pyrmathacoustics/_lib/libricemath_acoustics_capi\.so' \
    || fail "the wheel holds no pyrmathacoustics/_lib/ C library: ${wheels[0]}"
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${wheels[0]}"
  mkdir -p target/wheel-run
  (
    root="$PWD"
    cd target/wheel-run
    unset RICEMATH_ACOUSTICS_LIB RICEMATH_ACOUSTICS_PYO3 PYTHONPATH
    "$root/target/wheel-venv/bin/python" -c 'import pathlib, sys, pyrmathacoustics; sys.exit(pathlib.Path(sys.prefix) not in pathlib.Path(pyrmathacoustics.__file__).parents)' \
      || fail "pyrmathacoustics was not imported from the installed wheel"
    "$root/target/wheel-venv/bin/python" -c 'import sys, pyrmathacoustics as p; sys.exit(p._BACKEND != "pyo3" or p.db_sum is not sys.modules["pyrmathacoustics._native_pyo3"].db_sum)' \
      || fail "the installed wheel does not use the compiled module pyrmathacoustics._native_pyo3"
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACOUSTICS_WHEEL=1 RICEMATH_ACOUSTICS_RESULTS="$root/target/python/fixture_results.tsv" \
      "$root/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib \
      "$root/python/tests/test_replay.py" "$root/python/tests/test_pyo3_wheel.py"
  )
else
  echo "SKIPPED: maturin or pytest is not installed"
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
mapfile -d '' -t perl_files < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)

step "Perl: perl -c and podchecker (perl/)"
perl_test_syntax=true
if ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Test2::V0 is not installed; Perl test syntax"
  perl_test_syntax=false
fi
for f in "${perl_files[@]}"; do
  if [[ "$f" != *.t ]] || "$perl_test_syntax"; then
    perl -Iperl/lib -c "$f"
  fi
  if [[ "$f" = *.pm ]]; then
    if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$out"
      fail "POD check failed: $f"
    fi
    if printf '%s\n' "$out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then
      printf '%s\n' "$out"
      fail "POD diagnostic: $f"
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/\#\#\s*no\s+critic\b/xms &&
      !/\#\#\sno\scritic\s\([A-Za-z]\w*(?:::\w+)*(?:[ ,]+[A-Za-z]\w*(?:::\w+)*\s*)*\)\s--\s\S/xms) {
    die "$ARGV:$.: lint exception needs named policies and a -- reason\n";
  }
  close ARGV if eof;
' "${perl_files[@]}"
if command -v perlcritic >/dev/null 2>&1; then
  perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"
else
  echo "SKIPPED: perlcritic is not installed"
fi

step "Perl: perltidy -st shows no change"
if command -v perltidy >/dev/null 2>&1; then
  for f in "${perl_files[@]}"; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
else
  echo "SKIPPED: perltidy is not installed"
fi

step "Perl: tests under prove"
perl_tests_ready=true
for module in FFI::Platypus=2.00 Test2::V0; do
  if ! perl -M"$module" -e1 >/dev/null 2>&1; then
    echo "SKIPPED: $module is not installed; Perl tests"
    perl_tests_ready=false
  fi
done
if "$perl_tests_ready"; then
  cargo build --offline --locked $J --release -p ricemath-acoustics-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-acoustics-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so" RICEMATH_ACOUSTICS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

printf '\nGATE GREEN\n'
