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
