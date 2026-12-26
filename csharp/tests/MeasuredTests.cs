using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;

namespace RiceMath.Acoustics.Tests;

/// <summary>Tests of the measured overloads: plain calls, reference table, errors, warnings and the README example.</summary>
internal static class MeasuredTests
{
    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string snake) => string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static double[] Parse(string list) => list.Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();

    /// <summary>Plain calls with double and float arguments compile without a cast and keep their bits.</summary>
    internal static void PlainCallsUnchanged()
    {
        double d = Acoustics.AirDensity(293.15, 101325.0);
        float f = Acoustics.AirDensity(293.15f, 101325.0f);
        double w = Acoustics.Wavelength(343.0, 1000.0);
        float wf = Acoustics.Wavelength(343.0f, 1000.0f);
        double a = Acoustics.FrequencyWeighting(Weighting.A, 1000.0);
        float af = Acoustics.FrequencyWeighting(Weighting.A, 1000.0f);
        Require(d > 1.0 && f > 1.0f && w > 0.3 && wf > 0.3f && double.IsFinite(a) && float.IsFinite(af), "plain calls give numbers");
        MeasuredResult m = Acoustics.AirDensity(new Measured(293.15, 0.5), new Measured(101325.0, 100.0));
        Require(BitConverter.DoubleToInt64Bits(m.Value) == BitConverter.DoubleToInt64Bits(d), "value bits equal the plain result");
        MeasuredResult exact = Acoustics.AirDensity(Measured.Exact(293.15), Measured.Exact(101325.0));
        Require(exact.StdDev == 0.0, "all inputs exact give std_dev 0");
        MeasuredResult sel = Acoustics.FrequencyWeighting(Weighting.A, new Measured(1000.0, 1.0));
        Require(BitConverter.DoubleToInt64Bits(sel.Value) == BitConverter.DoubleToInt64Bits(a), "weighting value bits");
    }

    /// <summary>Replay of tests/data/uncertain_reference.tsv through the Propagate methods.</summary>
    internal static void ReferenceTable(string path)
    {
        HashSet<string> covered = [];
        int rows = 0;
        foreach (string line in File.ReadLines(path))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] cols = line.Split('\t');
            double[] x = Parse(cols[1]);
            double[] want = Parse(cols[2]);
            string name = Pascal(cols[0]);
            covered.Add(name);
            double[] sd = x.Select(v => 1e-6 * Math.Max(Math.Abs(v), 1.0)).ToArray();
            MeasuredResult r = PropagateByName(name + "Propagate", x, sd, null);
            Require(r.Gradient.Count == want.Length, name + " gradient length");
            double sum = 0.0;
            for (int i = 0; i < want.Length; i++)
            {
                Require(Math.Abs(r.Gradient[i] - want[i]) <= 1e-9 * Math.Max(Math.Abs(want[i]), 1e-300), name + " gradient " + i + ": " + r.Gradient[i] + " against " + want[i]);
                sum += want[i] * want[i] * sd[i] * sd[i];
            }

            Require(Math.Abs(r.StdDev - Math.Sqrt(sum)) <= 1e-9 * Math.Max(Math.Sqrt(sum), 1e-300), name + " StdDev " + r.StdDev);
            Require(!double.IsNaN(r.Value), name + " value is a number");
            rows++;
        }

        Require(rows >= 70, "rows " + rows);
        int methods = 0;
        foreach (MethodInfo m in typeof(Acoustics).GetMethods(BindingFlags.Public | BindingFlags.Static).Where(m => m.ReturnType == typeof(MeasuredResult) && !m.Name.EndsWith("Propagate", StringComparison.Ordinal)))
        {
            if (m.Name != "FrequencyWeighting")
            {
                Require(covered.Contains(m.Name), "no reference row for " + m.Name);
            }

            methods++;
        }

        Require(methods >= 31, "in-scope methods " + methods);
        Console.WriteLine("C# reference table: " + rows + " rows, " + methods + " methods");
    }

    private static MeasuredResult PropagateByName(string methodName, double[] x, double[] sd, double[]? corr)
    {
        // Span parameters cannot go through reflection, so a delegate with the same signature is bound.
        SpanCall call = (SpanCall)typeof(Acoustics).GetMethod(methodName)!.CreateDelegate(typeof(SpanCall));
        return call(x, sd, corr ?? []);
    }

    private delegate MeasuredResult SpanCall(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation);

    /// <summary>Bad std_dev, correlation, unavailable output, warning and the exception kinds.</summary>
    internal static void ErrorsAndWarnings()
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            AcousticsException e = Throws(() => Acoustics.SpeedOfSoundAir(new Measured(293.15, bad)));
            Require(e.Kind == AcousticsErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "bad std_dev error names std_dev: " + e.Message);
        }

        Require(Throws(() => new Measured(1.0, -1.0).Check()).Kind == AcousticsErrorKind.BadStdDev, "Check throws");
        Require(Throws(() => Acoustics.WavelengthPropagate([343.0, 1000.0], [1.0, 1.0], [1.0, 0.5, 0.5])).Kind == AcousticsErrorKind.BadCorrelation, "bad correlation size");
        Require(Throws(() => Acoustics.SpeedOfSoundAir(new Measured(-5.0, 0.1))).Kind == AcousticsErrorKind.InvalidInput, "nominal outside the range is an error");
        MeasuredResult near = Acoustics.SpeedOfSoundAir(new Measured(1.0, 0.6));
        Require(near.IsAvailable && near.Warnings.Count == 1 && near.Warnings[0] == "near_limit: temperature", "near_limit warning names the input");
        Require(near.ToString().Contains("near_limit: temperature", StringComparison.Ordinal), "ToString shows the warning");
        MeasuredResult plain = Acoustics.SpeedOfSoundAir(new Measured(293.15, 0.5));
        Require(plain.Warnings.Count == 0, "no warning away from a limit");
        MeasuredResult linked = Acoustics.WavelengthPropagate([343.0, 1000.0], [2.0, 10.0], [1.0, 0.5, 0.5, 1.0]);
        MeasuredResult free = Acoustics.Wavelength(new Measured(343.0, 2.0), new Measured(1000.0, 10.0));
        Require(linked.StdDev != free.StdDev, "correlation changes the std_dev");
        MeasuredResult none = new("X", double.NaN, double.NaN, [], [], "no reason");
        Require(!none.IsAvailable && Throws(() => _ = none.Value).Kind == AcousticsErrorKind.NoValue, "unavailable output throws NoValue");
    }

    private static AcousticsException Throws(Action action)
    {
        try
        {
            action();
        }
        catch (AcousticsException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    /// <summary>The README shows the output of the recording and loudness example.</summary>
    internal static void RecordingExample()
    {
        string readme = File.ReadAllText("csharp/README.md");
        double factor = Acoustics.CalibrationFactor(new double[] { 0.5, -0.5, 0.5, -0.5 }, 1.0);
        double loudness = Acoustics.LoudnessFromPower(1.0);
        string[] lines =
        {
            FormattableString.Invariant($"Calibration factor: {factor:G6}"),
            FormattableString.Invariant($"Loudness: {loudness:G6}"),
        };
        foreach (string line in lines)
        {
            Require(readme.Contains(line, StringComparison.Ordinal), "README lacks the output line: " + line);
        }
    }

    /// <summary>The README shows the output that the example prints.</summary>
    internal static void ReadmeExample()
    {
        string readme = File.ReadAllText("csharp/README.md");
        double c = Acoustics.SpeedOfSoundAir(293.15);
        MeasuredResult m = Acoustics.SpeedOfSoundAir(new Measured(293.15, 0.5));
        string plain = FormattableString.Invariant($"Plain: {c:G6} m/s");
        string unc = FormattableString.Invariant($"Uncertain: {m.Value:G6} +/- {m.StdDev:G3} m/s");
        MeasuredResult warn = Acoustics.SpeedOfSoundAir(new Measured(1.0, 0.6));
        string warning = "Warning: " + string.Join("; ", warn.Warnings);
        foreach (string line in new[] { plain, unc, warning })
        {
            Require(readme.Contains(line, StringComparison.Ordinal), "README lacks the output line: " + line);
        }
    }
}
