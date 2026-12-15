with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Acoustics.Db;
with Ricemath_Acoustics.Decay;
package body Db_Decay_Tests is
   use Ricemath_Acoustics;
   package D is new Ricemath_Acoustics.Db (Real);
   package C is new Ricemath_Acoustics.Decay (Real);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package F64 is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function Signal (A : D.Vector) return C.Vector is
      H : C.Vector (0 .. Integer (A (4)) - 1);
   begin
      for I in H'Range loop
         H (I) := Real (F64.Sqrt (F64."**" (10.0, -6.0 * Long_Float (I) / Long_Float (A (1)))
                    + Long_Float (A (3)) * F64."**" (10.0, -6.0 * Long_Float (I) / Long_Float (A (2)))));
      end loop;
      return H;
   end Signal;
   procedure Check (E : Error; Want : String) is
   begin
      Assert ((if Want = "-" then E.Kind = Ok elsif Want = "NoValue" then E.Kind = No_Value
               else E.Kind = Invalid_Input and then "InvalidInput:" & Image (E.Name) = Want), "error " & Want);
   end Check;
   --  Given every fixture, when replayed, then O/X values and named errors meet the row bounds.
   procedure Replay is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      function Field (R : Fixture_Reader.Fields_Vectors.Vector; N : String) return String
      is (To_String (R (Fixture_Reader.Col (T, N))));
      Counts, Bad : array (1 .. 10) of Natural := [others => 0];
      Names : constant array (1 .. 10) of Unbounded_String :=
        [To_Unbounded_String ("db_from_power_ratio"), To_Unbounded_String ("db_from_amplitude_ratio"),
         To_Unbounded_String ("power_ratio_from_db"), To_Unbounded_String ("amplitude_ratio_from_db"),
         To_Unbounded_String ("db_sum"), To_Unbounded_String ("db_mean"), To_Unbounded_String ("db_difference"),
         To_Unbounded_String ("schroeder_decay"), To_Unbounded_String ("decay_time"), To_Unbounded_String ("decay_time_between")];
      procedure Row (R : Fixture_Reader.Fields_Vectors.Vector; Op : Positive) is
         Raw : constant String := Field (R, "args"); A : D.Vector (1 .. 32) := [others => 0.0];
         N : Natural := 0; Start : Positive := Raw'First; X, O, S, K : Long_Float; P : Boolean;
         Got : Real := 0.0; E : Error; Res : D.Result;
      begin
         for I in Raw'First .. Raw'Last + 1 loop
            if I = Raw'Last + 1 or else Raw (I) = ';' then
               if I > Start then Fixture_Reader.Parse (Raw (Start .. I - 1), X, P); N := N + 1; A (N) := Real (X); end if;
               Start := I + 1; end if;
         end loop;
         if Op <= 7 then
            Res := (case Op is
              when 1 => D.Db_From_Power_Ratio (A (1)), when 2 => D.Db_From_Amplitude_Ratio (A (1)),
              when 3 => D.Power_Ratio_From_Db (A (1)), when 4 => D.Amplitude_Ratio_From_Db (A (1)),
              when 5 => D.Db_Sum (A (1 .. N)), when 6 => D.Db_Mean (A (1 .. N)),
              when others => D.Db_Difference (A (1), A (2)));
            if Res.Kind = Ok then Got := Res.Value; else E := Res.Err; end if;
         else
            declare H : constant C.Vector := Signal (A); Outp : C.Vector (H'Range); V : C.Result;
               Rng : constant Decay_Range := (if Field (R, "variant") = "EarlyDecay" then Early_Decay
                                             elsif Field (R, "variant") = "T20" then T20 else T30);
            begin
               if Op = 8 then C.Schroeder_Decay (H, Outp, E); if E.Kind = Ok then Got := Outp (Integer (A (5))); end if;
               else
                  V := (if Op = 9 then C.Decay_Time (H, A (5), Rng, Outp)
                        else C.Decay_Time_Between (H, A (5), A (6), A (7), Outp));
                  if V.Kind = Ok then Got := V.Value; else E := V.Err; end if;
               end if;
            end;
         end if;
         Counts (Op) := Counts (Op) + 1; Check (E, Field (R, "error"));
         if E.Kind /= Ok then Bad (Op) := Bad (Op) + 1; else
            Fixture_Reader.Parse (Field (R, "o"), O, P); Fixture_Reader.Parse (Field (R, "scale"), S, P);
            Fixture_Reader.Parse (Field (R, "k"), K, P);
            Assert (Fixture_Reader.Matches (Long_Float (Got), O, K * Eps * S), "route O " & To_String (Names (Op)) & " " & Raw & Real'Image (Got));
            Fixture_Reader.Parse (Field (R, "x"), X, P);
            Assert (not P or else Fixture_Reader.Matches (Long_Float (Got), X, K * Eps * S + abs (X - O)), "route X " & Raw);
         end if;
      end Row;
   begin
      for R of T.Rows loop for Op in Names'Range loop
         if Field (R, "function") = To_String (Names (Op)) then Row (R, Op); end if;
      end loop; end loop;
      Assert (Counts = (if Real'Machine_Mantissa = 24 then [17, 17, 22, 22, 16, 16, 12, 37, 20, 28]
                       else [17, 17, 23, 23, 16, 16, 12, 37, 20, 31]), "row counts");
      Assert (Bad = (if Real'Machine_Mantissa = 24 then [5, 5, 7, 5, 3, 3, 6, 1, 7, 12]
                    else [4, 4, 4, 3, 3, 3, 5, 1, 7, 12]), "error counts");
   end Replay;
   --  Given Rust property inputs, when converted and fitted, then their invariants hold.
   procedure Properties is
      procedure Near (A, B : Real; Bound : Real := Real'Max (1.0e-12, 64.0 * Real (Eps))) is
      begin Assert (abs (A - B) <= Bound * Real'Max (1.0, abs B), "property"); end Near;
      Levels : constant D.Vector := [-120.0, -3.0, 0.0, 0.5, 20.0, 94.0, 140.0];
      H : C.Vector := Signal ([1000.0, 1000.0, 0.0, 2500.0]); S : C.Vector (0 .. H'Last + 1) := [others => 7.5];
      E : Error; V, W : C.Result;
   begin
      for L of Levels loop Near (D.Db_From_Power_Ratio (D.Power_Ratio_From_Db (L).Value).Value, L);
         Near (D.Db_From_Amplitude_Ratio (D.Amplitude_Ratio_From_Db (L).Value).Value, L); end loop;
      Near (D.Db_Sum ([70.0, 80.0, 75.0]).Value, D.Db_Sum ([75.0, 70.0, 80.0]).Value);
      Near (D.Db_Sum ([60.0, 60.0, 60.0, 60.0]).Value, 60.0 + 10.0 * Fn.Log (4.0, 10.0));
      Near (D.Db_Mean ([55.5, 55.5, 55.5, 55.5, 55.5, 55.5, 55.5]).Value, 55.5);
      Near (D.Db_Difference (D.Db_Sum ([88.0, 85.0]).Value, 85.0).Value, 88.0);
      Assert (D.Db_Mean ([90.0, 70.0]).Value < D.Db_Sum ([90.0, 70.0]).Value, "mean below sum");
      C.Schroeder_Decay (H, S, E); Check (E, "-"); Near (S (0), 0.0, 0.0);
      for I in 1 .. H'Last loop Assert (S (I) <= S (I - 1), "monotone"); end loop; Near (S (S'Last), 7.5, 0.0);
      for R in T20 .. T30 loop
         V := C.Decay_Time (H, 1000.0, R, S); Assert (V.Kind = Ok, "time success"); Near (V.Value, 1.0, 1.0e-3);
         declare Scaled : C.Vector := H; begin
            for X of Scaled loop X := X * 1.0e10; end loop;
            W := C.Decay_Time (Scaled, 1000.0, R, S); Near (W.Value, V.Value);
         end;
      end loop;
      H := Signal ([1000.0, 1000.0, 0.0, 2500.0]);
      C.Schroeder_Decay ([1.0, 0.5, 0.0], S, E); Check (E, "-"); Assert (S (2) < -Real'Last, "negative infinity tail");
      C.Schroeder_Decay (H, S (0 .. 1), E); Check (E, "InvalidInput:out");
      C.Schroeder_Decay ([0.0, -0.0], S, E); Check (E, "NoValue");
      V := C.Decay_Time_Between (H, 0.0, 1.0, 1.0, S (0 .. -1)); Check (V.Err, "InvalidInput:sample_rate");
      declare Short : constant C.Vector := Signal ([1000.0, 1000.0, 0.0, 40.0]); begin
         V := C.Decay_Time (Short, 1000.0, Early_Decay, S); Assert (V.Kind = Ok, "short EDT");
         V := C.Decay_Time (Short, 1000.0, T30, S); Check (V.Err, "NoValue"); end;
      declare Two : constant C.Vector := Signal ([1500.0, 300.0, 9.0, 3000.0]); Outp : C.Vector (Two'Range); begin
         V := C.Decay_Time (Two, 1000.0, Early_Decay, Outp); W := C.Decay_Time (Two, 1000.0, T30, Outp);
         Assert (V.Value < W.Value, "two slopes"); end;
   end Properties;
end Db_Decay_Tests;
