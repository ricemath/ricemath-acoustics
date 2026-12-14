I will inspect the XLL ABI, registration harness, and gate changes against the repository rules.
I will reproduce the failing gate checks before changing their implementation.
I will keep changes within the assigned task and validate focused tests followed by tools/gate.sh.
Reproduced five setup-coverage failures: XLL target variable is parsed as a literal; CI setup lacks Windows build/runtime prerequisites.
