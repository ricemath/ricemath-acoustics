Fix the assistant checker's reported Pyright attribute-access error.
Read the repository plan and rules before changing the smallest necessary code.
Run focused assistant and lint checks; leave the full gate to the factory as instructed.
Reproduced both Pyright errors; direct getattr fixed typing but Ruff rejected constant lookup without a default. Use a default and callable guard; assistant self-test, all 84 examples/44 questions, and package resource test already pass.
