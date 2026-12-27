with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Fixture_Reader;
with Ricemath_Acoustics.Weighting_Curves;

package body Weighting_Tests is
   use Ricemath_Acoustics;
   package W is new Ricemath_Acoustics.Weighting_Curves (Real);
   package Fn renames W.Math.Fn;
   use type W.Vector;

   procedure Check (E : Error; Want : String) is
   begin
      Assert
        ((if Want = "-"
          then E.Kind = Ok
          elsif Want = "NoValue"
          then E.Kind = No_Value
          else E.Kind = Invalid_Input and then "InvalidInput:" & Image (E.Name) = Want),
         "error " & Want);
   end Check;


   --  Given each fixture row of the three functions, when replayed, then the value or the
   --  named error meets the bound of the row (route O and route X).
   procedure Replay is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      Cnt : array (1 .. 3) of Natural := [others => 0];
      Bad : array (1 .. 3) of Natural := [others => 0];

      function Field (Row : Fixture_Reader.Fields_Vectors.Vector; N : String) return String
      is (To_String (Row (Fixture_Reader.Col (T, N))));
   begin
      for Rw of T.Rows loop
         declare
            Name : constant String := Field (Rw, "function");
            Op   : constant Natural :=
              (if Name = "a_weighting" then 1
               elsif Name = "c_weighting" then 2
               elsif Name = "frequency_weighting" then 3 else 0);
         begin
            if Op /= 0 then
               declare
                  Variant : constant String := Field (Rw, "variant");
                  Kind    : constant Weighting :=
                    (if Variant = "C" then C elsif Variant = "Z" then Z else A);
                  X, O, S, K : Long_Float;
                  P : Boolean;
                  F : Long_Float;
                  Res : W.Result;
               begin
                  Fixture_Reader.Parse (Field (Rw, "args"), F, P);
                  Res := (case Op is
                             when 1 => W.A_Weighting (Real (F)),
                             when 2 => W.C_Weighting (Real (F)),
                             when others => W.Frequency_Weighting (Kind, Real (F)));
                  Cnt (Op) := Cnt (Op) + 1;
                  if Res.Kind = Ok then
                     Check ((Kind => Ok), Field (Rw, "error"));
                     Fixture_Reader.Parse (Field (Rw, "o"), O, P);
                     Fixture_Reader.Parse (Field (Rw, "scale"), S, P);
                     Fixture_Reader.Parse (Field (Rw, "k"), K, P);
                     Assert (Fixture_Reader.Matches (Long_Float (Res.Value), O, K * Eps * S),
                             "route O " & Name & " " & Field (Rw, "args"));
                     Fixture_Reader.Parse (Field (Rw, "x"), X, P);
                     Assert (not P or else Fixture_Reader.Matches
                               (Long_Float (Res.Value), X, K * Eps * S + abs (X - O)),
                             "route X " & Name & " " & Field (Rw, "args"));
                  else
                     Bad (Op) := Bad (Op) + 1;
                     Check (Res.Err, Field (Rw, "error"));
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Cnt = [28, 28, 14], "row counts");
      Assert (Bad = [4, 4, 2], "error counts");
   end Replay;

   function Freq (I : Natural) return Real is
     (10.0 * Fn."**" (2000.0, Real (I) / 39.0));

   --  Given A and C at 48000 Hz and A at 8000 Hz, when Weighting_Filter runs (Long_Float),
   --  then each listed coefficient matches within 1e-11.
   procedure Listed_Coefficients is
      type Table is array (Positive range <>, Positive range <>) of Long_Float;
      A48 : constant Table :=
        [[1.258439289447083, -2.516878578894166, 1.258439289447083, 1.0, -1.9946144592366, 0.9946217102489288],
         [1.0, -2.0, 1.0, 1.0, -1.893938990943602, 0.8952272888746266],
         [0.4710470314415464, 0.1445471762658482, -0.0154522467376281, 1.0, -0.4053225490428303, 0.0410715921906444]];
      C48 : constant Table :=
        [[1.006774661268315, -2.013549322536631, 1.006774661268315, 1.0, -1.9946144592366, 0.9946217102489288],
         [0.4976094273622738, 0.1527528824155936, -0.01632480867176295, 1.0, -0.4053225490428303, 0.0410715921906444]];
      A8 : constant Table :=
        [[1.253691435750224, -2.507382871500448, 1.253691435750224, 1.0, -1.967903506352626, 0.96816105257874],
         [1.0, -2.0, 1.0, 1.0, -1.479095155166927, 0.5147541693294776],
         [0.6951253620565521, 0.02728321161099481, -0.006409161095437427, 1.0, -0.0001385653404273959, 4.800088391940026e-9]];
      Sos : W.Sections (1 .. 3) := [others => [others => 0.0]];
      Cnt : Natural;
      E   : Error;

      procedure Run (Kind : Weighting; Rate : Real; Want : Table) is
      begin
         W.Weighting_Filter (Kind, Rate, Sos, Cnt, E);
         Assert (E.Kind = Ok and then Cnt = Want'Length (1), "listed design count");
         for I in Want'Range (1) loop
            for J in 1 .. 6 loop
               Assert (abs (Long_Float (Sos (I) (J)) - Want (I, J)) <= 1.0e-11,
                       "listed coefficient" & I'Image & J'Image);
            end loop;
         end loop;
      end Run;
   begin
      if Real'Digits < 15 then
         return;
      end if;
      Run (A, 48_000.0, A48);
      Run (C, 48_000.0, C48);
      Run (A, 8_000.0, A8);
   end Listed_Coefficients;

   --  Given the filter and spectrum functions, when evaluated, then designs, errors and
   --  values match the Rust behaviour.
   procedure Filter_Properties is
      Rate : constant Real := 48_000.0;
      Sos  : W.Sections (1 .. 3) := [others => [others => 0.0]];
      Cnt  : Natural;
      E    : Error;
      Out2 : W.Vector (1 .. 2) := [0.0, 0.0];
      Out1 : W.Vector (1 .. 1) := [0.0];
      No_States : W.States (1 .. 0);
      No_Sos : W.Sections (1 .. 0);
   begin
      W.Weighting_Filter (Z, Rate, Sos, Cnt, E);
      Assert (E.Kind = Ok and then Cnt = 0, "Z design");
      W.Weighting_Filter (A, 0.0, Sos, Cnt, E);
      Check (E, "InvalidInput:sample_rate");
      W.Weighting_Filter (A, 2000.0, Sos, Cnt, E);
      Check (E, "InvalidInput:sample_rate");
      W.Weighting_Filter (A, Rate, Sos (1 .. 2), Cnt, E);
      Check (E, "InvalidInput:sos");
      W.Weighting_Filter (A, Rate, Sos, Cnt, E);
      Assert (E.Kind = Ok and then Cnt = 3, "A design");
      Assert (abs (W.Sos_Response_Db (Sos, 1000.0, Rate).Value
                   - W.A_Weighting (1000.0).Value) < 1.0e-3, "A response at 1 kHz");
      W.Weighting_Filter (C, Rate, Sos, Cnt, E);
      Assert (E.Kind = Ok and then Cnt = 2, "C design");
      Assert (abs (W.Sos_Response_Db (Sos (1 .. 2), 1000.0, Rate).Value
                   - W.C_Weighting (1000.0).Value) < 1.0e-3, "C response at 1 kHz");
      Check (W.Sos_Response_Db (Sos (1 .. 2), 24_000.0, Rate).Err, "InvalidInput:frequency");
      Check (W.Sos_Response_Db (Sos (1 .. 2), 0.0, Rate).Err, "InvalidInput:frequency");
      Assert (abs W.Sos_Response_Db (No_Sos, 1000.0, Rate).Value < 1.0e-12, "empty cascade");
      Sos (1) (4) := 2.0;
      Check (W.Sos_Response_Db (Sos (1 .. 1), 1000.0, Rate).Err, "InvalidInput:sos");
      W.Sos_Filter (Sos (1 .. 1), No_States, [1.0], Out1, E);
      Check (E, "InvalidInput:sos");
      W.Sos_Filter (No_Sos, No_States, [1.0, -1.0], Out2, E);
      Assert (E.Kind = Ok and then Out2 = [1.0, -1.0], "empty SOS copies");
      W.Sos_Filter (No_Sos, No_States, [1.0, -1.0], Out1, E);
      Check (E, "InvalidInput:out");
      declare
         Row : constant W.Section := [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
         St  : W.States (1 .. 1) := [[0.0, 0.0]];
      begin
         W.Sos_Filter ([Row], St, [3.0, 4.0], Out2, E);
         Assert (E.Kind = Ok and then Out2 = [3.0, 4.0], "identity section");
         W.Sos_Filter ([Row], No_States, [3.0], Out1, E);
         Check (E, "InvalidInput:state");
      end;
      declare
         Lv  : constant W.Vector := [42.0];
         Got : W.Vector (1 .. 1) := [0.0];
      begin
         W.Weighted_Band_Levels (Z, 1, 0, Lv, Got, E);
         Assert (E.Kind = Ok and then Got (1) = 42.0, "Z band level");
         W.Weighted_Band_Levels (A, 1, 0, Lv, Got, E);
         Assert (E.Kind = Ok and then abs (Got (1) - 42.0 - W.A_Weighting (1000.0).Value) < 1.0e-4,
                 "A band level");
         W.Weighted_Band_Levels (A, 0, 0, Lv, Got, E);
         Check (E, "InvalidInput:fraction");
         W.Weighted_Band_Levels (A, 1, 0, [], Got, E);
         Check (E, "InvalidInput:band_levels");
         W.Weighted_Band_Levels (A, 1, 0, [1.0, 2.0], Got, E);
         Check (E, "InvalidInput:out");
         Assert (W.Weighted_Total_Level (Z, 1, 0, Lv).Value = 42.0, "Z total");
         Check (W.Weighted_Total_Level (Z, 0, 0, Lv).Err, "InvalidInput:fraction");
         Assert (abs (W.Weighted_Total_Level (Z, 1, 0, [40.0, 40.0]).Value
                      - 40.0 - 3.0103) < 1.0e-3, "two equal bands add 3 dB");
      end;
   end Filter_Properties;

   --  Given the Rust route P inputs, when evaluated, then the Rust properties hold.
   procedure Properties is
      R1 : constant Real := 1000.0;
      Nan : Real;
      X : Long_Float;
      P : Boolean;
   begin
      Assert (abs W.A_Weighting (R1).Value < 1.0e-3, "A at 1 kHz");
      Assert (abs W.C_Weighting (R1).Value < 1.0e-3, "C at 1 kHz");
      for I in 0 .. 39 loop
         declare
            F : constant Real := (if I = 0 then 10.0 elsif I = 39 then 20_000.0 else Freq (I));
            Aw : constant Real := W.A_Weighting (F).Value;
            Cw : constant Real := W.C_Weighting (F).Value;
         begin
            Assert (W.Frequency_Weighting (A, F).Value = Aw, "A selects A");
            Assert (W.Frequency_Weighting (C, F).Value = Cw, "C selects C");
            Assert (W.Frequency_Weighting (Z, F).Value = 0.0, "Z is zero");
            Assert ((if F < 999.9 then Cw >= Aw - 1.0e-4 else Aw >= Cw - 1.0e-4), "order of C and A");
         end;
      end loop;
      Assert (abs (W.A_Weighting (1.0e-2).Value - W.A_Weighting (1.0e-3).Value - 80.0) < 0.01, "A slope low");
      Assert (abs (W.C_Weighting (1.0e-2).Value - W.C_Weighting (1.0e-3).Value - 40.0) < 0.01, "C slope low");
      Assert (abs (W.A_Weighting (1.0e6).Value - W.A_Weighting (1.0e7).Value - 40.0) < 0.01, "A slope high");
      Assert (abs (W.C_Weighting (1.0e6).Value - W.C_Weighting (1.0e7).Value - 40.0) < 0.01, "C slope high");
      Assert (W.Frequency_Weighting (Z, 1.0e30).Value = 0.0 or else Real'Last < 1.0e30, "Z large");
      Fixture_Reader.Parse ("nan", X, P);
      Nan := Real (X);
      for F of W.Vector'[0.0, -0.0, -1.0, Nan] loop
         Check (W.A_Weighting (F).Err, "InvalidInput:frequency");
         Check (W.C_Weighting (F).Err, "InvalidInput:frequency");
         for K in Weighting loop
            Check (W.Frequency_Weighting (K, F).Err, "InvalidInput:frequency");
         end loop;
      end loop;
      Filter_Properties;
      Listed_Coefficients;
   end Properties;

   --  Given every row of tests/data/band_filters.tsv, when the band filter is designed and its
   --  response is read, then the dB value or the named error meets the bound of the row.
   procedure Band_Filter_Replay is
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/data/band_filters.tsv");
      function Field (R : Fixture_Reader.Fields_Vectors.Vector; N : String) return String
      is (To_String (R (Fixture_Reader.Col (Tab, N))));
      Valid, Bad : Natural := 0;
   begin
      for R of Tab.Rows loop
         if Field (R, "function") = "band_filter" then
            declare
               Raw : constant String := Field (R, "args"); V : array (1 .. 6) of Real := [others => 0.0];
               Start : Positive := Raw'First; N : Natural := 0; X, O, Sc, K : Long_Float; P : Boolean;
               E : Error; Cnt : Natural; Got : Real := 0.0;
            begin
               for I in Raw'First .. Raw'Last + 1 loop
                  if I = Raw'Last + 1 or else Raw (I) = ';' then
                     Fixture_Reader.Parse (Raw (Start .. I - 1), X, P); N := N + 1; V (N) := Real (X); Start := I + 1;
                  end if;
               end loop;
               declare
                  Sos : W.Sections (1 .. Natural (V (6))) := [others => [others => 0.0]];
                  Res : W.Result;
               begin
                  W.Band_Filter (W.Band_Math.Fraction_Type (V (1)), W.Band_Math.Index_Type (V (2)),
                                 Interfaces.Unsigned_32 (V (3)), V (4), Sos, Cnt, E);
                  if E.Kind = Ok then
                     Res := W.Sos_Response_Db (Sos (1 .. Cnt), V (5), V (4));
                     if Res.Kind = Ok then Got := Res.Value; else E := Res.Err; end if;
                  end if;
               end;
               Check (E, Field (R, "error"));
               if E.Kind = Ok then
                  Valid := Valid + 1;
                  Fixture_Reader.Parse (Field (R, "o"), O, P); Fixture_Reader.Parse (Field (R, "scale"), Sc, P);
                  Fixture_Reader.Parse (Field (R, (if Real'Machine_Mantissa = 24 then "k32" else "k64")), K, P);
                  Assert (Fixture_Reader.Matches (Long_Float (Got), O, K * Eps * Sc), "band_filter " & Raw & Real'Image (Got));
               else Bad := Bad + 1; end if;
            end;
         end if;
      end loop;
      Assert (Valid = 40 and then Bad = 5, "band_filter rows");
   end Band_Filter_Replay;
end Weighting_Tests;
