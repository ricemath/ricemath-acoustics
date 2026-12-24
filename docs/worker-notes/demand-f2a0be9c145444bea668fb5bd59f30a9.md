Plan: fix gate failure: ruff PERF401 in tools/gen_fortran_measured.py not in tools/lint/ruff-baseline.toml.
Fix the code (list comprehension / extend), do not weaken lint tables. Then run tools/gate.sh.
