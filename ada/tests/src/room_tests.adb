with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Acoustics.Room;

package body Room_Tests is
   use Ricemath_Acoustics;
   package R is new Ricemath_Acoustics.Room (Real);
   package Fn renames R.Math.Fn;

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

   Names : constant array (1 .. 5) of Unbounded_String :=
     [To_Unbounded_String ("absorption_area"),
      To_Unbounded_String ("mean_absorption_coefficient"),
      To_Unbounded_String ("sabine_reverberation_time"),
      To_Unbounded_String ("eyring_reverberation_time"),
      To_Unbounded_String ("millington_reverberation_time")];

   --  Given each fixture row, when replayed, then its value or named error meets the row bound.
   procedure Replay is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);

      function Field
        (Row : Fixture_Reader.Fields_Vectors.Vector; N : String) return String
      is (To_String (Row (Fixture_Reader.Col (T, N))));

      Counts, Bad : array (Names'Range) of Natural := [others => 0];

      procedure Row (Rw : Fixture_Reader.Fields_Vectors.Vector; Op : Positive)
      is
         Raw   : constant String := Field (Rw, "args");
         A     : R.Vector (1 .. 32) := [others => 0.0];
         N     : Natural := 0;
         Start : Positive := Raw'First;
         X, O, S, K : Long_Float;
         P     : Boolean;
         Got   : Real := 0.0;
         E     : Error;
         Res   : R.Result;
      begin
         for I in Raw'First .. Raw'Last + 1 loop
            if I = Raw'Last + 1 or else Raw (I) = ';' then
               if I > Start and then Raw (Start .. I - 1) /= "-" then
                  Fixture_Reader.Parse (Raw (Start .. I - 1), X, P);
                  N := N + 1;
                  A (N) := Real (X);
               end if;
               Start := I + 1;
            end if;
         end loop;
         case Op is
            when 1 =>
               Res := R.Absorption_Area (A (1 .. N / 2), A (N / 2 + 1 .. N));
            when 2 =>
               Res := R.Mean_Absorption_Coefficient (A (1 .. N / 2), A (N / 2 + 1 .. N));
            when 3 =>
               Res := R.Sabine_Reverberation_Time (A (1), A (2), A (3), A (4));
            when 4 =>
               Res := R.Eyring_Reverberation_Time (A (1), A (2), A (3), A (4), A (5));
            when others =>
               declare
                  M : constant Natural := (N - 3) / 2;
               begin
                  Res :=
                    R.Millington_Reverberation_Time
                      (A (1), A (2 .. 1 + M), A (2 + M .. 1 + 2 * M), A (N - 1), A (N));
               end;
         end case;
         if Res.Kind = Ok then
            Got := Res.Value;
         else
            E := Res.Err;
         end if;
         Counts (Op) := Counts (Op) + 1;
         Assert
           (Field (Rw, "error") /= "-" or else E.Kind = Ok,
            "row " & To_String (Names (Op)) & " " & Raw & " got error");
         begin
            Check (E, Field (Rw, "error"));
         exception
            when others =>
               Assert (False, "row " & Raw & " want " & Field (Rw, "error") & " kind " & Res.Kind'Image);
         end;
         if E.Kind /= Ok then
            Bad (Op) := Bad (Op) + 1;
         else
            Fixture_Reader.Parse (Field (Rw, "o"), O, P);
            Fixture_Reader.Parse (Field (Rw, "scale"), S, P);
            Fixture_Reader.Parse (Field (Rw, "k"), K, P);
            Assert (Fixture_Reader.Matches (Long_Float (Got), O, K * Eps * S),
                    "route O " & To_String (Names (Op)) & " " & Raw);
            Fixture_Reader.Parse (Field (Rw, "x"), X, P);
            Assert (not P or else Fixture_Reader.Matches (Long_Float (Got), X, K * Eps * S + abs (X - O)),
                    "route X " & Raw);
         end if;
      end Row;
   begin
      for Rw of T.Rows loop
         for Op in Names'Range loop
            if Field (Rw, "function") = To_String (Names (Op)) then
               Row (Rw, Op);
            end if;
         end loop;
      end loop;
      Assert (Counts = [10, 10, 20, 25, 18], "row counts");
      Assert (Bad = [5, 5, 15, 19, 13], "error counts");
   end Replay;

   procedure Near (A, B : Real; Bound : Real := Real'Max (1.0e-12, 64.0 * Real (Eps))) is
   begin
      Assert (abs (A - B) <= Bound * Real'Max (1.0, abs B), "property " & Real'Image (A) & " vs " & Real'Image (B));
   end Near;

   --  Given the Rust property inputs, when evaluated, then Eyring and Millington approach Sabine.
   procedure Time_Properties is
      V : constant Real := 100.0;
      S : constant Real := 150.0;
      C : constant Real := 343.0;
      Small : constant Real := 1.0e-6;
      Sab : constant Real := R.Sabine_Reverberation_Time (V, S * Small, C, 0.0).Value;
      Ey  : constant Real := R.Eyring_Reverberation_Time (V, S, Small, C, 0.0).Value;
      Mi  : constant Real := R.Millington_Reverberation_Time (V, [S], [Small], C, 0.0).Value;
      Bound : constant Real := (if Real'Machine_Mantissa = 53 then 1.0e-14 else 1.0e-6);
   begin
      Assert (abs (Ey / Sab - 1.0) <= 1.0e-5 and then abs (Mi / Sab - 1.0) <= 1.0e-5, "small alpha");
      for I in 1 .. 18 loop
         declare
            Alpha : constant Real := Real (I) * 0.05;
            Ts : constant Real := R.Sabine_Reverberation_Time (V, S * Alpha, C, 0.0).Value;
            Te : constant Real := R.Eyring_Reverberation_Time (V, S, Alpha, C, 0.0).Value;
            Tm : constant Real := R.Millington_Reverberation_Time (V, [S], [Alpha], C, 0.0).Value;
            M  : constant Real := 1.0e-3;
         begin
            Assert (Te <= Ts, "eyring not above sabine");
            Assert (abs (Tm / Te - 1.0) <= Bound, "millington equals eyring");
            Assert (R.Sabine_Reverberation_Time (V, S * Alpha, C, M).Value < Ts, "air, sabine");
            Assert (R.Eyring_Reverberation_Time (V, S, Alpha, C, M).Value < Te, "air, eyring");
            Assert (R.Millington_Reverberation_Time (V, [S], [Alpha], C, M).Value < Tm, "air, millington");
            Near (R.Sabine_Reverberation_Time (V * 2.0, S * Alpha, C, 0.0).Value, 2.0 * Ts, 8.0 * Real (Eps));
         end;
      end loop;
   end Time_Properties;

   --  Given edge inputs, when evaluated, then the result is zero or the named error.
   procedure Domain_Properties is
      V : constant Real := 100.0;
      S : constant Real := 150.0;
      C : constant Real := 343.0;
      X : Long_Float;
      P : Boolean;
   begin
      Fixture_Reader.Parse ("nan", X, P);
      Assert (R.Eyring_Reverberation_Time (V, S, 1.0, C, 0.0).Value = 0.0, "eyring zero");
      Assert (R.Millington_Reverberation_Time (V, [S], [1.0], C, 0.0).Value = 0.0, "millington zero");
      Check (R.Sabine_Reverberation_Time (V, 0.0, C, 0.0).Err, "NoValue");
      Check (R.Eyring_Reverberation_Time (V, S, 0.0, C, 0.0).Err, "NoValue");
      Check (R.Millington_Reverberation_Time (V, [S], [0.0], C, 0.0).Err, "NoValue");
      Check (R.Mean_Absorption_Coefficient ([0.0], [0.0]).Err, "NoValue");
      Check (R.Absorption_Area ([S, S], [1.0e-6]).Err, "InvalidInput:coefficients");
      Check (R.Mean_Absorption_Coefficient ([S, S], [1.0e-6]).Err, "InvalidInput:coefficients");
      Check (R.Millington_Reverberation_Time (V, [S, S], [1.0e-6], C, 0.0).Err, "InvalidInput:coefficients");
      Check (R.Millington_Reverberation_Time (0.0, R.Vector'(1 .. 0 => 0.0), R.Vector'(1 .. 0 => 0.0), 0.0, -1.0).Err, "InvalidInput:volume");
      Check (R.Absorption_Area ([-1.0], [Real (X)]).Err, "InvalidInput:areas");
   end Domain_Properties;

   --  Given the other public functions, when evaluated, then known values and errors hold.
   procedure Other_Functions is
      V : constant Real := 100.0;
      C : constant Real := 343.0;
      Pi : constant Real := R.Math.Pi;
      Bound : constant Real := 64.0 * Real (Eps);
      Area : constant Real := R.Sabine_Absorption_Area (V, 1.0, C, 0.0).Value;
      Alpha : constant Real := R.Eyring_Mean_Coefficient (V, 300.0, 1.0, C, 0.0).Value;
   begin
      Near (R.Sabine_Reverberation_Time (V, Area, C, 0.0).Value, 1.0, Bound);
      Near (R.Eyring_Reverberation_Time (V, 300.0, Alpha, C, 0.0).Value, 1.0, Bound);
      Check (R.Sabine_Absorption_Area (V, 1.0, C, 1.0).Err, "NoValue");
      Check (R.Eyring_Mean_Coefficient (V, 300.0, 1.0, C, 1.0).Err, "NoValue");
      Check (R.Sabine_Absorption_Area (V, 1.0, C, -1.0).Err, "InvalidInput:attenuation");
      Check (R.Eyring_Mean_Coefficient (V, 0.0, 1.0, C, 0.0).Err, "InvalidInput:surface_area");
      Near (R.Room_Constant (10.0, 0.5).Value, 20.0, Bound);
      Check (R.Room_Constant (10.0, 1.0).Err, "InvalidInput:mean_coefficient");
      Check (R.Room_Constant (0.0, 0.5).Err, "InvalidInput:absorption_area");
      Near (R.Critical_Distance (1.0, 16.0 * Pi).Value, 1.0, Bound);
      Check (R.Critical_Distance (0.0, 1.0).Err, "InvalidInput:directivity");
      Near (R.Direct_Reverberant_Level (90.0, 2.0, 3.0, 40.0).Value,
            90.0 + 10.0 * Fn.Log (2.0 / (4.0 * Pi * 9.0) + 4.0 / 40.0, 10.0), 1.0e-5);
      Check (R.Direct_Reverberant_Level (90.0, 2.0, 0.0, 40.0).Err, "InvalidInput:distance");
      Near (R.Schroeder_Frequency (2.0, 200.0, C).Value, Fn.Sqrt (C * C * C * 2.0 / (4.0 * Fn.Log (10.0) * 200.0)), 1.0e-3);
      Check (R.Schroeder_Frequency (0.0, 200.0, C).Err, "InvalidInput:reverberation_time");
      Near (R.Rectangular_Mode_Frequency ([5.0, 4.0, 3.0], [1, 0, 0], C).Value, 34.3, 1.0e-5);
      Near (R.Rectangular_Mode_Frequency ([5.0, 4.0, 3.0], [1, 1, 0], C).Value,
            Fn.Sqrt (34.3 ** 2 + 42.875 ** 2), 1.0e-5);
      Check (R.Rectangular_Mode_Frequency ([5.0, 4.0, 3.0], [0, 0, 0], C).Err, "NoValue");
      Check (R.Rectangular_Mode_Frequency ([5.0, 0.0, 3.0], [1, 0, 0], C).Err, "InvalidInput:lengths");
      Assert (R.Mode_Count (V, 150.0, 50.0, 200.0, C).Value > R.Mode_Count (V, 150.0, 50.0, 100.0, C).Value, "mode count grows");
      Assert (R.Modal_Density (V, 150.0, 50.0, 200.0, C).Value > R.Modal_Density (V, 150.0, 50.0, 100.0, C).Value, "density grows");
      Near (R.Mode_Count (V, 150.0, 50.0, 0.0, C).Value, 0.0, Bound);
      Check (R.Mode_Count (V, 150.0, 50.0, -1.0, C).Err, "InvalidInput:frequency");
      Check (R.Modal_Density (V, 150.0, 0.0, 1.0, C).Err, "InvalidInput:edge_length");
      Near (R.Mean_Free_Path (V, 150.0).Value, 400.0 / 150.0, Bound);
      Check (R.Mean_Free_Path (V, 0.0).Err, "InvalidInput:area");
      Near (R.Fitzroy_Reverberation_Time (V, [50.0, 50.0, 50.0], [0.2, 0.2, 0.2], C).Value,
            R.Eyring_Reverberation_Time (V, 150.0, 0.2, C, 0.0).Value, 1.0e-5);
      Check (R.Fitzroy_Reverberation_Time (V, [50.0, 50.0, 50.0], [0.2, 0.0, 0.2], C).Err, "InvalidInput:coefficients");
   end Other_Functions;

   procedure Properties is
   begin
      Time_Properties;
      Domain_Properties;
      Other_Functions;
   end Properties;
end Room_Tests;
