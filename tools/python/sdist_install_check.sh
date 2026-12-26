#!/usr/bin/env bash
# Install the source package in a new virtual environment with no _lib/ folder and no RICEMATH_ACOUSTICS_LIB,
# in a folder outside the repository, then run python/tests/test_replay.py on it.
# Usage: tools/python/sdist_install_check.sh <folder with the one .tar.gz> <fixture_results.tsv>
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "sdist_install_check: expected one .tar.gz in $sdist_dir" >&2; exit 1; }
work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
unset RICEMATH_ACOUSTICS_LIB RICEMATH_ACOUSTICS_PYO3 PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
(
  cd "$work"
  export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
  # Unpack the source package and build in that folder (outside the repository). The package cannot
  # carry vendor/ (maturin refuses a ".." include), so the checked copy of the shared crate that its
  # [patch.crates-io] path names is copied in from the repository, until ricemath-core 0.1.3 is published.
  mkdir "$work/src" "$work/wheels"
  tar -xzf "${archives[0]}" -C "$work/src" --strip-components=1
  mkdir -p "$work/src/vendor/generated"
  cp -R "$root/vendor/generated/num-core" "$work/src/vendor/generated/num-core"
  if "$work/venv/bin/python" -c 'import maturin' 2>/dev/null; then
    "$work/venv/bin/python" -m pip install --quiet --no-deps --no-build-isolation "$work/src"
  else
    # maturin is only a program here (no Python module for pip): build the wheel and install it.
    (cd "$work/src" && maturin build --release --offline --out "$work/wheels")
    "$work/venv/bin/python" -m pip install --quiet --no-deps --no-index "$work"/wheels/*.whl
  fi
  site="$("$work/venv/bin/python" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
  if [ -e "$site/pyrmathacoustics/_lib" ]; then echo "sdist_install_check: _lib/ exists in the install" >&2; exit 1; fi
  "$work/venv/bin/python" -c 'import pyrmathacoustics'
  # The ctypes layer must load the C functions from the module file.
  "$work/venv/bin/python" -c 'import pyrmathacoustics._native as n, importlib.util as u, pathlib, sys; f = u.find_spec("pyrmathacoustics._native_pyo3").origin; sys.exit(pathlib.Path(n.LIB._name).resolve() != pathlib.Path(f).resolve())'
  RICEMATH_ACOUSTICS_WHEEL=1 RICEMATH_ACOUSTICS_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 \
    "$work/venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib "$root/python/tests/test_replay.py"
)
echo "sdist_install_check: source package works without a built C library"
