Plan: restore 17 functions' tests/examples/docs from b81d3a33^1 in 6 language folders; keep decay_time withdrawn.
restored 30 files from 2fb4115f; now re-adding decay_time withdrawn marks + error tests
fixing: restore skip-withdrawn logic in perl/python/java tests (only decay_time skipped)
marks done in docs; next: decay_time error tests per language (py, r, perl, matlab, java, kotlin), run focused tests
tests written all langs; building capi + running perl/python focused tests
- 2026-12-26T13:42:24Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/matlab.md, docs/perl.md, docs/python-notes.md, docs/worker-notes/demand-9b74f92ba6d847e69475c4bddaec73c6.md, java/README.md, java/src/test/java/com/ricemath/acoustics/CompatTest.java, java/src/test/java/com/ricemath/acoustics/PropagationTest.java, java/src/test/java/com/ricemath/acoustics/RecordingTest.java, java/src/test/java/com/ricemath/acoustics/ReferenceTest.java, kotlin/src/test/kotlin/TestMain.kt, matlab/examples/example.m, matlab/tests/test_errors.m.
- 2026-12-26T13:43:25Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/matlab.md, docs/perl.md, docs/python-notes.md, docs/worker-notes/demand-9b74f92ba6d847e69475c4bddaec73c6.md, java/README.md, java/src/test/java/com/ricemath/acoustics/CompatTest.java, java/src/test/java/com/ricemath/acoustics/PropagationTest.java, java/src/test/java/com/ricemath/acoustics/RecordingTest.java, java/src/test/java/com/ricemath/acoustics/ReferenceTest.java, kotlin/src/test/kotlin/TestMain.kt, matlab/examples/example.m, matlab/tests/test_errors.m.
python tests pass; fixing perl 22-pages
perl pages: count threshold 34 (35 minus decay_time)
java passes; checking kotlin gen, R, matlab
octave pass; running R and kotlin
kotlin pass; R test fix range T20; rerun R
done; all six folders tested
