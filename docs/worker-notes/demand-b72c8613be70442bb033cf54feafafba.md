Plan: write capi/tests/replay.rs (replay of both fixture files through the C functions, plus a thread test).
One macro table gives the core call and the C call of each named function; one helper fills the detail, calls, and calls again with null detail.
Expected codes come from an explicit position table in the test.
Step 9 (clarity calls definition) will be tried once, then reverted.
- Read lib.rs, common/mod.rs, fixtures; now writing the test file.
- 2026-12-04T02:43:24Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-b72c8613be70442bb033cf54feafafba.md.
- 2026-12-04T02:45:55Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-b72c8613be70442bb033cf54feafafba.md.
- 2026-12-04T02:46:55Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-b72c8613be70442bb033cf54feafafba.md.
