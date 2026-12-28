#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/.local/rlang/bin"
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

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint nm node ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target x86_64-pc-windows-gnu
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"


for tool in aarch64-linux-gnu-gcc qemu-aarch64; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs tests/simd-gate.mjs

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

step "vendored shared core matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins, no retired macOS runner"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "npm workflow: manual run is a dry run, publish only on tag npm-v* from environment npm"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "action pins: no retired publish pin, every uses sha is 40 hex"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "cross settings: every cross test step of the emulated job has .github/cross.toml"
python3 -I tools/check_cross_settings.py --self-test
python3 -I tools/check_cross_settings.py

step "user text: no task names, plan rows or private file names on user pages"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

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

step "third-party NOTICE: the licence texts of the compiled crates are current"
python3 -I tools/third_party_notices.py --check

step "NOTICE copies: npm package and C archive ship the root NOTICE"
python3 -I - <<'PY_NOTICE_COPIES'
import json
import pathlib
import sys

root = pathlib.Path(".")
notice = (root / "NOTICE").read_bytes()
files = json.loads((root / "wasm/js/package.json").read_text(encoding="utf-8"))["files"]
if "NOTICE" not in files:
    sys.exit("NOTICE copies: wasm/js/package.json files lists no NOTICE")
if "cp \"$root/$f\" \"$root/wasm/js/$f\"" not in (root / "wasm/build-npm.sh").read_text(encoding="utf-8"):
    sys.exit("NOTICE copies: wasm/build-npm.sh does not copy NOTICE")
if "NOTICE" not in (root / ".github/workflows/c-release.yml").read_text(encoding="utf-8"):
    sys.exit("NOTICE copies: c-release.yml does not copy NOTICE into the C archive")
if (root / "wasm/js/NOTICE").exists() and (root / "wasm/js/NOTICE").read_bytes() != notice:
    sys.exit("NOTICE copies: wasm/js/NOTICE differs from NOTICE")
PY_NOTICE_COPIES

step "Python version: python/pyproject.toml equals Cargo.toml"
python3 -I - <<'PY_VERSION'
import pathlib
import sys
import tomllib


def version(path, table):
    try:
        return tomllib.loads(pathlib.Path(path).read_text(encoding="utf-8"))[table]["version"]
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"Python version: cannot read the version of {path}: {error!r}")


crate = version("Cargo.toml", "package")
package = version("python/pyproject.toml", "project")
if package != crate:
    sys.exit(f"Python version: python/pyproject.toml has {package}, Cargo.toml has {crate}")
PY_VERSION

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
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Extra paths of the Cargo.toml include list outside src/, tests/, examples/ and benches/: none.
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

step "crates.io package: unpack it and run its tests as a user gets them (no python3, node or git)"
python3 -I - <<'PY_PACKAGE_TEST'
import glob
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

CRATE = "ricemath-acoustics"
PATCH = 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
LINKS = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
STUBS = ("python3", "node", "git")
repo = pathlib.Path.cwd()

for old in glob.glob(f"target/package/{CRATE}-*.crate"):
    os.remove(old)
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", PATCH],
                     capture_output=True, text=True, check=False)
if run.returncode != 0:
    sys.exit(f"package test: cargo package failed ({run.returncode}): {run.stderr.strip()}")
crates = glob.glob(f"target/package/{CRATE}-*.crate")
if len(crates) != 1:
    sys.exit(f"package test: expected exactly one .crate file, found {len(crates)}")

