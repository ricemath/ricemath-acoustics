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

step "COBOL: example of the recording and loudness calls, output as in the document"
cobc -x -fstatic-call -fno-gen-c-decl-static-call \
  -A "-include ricemath_acoustics.h -I$PWD/capi/include -Wno-incompatible-pointer-types" \
  -I cobol/copy cobol/examples/example_recording.cob target/release/libricemath_acoustics_capi.a \
  -ldl -lpthread -lm -o "$out/example_recording"
awk '/^<!-- expected output of cobol\/examples\/example_recording.cob -->$/ { marked = 1; next } marked && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' cobol/README.md > "$out/example_recording.expected"
test -s "$out/example_recording.expected"
"$out/example_recording" > "$out/example_recording.actual"
diff -u "$out/example_recording.expected" "$out/example_recording.actual"
awk '/^<!-- source of cobol\/examples\/example_recording.cob -->$/ { marked = 1; next } marked && /^```cobol$/ { block = 1; next } block && /^```$/ { exit } block { print }' cobol/README.md > "$out/example_recording.readme.cob"
diff -u cobol/examples/example_recording.cob "$out/example_recording.readme.cob"

step "COBOL: -U calls (generated copybooks), reference rows, covariance, notes"
python3 -I tools/gen_cobol_measured.py --check
cobc -x -fstatic-call -fno-gen-c-decl-static-call \
  -A "-include ricemath_acoustics_uncertain.h -I$PWD/capi/include -Wno-incompatible-pointer-types" \
  -I cobol/copy cobol/test/check_measured.cob target/release/libricemath_acoustics_capi.a \
  -ldl -lpthread -lm -o "$out/check_measured"
"$out/check_measured"

step "COBOL: example of the -U calls (note access), output as in the document"
cobc -x -fstatic-call -fno-gen-c-decl-static-call \
  -A "-include ricemath_acoustics_uncertain.h -I$PWD/capi/include -Wno-incompatible-pointer-types" \
  -I cobol/copy cobol/examples/example_measured.cob target/release/libricemath_acoustics_capi.a \
  -ldl -lpthread -lm -o "$out/example_measured"
awk '/^<!-- expected output of cobol\/examples\/example_measured.cob -->$/ { marked = 1; next } marked && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' cobol/README.md > "$out/example_measured.expected"
test -s "$out/example_measured.expected"
"$out/example_measured" > "$out/example_measured.actual"
diff -u "$out/example_measured.expected" "$out/example_measured.actual"
awk '/^<!-- source of cobol\/examples\/example_measured.cob -->$/ { marked = 1; next } marked && /^```cobol$/ { block = 1; next } block && /^```$/ { exit } block { print }' cobol/README.md > "$out/example_measured.readme.cob"
diff -u cobol/examples/example_measured.cob "$out/example_measured.readme.cob"
