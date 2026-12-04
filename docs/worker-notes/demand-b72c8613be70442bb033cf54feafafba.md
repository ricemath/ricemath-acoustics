Plan: write capi/tests/replay.rs (replay of both fixture files through the C functions, plus a thread test).
One macro table gives the core call and the C call of each named function; one helper fills the detail, calls, and calls again with null detail.
Expected codes come from an explicit position table in the test.
Step 9 (clarity calls definition) will be tried once, then reverted.
- Read lib.rs, common/mod.rs, fixtures; now writing the test file.
