#!/usr/bin/env bash
# Run from the repository root. All output belongs under target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

export RICEMATH_ADA_OBJ="$PWD/target/ada"
if [ -d "${HOME:-}/.local/opt/gnatcheck/gate-bin" ]; then PATH="${HOME:-}/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
for tool in gprbuild gprls gnatformat gnatcheck gnatprove; do
  command -v "$tool" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$tool" >&2; exit 1; }
done
step "Ada: build, warnings are errors"
if command -v gprbuild >/dev/null 2>&1; then
  (cd ada && gprbuild -q -j2 -P ricemath_acoustics.gpr)
else
  echo "MISSING TOOL: gprbuild" >&2; exit 1
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  (cd ada && gnatformat --check -P ricemath_acoustics.gpr)
else
  echo "MISSING TOOL: gnatformat" >&2; exit 1
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  report="$RICEMATH_ADA_OBJ/gnatcheck.out"
  { : > "$report"; } 2>/dev/null || true
  rc=0
  (cd ada && gnatcheck -q -P ricemath_acoustics.gpr -o "$report" -rules -from=gnatcheck.rules) || rc=$?
  if [ "$rc" -ne 0 ]; then
    found=0
    if [ -r "$report" ]; then
      while IFS= read -r line || [ -n "$line" ]; do
        if [[ "$line" =~ ^[^[:space:]:]+:[0-9]+:[0-9]+:\  ]]; then printf '%s\n' "$line"; found=1; fi
      done < "$report"
      if [ "$found" -eq 0 ]; then
        while IFS= read -r line || [ -n "$line" ]; do printf '%s\n' "$line"; done < "$report"
      fi
    fi
    echo "ERROR: gnatcheck exit code $rc" >&2
    exit 1
  fi
else
  echo "MISSING TOOL: gnatcheck" >&2; exit 1
fi

step "Ada: gnatprove level 2, silver"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  (cd ada && gnatprove -P ricemath_acoustics.gpr --level=2 --mode=silver -j2)
else
  echo "MISSING TOOL: gnatprove" >&2; exit 1
fi

step "Ada: AUnit tests (Float and Long_Float)"
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
if command -v gprbuild >/dev/null 2>&1; then
  if ! gprls -P aunit >/dev/null 2>&1; then
    echo "MISSING TOOL: AUnit" >&2
    exit 1
  fi
  gprbuild -q -j2 -P ada/tests/ricemath_acoustics_tests.gpr
  "$RICEMATH_ADA_OBJ/tests/run_tests"
else
  echo "MISSING TOOL: gprbuild" >&2; exit 1
fi
