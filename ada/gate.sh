#!/usr/bin/env bash
# Run from the repository root. All output belongs under target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

export RICEMATH_ADA_OBJ="$PWD/target/ada"
if [ -d "${HOME:-}/.local/opt/gnatcheck/gate-bin" ]; then PATH="${HOME:-}/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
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
  mkdir -p "$RICEMATH_ADA_OBJ"
  report="$RICEMATH_ADA_OBJ/gnatcheck.out"
  rm -f "$report"
  rc=0
  (cd ada && gnatcheck -q -P ricemath_acoustics.gpr -o "$report" -rules -from=gnatcheck.rules) || rc=$?
  if [ "$rc" -ne 0 ]; then
    if [ -s "$report" ] && grep -E '^[^ :]+:[0-9]+:[0-9]+: ' "$report"; then :; elif [ -s "$report" ]; then cat "$report"; fi
    echo "ERROR: gnatcheck exit code $rc" >&2
    exit 1
  fi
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
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
if command -v gprbuild >/dev/null 2>&1; then
  if ! gprls -P aunit >/dev/null 2>&1; then
    echo "ERROR: AUnit is not installed or not found by gprls -P aunit" >&2
    exit 1
  fi
  gprbuild -q -j2 -P ada/tests/ricemath_acoustics_tests.gpr
  "$RICEMATH_ADA_OBJ/tests/run_tests"
else
  echo "SKIPPED: gprbuild is not installed; Ada tests"
fi
