Plan: PHP package via FFI, gen with tools/gen_php.py modeled on gen_kotlin.py; tests, gate step, README, pages.
- 2026-12-25T14:53:39Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-750e1e97c6ae4c9e9f353bbbec86f496.md.
pages/links done; next gen_php.py
gen_php.py + php/src work (smoke tested vs target/release lib); next tests, README, gate step
readme, gate step, changelog, agents done; remaining: lint gen_php, check other pytests, final run
final: all php tests pass locally; gate PHP step not run whole
