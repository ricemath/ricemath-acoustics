# worker notes ACOUSTICS-PACKAGES-CARRY-LICENCE-TEXTS
- Plan: check tools/third_party_notices.py vs packet text; fix libm licence line in NOTICE; make go/NOTICE equal root NOTICE; add python/ licence copies; gate step with --check; run only the focused checks (not full gate).
- Reason: size s, 40 min limit; full gate takes ~17 min so run targeted tests only.
- go/NOTICE copied from root (was stale). Root NOTICE --check passes. Next: go licence test, python copy step.