work = pathlib.Path(tempfile.mkdtemp(prefix="package-test-"))
try:
    unpacked = work / "unpacked"
    unpacked.mkdir()
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked, filter="data")
    roots = [p for p in unpacked.iterdir() if p.is_dir()]
    if len(roots) != 1:
        sys.exit("package test: the .crate file has not exactly one top folder")
    root = roots[0]
    (root / "vendor" / "generated").mkdir(parents=True)
    shutil.copytree(repo / "vendor/generated/num-core", root / "vendor/generated/num-core")
    tools = work / "bin"
    tools.mkdir()
    for name in LINKS:
        found = shutil.which(name)
        if found is None:
            if name in ("cargo", "rustc", "cc"):
                sys.exit(f"package test: required tool {name} is not installed")
            continue
        os.symlink(found, tools / name)
    for name in STUBS:
        stub = tools / name
        stub.write_text(f"#!/bin/sh\necho 'package test: {name} is not available here' >&2\nexit 127\n")
        stub.chmod(0o755)
    # Test binaries bake in CARGO_MANIFEST_DIR; a cached build of an earlier unpacked folder
    # would look for its fixtures in a folder that is gone. Start from an empty target folder.
    shutil.rmtree(repo / "target/package-test", ignore_errors=True)
    env = dict(os.environ, PATH=str(tools), CARGO_TARGET_DIR=str(repo / "target/package-test"))
    test = subprocess.run([str(tools / "cargo"), "test", "--offline", "--config", PATCH],
                          cwd=root, env=env, capture_output=True, text=True, check=False)
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr, file=sys.stderr)
        sys.exit(f"package test: cargo test in the unpacked package failed ({test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("package test: no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_PACKAGE_TEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py
python3 -I tools/check_withdrawn.py --self-test
python3 -I tools/check_withdrawn.py
python3 -I tools/check_withdrawn_examples.py --self-test
python3 -I tools/check_withdrawn_examples.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "sources and methods of the public functions (standard-library check)"
python3 -I tools/bibliography.py --check
python3 -I tests/bibliography/test_bibliography.py

step "user pages: function sections, plain words, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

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
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1

step "cargo test"
cargo test --offline --locked $J --workspace

step "SIMD: tests, scalar test hook, no_std fallback and clippy"
cargo test --offline --locked $J --features simd
cargo test --offline --locked $J --features simd --test batch forced_scalar
cargo test --offline --locked $J --no-default-features --features simd --test batch
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings

step "ARM64 SIMD: clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --all-targets -- -D warnings
# Optimize ARM64 test builds to keep QEMU runs practical while retaining debug checks.
CARGO_PROFILE_DEV_OPT_LEVEL=2 CARGO_PROFILE_TEST_OPT_LEVEL=2 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
CARGO_PROFILE_DEV_OPT_LEVEL=2 CARGO_PROFILE_TEST_OPT_LEVEL=2 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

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
require_tool javac
require_tool java
require_tool javadoc
require_tool dotnet

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-acoustics-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_acoustics_capi.so | awk '$3 ~ /^rm_acoustics_/ {print $3}' | sort > target/capi/exported
sed -n -E '/^(int32_t |const char \*)/s/^[^(]*(rm_acoustics_[^(]+)\(.*/\1/p' capi/include/ricemath_acoustics.h capi/include/ricemath_acoustics_uncertain.h | sort > target/capi/declared
test -s target/capi/exported && test -s target/capi/declared
diff -u target/capi/exported target/capi/declared
step "C library: header is valid C99 and C++11"
echo '#include "ricemath_acoustics.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
echo '#include "ricemath_acoustics.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
echo '#include "ricemath_acoustics_uncertain.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
echo '#include "ricemath_acoustics_uncertain.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "Java: required JDK, Java 22 compile, replay, contracts and documentation"
mkdir -p target/java
javac --release 22 -parameters -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/acoustics/*.java java/src/test/java/com/ricemath/acoustics/*.java
cargo run --offline --locked $J --quiet -p ricemath-acoustics-wasm --example fixture_results > target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp target/java com.ricemath.acoustics.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp target/java com.ricemath.acoustics.ReplayTest target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp target/java com.ricemath.acoustics.LoaderTest
java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp target/java com.ricemath.acoustics.PropagationTest
java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp target/java com.ricemath.acoustics.CompatTest
java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp target/java com.ricemath.acoustics.RecordingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp target/java com.ricemath.acoustics.ReferenceTest tests/data/uncertain_reference.tsv
python3 -I tools/gen_java_propagate.py --check
java -cp target/java com.ricemath.acoustics.MeasuredTest
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc java/src/main/java/com/ricemath/acoustics/*.java

step "Java: pom.xml fields and version, jar with the library for this platform, replay from the jar"
python3 -I java/ci/check_pom.py java/pom.xml Cargo.toml
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) java_platform=linux-x86_64 ;;
  Linux-aarch64|Linux-arm64) java_platform=linux-aarch64 ;;
  *) fail "Java jar step: unsupported gate platform $(uname -s)-$(uname -m)" ;;
esac
rm -rf target/java-jar target/java-jar-tests
mkdir -p target/java-jar/native/$java_platform target/java-jar-tests
javac --release 22 -parameters -Xlint:all -Werror -d target/java-jar java/src/main/java/com/ricemath/acoustics/*.java
cp target/release/libricemath_acoustics_capi.so target/java-jar/native/$java_platform/
jar --create --file target/ricemath-acoustics.jar -C target/java-jar .
javac --release 22 -parameters -Xlint:all -Werror -cp target/ricemath-acoustics.jar -d target/java-jar-tests java/src/test/java/com/ricemath/acoustics/BindingTest.java java/src/test/java/com/ricemath/acoustics/ReplayTest.java
env -u RICEMATH_ACOUSTICS_LIB java --enable-native-access=ALL-UNNAMED -cp target/ricemath-acoustics.jar:target/java-jar-tests com.ricemath.acoustics.BindingTest
env -u RICEMATH_ACOUSTICS_LIB java --enable-native-access=ALL-UNNAMED -cp target/ricemath-acoustics.jar:target/java-jar-tests com.ricemath.acoustics.ReplayTest target/java/fixture_results.tsv

step "Kotlin: generated files are current, compile, coverage, replay, errors and page"
command -v kotlinc >/dev/null 2>&1 || { echo "ERROR: required tool kotlinc is not installed"; exit 1; }
python3 -I tools/gen_kotlin.py --check
KOTLIN_LIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib"
[ -f "$KOTLIN_LIB/kotlin-stdlib.jar" ] || { echo "ERROR: kotlin-stdlib.jar is not in $KOTLIN_LIB"; exit 1; }
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/acoustics/*.java
kotlinc -Werror -jvm-target 22 -java-parameters -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin kotlin/src/test/kotlin
for kotlin_test in coverage replay errors page; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.acoustics.lib="$PWD/target/release/libricemath_acoustics_capi.so" -cp "target/kotlin/classes:target/kotlin/java:$KOTLIN_LIB/kotlin-stdlib.jar" TestMainKt "$kotlin_test" target/java/fixture_results.tsv tests/data/uncertain_reference.tsv
done
step "PHP: generated files are current, syntax, coverage, replay, errors, loader and page"
command -v php >/dev/null 2>&1 || { echo "ERROR: required tool php is not installed"; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP 8.2 or later is required"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: the PHP extension ffi is not loaded"; exit 1; }
python3 -I tools/gen_php.py --check
find php -name '*.php' -print0 | xargs -0 -n 1 php -l > /dev/null
for php_test in coverage replay errors loader page; do
  if [ "$php_test" = replay ]; then php_arg=target/java/fixture_results.tsv; else php_arg=; fi
  RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so" php -d ffi.enable=1 "php/tests/$php_test.php" $php_arg
done

step "Swift: generated files are current, no skip and no unsafe flag, tests, example and page"
command -v swift >/dev/null 2>&1 || { echo "ERROR: required tool swift is not installed"; exit 1; }
python3 -I tools/gen_swift.py --check
if grep -rIE 'XCTSkip|unsafeFlags' swift --include='*.swift' --exclude-dir=.build; then fail "Swift: XCTSkip and unsafeFlags are not allowed in swift/"; fi
swift_flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")
mkdir -p target/swift
swift test "${swift_flags[@]}" > target/swift/test.log 2>&1 || { cat target/swift/test.log; fail "Swift: tests failed"; }
cat target/swift/test.log
if grep -Eiq 'skipped' target/swift/test.log; then fail "Swift: a test was skipped"; fi
grep -Eq 'Executed [1-9][0-9]* tests?' target/swift/test.log || fail "Swift: zero tests executed"
swift run "${swift_flags[@]}" RiceMathAcousticsExample > target/swift/example.out
python3 -I tools/check_swift_page.py target/swift/example.out

step "C#: build with no package source, format check, tests"
mkdir -p target/csharp/nosrc
cargo run --offline --locked $J --quiet -p ricemath-acoustics-wasm --example fixture_results > target/csharp/fixture_results.tsv
dotnet build csharp/tests/RiceMath.Acoustics.Tests.csproj -p:RestoreSources="$PWD/target/csharp/nosrc" --nologo -v q
dotnet format csharp/tests/RiceMath.Acoustics.Tests.csproj --verify-no-changes --no-restore
python3 -I tools/gen_csharp_propagate.py --check
bash csharp/tests/run.sh

step "C#: NuGet package with the C library for this platform, replay from the package"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) nuget_rid=linux-x64 ;;
  Linux-aarch64|Linux-arm64) nuget_rid=linux-arm64 ;;
  *) fail "NuGet step: unsupported gate platform $(uname -s)-$(uname -m)" ;;
esac
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/csharp/stage target/csharp/nupkg target/csharp/pkg-cache target/csharp/obj/pkg-tests target/csharp/bin/pkg-tests
mkdir -p "target/csharp/stage/runtimes/$nuget_rid/native" target/csharp/nupkg
cp target/release/libricemath_acoustics_capi.so "target/csharp/stage/runtimes/$nuget_rid/native/"
dotnet pack csharp/src/RiceMath.Acoustics.csproj -c Release --nologo -v q -p:NativeStage="$PWD/target/csharp/stage" -o target/csharp/nupkg
test -s "target/csharp/nupkg/RiceMath.Acoustics.$cargo_version.nupkg" || fail "NuGet package version is not the version of Cargo.toml ($cargo_version)"
python3 -I - "target/csharp/nupkg/RiceMath.Acoustics.$cargo_version.nupkg" "$cargo_version" "$nuget_rid" <<'PY_NUGET'
import re
import sys
import zipfile

path, version, rid = sys.argv[1:4]
with zipfile.ZipFile(path) as package:
    names = package.namelist()
    nuspec = package.read(next(n for n in names if n.endswith(".nuspec"))).decode()
    for needed in (f"runtimes/{rid}/native/libricemath_acoustics_capi.so", "README.md", "lib/net10.0/RiceMath.Acoustics.dll", "lib/net10.0/RiceMath.Acoustics.xml"):
        if needed not in names:
            sys.exit(f"NuGet package lacks {needed}")
for field, pattern in (
    ("id", r"<id>RiceMath\.Acoustics</id>"),
    ("version", rf"<version>{re.escape(version)}</version>"),
    ("license", r"<license type=\"expression\">MIT OR Apache-2\.0</license>"),
    ("readme", r"<readme>README\.md</readme>"),
    ("repository", r"<repository [^>]*url=\"https://github\.com/ricemath/ricemath-acoustics\""),
    ("projectUrl", r"<projectUrl>https://ricemath\.com/?</projectUrl>"),
    ("description", r"<description>[^<]+</description>"),
):
    if not re.search(pattern, nuspec):
        sys.exit(f"NuGet package metadata lacks {field}")
if "<dependency " in nuspec:
    sys.exit("NuGet package has a dependency")
print("NuGet package metadata ok")
PY_NUGET
dotnet build csharp/tests/RiceMath.Acoustics.Tests.csproj --nologo -v q -p:PackageFolder="$PWD/target/csharp/nupkg" -p:PackageVersion="$cargo_version" -p:BaseIntermediateOutputPath="$PWD/target/csharp/obj/pkg-tests/" -p:BaseOutputPath="$PWD/target/csharp/bin/pkg-tests/"
env -u RICEMATH_ACOUSTICS_LIB dotnet target/csharp/bin/pkg-tests/Debug/net10.0/RiceMath.Acoustics.Tests.dll target/csharp/fixture_results.tsv

step "Visual Basic: build with no package source, tests, example and page"
command -v dotnet >/dev/null 2>&1 || { echo "ERROR: required tool dotnet is not installed"; exit 1; }
mkdir -p target/vb/nosrc
for vb_project in vb/example/Example.vbproj vb/tests/RiceMath.Acoustics.Vb.Tests.vbproj; do
  dotnet build "$vb_project" -c Release -warnaserror -p:RestoreSources="$PWD/target/vb/nosrc" --nologo -v q
done
RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so" dotnet target/vb/bin/RiceMath.Acoustics.Vb.Tests/Release/net10.0/RiceMath.Acoustics.Vb.Tests.dll target/csharp/fixture_results.tsv
RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example.out
python3 -I tools/check_vb_page.py target/vb/example.out

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-acoustics-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_acoustics_capi.a

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for fixture_copy in go/testdata/fixtures/*; do
  fixture_name=${fixture_copy##*/}
  cmp -s "$fixture_copy" "tests/fixtures/$fixture_name" || fail "$fixture_copy differs from tests/fixtures/$fixture_name"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in 'linux arm64' 'darwin arm64' 'windows amd64' 'js wasm' 'linux s390x'; do
  read -r go_os go_arch <<< "$pair"
  (cd go && CGO_ENABLED=0 GOOS="$go_os" GOARCH="$go_arch" go build ./...)
  if [ "$go_arch" = s390x ]; then
    (cd go && CGO_ENABLED=0 GOOS="$go_os" GOARCH="$go_arch" go vet ./...)
  fi
