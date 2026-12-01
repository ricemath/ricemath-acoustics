Read repository rules and existing guides before drafting the remaining task pages.
Add a guide index that maps common engineering questions to the available pages.
Mirror new Rust examples in integration tests and verify repository links.
Run focused documentation tests, then the declared project gate; keep changes within documentation and its tests.
Existing guides cover four groups; five pages and the index remain. CodeGraph has no indexed files, so direct repository reads supply the specifications.
Added acceptance checks; the index coverage test fails because index.md is absent. Drafted level and room guides from specs and validation report; drafting impulse and partition guides next.
Drafted all five remaining task guides and the index question map; copied each new example into its named Rust integration test. Running focused examples and link checks next.
Focused run: all executable examples, README coverage and local link checks pass; text matching caught rustfmt wrapping. Synchronized guide bodies and corrected extraction around nested braces.
All 17 focused tests pass and the full gate ends GATE GREEN, including no_std target build. Final numerical-table audit found transcription errors; synchronized all new accuracy rows directly from the unchanged report.
Final link audit found one pre-existing README link to a directory rather than a file. Replaced it with a concrete specification link and strengthened the link test to require files; rerunning the final gate.
Complete: all nine README task groups have guides and question-map entries; 120 links resolve to files and 18 new accuracy rows match the report. All 17 documentation tests pass; final tools/gate.sh ends GATE GREEN.
