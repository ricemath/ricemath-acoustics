with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Acoustics.Weighting_Curves;

package body Weighting_Tests is
   use Ricemath_Acoustics;
   package W is new Ricemath_Acoustics.Weighting_Curves (Real);
   package Fn renames W.Math.Fn;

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

   function Near (A, B, Bound : Long_Float) return Boolean is (abs (A - B) <= Bound);

   --  Given each fixture row of the three functions, when replayed, then the value or the
   --  named error meets the bound of the row (route O and route X).
   procedure Replay is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      C : array (1 .. 3) of Natural := [others => 0];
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
                  C (Op) := C (Op) + 1;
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
      Assert (C = [28, 28, 14], "row counts");
      Assert (Bad = [4, 4, 2], "error counts");
   end Replay;

   function Freq (I : Natural) return Real is
     (Real (10.0 * 2000.0 ** (Long_Float (I) / 39.0)));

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
            A : constant Real := W.A_Weighting (F).Value;
            Cw : constant Real := W.C_Weighting (F).Value;
         begin
            Assert (W.Frequency_Weighting (A, F).Value = A, "A selects A");
            Assert (W.Frequency_Weighting (C, F).Value = Cw, "C selects C");
            Assert (W.Frequency_Weighting (Z, F).Value = 0.0, "Z is zero");
            Assert ((if F < 999.9 then Cw >= A - 1.0e-4 else A >= Cw - 1.0e-4), "order of C and A");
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
   end Properties;
end Weighting_Tests;
