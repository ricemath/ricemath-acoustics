Plan: document the existing C ABI and add a C99 example with gate output comparisons.
Read repository rules and current API before editing; keep changes within the named documentation and example paths.
Verify static/shared output, deliberate expected-output mismatch, and the full project gate.
API inspection: example and guide are absent; existing ABI already includes caller-owned error details.
New gate step fails before implementation: C compiler reports missing capi/examples/example.c; implementing the example and guide next.
Added example, documentation draft and release text; capturing expected output from the compiled program next.
Static/shared example checks passed. Changing expected db_sum from 93.0102999566398 to 94.0102999566398 failed with diff; restored correct output. Simulated missing cc printed the required skip and reached GATE GREEN.
Full gate running after positive, mismatch and missing-compiler focused checks; reviewing the six task files for scope and ABI accuracy.
Full gate stopped after 12 seconds: existing cppcheck constVariable findings in capi/tests/smoke.c (forbidden task path); new example passed C lint. Checking remaining gate steps independently; no lint suppression or scope expansion.
Remaining gate checks running; full-gate failure is confined to pre-existing smoke.c const-array style diagnostics.
