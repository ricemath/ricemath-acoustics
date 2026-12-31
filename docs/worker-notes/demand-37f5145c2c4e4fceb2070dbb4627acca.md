Implement the assistant function catalog and plain-language search questions from repository documentation.
Preserve the supplied checker, adapting only repository-specific construction and lint needs.
Verify examples, package resources and focused gate steps; the full gate is reserved for the factory.
Read the repository plan and Python packaging/gate conventions; building only the C library for example execution.
- 2026-12-31T12:12:19Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-37f5145c2c4e4fceb2070dbb4627acca.md.
The new resource test fails as expected before the catalog exists. mw-test selected Rust and collected no tests, so focused Python verification uses the gate's pytest command directly.
Enumerated 84 plain public APIs. decay_time is withdrawn: its catalog notice and example will report its documented error only, without testing a numerical value.
- 2026-12-31T12:14:50Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: CHANGELOG.d/assistant.md, docs/worker-notes/demand-37f5145c2c4e4fceb2070dbb4627acca.md, python/pyproject.toml, python/tests/test_assistant.py, tools/check_assistant.py, tools/gate.d/80-assistant.sh, tools/gate.sh.
Draft catalog examples all execute; added 44 questions spanning all 12 groups and the package/gate wiring. Checking rankings before final metadata and wheel validation.
Catalog and checker now pass: 84 functions, 44 questions; the resource test passes. Building an offline maturin wheel to verify installed package data and the compiled backend.
The offline wheel builds successfully and includes assistant.json. Added documentation of units, source labels and mutable buffer examples; checking the installed wheel next.
Installed-wheel resource comparison passed without checkout imports or library environment overrides; the installed compiled backend also passes all 84 examples and 44 searches. Finishing focused lint, syntax and metadata checks.
Added only documented ACOUSTICS worksheet aliases and clarified count outputs. Focused source resource/build-settings tests, both assistant gate checks, ruff and shell syntax pass; refreshing the wheel for the final catalog bytes.
Final catalog wheel rebuilt and installed; isolated pyo3 import, resource equality, 84 example replays and all 44 search questions pass. Metadata source keys and 12 groups check out; no core, fixture or dependency changes. Full gate remains for factory execution as instructed.
