using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;

namespace RiceMath.Acoustics.Tests;

/// <summary>Console test program: exit code 0 when every test passes, 1 otherwise.</summary>
internal static class Program
{
    private static int failures;

    private static int Main(string[] args)
    {
#if !FROM_PACKAGE
        string built = Path.GetFullPath("target/release/libricemath_acoustics_capi.so");
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_ACOUSTICS_LIB")) && File.Exists(built))
        {
            Environment.SetEnvironmentVariable("RICEMATH_ACOUSTICS_LIB", built);
        }
#endif

        Run("coverage of the header", Coverage);
        Run("known values, both precisions", KnownValues);
        Run("errors are exceptions", Errors);
        Run("loader message", LoaderMessage);
        Run("four threads", Threads);
        Run("plain calls with double and float arguments", MeasuredTests.PlainCallsUnchanged);
        Run("reference table of the measured overloads", () => MeasuredTests.ReferenceTable("tests/data/uncertain_reference.tsv"));
        Run("measured errors and warnings", MeasuredTests.ErrorsAndWarnings);
        Run("README example output", MeasuredTests.ReadmeExample);
        Run("README recording example output", MeasuredTests.RecordingExample);
        if (args.Length > 0)
        {
            Run("replay of the native results", () => Console.WriteLine("C# replay: " + Replay.RunFile(args[0]) + " rows, both precisions, identical bits"));
        }

        Console.WriteLine(failures == 0 ? "C# tests passed" : "C# tests failed: " + failures);
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok   " + name);
        }
        catch (Exception error)
        {
            failures++;
            Console.WriteLine("FAIL " + name + ": " + error);
        }
    }

    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static void Near(double expected, double actual, double tolerance, string what)
    {
        Require(Math.Abs(expected - actual) <= tolerance, what + ": " + actual + " is not " + expected);
    }

    private static string Pascal(string cName)
    {
        string name = cName["rm_acoustics_".Length..];
        return string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    }

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_acoustics.h");
        string readme = File.ReadAllText("csharp/README.md");
        string exclusions = File.ReadAllText("docs/language-coverage.md");
        HashSet<string> methods = typeof(Acoustics).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        List<string> functions = Regex.Matches(header, @"^(?:int32_t|const char \*)\s*(rm_acoustics_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Require(functions.Count > 100, "header functions found: " + functions.Count);
        List<string> missing = [];
        foreach (string function in functions)
        {
            // The forms of this language come with its own task; each name has a reason in the table.
            if (exclusions.Contains("| csharp | " + function["rm_acoustics_".Length..] + " |", StringComparison.Ordinal)) continue;
            string baseName = function.EndsWith("_f32", StringComparison.Ordinal) ? function[..^4] : function;
            string method = Pascal(baseName);
            bool has = function.EndsWith("_f32", StringComparison.Ordinal)
                ? methods.Contains(method) || methods.Contains(method + "F32")
                : methods.Contains(method);
            if (!has && !readme.Contains("`" + function + "`", StringComparison.Ordinal))
            {
                missing.Add(function);
            }
        }

        Require(missing.Count == 0, "no method and no entry in the exception list: " + string.Join(", ", missing));
    }

    private static void KnownValues()
    {
        Near(63.0102999566398, Acoustics.DbSum([60.0, 60.0]), 1e-9, "DbSum f64");
        Near(63.0103, Acoustics.DbSum([60.0f, 60.0f]), 1e-3, "DbSum f32");
        Near(0.343, Acoustics.Wavelength(343.0, 1000.0), 1e-12, "Wavelength");
        Band band = Acoustics.BandEdges(3, 0);
        Near(1000.0, band.Centre, 1e-9, "BandEdges centre");
        Require(band.Lower < band.Centre && band.Centre < band.Upper, "band order");
        BandF32 bandF32 = Acoustics.BandEdgesF32(3, 0);
        Near(1000.0, bandF32.Centre, 1e-3, "BandEdgesF32 centre");
        Near(0.0, Acoustics.FrequencyWeighting(Weighting.A, 1000.0), 0.01, "A weighting at 1 kHz");
        double[] levels = [50.0, 70.0, 60.0];
        Near(70.0, Acoustics.ExceedanceLevel(levels, 0.0), 1e-9, "ExceedanceLevel");
        Require(Acoustics.Version().Length > 0, "version text");
    }

    private static void Errors()
    {
        AcousticsException error = Expect(() => Acoustics.DbSum(ReadOnlySpan<double>.Empty));
        Require(Enum.IsDefined(error.Kind), "error kind");
        Require(error.Message.Length > 0, "error message");
        AcousticsException other = Expect(() => Acoustics.Wavelength(343.0, -1.0));
        Require(other.Kind == AcousticsErrorKind.InvalidInput, "invalid input kind: " + other.Kind);
        Require(other.Field.Length > 0, "error field");
        Require(other.ParameterPosition == 1, "parameter position: " + other.ParameterPosition);
        Near(7, Acoustics.Wavelength(7.0, 1.0), 0, "the process goes on");
    }

    private static AcousticsException Expect(Action call)
    {
        try
        {
            call();
        }
        catch (AcousticsException error)
        {
            return error;
        }

        throw new InvalidOperationException("No exception");
    }

    private static void LoaderMessage()
    {
        string message = Native.FailureMessage();
        Require(message.Contains("RICEMATH_ACOUSTICS_LIB", StringComparison.Ordinal), "variable name in message");
        Require(message.Contains(Native.FileName(), StringComparison.Ordinal), "file name in message");
    }

    private static void Threads()
    {
        double expected = Acoustics.DbSum([60.0, 63.0, 66.0]);
        int bad = 0;
        Thread[] threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 5000; i++)
            {
                if (Acoustics.DbSum([60.0, 63.0, 66.0]) != expected)
                {
                    Interlocked.Increment(ref bad);
                }

                try
                {
                    Acoustics.Wavelength(1.0, -1.0);
                    Interlocked.Increment(ref bad);
                }
                catch (AcousticsException)
                {
                }
            }
        })).ToArray();
        foreach (Thread thread in threads)
        {
            thread.Start();
        }

        foreach (Thread thread in threads)
        {
            thread.Join();
        }

        Require(bad == 0, "thread results differ: " + bad);
    }
}
