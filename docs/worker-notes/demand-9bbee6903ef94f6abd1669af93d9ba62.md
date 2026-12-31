Implement the exact-number checker and in-memory tests from the fixed work packet.
Derive the sorted scope from tracked hand-written Rust files without editing library sources.
Add the gate part, the two repository-rule lines, documentation and change-log part.
Run focused self-tests, scope validation and Python lint; leave the whole gate to factory validation.
The initial rounded-fraction test failed against the stub; the scanner now passes the required in-memory cases. First lint run found import/style issues, now corrected; next derive and audit the source scope.
Scope audit exposed an integer-suffix classification error (`usize` contains e); fixed it and added a regression case. The corrected audit matches the packet exactly: 15 passing files and 47 refused literals in eight excluded files. Gate part, repository rule and documents are written.
Focused self-test, the 15-file scope check, ruff and the exact gate part pass. Added cases proving both mark regions end and whitespace-only mark text fails; next validate CLI failure output and the unchanged-source boundary in memory.
- 2026-12-31T21:46:02Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/exact-numbers.md, docs/expansion/exact-numbers-rs.md, docs/worker-notes/demand-9bbee6903ef94f6abd1669af93d9ba62.md, tools/check_exact_numbers.py, tools/exact_scope.txt, tools/gate.d/15-exact-numbers.sh.
CLI regression tests passed in memory: rounded literal exits 1 with exact path/line/literal, fraction exits 0, missing file exits 1. A base-text assertion encountered tool-truncated git-show output; validation through git diff numstat and the appended suffix confirms exactly two AGENTS.md additions. Scope and changed-path audits pass.
