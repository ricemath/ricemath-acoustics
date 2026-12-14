Complete the assigned XLL UDF and fixture replay task within the existing architecture.
Read PLAN.md, repository rules, and current XLL sources before making changes.
Verify the imported work and add focused checks for any remaining gaps.
Run tools/gate.sh and record its outcome; leave git writes to the launcher.
Initial inspection found all 63 UDF rows and replay already present; started the full gate to identify remaining merged-source or validation failures.
The gate requires bash; corrected the invocation after sh rejected its existing here-string syntax. Review found replay and argument shapes implemented; preparing the Windows C library for focused harness validation.
Added focused C harness tests for two-row coercion, caller-cell preservation during sorting, invalid range cells, and fractional/out-of-range integer rejection; launched the Windows build and fixture replay.
The first focused link omitted Rust native synchronization libraries; rerunning with cargo native-static-libs discovery, matching the gate. Full gate continues through Rust tests.
Clang-tidy found the new tests require a direct stdlib.h include for free; added it. Focused link now uses the exact Rust native-library set.
Focused checks remain in progress; new test source passes diff whitespace checks, and no implementation change has yet been needed for the existing UDF shapes.
Windows XLL and harness build successfully with strict warnings. Clang-tidy and cppcheck pass. Wine cannot create its server directory under read-only /run/user/1000/wine; full gate remains running for other source failures.
Added replay error-kind checks: status 256 exposes an existing mapper inconsistency (kind zero on a nonzero status must map to VALUE, matching xll finish). Wine execution is unavailable due to sandbox runtime permissions.
Corrected replay error mapping to recognize exactly INVALID_INPUT and NO_VALUE. The isolated host check cannot include the Windows-only ABI header; Windows compilation/lints and the gate remain the available checks here.
Rust default-feature and no_std test suites have passed so far. Final replay mapper and harness changes are undergoing another focused clang-tidy/cppcheck pass.
Isolated native execution of the actual replay comparison and new error-mapping test confirms one failure before the fix and zero after. Used the repository-owned operand declarations without Windows loader declarations; final clang-tidy/cppcheck pass.
Full gate progress checked again; retaining the scoped XLL mapper fix and edge-case tests while the remaining language binding checks run.
Full gate stopped at staticcheck attempting a read-only home cache, after Go build/vet passed. Restarted with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/; no source change needed for this sandbox constraint.
Prepared an additional native execution of the same XLL and harness sources using a temporary POSIX loader shim, to exercise fixture replay despite the blocked Wine server. This supplements, and does not replace, the required Wine check.
Supplemental native loader harness passed all 63 registrations and 2687 replayed rows with zero differences; 2678 rows were skipped by the existing f32/unregistered/exact-integer rule. Missing results file also fails as required. Required Wine execution remains blocked by read-only /run.
Continued the full gate with writable caches; native XLL replay remains green with 2687 rows and no differences.
- 2026-12-14T23:49:22Z launcher: no commit for 60 s; 579 s elapsed. Files changed so far: docs/worker-notes/demand-6afc8aca26d14ef0a718d3e0630c3e1c.md, excel-xll/tests/harness.c, excel-xll/tests/replay.c, excel/src/functions.ts, excel/tests/part3.test.ts, excel/tests/replay.test.ts, matlab/generated/+ricemath/+acoustics/absorption_area.m, matlab/generated/+ricemath/+acoustics/band_filter.m, matlab/generated/+ricemath/+acoustics/centre_time.m, matlab/generated/+ricemath/+acoustics/clarity.m, matlab/generated/+ricemath/+acoustics/daily_exposure_level.m, matlab/generated/+ricemath/+acoustics/db_mean.m.
Gate checked again: Go static analysis passed with zero issues; waiting for remaining binding tests, with no new XLL source failure.
