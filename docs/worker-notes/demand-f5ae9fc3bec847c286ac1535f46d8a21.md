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
Confirmed baseline failure by running cppcheck on smoke.c alone (exit 1). README documentation tests passed (17 tests); remaining gate checks continue. Owner question records the protected-path blocker.
All 35 named core function definitions match the scoped base (documentation/new functions only outside them); no signature or function-body changes to report. Workspace and README tests passed; no_std checks running.
Remaining gate passed workspace tests, replay/thread checks, validation report, host no_std tests and rustdoc; microcontroller and Go checks in progress.
Remaining gate passed core/C microcontroller builds, C smoke (238 checks), Go build/vet and formatting; staticcheck hit read-only default cache. Retrying affected Go checks with XDG_CACHE_HOME under /tmp.
Go staticcheck/golangci-lint passed with writable XDG cache (0 issues); race tests and cross builds now running. Final source review confirms gate diff only appends the required example step.
Go race/benchmark run still active; no further implementation edits needed. Full gate remains blocked only by protected smoke-test lint findings; suggested commit validation notes include the 12-second failed full gate and successful deliberate output mismatch test.
Go race tests passed for core and cgo packages; waiting for benchmarks/cross builds and final static/shared example step.
Go benchmarks passed; cross builds are the final pending checks. No fixtures, core source, C boundary source or existing C tests were edited.
Cross builds still running without reported failures; all task-specific checks passed. The full gate cannot be green within allowed paths because smoke.c cppcheck constVariable findings require an owner decision recorded in NEEDS_OWNER.json.
Final: all requested implementation is written (six files, 301 added lines); positive static/shared, mismatch and missing-cc checks passed. Remaining gate checks passed, including Go cross builds and final example (Go/example retry 126.8 seconds). Full tools/gate.sh failed after 12 seconds on ten pre-existing cppcheck constVariable findings in forbidden capi/tests/smoke.c; no existing gate step was changed. NEEDS_OWNER.json requests authorization for that repair; no git writes performed.
