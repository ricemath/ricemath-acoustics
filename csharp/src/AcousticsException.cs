using System;
using System.Text;

namespace RiceMath.Acoustics;

/// <summary>The kind of an error of the library.</summary>
public enum AcousticsErrorKind
{
    InvalidInput = 1,
    NoValue = 2,
    NullPointer = 3,
    Panic = 4,
    UnknownError = 5,
    BadStdDev = 16,
    BadCorrelation = 17,
    AllUnavailable = 18,
}

/// <summary>Error of the library, with the fields of the C error detail.</summary>
public sealed class AcousticsException : Exception
{
    internal AcousticsException(string message, AcousticsErrorKind kind)
        : base(message)
    {
        Kind = kind;
    }

    /// <summary>The kind of error.</summary>
    public AcousticsErrorKind Kind { get; }

    /// <summary>Zero-based position of the C parameter, or null when the error has none.</summary>
    public int? ParameterPosition { get; private init; }

    /// <summary>Code of the C error detail.</summary>
    public int DetailCode { get; private init; }

    /// <summary>Expected length or count, when the library gives it.</summary>
    public ulong? Expected { get; private init; }

    /// <summary>Found length or count, when the library gives it.</summary>
    public ulong? Found { get; private init; }

    /// <summary>Index of the bad element, when the library gives it.</summary>
    public ulong? Index { get; private init; }

    /// <summary>Expected value, when the library gives it.</summary>
    public double? ExpectedValue { get; private init; }

    /// <summary>Found value, when the library gives it.</summary>
    public double? FoundValue { get; private init; }

    /// <summary>Name of the field or parameter that the error is about.</summary>
    public string Field { get; private init; } = string.Empty;

    /// <summary>Reason text of the library.</summary>
    public string Reason { get; private init; } = string.Empty;

    internal static AcousticsException FromNative(int status, in ErrorDetail detail)
    {
        int kindNumber = Native.rm_acoustics_error_kind(status);
        AcousticsErrorKind kind = Enum.IsDefined((AcousticsErrorKind)kindNumber)
            ? (AcousticsErrorKind)kindNumber
            : AcousticsErrorKind.UnknownError;
        ReadOnlySpan<byte> fieldBytes = detail.Field;
        ReadOnlySpan<byte> reasonBytes = detail.Reason;
        string field = Text(fieldBytes);
        string reason = Text(reasonBytes);
        int position = (status >> 8) - 1;
        string named = kind == AcousticsErrorKind.BadStdDev && field.Length > 0 ? "std_dev of " + field : field;
        string message = kind + (named.Length > 0 ? " (" + named + ")" : string.Empty)
            + (reason.Length > 0 ? ": " + reason : string.Empty);
        return new AcousticsException(message, kind)
        {
            ParameterPosition = position >= 0 ? position : null,
            DetailCode = detail.Code,
            Expected = (detail.Set & 1) != 0 ? detail.Expected : null,
            Found = (detail.Set & 2) != 0 ? detail.Found : null,
            Index = (detail.Set & 4) != 0 ? detail.Index : null,
            ExpectedValue = (detail.Set & 8) != 0 ? detail.ExpectedValue : null,
            FoundValue = (detail.Set & 16) != 0 ? detail.FoundValue : null,
            Field = field,
            Reason = reason,
        };
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }
}
