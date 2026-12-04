Plan: document the existing C ABI and add a C99 example with gate output comparisons.
Read repository rules and current API before editing; keep changes within the named documentation and example paths.
Verify static/shared output, deliberate expected-output mismatch, and the full project gate.
API inspection: example and guide are absent; existing ABI already includes caller-owned error details.
New gate step fails before implementation: C compiler reports missing capi/examples/example.c; implementing the example and guide next.
Added example, documentation draft and release text; capturing expected output from the compiled program next.
