# Worker notes demand-2a7e5ac6
Plan: continue pyrmacoustics pyo3 task (rev 7). Review finding: tools/gate.sh exits 1 (node test "fail 2").
1. Run the gate, find the 2 failing node tests. 2. Fix them inside the allowed scope. 3. Commit, re-run gate to GATE GREEN.
- gate failed: node test slices up to 'step "Python: wheel build'; renamed gate step to match. Rerunning gate.
- removed noqa comments (lint v1 forbids them): importlib switch, inline probe literal, copy_capi only copies (cargo build moved to gate/workflow). Rerunning gate.
