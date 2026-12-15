with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Acoustics.Levels;
with Ricemath_Acoustics.Partition;
package body Levels_Partition_Tests is
   use Ricemath_Acoustics;
   package L is new Ricemath_Acoustics.Levels (Real);
   package W is new Ricemath_Acoustics.Partition (Real);
   use type L.Vector;
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   procedure Check (E : Error; Want : String) is
   begin
      Assert ((if Want = "-" then E.Kind = Ok elsif Want = "NoValue" then E.Kind = No_Value
               else E.Kind = Invalid_Input and then "InvalidInput:" & Image (E.Name) = Want), "error " & Want);
   end Check;
   --  Given each fixture row, when replayed, then its value or named error meets the row bound.
   procedure Replay is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      function Field (R : Fixture_Reader.Fields_Vectors.Vector; N : String) return String
      is (To_String (R (Fixture_Reader.Col (T, N))));
      Names : constant array (1 .. 7) of Unbounded_String :=
        [To_Unbounded_String ("equivalent_level"), To_Unbounded_String ("exposure_level"),
         To_Unbounded_String ("exposure_level_from_leq"), To_Unbounded_String ("exceedance_level"),
         To_Unbounded_String ("mass_law_normal"), To_Unbounded_String ("mass_law_diffuse"),
         To_Unbounded_String ("critical_frequency")];
      Counts, Bad : array (Names'Range) of Natural := [others => 0];
      procedure Row (R : Fixture_Reader.Fields_Vectors.Vector; Op : Positive) is
         Raw : constant String := Field (R, "args"); A : L.Vector (1 .. 32) := [others => 0.0];
         N : Natural := 0; Start : Positive := Raw'First; X, O, S, K : Long_Float; P : Boolean;
         Got : Real := 0.0; E : Error; LR : L.Result; WR : W.Result;
      begin
         for I in Raw'First .. Raw'Last + 1 loop
            if I = Raw'Last + 1 or else Raw (I) = ';' then
               if I > Start and then Raw (Start .. I - 1) /= "-" then
                  Fixture_Reader.Parse (Raw (Start .. I - 1), X, P); N := N + 1; A (N) := Real (X);
               end if;
               Start := I + 1;
            end if;
         end loop;
         if Op <= 4 then
            case Op is
               when 1 => LR := L.Equivalent_Level (A (1 .. N - 1), A (N));
               when 2 => LR := L.Exposure_Level (A (1 .. N - 2), A (N - 1), A (N));
               when 3 => LR := L.Exposure_Level_From_Leq (A (1), A (2));
               when others => L.Exceedance_Level (A (1 .. N - 1), A (N), LR);
            end case;
            if LR.Kind = Ok then Got := LR.Value; else E := LR.Err; end if;
         else
            WR := (case Op is
              when 5 => W.Mass_Law_Normal (A (1), A (2), A (3)),
              when 6 => W.Mass_Law_Diffuse (A (1), A (2), A (3), A (4)),
              when others => W.Critical_Frequency (A (1), A (2), A (3), A (4), A (5)));
            if WR.Kind = Ok then Got := WR.Value; else E := WR.Err; end if;
         end if;
         Counts (Op) := Counts (Op) + 1; Check (E, Field (R, "error"));
         if E.Kind /= Ok then Bad (Op) := Bad (Op) + 1; else
            Fixture_Reader.Parse (Field (R, "o"), O, P); Fixture_Reader.Parse (Field (R, "scale"), S, P);
            Fixture_Reader.Parse (Field (R, "k"), K, P);
            Assert (Fixture_Reader.Matches (Long_Float (Got), O, K * Eps * S), "route O " & To_String (Names (Op)) & " " & Raw);
            Fixture_Reader.Parse (Field (R, "x"), X, P);
            Assert (not P or else Fixture_Reader.Matches (Long_Float (Got), X, K * Eps * S + abs (X - O)), "route X " & Raw);
         end if;
      end Row;
   begin
      for R of T.Rows loop for Op in Names'Range loop
         if Field (R, "function") = To_String (Names (Op)) then Row (R, Op); end if;
      end loop; end loop;
      Assert (Counts = [24, 45, 10, 23, 29, 67, 25], "row counts");
      Assert (Bad = [8, 13, 6, 5, 12, 16, 19], "error counts");
   end Replay;
   --  Given Rust property inputs, when evaluated in both precisions, then the invariants hold.
   procedure Properties is
      procedure Near (A, B : Real; Bound : Real := Real'Max (1.0e-12, 64.0 * Real (Eps))) is
      begin Assert (abs (A - B) <= Bound * Real'Max (1.0, abs B), "property"); end Near;
      P : constant L.Vector := [0.1, -0.3, 0.2, -0.5]; V : L.Vector := [20.0, -10.0, 80.0, 40.0, 40.0];
      R : L.Result; Prev : Real := Real'Last; X : Long_Float; Present : Boolean;
      C64_Pi : constant Long_Float := 3.141592653589793; Pi : constant Real := Real (C64_Pi);
      Base : constant Real := W.Mass_Law_Normal (1.0e6, 1000.0, 400.0).Value;
   begin
      for Pressure of L.Vector'[-0.2, 0.01, 2.0] loop
         Near (L.Equivalent_Level ([Pressure, Pressure, Pressure, Pressure], 2.0e-5).Value, 20.0 * Fn.Log (abs Pressure / 2.0e-5, 10.0));
      end loop;
      Near (L.Equivalent_Level (P & P, 2.0e-5).Value, L.Equivalent_Level (P, 2.0e-5).Value);
      for Rate of L.Vector'[1.0, 8.0, 48_000.0] loop
         Near (L.Exposure_Level (P, Rate, 2.0e-5).Value, L.Exposure_Level_From_Leq (L.Equivalent_Level (P, 2.0e-5).Value, 4.0 / Rate).Value);
      end loop;
      for I in 0 .. 10 loop L.Exceedance_Level (V, Real (I * 10), R);
         Assert (R.Value <= Prev, "monotone ranks"); Prev := R.Value; end loop;
      Near (Prev, -10.0); L.Exceedance_Level (V, 0.0, R); Near (R.Value, 80.0);
      for I in V'First + 1 .. V'Last loop Assert (V (I - 1) >= V (I), "sorted"); end loop;
      L.Exceedance_Level (V, 20.0, R); Near (R.Value, 80.0);
      L.Exceedance_Level (V, 20.01, R); Near (R.Value, 40.0);
      Check (L.Equivalent_Level ([0.0, 0.0], 2.0e-5).Err, "NoValue");
      Check (L.Exposure_Level ([0.0, 0.0], 48_000.0, 2.0e-5).Err, "NoValue");
      L.Exceedance_Level (V (1 .. 0), 50.0, R); Check (R.Err, "InvalidInput:levels");
      Fixture_Reader.Parse ("nan", X, Present);
      Check (L.Exposure_Level ([Real (X)], 0.0, 0.0).Err, "InvalidInput:pressures");
      Check (L.Exposure_Level ([0.0], 0.0, 0.0).Err, "InvalidInput:sample_rate");
      Check (L.Equivalent_Level ([0.0], 0.0).Err, "InvalidInput:reference");
      Check (L.Exposure_Level_From_Leq (Real (X), 0.0).Err, "InvalidInput:leq");
      V := [1.0, 3.0, 2.0, 4.0, 5.0]; L.Exceedance_Level (V, Real (X), R);
      Check (R.Err, "InvalidInput:percent"); Assert (V = [1.0, 3.0, 2.0, 4.0, 5.0], "unchanged");
      Near (W.Mass_Law_Normal (2.0e6, 1000.0, 400.0).Value - Base, 20.0 * Fn.Log (2.0, 10.0), 1.0e-5);
      Near (W.Mass_Law_Normal (1.0e6, 2000.0, 400.0).Value - Base, 20.0 * Fn.Log (2.0, 10.0), 1.0e-5);
      for Angle of L.Vector'[0.5, 1.0, Pi * 0.5] loop
         Assert (W.Mass_Law_Diffuse (10.0, 500.0, 400.0, Angle).Value < W.Mass_Law_Normal (10.0, 500.0, 400.0).Value, "diffuse below normal");
      end loop;
      Near (W.Mass_Law_Diffuse (10.0, 500.0, 400.0, Pi * 0.5).Value,
            -10.0 * Fn.Log (Fn.Log (1.0 + (Pi * 500.0 * 10.0 / 400.0) ** 2) / (Pi * 500.0 * 10.0 / 400.0) ** 2, 10.0));
      Near (W.Critical_Frequency (343.0, 0.02, 2.0e11, 7800.0, 0.3).Value,
            W.Critical_Frequency (343.0, 0.01, 2.0e11, 7800.0, 0.3).Value * 0.5);
      Check (W.Mass_Law_Normal (Real'Last, 2.0, 0.0).Err, "InvalidInput:impedance");
      Check (W.Mass_Law_Diffuse (Real'Last, 2.0, 400.0, 2.0).Err, "InvalidInput:limit_angle");
      Check (W.Critical_Frequency (Real'Last, 0.01, 2.0e11, 7800.0, 1.0).Err, "InvalidInput:poisson_ratio");
      Assert (W.Critical_Frequency (343.0, 0.01, 2.0e11, 7800.0, 0.0).Kind = Ok, "zero poisson");
      Near (W.Mass_Law_Diffuse (Real'Model_Small, 1.0, 1.0, 1.0).Value, 0.0, 0.0);
   end Properties;
end Levels_Partition_Tests;
