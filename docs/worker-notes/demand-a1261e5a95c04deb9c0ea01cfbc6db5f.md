Plan: add Ada Measured type + result record + air overloads first (smooth formulas), then other packages; tests in ada/tests. Notes appended each step.
Wrote ada Uncertain generic package (Measured, Note, Combine, correlation check). Next: Air overloads.
- 2026-12-24T04:25:16Z launcher: no commit for 60 s; 397 s elapsed. Files changed so far: ada/src/ricemath_acoustics-air.adb, ada/src/ricemath_acoustics-air.ads, ada/src/ricemath_acoustics-uncertain.adb, ada/src/ricemath_acoustics-uncertain.ads, ada/tests/src/run_tests.adb, ada/tests/src/uncertain_tests.adb, ada/tests/src/uncertain_tests.ads, docs/worker-notes/demand-a1261e5a95c04deb9c0ea01cfbc6db5f.md.
Air Measured overloads + AUnit tests pass; fixing docs/ada.md doc test (needs sections). Remaining: other modules, docs, gate.
