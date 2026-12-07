# Worker notes demand-2a7e5ac6
Plan: continue pyrmacoustics pyo3 task (rev 7). Review finding: tools/gate.sh exits 1 (node test "fail 2").
1. Run the gate, find the 2 failing node tests. 2. Fix them inside the allowed scope. 3. Commit, re-run gate to GATE GREEN.
- gate failed: node test slices up to 'step "Python: wheel build'; renamed gate step to match. Rerunning gate.
- removed noqa comments (lint v1 forbids them): importlib switch, inline probe literal, copy_capi only copies (cargo build moved to gate/workflow). Rerunning gate.
- 2026-12-07T22:26:37Z launcher: no commit for 61 s; 182 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2a7e5ac6d6fe42a5beb9c31a585366f5.md, python/pyrmacoustics/__init__.py, python/tests/test_pyo3_wheel.py, python/tools/copy_capi.py, tools/gate.sh.
- 2026-12-07T22:27:39Z launcher: no commit for 61 s; 244 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2a7e5ac6d6fe42a5beb9c31a585366f5.md, python/pyrmacoustics/__init__.py, python/tests/test_pyo3_wheel.py, python/tools/copy_capi.py, tools/gate.sh.
- 2026-12-07T22:28:42Z launcher: no commit for 60 s; 307 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2a7e5ac6d6fe42a5beb9c31a585366f5.md, python/pyrmacoustics/__init__.py, python/tests/test_pyo3_wheel.py, python/tools/copy_capi.py, tools/gate.sh.
- 2026-12-07T22:29:46Z launcher: no commit for 60 s; 371 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2a7e5ac6d6fe42a5beb9c31a585366f5.md, python/pyrmacoustics/__init__.py, python/tests/test_pyo3_wheel.py, python/tools/copy_capi.py, tools/gate.sh.
