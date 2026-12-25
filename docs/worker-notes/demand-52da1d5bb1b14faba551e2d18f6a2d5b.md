Plan: C# measured overloads modelled on the Java binding (tools/gen_java_propagate.py).
- tools/gen_csharp_propagate.py writes csharp/src/Acoustics.Measured.g.cs from the C header (_propagate calls).
- Hand-written csharp/src/Measured.cs (Measured, MeasuredResult, shared Propagate via function pointers).
- Tests: csharp/tests/MeasuredTests.cs (overload ambiguity, reference replay, README example); gate lines; README + guide page.
C# done; running gate
- 2026-12-25T03:01:30Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: CHANGELOG.md, csharp/README.md, csharp/src/Acoustics.Measured.g.cs, csharp/src/AcousticsException.cs, csharp/src/Measured.cs, csharp/tests/MeasuredTests.cs, csharp/tests/Program.cs, docs/guide/numbers-with-an-uncertainty.md, docs/worker-notes/demand-52da1d5bb1b14faba551e2d18f6a2d5b.md, tools/gate.sh, tools/gen_csharp_propagate.py.
- 2026-12-25T03:02:31Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: CHANGELOG.md, csharp/README.md, csharp/src/Acoustics.Measured.g.cs, csharp/src/AcousticsException.cs, csharp/src/Measured.cs, csharp/tests/MeasuredTests.cs, csharp/tests/Program.cs, docs/guide/numbers-with-an-uncertainty.md, docs/worker-notes/demand-52da1d5bb1b14faba551e2d18f6a2d5b.md, tools/gate.sh, tools/gen_csharp_propagate.py.
