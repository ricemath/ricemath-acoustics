using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Acoustics;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_acoustics_capi";

    internal const string EnvironmentVariable = "RICEMATH_ACOUSTICS_LIB";

    private static readonly object Gate = new();

    private static bool registered;

    static Native()
    {
        lock (Gate)
        {
            if (!registered)
            {
                NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
                registered = true;
            }
        }
    }

    /// <summary>The file name of the C library on this system.</summary>
    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_acoustics_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_acoustics_capi.dylib" : "libricemath_acoustics_capi.so";
    }

    /// <summary>The runtime identifier of the package folder for this system, for example linux-x64.</summary>
    internal static string PackageRid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X86 => "x86",
            Architecture.Arm => "arm",
            _ => "x64",
        };
        return os + "-" + arch;
    }

    /// <summary>The message when no library can be loaded.</summary>
    internal static string FailureMessage()
    {
        return "Cannot load the C library of RiceMath.Acoustics. Set the environment variable "
            + EnvironmentVariable + " to the full path of the file " + FileName()
            + ", or put that file in the runtimes/" + PackageRid()
            + "/native folder next to the assembly or in the system library path.";
    }

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_acoustics_error_kind(int code);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* rm_acoustics_version();

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? fromEnvironment = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(fromEnvironment))
        {
            if (NativeLibrary.TryLoad(fromEnvironment, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException(FailureMessage() + " The value of " + EnvironmentVariable
                + " is '" + fromEnvironment + "' and it did not load.");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", PackageRid(), "native", FileName());
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr packagedHandle))
        {
            return packagedHandle;
        }

        string beside = Path.Combine(AppContext.BaseDirectory, FileName());
        if (File.Exists(beside) && NativeLibrary.TryLoad(beside, out IntPtr besideHandle))
        {
            return besideHandle;
        }

        if (NativeLibrary.TryLoad(FileName(), assembly, path, out IntPtr systemHandle))
        {
            return systemHandle;
        }

        throw new DllNotFoundException(FailureMessage());
    }
}
