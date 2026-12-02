Implement optional cgo wrappers over the existing C ABI, preserving Go signatures and errors.
Write fixture agreement, concurrency tests and benchmarks before wrappers.
Keep changes in go/cgo and docs/go.md, plus this required worker record.
Run focused tests, disabled-cgo builds and the declared project gate.
Confirmed 35 numeric C functions (70 precision variants); metadata functions are not numeric wrappers. CodeGraph index contains no symbols; direct source reads supply signatures.
Agreement tests written first; confirmed expected compile failure without wrappers. Added 70 wrappers with per-call detail storage and shared C boundary helpers.
All wrappers are now written; running race-enabled fixture agreement and concurrency tests before the full gate.
