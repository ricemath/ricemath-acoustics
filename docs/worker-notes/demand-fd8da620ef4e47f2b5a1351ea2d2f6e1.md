Plan: fix repository/homepage/bugs/keywords/author/version in Cargo.toml and wasm/js/package.json; add checks to wasm/tests/package.mjs; run node --test and gate.sh.
step: edits done, ran node --test
- 2026-12-09T03:58:52Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-fd8da620ef4e47f2b5a1351ea2d2f6e1.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T03:59:52Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-fd8da620ef4e47f2b5a1351ea2d2f6e1.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T04:00:53Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-fd8da620ef4e47f2b5a1351ea2d2f6e1.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T04:01:53Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-fd8da620ef4e47f2b5a1351ea2d2f6e1.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T04:02:54Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-fd8da620ef4e47f2b5a1351ea2d2f6e1.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T04:03:54Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-fd8da620ef4e47f2b5a1351ea2d2f6e1.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T04:04:55Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-fd8da620ef4e47f2b5a1351ea2d2f6e1.md, wasm/js/package.json, wasm/tests/package.mjs.
gate GREEN; package tests 3-4 need wasm/build-npm.sh output (absent here, pre-existing). Committing.
