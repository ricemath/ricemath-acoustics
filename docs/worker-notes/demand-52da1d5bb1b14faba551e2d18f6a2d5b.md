Plan: C# measured overloads modelled on the Java binding (tools/gen_java_propagate.py).
- tools/gen_csharp_propagate.py writes csharp/src/Acoustics.Measured.g.cs from the C header (_propagate calls).
- Hand-written csharp/src/Measured.cs (Measured, MeasuredResult, shared Propagate via function pointers).
- Tests: csharp/tests/MeasuredTests.cs (overload ambiguity, reference replay, README example); gate lines; README + guide page.
C# done; running gate
