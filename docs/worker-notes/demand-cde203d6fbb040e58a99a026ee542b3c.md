Check existing C exports and prior changes against the ten requested levels and room functions.
Add missing bit-exact, error-detail, null-output, replay and C smoke coverage within authorized paths.
Regenerate derived headers and permitted MATLAB output if needed; run focused tests and the project gate.
Keep the existing branch and leave git writes to the launcher.
Existing ten export pairs, header, C smoke calls, replay mappings and 55-function README count are present; focused tests passed (60 unit, 2 integration). Added fixed-array null-input precedence tests in both precisions; full gate running.
Gate failed only at wasm::tests::c_names_and_errors: C catalog 55 versus Wasm part-one catalog 47. Applied the owner-authorized count-assertion adjustment, preserving prefix name/order verification; no MATLAB generator or generated directory exists in this checkout. New C null-input tests pass (62 unit, 2 integration).
Wasm focused tests pass (38); generated C header check passes. Full gate rerun passes workspace tests including 62 C unit tests and the new null-array cases; awaiting remaining no_std, symbol, C smoke and Go checks.
Full gate passes no_std host tests, documentation, microcontroller core/C static builds, generated header and exported-symbol agreement, and all 372 C smoke checks. Go build/vet passed; lint and race checks remain in progress.
Gate stopped at Staticcheck because its default cache is outside writable roots. Rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/tool-cache; no persisted settings or gate edits.
Writable-cache gate rerun passes Staticcheck/golangci-lint (zero issues), Go race tests and benchmarks. Cross builds and final C documentation example remain; no further source changes needed.
COMPLETE: tools/gate.sh exited 0 with final line GATE GREEN using writable tool caches. All ten requested f64/f32 export pairs verified; no skipped functions or core signature changes found. Added null-array precedence coverage and adjusted only the owner-authorized Wasm catalog assertion. Header regenerated unchanged; no MATLAB generation paths exist. No git writes performed.
