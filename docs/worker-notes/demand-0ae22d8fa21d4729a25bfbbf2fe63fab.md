# demand-0ae22d8fa21d4729a25bfbbf2fe63fab

Plan: the gate fails with "types check: package.json is not private". The task removes "private"
from wasm/js/package.json, so the types check that asserts it must change to check the publish
fields instead. Find the check, update it, run tools/gate.sh until GATE GREEN, commit.

- found the failing check; next: edit it.
- 2026-12-07T23:09:16Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0ae22d8fa21d4729a25bfbbf2fe63fab.md, wasm/tests/check-types.mjs.
- 2026-12-07T23:10:16Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-0ae22d8fa21d4729a25bfbbf2fe63fab.md, wasm/tests/check-types.mjs.
- check-types.mjs now asserts no "private", name, version = Cargo.toml, files list, publishConfig.access public. tools/gate.sh -> GATE GREEN. Last step: commit.
