I will inspect the XLL ABI, registration harness, and gate changes against the repository rules.
I will reproduce the failing gate checks before changing their implementation.
I will keep changes within the assigned task and validate focused tests followed by tools/gate.sh.
Reproduced five setup-coverage failures: XLL target variable is parsed as a literal; CI setup lacks Windows build/runtime prerequisites.
Added failing prerequisite/installer regressions, then made XLL requirements explicit at gate startup and in CI setup; one installer-removal test exposed a missing package-name mapping; correcting it before rerunning.
All 89 focused Node prerequisite regressions now pass, including missing compiler, Wine, Windows target, and installer removal. Full gate restarted after the mapping fix.
Full gate passed all 89 prerequisite checks, workflow checks, fixture integrity and spec checks; Rust build/lint checks are running. Shell syntax checks passed.
Full gate passed Rust formatting, Clippy and lint baseline checks; C lint is running before the remaining language gates and XLL harness.
C, JavaScript, Python and shell lint checks passed; the gate is now compiling/running the Rust test suites.
- 2026-12-14T22:43:09Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-05d8383032ad4e13bcb04a5fbdd6e78e.md, excel/src/functions.ts, excel/tests/lib/fixtures.ts, excel/tests/replay.test.ts, tools/gate.sh.
Gate continues through the remaining test/build stages; reviewing live command output for failures.
Gate continues through the remaining test/build stages; reviewing live command output for failures.
Gate stopped at Go staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME in an authorized temporary directory. Rust and C tests passed.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
Full gate rerun with writable temporary cache continues; checking streamed test results.
XLL cross-build passed with -Werror; MATLAB and all earlier language gates passed; XLL lint and Wine harness are the final checks.
Wine harness startup failed on a read-only /run/user/1000 server directory after XLL build and lint passed; investigating a temporary runtime override.
Final: fixed explicit XLL gate prerequisites and CI installation coverage; 89 Node regressions pass. Full gate passed through XLL build and lint, but Wine cannot create its server under read-only /run/user/1000; temporary environment overrides did not resolve this host restriction. No harness or numerical source change was needed.
