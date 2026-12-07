# demand-6baea81f notes
- Fix vulture finding: unused TYPE_CHECKING import mpnumeric in tools/sverif/fresh_points.py.
- Replace it with typing.Any on the inner weighting function; re-run ruff, pyright, vulture and the gate.
- Any failed lint ANN401; switched to object annotation, re-running gate.
- 2026-12-07T10:15:51Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-6baea81f1d834b0fa66ffcb967abfffa.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- Done: ruff, pyright, vulture clean; tools/gate.sh exit 0, GATE GREEN.
