Fix the assistant checker's reported Pyright attribute-access error.
Read the repository plan and rules before changing the smallest necessary code.
Run focused assistant and lint checks; leave the full gate to the factory as instructed.
Reproduced both Pyright errors; direct getattr fixed typing but Ruff rejected constant lookup without a default. Use a default and callable guard; assistant self-test, all 84 examples/44 questions, and package resource test already pass.
Added an explicit record type cast after the callable lookup; Pyright now reports zero errors, Ruff check and configured format check pass. Re-ran both assistant modes (84 functions, 44 questions), resource test (1 passed), and namedtuple serialization smoke test successfully. Finished the reported fix; full gate and installed-wheel checks remain with factory validation as instructed.
