using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;

namespace RiceMath.Acoustics.Tests;

/// <summary>Replay of the native runner results of the repository (fixture results, both precisions).</summary>
internal static partial class Replay
{
    private static readonly string[] SizedByInput = ["schroeder_decay", "exponential_mean_squares", "weighted_band_levels", "sos_filter"];

    internal static double[] Widen(ReadOnlySpan<float> values)
    {
        double[] result = new double[values.Length];
        for (int i = 0; i < result.Length; i++)
        {
            result[i] = values[i];
        }

        return result;
    }

    internal static double[] Widen(ReadOnlySpan<double> values) => values.ToArray();

    internal static double[] ToDouble(double[] values) => values;

    internal static double[] ToDouble(double[] values, int length) => PadCopy(values, length);

    internal static float[] ToFloat(double[] values) => values.Select(x => (float)x).ToArray();

    internal static float[] ToFloat(double[] values, int length) => ToFloat(PadCopy(values, length));

    internal static uint[] ToUInt(double[] values) => values.Select(x => (uint)x).ToArray();

    internal static int Cap(Dictionary<string, double[]> v, string key) => (int)v["cap_" + key][0];

    private static double[] PadCopy(double[] values, int length)
    {
        double[] result = new double[length];
        Array.Copy(values, result, Math.Min(length, values.Length));
        return result;
    }

    private static double[] Decode(string value)
    {
        if (value == "-")
        {
            return [];
        }

        return value.Split(',')
            .Select(s => BitConverter.UInt64BitsToDouble(ulong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture)))
            .ToArray();
    }

    private static string Camel(string value)
    {
        string[] words = value.Split('_');
        return words[0] + string.Concat(words.Skip(1).Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    }

    private static Dictionary<string, double[]> Arguments(string name, double[] flat)
    {
        Dictionary<string, double[]> result = [];
        int offset = 0;
        int? count = null;
        foreach (string parameter in Layouts[name].Split(' '))
        {
            if (parameter == "^")
            {
                count = (int)flat[offset++];
            }
            else if (parameter == "sos/6")
            {
                int rows = (int)flat[offset++];
                result["sos"] = flat[offset..(offset + (rows * 6))];
                offset += rows * 6;
                result["state"] = flat[offset..(offset + (rows * 2))];
                offset += rows * 2;
                result["input"] = flat[offset..];
                break;
            }
            else if (parameter.EndsWith("[]", StringComparison.Ordinal) || parameter.EndsWith(":3", StringComparison.Ordinal))
            {
                int size = parameter.EndsWith(":3", StringComparison.Ordinal) ? 3 : count ?? (flat.Length - offset);
                int from = Math.Min(offset, flat.Length);
                int to = Math.Min(offset + size, flat.Length);
                result[Camel(parameter[..^2])] = flat[from..to];
                offset += size;
            }
            else
            {
                result[Camel(parameter)] = [flat[offset++]];
            }
        }

        return result;
    }

    private static void ReplayRow(string[] row, List<string> names, HashSet<string> covered)
    {
        bool single = row[1] == "f32";
        string name = names[int.Parse(row[2], CultureInfo.InvariantCulture)];
        covered.Add(name + row[1]);
        Dictionary<string, double[]> values = Arguments(name, Decode(row[4]));
        int[] capacity = row.Length > 8 && row[8].Length > 0
            ? row[8].Split(',').Select(s => int.Parse(s, CultureInfo.InvariantCulture)).ToArray()
            : [];
        int outputSize = name switch
        {
            "schroeder_decay" => values["impulse"].Length,
            "exponential_mean_squares" => values["pressures"].Length,
            "weighted_band_levels" => values["bandLevels"].Length,
            "sos_filter" => values["input"].Length,
            "band_filter" => 4,
            "weighting_filter" => 3,
            _ => 0,
        };
        if (capacity.Length > 0)
        {
            outputSize = capacity[0];
        }

        values["cap_output"] = [outputSize];
        values["cap_sos"] = [outputSize];
        values["cap_state"] = [capacity.Length > 1 ? capacity[1] : (values.TryGetValue("state", out double[]? s) ? s.Length / 2 : 0)];
        int expectedStatus = int.Parse(row[6], CultureInfo.InvariantCulture);
        double[] actual;
        try
        {
            actual = Run(name, single, values);
        }
        catch (AcousticsException failure)
        {
            string field = failure.Field.Length == 0 ? "-" : failure.Field;
            if (expectedStatus != failure.DetailCode || row[7] != field)
            {
                throw new InvalidOperationException(name + " " + row[3] + ": error detail mismatch: " + failure.Message, failure);
            }

            return;
        }

        if (expectedStatus != 0)
        {
            throw new InvalidOperationException("Expected error: " + name + " " + row[3]);
        }

        double[] expected = Decode(row[5]);
        if (actual.Length != expected.Length)
        {
            throw new InvalidOperationException("Result size: " + name + " " + row[3]);
        }

        for (int i = 0; i < actual.Length; i++)
        {
            if (BitConverter.DoubleToInt64Bits(actual[i]) != BitConverter.DoubleToInt64Bits(expected[i]))
            {
                throw new InvalidOperationException(name + " " + row[1] + " " + row[3] + " slot " + i + ": " + actual[i] + " != " + expected[i]);
            }
        }
    }

    /// <summary>Replay every row of the native result file; return the number of rows.</summary>
    internal static int RunFile(string resultsPath)
    {
        string catalog = File.ReadAllText("wasm/src/lib.rs");
        catalog = catalog[catalog.IndexOf("pub const FUNCTION_NAMES:", StringComparison.Ordinal)..];
        catalog = catalog[..(catalog.IndexOf("];", StringComparison.Ordinal) + 2)];
        List<string> names = Regex.Matches(catalog, "c\"(\\w+)\"").Select(m => m.Groups[1].Value).ToList();
        if (names.Count == 0)
        {
            throw new InvalidOperationException("Empty native function catalog");
        }

        HashSet<string> covered = [];
        int count = 0;
        bool end = false;
        foreach (string line in File.ReadAllLines(resultsPath))
        {
            if (line.StartsWith("R\t", StringComparison.Ordinal) && !end)
            {
                ReplayRow(line.Split('\t'), names, covered);
                count++;
            }
            else if (line == "END " + count && !end && count > 0)
            {
                end = true;
            }
            else
            {
                throw new InvalidOperationException("Malformed native result row: " + line);
            }
        }

        if (!end)
        {
            throw new InvalidOperationException("Missing native END count");
        }

        HashSet<string> closed = File.ReadAllLines("docs/withdrawn.txt").Select(l => l.Split('\t')[0]).ToHashSet();
        // The rows of these two were built with the withdrawn weighting_filter (deleted).
        closed.Add("sos_response_db");
        closed.Add("sos_filter");
        foreach (string name in names.Where(n => !closed.Contains(n)))
        {
            foreach (string precision in new[] { "f32", "f64" })
            {
                if (!covered.Contains(name + precision))
                {
                    throw new InvalidOperationException("No replay: " + name + precision);
                }
            }
        }

        return count;
    }
}
