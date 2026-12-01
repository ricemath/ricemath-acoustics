I will document the public crate API and package metadata within the assigned scope.
I will derive quantities, units, input rules, and validation claims from repository sources.
I will copy README Rust examples into integration tests, then run the declared gate.
I will preserve fixtures, source implementations, the task plan, and dependency settings.
Read the public exports, specs, provenance, and gate; confirmed 35 functions and no bindings. Added acceptance tests first; the metadata include must fail until the new file exists.
- 2026-12-01T16:05:51Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-8ae9d8f228b14ddebfa512865c4e9df4.md, tests/doc_examples.rs.
The initial test failed because docs/metadata.toml was absent. Wrote the README, complete function index, reserved guide links, and repository/package descriptions; now checking examples and the full gate.
Focused integration tests passed (5 tests, 0.03 s), including API index coverage, Rust block/test equality, and metadata limits. Both metadata files parse as TOML; the full gate is in progress.
The gate found two clippy assertions that should use assert_ne; corrected those assertions without lint exceptions and restarted the gate.
