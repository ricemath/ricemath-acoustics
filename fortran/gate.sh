#!/usr/bin/env bash
# Run from the repository root, after the C library is built (target/release).
# With fpm: fpm test. Without fpm: gfortran builds the same module and test by hand.
# All output belongs under target/fortran.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

if ! command -v gfortran >/dev/null 2>&1; then
  echo "SKIPPED: gfortran is not installed; Fortran build and tests"
  exit 0
fi
out="$PWD/target/fortran"
mkdir -p "$out"
lib="$PWD/target/release/libricemath_acoustics_capi.a"
test -s "$lib"

step "Fortran: build with warnings as errors, and test"
gfortran -std=f2018 -Wall -Wextra -Werror -J "$out" -c fortran/src/ricemath_acoustics.f90 -o "$out/ricemath_acoustics.o"
gfortran -std=f2018 -Wall -Wextra -J "$out" -I "$out" fortran/test/check_acoustics.f90 "$out/ricemath_acoustics.o" \
  "$lib" -ldl -lpthread -lm -o "$out/check_acoustics"
(cd fortran && "$out/check_acoustics")

step "Fortran: loudness and recording functions, replay of the reference data"
gfortran -std=f2018 -Wall -Wextra -J "$out" -I "$out" fortran/test/check_loudness.f90 "$out/ricemath_acoustics.o" \
  "$lib" -ldl -lpthread -lm -o "$out/check_loudness"
(cd fortran && "$out/check_loudness")

step "Fortran: example of the level calls, output as in the document"
awk '/^<!-- source of the level example -->$/ { marked = 1; next } marked && /^```fortran$/ { block = 1; next } block && /^```$/ { exit } block { print }' fortran/README.md > "$out/example_levels.f90"
awk '/^<!-- expected output of the level example -->$/ { marked = 1; next } marked && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' fortran/README.md > "$out/example_levels.expected"
test -s "$out/example_levels.f90"
test -s "$out/example_levels.expected"
gfortran -std=f2018 -Wall -Wextra -J "$out" -I "$out" "$out/example_levels.f90" "$out/ricemath_acoustics.o" \
  "$lib" -ldl -lpthread -lm -o "$out/example_levels"
"$out/example_levels" | diff -u "$out/example_levels.expected" -

step "Fortran: measured module (generated), build with warnings as errors, and test"
python3 -I tools/gen_fortran_measured.py --check
gfortran -std=f2018 -Wall -Wextra -Werror -J "$out" -I "$out" -c fortran/src/ricemath_acoustics_measured.f90 -o "$out/measured.o"
gfortran -std=f2018 -Wall -Wextra -Werror -J "$out" -I "$out" -c fortran/test/measured_dispatch.f90 -o "$out/dispatch.o"
gfortran -std=f2018 -Wall -Wextra -J "$out" -I "$out" fortran/test/check_measured.f90 "$out/dispatch.o" \
  "$out/measured.o" "$out/ricemath_acoustics.o" "$lib" -ldl -lpthread -lm -o "$out/check_measured"
(cd fortran && "$out/check_measured")

step "Fortran: fpm test"
if command -v fpm >/dev/null 2>&1; then
  (cd fortran && fpm test --flag "-std=f2018" --link-flag "-L$PWD/../target/release -lricemath_acoustics_capi -ldl -lpthread -lm" --build-dir "$out/fpm")
else
  echo "SKIPPED: fpm is not installed; fpm test"
fi
