I will inspect the repository plan, rules, and existing C API changes before editing.
I will implement the authorized C boundary and unit tests within the named files.
I will check exact core-result bits, error positions, and no_std compilation.
I will run the declared project gate and record any limits or failures here.
Tests were written first and failed on missing exports; implemented the 14 paired wrappers and stateless boundary helpers next.
Six focused tests pass. Clippy exposed documentation, const MSRV, and safety-comment placement issues; corrected these without lint exceptions and simplified guard.
Workspace clippy and lint checks pass; the required no_std rlib build passes. Full workspace tests pass; the gate is continuing through no_std tests and docs.
Completed: all 14 f64/f32 exports and tests are written; no_std rlib passes; tools/gate.sh exited 0 with final line GATE GREEN. Exact manifest, lockfile, and AGENTS.md edits verified; no lint exceptions or core changes.
