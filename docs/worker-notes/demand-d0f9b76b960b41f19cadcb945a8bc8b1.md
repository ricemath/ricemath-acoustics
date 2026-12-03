Implement optional cgo wrappers over the existing C ABI, preserving Go signatures and errors.
Write fixture agreement, concurrency tests and benchmarks before wrappers.
Keep changes in go/cgo and docs/go.md, plus this required worker record.
Run focused tests, disabled-cgo builds and the declared project gate.
Confirmed 35 numeric C functions (70 precision variants); metadata functions are not numeric wrappers. CodeGraph index contains no symbols; direct source reads supply signatures.
Agreement tests written first; confirmed expected compile failure without wrappers. Added 70 wrappers with per-call detail storage and shared C boundary helpers.
All wrappers are now written; running race-enabled fixture agreement and concurrency tests before the full gate.
- 2026-12-03T00:00:25Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-d0f9b76b960b41f19cadcb945a8bc8b1.md, go/cgo/acousticscgo.go, go/cgo/acousticscgo_test.go, go/cgo/doc.go.
Compressed agreement adapters into a table-driven reflection adapter; focused race test now checks both fixture precisions.
Race tests passed: float64 634/794 and float32 730/764 successful fixture rows have equal bits; all oracle and agreement bounds passed. Fixing the sole lint finding, then measuring benchmarks and running the gate.
Focused cgo lint passes with no exceptions. Four required one-shot benchmarks passed; collecting a 100 ms benchmark run for the documentation while the project gate runs.
Documented static-library build, optional cgo API, buffer contract and measured benchmarks (139.1/340.4 ns A weighting; 8.206/248.1 ns sound speed, Go/cgo). Gate has passed Rust tests and is moving through C and Go checks.
Full gate stopped at staticcheck because its default cache is read-only. Rerunning unchanged gate with writable temporary cache environment variables.
Gate rerun passed staticcheck, golangci-lint, all race tests and all four benchmarks; cross builds are running. Only the requested code/docs and required worker notes were edited; all requested wrappers and tests are written.
Completed: unchanged tools/gate.sh exited 0 with final line GATE GREEN, including all five cross builds; host CGO_ENABLED=0 build and git diff --check also pass. Three cgo files total 797 lines; docs/go.md records benchmarks. Equal-bit counts for the launcher commit: f64 634/794, f32 730/764. No git writes or publication performed.
