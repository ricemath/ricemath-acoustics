Implement caller-owned C error details in capi/src/lib.rs and append the boundary rules to AGENTS.md.
Read the repository plan and existing C boundary before editing; keep error codes and outputs intact.
Add failing Rust coverage first, then implement Fault, detail serialization, and finish.
Run the focused C crate tests, the required no-default-features build, and the project gate.
- 2026-12-02T08:57:03Z launcher: no commit for 60 s; 1616 s elapsed. Files changed so far: docs/worker-notes/demand-bce1fb3c551742cfa69cfc2408ede9d4.md.
- 2026-12-02T08:58:06Z launcher: no commit for 60 s; 1679 s elapsed. Files changed so far: docs/worker-notes/demand-bce1fb3c551742cfa69cfc2408ede9d4.md.
The new tests fail on the base for the missing detail type and signatures; implemented Fault, serialization, finish, and the export argument next.
All 12 focused tests pass, including f32/f64 errors, layout, UTF-8 boundaries, reset, panic, and concurrency; checking lints and no_std before the gate.
The no-default-features build passes; Clippy required safety comments immediately inside four test assertions, now corrected; rerunning the gate.
Workspace tests and validation-report comparison pass; the gate is now checking the core no_std tests and documentation.
Complete: all 12 focused tests, required no-default-features build, and full gate pass; gate exits 0 with GATE GREEN. No git writes or publication performed.
