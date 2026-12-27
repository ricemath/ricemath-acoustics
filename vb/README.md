# Acoustics for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

This page is for Visual Basic .NET (VB.NET) on .NET 10 or newer. It lets a Visual Basic program call the sound functions of this
library: sound levels, air properties, frequency bands, room echoes, filters and sound loss through a wall. It takes numbers and
lists of numbers. It does not read audio files.

There is no separate Visual Basic package. A Visual Basic program uses the .NET assembly `RiceMath.Acoustics` of the
[C# and .NET page](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md). That assembly calls the C library of this repository.
VBA in Office (Excel macros, Word macros) is not covered here. For Excel, use the [Excel page](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md).

## Install

Use .NET 10 or newer. Build the C library, then add a project reference to `csharp/src/RiceMath.Acoustics.csproj`.
Run these commands in a copy of this repository, on Linux:

```text
cargo build --release -p ricemath-acoustics-capi
dotnet add reference csharp/src/RiceMath.Acoustics.csproj
export RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so"
```

Run `dotnet add reference` in the folder of your own project, and write the path of the project file in full. The variable
`RICEMATH_ACOUSTICS_LIB` names the C library file. The package is not on a package index.

## Quick start

This program is the file `vb/example/Program.vb`:

```vb
Imports System
Imports RiceMath.Acoustics

Module Example
    Sub Main()
        Dim speed As Double = Acoustics.SpeedOfSoundAir(293.15)
        Console.WriteLine("Sound speed: " & speed.ToString("G6", Globalization.CultureInfo.InvariantCulture) & " m/s")
        Dim measured As MeasuredResult = Acoustics.SpeedOfSoundAir(New Measured(293.15, 0.5))
        Console.WriteLine("Uncertain: " & measured.Value.ToString("G6", Globalization.CultureInfo.InvariantCulture) &
            " +/- " & measured.StdDev.ToString("G3", Globalization.CultureInfo.InvariantCulture) & " m/s")
        Dim warned As MeasuredResult = Acoustics.SpeedOfSoundAir(New Measured(1.0, 0.6))
        Console.WriteLine("Warning: " & String.Join("; ", warned.Warnings))
        Try
            Acoustics.SpeedOfSoundAir(-5.0)
        Catch failure As AcousticsException
            Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field & ": " & failure.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
Sound speed: 343.236 m/s
Uncertain: 343.236 +/- 0.293 m/s
Warning: near_limit: temperature
InvalidInput: temperature: must be finite and greater than 0
```

## Errors

When the library rejects an input, the call throws `AcousticsException`. The process goes on. The exception has these fields:

- `Kind`: an `AcousticsErrorKind` value, for example `InvalidInput` or `NoValue`.
- `Field`: the name of the input that the library rejects.
- `Reason`: the reason, in words.
- `ParameterPosition`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`: the other fields of the C error detail. A field is `Nothing` when the library gives no value.

Use `Try ... Catch failure As AcousticsException` to read them.

## Results with a standard deviation

A function that takes `Measured` inputs (`New Measured(293.15, 0.5)`: a value and a standard deviation) gives a `MeasuredResult`.
It has `Value`, `StdDev`, `Gradient` and `Warnings`. Always read `Warnings`, also when the call does not fail.
An empty list means nothing to report. A text such as `near_limit: temperature` means that the result is complete, but an input is near a limit.
When a result is not available, `Value` throws `AcousticsException` with the kind `NoValue`.

## Functions

Each function is a shared function of the class `Acoustics`, for example `Acoustics.SpeedOfSoundAir`, `Acoustics.Wavelength`,
`Acoustics.DbSum` and `Acoustics.BandEdges`. The `Single` form and the `Measured` form have the same name as the `Double` form,
and share its line. Visual Basic picks the form from the types of the arguments. A list is a `Double()` or a `Single()` array.
A result with several values is a structure, for example `Band` with `Lower`, `Centre` and `Upper`.

The table with one line for each function (inputs with units, result with unit, and what it does) is on the
[C# and .NET page](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md). The method names are the same in Visual Basic.
The words for each function are in the [list of functions](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/functions.md).

## Release notes

Version 0.1.2 gives Visual Basic examples and tests over the C# assembly. The tests run in the gate.

The source is in the [Visual Basic source folder](https://github.com/ricemath/ricemath-acoustics/tree/main/vb).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

