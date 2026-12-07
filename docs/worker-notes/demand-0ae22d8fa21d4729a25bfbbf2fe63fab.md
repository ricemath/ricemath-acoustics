# demand-0ae22d8fa21d4729a25bfbbf2fe63fab

Plan: the gate fails with "types check: package.json is not private". The task removes "private"
from wasm/js/package.json, so the types check that asserts it must change to check the publish
fields instead. Find the check, update it, run tools/gate.sh until GATE GREEN, commit.

- found the failing check; next: edit it.
