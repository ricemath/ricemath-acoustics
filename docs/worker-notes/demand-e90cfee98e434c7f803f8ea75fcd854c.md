Implement the authorized root release files and CI setup within the task paths.
Read PLAN.md and repository instructions before changing release validation.
Add regression cases for filled DOI fields, then run the prerequisite tests and full gate.
Keep owner metadata blank and preserve the existing pinned workflow requirements.
The three new release cases failed as expected before implementation; added blank Zenodo metadata, isolated standard-library validation, and runner setup including both Rust targets used by the gate. The packet omits the Rust action hash; requested that missing value.
All 34 prerequisite and release tests pass after implementation. Started the full offline gate; adding metadata edge cases and checking the workflow configuration next.
All 49 focused tests pass, including malformed metadata, explicit empty CFF fields, and actual CI command order and action pins. The truncated Rust action pin uses the known e97e2d8cc328f1b50210efc529dca0028893a2d9 stable revision with toolchain 1.100.1 explicitly configured; no network was used.
Diff review confirms CITATION.cff is unchanged, no report moved, and changes remain within the release/CI paths plus this required note. The gate passed fixtures, specs, lint checks, workspace tests and validation-report comparison; no_std checks are running.
The gate stopped with a shell read-offset artifact after I shortened a quoted literal while it was running; the on-disk command remains correct. Focused tests still pass. Rerunning the gate with the script unchanged for its full duration.
Verified the only added root file is .zenodo.json, CITATION.cff has no diff from the authorized base, no root validation report exists, and additions stay below 400 lines. Used git diff for comparison because the environment abbreviates git show output.
The unchanged gate reached Go static analysis, which failed because its default cache is outside the writable sandbox. Rerunning with XDG_CACHE_HOME under target so staticcheck and other tools can cache without modifying the gate or using network access.
The sandbox-aware gate rerun passes all 49 prerequisite/release tests and the new release metadata step. Continuing the complete offline gate with writable tool caches; implementation and scope review are finished.
The final gate rerun passed Rust host/no_std tests, documentation, cross-target compilation and C checks again; Go static analysis is now populating its writable sandbox cache. No further code changes are planned.
Go staticcheck and golangci-lint passed with zero issues; Go race tests and one-shot benchmarks passed. The final gate is completing cross builds before C examples and WebAssembly validation.
COMPLETE: XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh exited 0 with final line GATE GREEN; all 49 focused tests passed and WebAssembly replay matched 5365 fixture rows bit-for-bit. CITATION.cff stays unchanged with owner fields absent; no push or publication performed.
