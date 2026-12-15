with Ada.Numerics.Generic_Elementary_Functions; with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Interfaces; with Fixture_Reader;
with Ricemath_Acoustics.Bands; with Ricemath_Acoustics.Clarity;
package body Bands_Clarity_Tests is
   use Ricemath_Acoustics;
   use type Interfaces.Integer_32;
   package B is new Ricemath_Acoustics.Bands (Real);
   package C is new Ricemath_Acoustics.Clarity (Real);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Long_Math renames Ada.Numerics.Long_Elementary_Functions;
   type Args is array (Positive range <>) of Real;
   function Signal (V : Args) return C.Real_Array is
      H : C.Real_Array (0 .. Integer (V (4)) - 1);
   begin
      for I in H'Range loop
         H (I) := Real (Long_Math.Sqrt
           (Long_Math."**" (10.0, -6.0 * Long_Float (I) / Long_Float (V (1)))
            + Long_Float (V (3)) * Long_Math."**"
              (10.0, -6.0 * Long_Float (I) / Long_Float (V (2))))); end loop; return H; end Signal;
   function Response (Sos : B.Sections; Frequency, Rate : Real) return Real is
      C64_Pi : constant Long_Float := 3.141_592_653_589_793; W : constant Real := 2.0 * Real (C64_Pi) * (Frequency / Rate);
      Co : constant Real := Fn.Cos (W); Si : constant Real := Fn.Sin (W); Db : Real := 0.0;
      function Norm (B0, B1, B2 : Real) return Real is
        (((B0 + B2) * Co + B1) ** 2 + ((B0 - B2) * Si) ** 2);
   begin
      for Row of Sos loop
         Db := Db + 10.0 * (Fn.Log (Norm (Row (0), Row (1), Row (2)), 10.0)
                          - Fn.Log (Norm (Row (3), Row (4), Row (5)), 10.0)); end loop; return Db; end Response;
   procedure Check_Error (E : Error; Want, Context : String) is
   begin
      if Want = "-" then
         Assert (E.Kind = Ok, Context & " precision" & Integer'Image (Real'Machine_Mantissa) & " " & (if E.Kind = Ok then "OK" else Display (E)));
      elsif Want = "NoValue" then
         Assert (E.Kind = No_Value, Context & " expected NoValue");
      else
         Assert (E.Kind = Invalid_Input and then "InvalidInput:" & Image (E.Name) = Want,
                 Context & " expected " & Want); end if; end Check_Error; Tab : Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      function Field (Row : Fixture_Reader.Fields_Vectors.Vector; Name : String) return String
      is (To_String (Row (Fixture_Reader.Col (Tab, Name))));
      procedure Row_Check (Row : Fixture_Reader.Fields_Vectors.Vector; Op : Positive) is
         Raw : constant String := Field (Row, "args"); Want : constant String := Field (Row, "error"); V : Args (1 .. 6) := [others => 0.0];
         Start : Positive := Raw'First; N : Natural := 0; X, O, Scale, K : Long_Float; Present : Boolean; Got : Real := 0.0; E : Error;
      begin
         for I in Raw'First .. Raw'Last + 1 loop
            if I = Raw'Last + 1 or else Raw (I) = ';' then
               Fixture_Reader.Parse (Raw (Start .. I - 1), X, Present); Assert (Present, "argument"); N := N + 1; V (N) := Real (X); Start := I + 1; end if;
         end loop;
         if Op <= 3 then
            declare R : constant B.Result :=
                 (case Op is
                    when 1 => B.Exact_Centre_Frequency (Interfaces.Unsigned_32 (V (1)), Interfaces.Integer_32 (V (2))),
                    when 2 => B.Band_Edges (Interfaces.Unsigned_32 (V (1)), Interfaces.Integer_32 (V (2))),
                    when others => B.Band_Index (Interfaces.Unsigned_32 (V (1)), V (2)));
            begin
               if R.Kind /= Ok then E := R.Err; elsif Op = 3 then Got := Real (R.Index); elsif Op = 1 then Got := R.Value;
               else
                  Got := (if Field (Row, "variant") = "lower" then R.Frequencies.Lower
                          elsif Field (Row, "variant") = "upper" then R.Frequencies.Upper
                          else R.Frequencies.Centre); end if; end;
         elsif Op = 7 then
            declare Sos : B.Sections (0 .. Integer (V (6)) - 1) := [others => [others => 7.0]];
               R : constant B.Result := B.Band_Filter (Interfaces.Unsigned_32 (V (1)),
                 Interfaces.Integer_32 (V (2)), Interfaces.Unsigned_32 (V (3)), V (4), Sos);
            begin
               if R.Kind /= Ok then E := R.Err; else Got := Response (Sos (0 .. R.Count - 1), V (5), V (4)); end if; end;
         else
            declare H : constant C.Real_Array := Signal (V);
               R : constant C.Result :=
                 (case Op is
                    when 4 => C.Clarity (H, V (5), V (6)),
                    when 5 => C.Definition (H, V (5), V (6)),
                    when others => C.Centre_Time (H, V (5)));
            begin
               if R.Kind /= Ok then E := R.Err; else Got := R.Value; end if; end; end if; Check_Error (E, Want, Field (Row, "function") & " " & Raw);
         if Want = "-" then
            Fixture_Reader.Parse (Field (Row, "o"), O, Present); Fixture_Reader.Parse (Field (Row, "scale"), Scale, Present);
            Fixture_Reader.Parse (Field (Row, (if Op /= 7 then "k" elsif Real'Machine_Mantissa = 24 then "k32" else "k64")), K, Present);
            Assert (Fixture_Reader.Matches (Long_Float (Got), O, K * Eps * Scale),
                    "route O " & Field (Row, "function") & " " & Raw & Real'Image (Got)); Fixture_Reader.Parse (Field (Row, "x"), X, Present);
            Assert (not Present or else Fixture_Reader.Matches (Long_Float (Got), X,
                    K * Eps * Scale + abs (X - O)), "route X " & Raw); end if; end Row_Check;
      Names : constant array (1 .. 6) of Unbounded_String :=
        [To_Unbounded_String ("exact_centre_frequency"), To_Unbounded_String ("band_edges"),
         To_Unbounded_String ("band_index"), To_Unbounded_String ("clarity"),
         To_Unbounded_String ("definition"), To_Unbounded_String ("centre_time")];
   --  Given every fixture row, when both types replay it, then values and named errors match.
   procedure Replay is
      Counts : array (1 .. 6) of Natural := [others => 0];
   begin
      for Row of Tab.Rows loop
         for Op in Names'Range loop
            if Field (Row, "function") = To_String (Names (Op)) then
               Row_Check (Row, Op); Counts (Op) := Counts (Op) + 1; end if; end loop; end loop;
      Assert (Counts = [56, 168, (if Real'Machine_Mantissa = 24 then 78 else 82), 39, 39, 11],
              "all fixture rows replayed"); Tab := Fixture_Reader.Read ("tests/data/band_filters.tsv");
      Assert (Natural (Tab.Rows.Length) = 45, "all filter rows replayed"); for Row of Tab.Rows loop Row_Check (Row, 7); end loop; end Replay;
   procedure Filter_Properties is
      Cases : constant array (1 .. 4) of Args (1 .. 4) :=
        [[1.0, -5.0, 1.0, 44_100.0], [1.0, 3.0, 4.0, 48_000.0],
         [3.0, -15.0, 3.0, 44_100.0], [3.0, 9.0, 2.0, 44_100.0]]; Pi64 : constant Long_Float := 3.141_592_653_589_793; Pi : constant Real := Real (Pi64);
      Tol : constant Real := (if Real'Machine_Mantissa = 24 then 0.15 else 1.0E-6);
   begin
      for V of Cases loop
         declare Sos : B.Sections (0 .. 4) := [others => [others => 7.0]];
            R : constant B.Result := B.Band_Filter (Interfaces.Unsigned_32 (V (1)),
              Interfaces.Integer_32 (V (2)), Interfaces.Unsigned_32 (V (3)), V (4), Sos);
            Band : constant B.Result := B.Band_Edges (Interfaces.Unsigned_32 (V (1)), Interfaces.Integer_32 (V (2)));
            Lo : constant Real := 2.0 * V (4) * Fn.Tan (Pi * (Band.Frequencies.Lower / V (4)));
            Hi : constant Real := 2.0 * V (4) * Fn.Tan (Pi * (Band.Frequencies.Upper / V (4)));
            Peak : constant Real := V (4) * Fn.Arctan (Fn.Sqrt (Lo * Hi) / (2.0 * V (4))) / Pi;
         begin Assert (R.Kind = Ok and then R.Count = Natural (V (3)), "section count");
            for Row of Sos (0 .. R.Count - 1) loop Assert (Row (5) < 1.0, "stable poles"); end loop;
            for Edge of Args'[Band.Frequencies.Lower, Band.Frequencies.Upper] loop
               Assert (abs (Response (Sos (0 .. R.Count - 1), Edge, V (4)) + 10.0 * Fn.Log (2.0, 10.0)) < Tol, "edge"); end loop;
            Assert (abs (Response (Sos (0 .. R.Count - 1), Peak, V (4))) < Tol, "peak");
            for I in 1 .. 59 loop
               Assert (Response (Sos (0 .. R.Count - 1),
                 10.0 * Fn."**" (0.45 * V (4) / 10.0, Real (I) / 60.0), V (4)) < Tol, "stopband"); end loop; end; end loop; end Filter_Properties;
   --  Given bands and impulse responses, when transformed, then the Rust properties hold.
   procedure Properties is
      Fractions : constant array (1 .. 4) of Interfaces.Unsigned_32 := [1, 3, 6, 12]; H : constant C.Real_Array := Signal ([1000.0, 1000.0, 0.0, 2500.0]);
      Last_Slot : B.Sections (Natural'Last .. Natural'Last); Big : C.Real_Array (H'Range); Previous : Real := -Real'Last;
      procedure Near (Got, Want : Real; K : Real := 64.0) is
      begin Assert (abs (Got - Want) <= K * Real (Eps) * Real'Max (1.0, abs Want), "property value"); end Near;
   begin
      Filter_Properties;
      --  Given large finite bands, when pole arithmetic overflows as in Rust,
      --  then the filter returns No_Value instead of finite coefficients.
      declare
         Sos : B.Sections (0 .. 0);
         I : constant Interfaces.Integer_32 :=
           (if Real'Machine_Mantissa = 24 then 100 else 770);
         Rate : constant Real :=
           (if Real'Machine_Mantissa = 24 then Real (1.0E15) else Real'Value ("1.0E82"));
      begin
         Assert (B.Band_Filter (3, I, 1, Rate, Sos).Kind = No_Value,
                 "overflow in complex pole magnitude");
         Assert (B.Band_Filter
           (3, (if Real'Machine_Mantissa = 24 then -300 else -3000), 1, 48_000.0, Sos).Kind = No_Value,
                 "underflow in prewarped band product");
      end;
      for F of Fractions loop
         for I in Interfaces.Integer_32 range -20 .. 20 loop
            declare R : constant B.Result := B.Band_Edges (F, I); Next : constant B.Result := B.Band_Edges (F, I + 1);
               Centre : constant B.Result := B.Exact_Centre_Frequency (F, I); Step : constant Real := 64.0 * Real (Eps);
            begin
               Assert (B.Band_Index (F, R.Frequencies.Lower).Index in I - 1 .. I,
                       "rounded lower boundary");
               Assert (B.Band_Index (F, R.Frequencies.Upper).Index in I .. I + 1,
                       "rounded upper boundary");
               Near (R.Frequencies.Upper, Next.Frequencies.Lower); Assert (B.Band_Index (F, Centre.Value).Index = I, "centre round trip");
               Assert (B.Band_Index (F, R.Frequencies.Lower * (1.0 + Step)).Index = I, "above lower");
               Assert (B.Band_Index (F, R.Frequencies.Lower * (1.0 - Step)).Index = I - 1, "below lower");
               Assert (B.Band_Index (F, R.Frequencies.Upper * (1.0 - Step)).Index = I, "below upper");
               Assert (B.Band_Index (F, R.Frequencies.Upper * (1.0 + Step)).Index = I + 1, "above upper");
               Near (Fn.Sqrt (R.Frequencies.Lower * R.Frequencies.Upper), R.Frequencies.Centre);
               Near (B.Exact_Centre_Frequency (F, I + Interfaces.Integer_32 (F)).Value / Centre.Value,
                     Fn."**" (10.0, 0.3)); end; end loop; end loop; for I in H'Range loop Big (I) := H (I) * 1.0E10; end loop;
      for T of Args'[0.002, 0.05, 0.08] loop
         declare Cl : constant Real := C.Clarity (H, 1000.0, T).Value; D : constant Real := C.Definition (H, 1000.0, T).Value;
         begin Assert (D >= 0.0 and then D <= 1.0 and then Cl > Previous, "clarity rises"); Near (Cl, 10.0 * Fn.Log (D / (1.0 - D), 10.0));
            Near (C.Clarity (Big, 1000.0, T).Value, Cl); Near (C.Definition (Big, 1000.0, T).Value, D); Previous := Cl; end;
      end loop; Near (C.Centre_Time (Big, 1000.0).Value, C.Centre_Time (H, 1000.0).Value); Previous := 0.0;
      for M of Args'[500.0, 1000.0, 2000.0] loop
         declare T : constant Real := C.Centre_Time (Signal ([M, M, 0.0, 8000.0]), 48_000.0).Value;
         begin Assert (T > Previous, "slower decay"); Previous := T; end; end loop;
      declare X : Long_Float; Present : Boolean; Sos : B.Sections (3 .. 7) := [others => [others => 7.0]]; R : B.Result;
      begin
         for Token of Args'[0.0, -1.0] loop
            Check_Error (B.Band_Index (1, Token).Err, "InvalidInput:frequency", "frequency");
         end loop; Fixture_Reader.Parse ("nan", X, Present); Check_Error (C.Clarity ([Real (X)], 0.0, 0.0).Err, "InvalidInput:impulse", "impulse first");
         Check_Error (B.Band_Index (0, Real (X)).Err, "InvalidInput:fraction", "fraction first");
         Check_Error (B.Band_Index (1, Real (X)).Err, "InvalidInput:frequency", "nan frequency"); Fixture_Reader.Parse ("inf", X, Present);
         Check_Error (C.Centre_Time (H, Real (X)).Err, "InvalidInput:sample_rate", "infinite rate");
         Check_Error (C.Clarity (C.Real_Array'(1 .. 0 => 0.0), 0.0, 0.0).Err, "InvalidInput:impulse", "empty impulse");
         Assert (B.Exact_Centre_Frequency (1, Interfaces.Integer_32'Last).Kind = No_Value, "overflow");
         Assert (B.Exact_Centre_Frequency (1, Interfaces.Integer_32'First).Kind = No_Value, "underflow");
         Assert (B.Band_Edges (1, Interfaces.Integer_32'Last).Kind = No_Value, "edge overflow");
         Assert (B.Band_Edges (1, Interfaces.Integer_32'First).Kind = No_Value, "edge underflow");
         Assert (B.Band_Index (2, 1000.0).Index = 0, "exact boundary"); Assert (B.Band_Index (2, Real'Adjacent (1000.0, 0.0)).Index = -1, "one ulp below");
         Assert (B.Band_Filter (3, 0, 1, 48_000.0, Last_Slot).Kind = Ok, "last legal array index");
         R := B.Band_Filter (3, 0, 2, 48_000.0, Sos); Assert (R.Kind = Ok and then R.Count = 2, "filter slots");
         for V of Sos (5) loop Assert (abs (V - 7.0) <= 0.0, "unused slots"); end loop;
         for Row of Sos (3 .. 4) loop Assert (Row (5) < 1.0, "stable poles"); end loop;
 end; Assert (C.Clarity ([0.0, 0.0], 1000.0, 0.05).Kind = No_Value, "zero clarity");
      Assert (C.Definition ([0.0, 0.0], 1000.0, 0.05).Kind = No_Value, "zero definition");
      Assert (C.Centre_Time ([0.0, 0.0], 1000.0).Kind = No_Value, "zero centre"); Check_Error (C.Clarity (H, 0.0, 0.0).Err, "InvalidInput:sample_rate", "order");
      Check_Error (C.Definition (H, 1000.0, 0.0).Err, "InvalidInput:early_time", "early time");
      Check_Error (B.Band_Index (0, 0.0).Err, "InvalidInput:fraction", "fraction first"); end Properties; end Bands_Clarity_Tests;
