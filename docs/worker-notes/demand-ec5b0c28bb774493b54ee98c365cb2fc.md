# Worker notes
- Plan: remove withdrawn-function examples from docs/ada.md and docs/excel.md; replace other examples with non-withdrawn calls and real output.
- Add check in tools/ (page check) that flags code blocks calling withdrawn names, with self-test (one bad, one good page).
- Fix red gate: tools/check_withdrawn_examples.py lacks ruff baseline entries (lint).
- Only run focused checks; not full gate.
- fixed ruff issues in check_withdrawn_examples.py (6 lint hits)
- ran ruff baseline on tools/tests py, doc_examples cargo test; committing
- last: done; lint fix committed cf98a689; no more changes.
