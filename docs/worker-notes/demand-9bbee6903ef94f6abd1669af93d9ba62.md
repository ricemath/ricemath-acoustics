Implement the exact-number checker and in-memory tests from the fixed work packet.
Derive the sorted scope from tracked hand-written Rust files without editing library sources.
Add the gate part, the two repository-rule lines, documentation and change-log part.
Run focused self-tests, scope validation and Python lint; leave the whole gate to factory validation.
The initial rounded-fraction test failed against the stub; the scanner now passes the required in-memory cases. First lint run found import/style issues, now corrected; next derive and audit the source scope.
