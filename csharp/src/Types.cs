using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Acoustics;

/// <summary>Frequency weighting.</summary>
public enum Weighting
{
    A = 0,
    C = 1,
    Z = 2,
}

/// <summary>Channel layout of a programme: mono, stereo or 5.1 surround.</summary>
public enum Layout
{
    Mono = 0,
    Stereo = 1,
    Surround51 = 2,
}

/// <summary>Range of a standard decay time.</summary>
public enum DecayRange
{
    EarlyDecay = 0,
    T20 = 1,
    T30 = 2,
}

/// <summary>Band edges and centre in Hz (f64).</summary>
public readonly record struct Band(double Lower, double Centre, double Upper);

/// <summary>Band edges and centre in Hz (f32).</summary>
public readonly record struct BandF32(float Lower, float Centre, float Upper);

[InlineArray(32)]
internal struct FieldText
{
    private byte first;
}

[InlineArray(128)]
internal struct ReasonText
{
    private byte first;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldText Field;
    public ReasonText Reason;
}

public static unsafe partial class Acoustics
{
    /// <summary>Version of the C library.</summary>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8((IntPtr)Native.rm_acoustics_version()) ?? string.Empty;
    }

    private static void Check(int status, in ErrorDetail detail)
    {
        if (status != 0)
        {
            throw AcousticsException.FromNative(status, in detail);
        }
    }
}
