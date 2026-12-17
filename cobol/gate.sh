#!/usr/bin/env bash
# Run from the repository root, after the C library is built (target/release).
# Needs GnuCOBOL 3 or later. All output belongs under target/cobol.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }

command -v cobc >/dev/null 2>&1 || fail "required tool cobc is not installed"
version=$(cobc --version | sed -n '1s/.* //p')
[ "${version%%.*}" -ge 3 ] || fail "cobc must be GnuCOBOL 3 or later, found $version"

step "COBOL: every function from COBOL, against the C library and the fixtures"
node cobol/test/replay.mjs

step "COBOL: example of cobol/README.md, output as in the document"
out="$PWD/target/cobol"
mkdir -p "$out"
cobc -x -fstatic-call -fno-gen-c-decl-static-call \
  -A "-include ricemath_acoustics.h -I$PWD/capi/include -Wno-incompatible-pointer-types" \
  -I cobol/copy cobol/examples/example.cob target/release/libricemath_acoustics_capi.a \
  -ldl -lpthread -lm -o "$out/example"
awk '/^<!-- expected output of cobol\/examples\/example.cob -->$/ { marked = 1; next } marked && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' cobol/README.md > "$out/example.expected"
test -s "$out/example.expected"
"$out/example" > "$out/example.actual"
diff -u "$out/example.expected" "$out/example.actual"
# The program in the document is the program that was run.
awk '/^<!-- source of cobol\/examples\/example.cob -->$/ { marked = 1; next } marked && /^```cobol$/ { block = 1; next } block && /^```$/ { exit } block { print }' cobol/README.md > "$out/example.readme.cob"
diff -u cobol/examples/example.cob "$out/example.readme.cob"