done
step "Go: the module alone (a copy of go/ outside the repository)"
module_tmp="${TMPDIR:-/tmp}/ricemath-go-$$"; mkdir -p "$module_tmp"
module_archive="$module_tmp/repository.tar"
git archive --format=tar HEAD go > "$module_archive"
tar -xf "$module_archive" -C "$module_tmp"
(
  cd "$module_tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/acoustics
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$module_tmp"

step "Ada: every function with an uncertainty form has a same-name overload or a reason"
python3 -I tools/check_ada_coverage.py --self-test
python3 -I tools/check_ada_coverage.py

step "Ada: gate regression tests"
node --test ada/tests/gate.mjs
bash ada/gate.sh

step "Fortran: binding, measured calls and tests"
bash fortran/gate.sh

require_tool cobc
bash cobol/gate.sh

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
RICEMATH_ACOUSTICS_WASM="$PWD/target/wasm/acoustics.wasm" node --test wasm/tests/readme.mjs wasm/tests/uncertain.mjs wasm/tests/recording.mjs wasm/tests/whole_task.mjs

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
cargo check --offline --locked $J --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3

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
  # The source package comes first: copy_capi.py puts licence copies in python/, and maturin refuses a
  # licence file that it finds both there and in the repository root.
  find python -maxdepth 1 \( -name 'LICENSE-*' -o -name 'NOTICE' \) -delete
  rm -rf target/sdist
  (cd python && maturin sdist --out ../target/sdist)
  python3 -I tools/check_sdist.py target/sdist
  cargo build --offline --locked $J --release -p ricemath-acoustics-capi
  python3 python/tools/copy_capi.py
  # Reuse the checked pyo3 build directory and keep wheel compilation CPU-limited.
  (cd python && maturin build --release --locked --offline $J --target-dir ../target/pyo3 -o ../target/wheels)
  find python/pyrmathacoustics/_lib -depth -delete
  mapfile -t wheels < <(find target/wheels -name 'pyrmathacoustics-0.1.2-cp311-abi3-*.whl')
  [ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one pyrmathacoustics-0.1.2-cp311-abi3-*.whl: ${wheels[*]}"
  python3 -I - "${wheels[0]}" <<'PY_WHEEL_NOTICE'
import pathlib
import sys
import zipfile

wheel = sys.argv[1]
with zipfile.ZipFile(wheel) as archive:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        inside = [n for n in archive.namelist() if n.endswith(".dist-info/licenses/" + name)]
        if len(inside) != 1:
            sys.exit(f"wheel: expected one {name} in dist-info/licenses, found {inside}")
        if archive.read(inside[0]) != pathlib.Path(name).read_bytes():
            sys.exit(f"wheel: {inside[0]} differs from the root {name}")
PY_WHEEL_NOTICE
  # No pipe into grep -q: it exits at the first match, and pipefail then reports the writer's
  # broken pipe as a missing file.
  wheel_files=$(python3 -m zipfile -l "${wheels[0]}")
  grep -q 'pyrmathacoustics/_native_pyo3\.abi3\.so' <<< "$wheel_files" \
    || fail "the wheel holds no pyo3 module pyrmathacoustics/_native_pyo3: ${wheels[0]}"
  grep -q 'pyrmathacoustics/_lib/libricemath_acoustics_capi\.so' <<< "$wheel_files" \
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
  step "Python: source package installs and replays without a built C library (no _lib/, no RICEMATH_ACOUSTICS_LIB)"
  bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv
else
  echo "SKIPPED: maturin or pytest is not installed"
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
shopt -s globstar nullglob
perl_files=(perl/**/Makefile.PL perl/**/*.pm perl/**/*.t perl/**/*.pl)
shopt -u globstar nullglob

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

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Perl: standalone CPAN tarball test"
if "$perl_tests_ready"; then
  python3 -I - <<'PY_CPAN'
import os
import pathlib
import shutil
import subprocess
import tarfile
import tempfile

root = pathlib.Path.cwd()
with tempfile.TemporaryDirectory(prefix="ricemath-cpan-") as temporary:
    base = pathlib.Path(temporary)
    source = base / "src"
    shutil.copytree(root / "perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=source, check=True, timeout=50)
    output = base / "out"
    output.mkdir()
    with tarfile.open(source / "Math-RiceMath-Acoustics-v0.1.2.tar.gz") as archive:
        archive.extractall(output, filter="data")
    unpacked = output / "Math-RiceMath-Acoustics-v0.1.2"
    environment = dict(os.environ)
    environment["RICEMATH_ACOUSTICS_LIB"] = str(root / "target/release/libricemath_acoustics_capi.so")
    environment.pop("RICEMATH_ACOUSTICS_RESULTS", None)
    for command in (["perl", "Makefile.PL"], ["make", "test"]):
        subprocess.run(command, cwd=unpacked, env=environment, check=True, timeout=50)
PY_CPAN
fi

excel_files=$(find excel/src excel/tests -name '*.ts' | sort)

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs does not exist yet"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  # shellcheck disable=SC2086
  tsc --noEmit --target ES2022 --module ESNext --moduleResolution Bundler --strict --erasableSyntaxOnly \
    --allowImportingTsExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck \
    --types node --typeRoots "$JS_TOOLS/node_modules/@types" $excel_files wasm/js/acoustics.d.ts
else
  fail "required tool @types/node is not installed under $JS_TOOLS"
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required tool typescript-eslint is not installed under $JS_TOOLS"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' \
  | grep -vE 'eslint-disable(-next-line)? [@A-Za-z0-9/_-]+ -- .+'; then
  fail "eslint-disable needs a rule and ' -- <reason>'"
fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml does not exist yet"
fi

step "Excel: custom functions under Node over the wasm module"
[ -f target/wasm/acoustics.wasm ] || fail "required target target/wasm/acoustics.wasm is not built"
[ -f target/wasm/fixture_results.tsv ] || fail "required target target/wasm/fixture_results.tsv is not built"
RICEMATH_ACOUSTICS_WASM="$PWD/target/wasm/acoustics.wasm" RICEMATH_ACOUSTICS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs does not exist yet"
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric; do require_tool "$tool"; done
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/
python3 -I - <<'PY_MATLAB'
import pathlib
import re
for path in pathlib.Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style.* -- \S", line):
            raise SystemExit(f"{path}: style exception needs a reason")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+,\s*"[^"]+",\s*"[^"]+"\)', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
PY_MATLAB
step "MATLAB: MEX gateway C lint"
require_tool mkoctfile
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_OCTAVE=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$MATLAB_OCTAVE" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_OCTAVE"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
require_tool octave
cargo build --offline --locked $J --release -p ricemath-acoustics-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex $MATLAB_INC matlab/src/mex_core.c target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_acoustics_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-acoustics-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ACOUSTICS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target x86_64-pc-windows-gnu -p ricemath-acoustics-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target x86_64-pc-windows-gnu -p ricemath-acoustics-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1) || fail "XLL native library discovery failed"
NATIVE=$(sed -n 's/.*native-static-libs: //p' <<< "$NATIVE" | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_acoustics_capi.a"
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_acoustics.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
require_tool clang-tidy
require_tool cppcheck
XLL_INCLUDE=$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include
for source in excel-xll/src/xll.c excel-xll/tests/harness.c; do
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet "$source" -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet --platform=win64 -Icapi/include -Iexcel-xll/src "$source"
done
step "XLL: UDF harness under wine"
require_tool wine
cargo run --offline --locked $J --quiet -p ricemath-acoustics-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/runtime target/xll/tmp
chmod 700 target/xll/runtime
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" XDG_RUNTIME_DIR="$PWD/target/xll/runtime" TMPDIR="$PWD/target/xll/tmp" TEMP="$PWD/target/xll/tmp" TMP="$PWD/target/xll/tmp" wine target/xll/harness.exe target/xll/ricemath_acoustics.xll target/xll/fixture_results.tsv tests/fixtures

step "R: required tools"
require_tool R
require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is not installed"
step "R: generated files are current"
python3 -I r/tools/gen_r.py --check
step "R: build the package (r/) and run its tests"
bash r/tools/run.sh

printf '\nGATE GREEN\n'
