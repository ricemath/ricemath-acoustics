# Worker notes: ACOUSTICS-PYPI-NAME-PYRMATH (demand a83e44bc)

- Plan: resolve README.md merge conflict (keep both sides), fix the one remaining old prefix in README.md, then fix the gate failure the review reported (ruff lint errors), then run tools/gate.sh.
- Finding: the rename is already applied in the tree; `git grep` for the old prefix shows only README.md:180.
