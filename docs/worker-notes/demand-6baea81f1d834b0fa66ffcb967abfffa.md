# demand-6baea81f notes
- Fix vulture finding: unused TYPE_CHECKING import mpnumeric in tools/sverif/fresh_points.py.
- Replace it with typing.Any on the inner weighting function; re-run ruff, pyright, vulture and the gate.
- Any failed lint ANN401; switched to object annotation, re-running gate.
