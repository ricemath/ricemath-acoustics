#!/usr/bin/env bash
# Run from the repository root. All output belongs under target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

export RICEMATH_ADA_OBJ="$PWD/target/ada"
step "Ada: build, warnings are errors"
if command -v gprbuild >/dev/null 2>&1; then
  (cd ada && gprbuild -q -j2 -P ricemath_acoustics.gpr)
else
  echo "SKIPPED: gprbuild is not installed; Ada build"
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  (cd ada && gnatformat --check -P ricemath_acoustics.gpr)
else
  echo "SKIPPED: gprbuild or gnatformat is not installed; Ada format"
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  (cd ada && gnatcheck -q -P ricemath_acoustics.gpr -rules -from=gnatcheck.rules)
else
  echo "SKIPPED: gprbuild or gnatcheck is not installed; Ada rules"
fi

step "Ada: gnatprove level 2, silver"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  (cd ada && gnatprove -P ricemath_acoustics.gpr --level=2 --mode=silver -j2)
else
  echo "SKIPPED: gprbuild or gnatprove is not installed; Ada SPARK proof"
fi

step "Ada: AUnit tests (Float and Long_Float)"
if command -v gprbuild >/dev/null 2>&1 && gprls -P ada/tests/ricemath_acoustics_tests.gpr >/dev/null 2>&1; then
  gprbuild -q -j2 -P ada/tests/ricemath_acoustics_tests.gpr
  "$RICEMATH_ADA_OBJ/tests/run_tests"
else
  echo "SKIPPED: gprbuild or AUnit is not installed; Ada tests"
fi

