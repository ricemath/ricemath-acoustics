Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Acoustics

' Plain test program, no test package. Exit code 0 when every check passes, 1 otherwise.
' Usage: RiceMath.Acoustics.Vb.Tests <fixture results file>; run it from the repository root.
Module Program
    Private failures As Integer
    Private rows As New List(Of String())
    Private names As New List(Of String)

    Function Main(args As String()) As Integer
        If args.Length <> 1 Then
            Console.WriteLine("usage: RiceMath.Acoustics.Vb.Tests <fixture results file>")
            Return 2
        End If
        Run("function names of the page", AddressOf PageNames)
        LoadRows(args(0))
        Run("number form (Double and Single)", AddressOf NumberForm)
        Run("array form", AddressOf ArrayForm)
        Run("structure form", AddressOf StructureForm)
        Run("measured number with a standard deviation", AddressOf MeasuredForm)
        Run("rejected input has kind and field", AddressOf RejectedInput)
        Console.WriteLine(If(failures = 0, "Visual Basic tests passed", "Visual Basic tests failed: " & failures))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch failure As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & failure.Message)
        End Try
    End Sub

    Private Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    ' Read the names of the C functions from the header, and the rows of the replay data.
    Private Sub LoadRows(path As String)
        Dim catalog As String = File.ReadAllText("wasm/src/lib.rs")
        catalog = catalog.Substring(catalog.IndexOf("pub const FUNCTION_NAMES:", StringComparison.Ordinal))
        catalog = catalog.Substring(0, catalog.IndexOf("];", StringComparison.Ordinal))
        For Each m As Match In Regex.Matches(catalog, "c""(\w+)""")
            names.Add(m.Groups(1).Value)
        Next
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then rows.Add(line.Split(vbTab(0)))
        Next
        Require(names.Count > 0 AndAlso rows.Count > 0, "no function name or no data row")
    End Sub

    Private Function Decode(value As String) As Double()
        If value = "-" Then Return New Double() {}
        Dim parts As String() = value.Split(","c)
        Dim result(parts.Length - 1) As Double
        For i As Integer = 0 To parts.Length - 1
            result(i) = BitConverter.UInt64BitsToDouble(ULong.Parse(parts(i), NumberStyles.HexNumber, CultureInfo.InvariantCulture))
        Next
        Return result
    End Function

    ' The rows of one function and precision. status = 0 gives the rows that return a result.
    Private Function RowsOf(name As String, precision As String, ok As Boolean) As List(Of String())
        Dim index As Integer = names.IndexOf(name)
        Require(index >= 0, "no function " & name)
        Dim found As New List(Of String())
        For Each row As String() In rows
            If row(1) = precision AndAlso Integer.Parse(row(2), CultureInfo.InvariantCulture) = index AndAlso (row(6) = "0") = ok Then found.Add(row)
        Next
        Require(found.Count > 0, "no data row for " & name & " " & precision)
        Return found
    End Function

    Private Sub Same(expected As Double, actual As Double, what As String)
        ' Same tolerance as the C# test: the same bits.
        Require(BitConverter.DoubleToInt64Bits(expected) = BitConverter.DoubleToInt64Bits(actual), what & ": " & actual.ToString("R", CultureInfo.InvariantCulture) & " is not " & expected.ToString("R", CultureInfo.InvariantCulture))
    End Sub

    Private Sub NumberForm()
        For Each row As String() In RowsOf("wavelength", "f64", True)
            Dim x As Double() = Decode(row(4))
            Same(Decode(row(5))(0), Acoustics.Wavelength(x(0), x(1)), "Wavelength " & row(3))
        Next
        For Each row As String() In RowsOf("wavelength", "f32", True)
            Dim x As Double() = Decode(row(4))
            Dim actual As Single = Acoustics.Wavelength(CSng(x(0)), CSng(x(1)))
            Same(Decode(row(5))(0), CDbl(actual), "Wavelength Single " & row(3))
        Next
        For Each row As String() In RowsOf("speed_of_sound_air", "f32", True)
            Dim t As Single = CSng(Decode(row(4))(0))
            Same(Decode(row(5))(0), CDbl(Acoustics.SpeedOfSoundAir(t)), "SpeedOfSoundAir Single " & row(3))
        Next
    End Sub

    Private Sub ArrayForm()
        For Each row As String() In RowsOf("db_sum", "f64", True)
            Dim levels As Double() = Decode(row(4))
            Same(Decode(row(5))(0), Acoustics.DbSum(levels), "DbSum " & row(3))
        Next
    End Sub

    Private Sub StructureForm()
        For Each row As String() In RowsOf("band_edges", "f64", True)
            Dim x As Double() = Decode(row(4))
            Dim want As Double() = Decode(row(5))
            Dim band As Band = Acoustics.BandEdges(CUInt(x(0)), CInt(x(1)))
            Same(want(0), band.Lower, "BandEdges lower " & row(3))
            Same(want(1), band.Centre, "BandEdges centre " & row(3))
            Same(want(2), band.Upper, "BandEdges upper " & row(3))
        Next
    End Sub

    Private Sub MeasuredForm()
        ' Reference: the partial derivative of speed_of_sound_air at 293.15, from tests/data/uncertain_reference.tsv.
        Dim gradient As Double = Double.NaN
        For Each line As String In File.ReadLines("tests/data/uncertain_reference.tsv")
            Dim cols As String() = line.Split(vbTab(0))
            If cols.Length >= 3 AndAlso cols(0) = "speed_of_sound_air" AndAlso cols(1) = "293.15" Then
                gradient = Double.Parse(cols(2), CultureInfo.InvariantCulture)
                Exit For
            End If
        Next
        Require(Not Double.IsNaN(gradient), "no reference row")
        Dim result As MeasuredResult = Acoustics.SpeedOfSoundAir(New Measured(293.15, 0.5))
        Same(Acoustics.SpeedOfSoundAir(293.15), result.Value, "measured value")
        Dim want As Double = gradient * 0.5
        Require(Math.Abs(result.StdDev - want) <= 1.0E-9 * want, "standard deviation " & result.StdDev.ToString("R", CultureInfo.InvariantCulture))
        Require(Acoustics.SpeedOfSoundAir(New Measured(1.0, 0.6)).Warnings.Count > 0, "no warning near the limit")
    End Sub

    Private Sub RejectedInput()
        For Each row As String() In RowsOf("wavelength", "f64", False)
            Dim x As Double() = Decode(row(4))
            Dim caught As AcousticsException = Nothing
            Try
                Acoustics.Wavelength(x(0), x(1))
            Catch failure As AcousticsException
                caught = failure
            End Try
            Require(caught IsNot Nothing, "no exception for " & row(3))
            Require(caught.Kind = AcousticsErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
            Require(caught.DetailCode = Integer.Parse(row(6), CultureInfo.InvariantCulture), "detail code " & caught.DetailCode)
            Require(caught.Field = row(7), "field " & caught.Field & " is not " & row(7))
        Next
        Same(7.0, Acoustics.Wavelength(7.0, 1.0), "the process goes on")
    End Sub

    ' Each function on the page exists in the assembly; the C header names are read, and the test fails when there is none.
    Private Sub PageNames()
        Dim header As String = File.ReadAllText("capi/include/ricemath_acoustics.h") & File.ReadAllText("capi/include/ricemath_acoustics_uncertain.h")
        Dim count As Integer = Regex.Matches(header, "rm_acoustics_\w+\(").Count
        Require(count > 0, "no function name in the headers")
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Acoustics).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            methods.Add(m.Name)
        Next
        Dim page As String = File.ReadAllText("vb/README.md")
        Dim seen As Integer = 0
        For Each m As Match In Regex.Matches(page, "`Acoustics\.(\w+)`")
            Require(methods.Contains(m.Groups(1).Value), "no method " & m.Groups(1).Value)
            seen += 1
        Next
        Require(seen > 0, "the page names no function")
    End Sub
End Module
