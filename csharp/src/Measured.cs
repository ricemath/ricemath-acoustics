using System.Linq;
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Acoustics;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation; 0 means an exact input. For a temperature it is a difference.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input: standard deviation 0.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>True when the standard deviation is finite and not negative.</summary>
    public bool IsValid => double.IsFinite(StdDev) && StdDev >= 0.0;

    /// <summary>Throw the exception of the binding when the standard deviation is negative, infinite or NaN.</summary>
    public void Check()
    {
        if (!IsValid)
        {
            throw new AcousticsException("BadStdDev (std_dev): must be finite and not negative", AcousticsErrorKind.BadStdDev);
        }
    }

    /// <summary>Text with the plus-minus sign written as +/-.</summary>
    /// <returns>The text.</returns>
    public override string ToString() => FormattableString.Invariant($"{Value:R} +/- {StdDev:R}");
}

/// <summary>One propagated output: value, standard deviation, gradient, warnings and availability.</summary>
public sealed class MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal MeasuredResult(string output, double value, double stdDev, double[] gradient, string[] warnings, string? reason)
    {
        Output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        UnavailableReason = reason;
    }

    /// <summary>Name of the output.</summary>
    public string Output { get; }

    /// <summary>Warnings, for example <c>near_limit: temperature</c>. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>The reason when the output is unavailable, otherwise null.</summary>
    public string? UnavailableReason { get; }

    /// <summary>True when the output has a value.</summary>
    public bool IsAvailable => UnavailableReason is null;

    /// <summary>The value, with the bits of the plain result. Throws when the output is unavailable.</summary>
    public double Value => Require(value);

    /// <summary>The standard deviation. Throws when the output is unavailable.</summary>
    public double StdDev => Require(stdDev);

    /// <summary>Partial derivatives for the inputs in plain-call order. Throws when the output is unavailable.</summary>
    public IReadOnlyList<double> Gradient
    {
        get
        {
            Require(0.0);
            return gradient;
        }
    }

    /// <summary>The value, the standard deviation, the gradient and the warnings as text.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return Output + ": unavailable (" + UnavailableReason + ")";
        }

        string text = Output + ": " + new Measured(value, stdDev) + " gradient=[" + string.Join(", ", gradient.Select(g => g.ToString("R", System.Globalization.CultureInfo.InvariantCulture))) + "]";
        return Warnings.Count == 0 ? text : text + " warnings=[" + string.Join("; ", Warnings) + "]";
    }

    private double Require(double item)
    {
        if (UnavailableReason is not null)
        {
            throw new AcousticsException(Output + ": " + UnavailableReason, AcousticsErrorKind.NoValue);
        }

        return item;
    }
}

[StructLayout(LayoutKind.Sequential)]
internal struct MeasuredOut
{
    public double Value;
    public double StdDev;
    public int Note;
}

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* rm_acoustics_note_text(int note);

    private static readonly ConcurrentDictionary<string, IntPtr> Exports = new();

    internal static IntPtr Export(string name)
    {
        return Exports.GetOrAdd(name, static n =>
        {
            RuntimeHelpers.RunClassConstructor(typeof(Native).TypeHandle);
            IntPtr library = NativeLibrary.Load(Library, typeof(Native).Assembly, null);
            return NativeLibrary.GetExport(library, n);
        });
    }
}

public static unsafe partial class Acoustics
{
    // One shared body for the generated overloads: the C function is found by name, so no 33 imports are needed.
    private static MeasuredResult Propagate(string function, string output, int? weighting, string[] inputs, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
    {
        int n = inputs.Length;
        if (values.Length != n || stdDevs.Length != n)
        {
            throw new AcousticsException(output + ": expected " + n + " values and " + n + " standard deviations", AcousticsErrorKind.InvalidInput);
        }

        if (correlation.Length != 0 && correlation.Length != n * n)
        {
            throw new AcousticsException(output + " (correlation): expected " + (n * n) + " elements, row-major", AcousticsErrorKind.BadCorrelation);
        }

        IntPtr export = Native.Export(function + "_propagate");
        ErrorDetail detail = default;
        MeasuredOut result = default;
        double* grad = stackalloc double[n];
        int status;
        fixed (double* v = values)
        fixed (double* s = stdDevs)
        fixed (double* r = correlation)
        {
            double* corr = correlation.Length == 0 ? null : r;
            status = weighting is int w
                ? ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, MeasuredOut*, double*, ErrorDetail*, int>)export)(w, v, s, corr, &result, grad, &detail)
                : ((delegate* unmanaged[Cdecl]<double*, double*, double*, MeasuredOut*, double*, ErrorDetail*, int>)export)(v, s, corr, &result, grad, &detail);
        }

        Check(status, in detail);
        int kind = result.Note & 255;
        int position = result.Note >> 8;
        if (kind == 2)
        {
            string text = Marshal.PtrToStringUTF8((IntPtr)Native.rm_acoustics_note_text(result.Note)) ?? "unavailable";
            return new MeasuredResult(output, double.NaN, double.NaN, [], [], text);
        }

        string[] warnings = [];
        if (kind == 1)
        {
            warnings = [position >= 1 && position <= n ? "near_limit: " + inputs[position - 1] : "near_limit"];
        }

        double[] gradient = new double[n];
        for (int i = 0; i < n; i++)
        {
            gradient[i] = grad[i];
        }

        return new MeasuredResult(output, result.Value, result.StdDev, gradient, warnings, null);
    }
}
