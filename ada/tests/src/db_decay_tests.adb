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
   procedure Check (E : Error; Want : String; Context : String := "") is
   begin
      Assert ((if Want = "-" then E.Kind = Ok elsif Want = "NoValue" then E.Kind = No_Value
               else E.Kind = Invalid_Input and then "InvalidInput:" & Image (E.Name) = Want), "error " & Want & " " & Context);
   end Check;
   --  Given every fixture, when replayed, then O/X values and named errors meet the row bounds.
   procedure Replay is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      function Field (R : Fixture_Reader.Fields_Vectors.Vector; N : String) return String
      is (To_String (R (Fixture_Reader.Col (T, N))));
      Counts, Bad : array (1 .. 8) of Natural := [others => 0];
      Names : constant array (1 .. 8) of Unbounded_String :=
        [To_Unbounded_String ("db_from_power_ratio"), To_Unbounded_String ("db_from_amplitude_ratio"),
         To_Unbounded_String ("power_ratio_from_db"), To_Unbounded_String ("amplitude_ratio_from_db"),
         To_Unbounded_String ("db_sum"), To_Unbounded_String ("db_mean"), To_Unbounded_String ("db_difference"),
         To_Unbounded_String ("schroeder_decay")];
      procedure Row (R : Fixture_Reader.Fields_Vectors.Vector; Op : Positive) is
         Raw : constant String := Field (R, "args"); A : D.Vector (1 .. 32) := [others => 0.0];
         N : Natural := 0; Start : Positive := Raw'First; X, O, S, K : Long_Float; P : Boolean;
         Got : Real := 0.0; E : Error; Res : D.Result;
      begin
         for I in Raw'First .. Raw'Last + 1 loop
            if I = Raw'Last + 1 or else Raw (I) = ';' then
               if I > Start and then Raw (Start .. I - 1) /= "-" then Fixture_Reader.Parse (Raw (Start .. I - 1), X, P); N := N + 1; A (N) := Real (X); end if;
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
            declare H : constant C.Vector := Signal (A); Outp : C.Vector (H'Range);
            begin
               C.Schroeder_Decay (H, Outp, E); if E.Kind = Ok then Got := Outp (Integer (A (5))); end if;
            end;
         end if;
         Counts (Op) := Counts (Op) + 1; Check (E, Field (R, "error"), To_String (Names (Op)) & " " & Raw);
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
      Assert (Counts = (if Real'Machine_Mantissa = 24 then [17, 17, 22, 22, 16, 16, 12, 37]
                       else [17, 17, 23, 23, 16, 16, 12, 37]), "row counts");
      Assert (Bad = (if Real'Machine_Mantissa = 24 then [5, 5, 7, 5, 3, 3, 6, 1]
                    else [4, 4, 4, 3, 3, 3, 5, 1]), "error counts");
   end Replay;
   --  Given generated whole-task rows, all fields meet the oracle bound.
   procedure Whole_Task is
      T : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/whole_task.tsv");
      function Field (R : Fixture_Reader.Fields_Vectors.Vector; N : String)
        return String is (To_String (R (Fixture_Reader.Col (T, N))));
      procedure Row (R : Fixture_Reader.Fields_Vectors.Vector) is
         Raw : constant String := Field (R, "levels");
         A : D.Vector (1 .. 32) := [others => 0.0];
         N : Natural := 0;
         Start : Positive := Raw'First;
         X, Ref, Dist : Long_Float;
         Present : Boolean;
         Got : D.Distance_Result;
         procedure Near (Name : String; Value : Real) is
         begin
            Fixture_Reader.Parse (Field (R, Name), X, Present);
            Assert (Fixture_Reader.Matches
              (Long_Float (Value), X,
               Long_Float'Max (1.0e-9, 64.0 * Eps)
                 * Long_Float'Max (1.0, abs X)), Name);
         end Near;
      begin
         for I in Raw'First .. Raw'Last + 1 loop
            if I = Raw'Last + 1 or else Raw (I) = ';' then
               Fixture_Reader.Parse (Raw (Start .. I - 1), X, Present);
               N := N + 1;
               A (N) := Real (X);
               Start := I + 1;
            end if;
         end loop;
         Fixture_Reader.Parse (Field (R, "reference_distance"), Ref, Present);
         Fixture_Reader.Parse (Field (R, "distance"), Dist, Present);
         Got := D.Level_Sum_And_Distance (A (1 .. N), Real (Ref), Real (Dist));
         Assert (Got.Kind = Ok, "whole task success");
         Near ("level_sum", Got.Value.Level_Sum);
         Near ("attenuation", Got.Value.Attenuation);
         Near ("level", Got.Value.Level);
         Near ("above_loudest", Got.Value.Above_Loudest);
         Fixture_Reader.Parse (Field (R, "loudest"), X, Present);
         Assert (Got.Value.Loudest = Natural (X), "first loudest index");
      end Row;
   begin
      Assert (not T.Rows.Is_Empty, "whole task rows exist");
      for R of T.Rows loop
         Row (R);
      end loop;
      Check (D.Level_Sum_And_Distance (Levels => [], Reference_Distance => 0.0,
        Distance => 0.0).Err, "InvalidInput:levels");
      Check (D.Level_Sum_And_Distance ([60.0], 0.0, 0.0).Err,
             "InvalidInput:reference_distance");
      Check (D.Level_Sum_And_Distance ([60.0], 1.0, 0.0).Err,
             "InvalidInput:distance");
      declare
         Shifted : constant D.Vector (5 .. 6) := [60.0, 60.0];
         Got : constant D.Distance_Result :=
           D.Level_Sum_And_Distance (Shifted, 1.0, 1.0);
      begin
         Assert (Got.Kind = Ok and then Got.Value.Loudest = 0,
                 "first tie uses zero-based offset");
      end;
   end Whole_Task;
   --  Given Rust property inputs, when converted and integrated, then their invariants hold.
   procedure Properties is
      procedure Near (A, B : Real; Bound : Real := Real'Max (1.0e-12, 64.0 * Real (Eps))) is
      begin Assert (abs (A - B) <= Bound * Real'Max (1.0, abs B), "property"); end Near;
      Levels : constant D.Vector := [-120.0, -3.0, 0.0, 0.5, 20.0, 94.0, 140.0];
      H : constant C.Vector := Signal ([1000.0, 1000.0, 0.0, 2500.0]); S : C.Vector (0 .. H'Last + 1) := [others => 7.5];
      E : Error; X : Long_Float; Present : Boolean;
   begin
      Whole_Task;
      Near (D.Db_From_Power_Ratio (1.0).Value, 0.0, 0.0);
      Near (D.Db_From_Power_Ratio (100.0).Value, 20.0, 0.0);
      Near (D.Db_From_Amplitude_Ratio (10.0).Value, 20.0, 0.0);
      Near (D.Power_Ratio_From_Db (0.0).Value, 1.0, 0.0);
      Near (D.Amplitude_Ratio_From_Db (0.0).Value, 1.0, 0.0);
      Near (D.Db_Sum ([42.5]).Value, 42.5, 0.0);
      Fixture_Reader.Parse ("nan", X, Present);
      Check (D.Db_Difference (Real (X), Real (X)).Err, "InvalidInput:total");
      Check (D.Db_Difference (90.0, Real (X)).Err, "InvalidInput:background");
      Check (D.Db_Mean ([1.0, Real (X)]).Err, "InvalidInput:levels");
      C.Schroeder_Decay ([Real (X)], S (0 .. -1), E); Check (E, "InvalidInput:impulse");
      C.Schroeder_Decay (H (1 .. 0), S, E); Check (E, "InvalidInput:impulse");
      for L of Levels loop Near (D.Db_From_Power_Ratio (D.Power_Ratio_From_Db (L).Value).Value, L);
         Near (D.Db_From_Amplitude_Ratio (D.Amplitude_Ratio_From_Db (L).Value).Value, L); end loop;
      Near (D.Db_Sum ([70.0, 80.0, 75.0]).Value, D.Db_Sum ([75.0, 70.0, 80.0]).Value);
      Near (D.Db_Sum ([60.0, 60.0, 60.0, 60.0]).Value, 60.0 + 10.0 * Fn.Log (4.0, 10.0));
      Near (D.Db_Mean ([55.5, 55.5, 55.5, 55.5, 55.5, 55.5, 55.5]).Value, 55.5);
      Near (D.Db_Difference (D.Db_Sum ([88.0, 85.0]).Value, 85.0).Value, 88.0);
      Assert (D.Db_Mean ([90.0, 70.0]).Value < D.Db_Sum ([90.0, 70.0]).Value, "mean below sum");
      C.Schroeder_Decay (H, S, E); Check (E, "-"); Near (S (0), 0.0, 0.0);
      for I in 1 .. H'Last loop Assert (S (I) <= S (I - 1), "monotone"); end loop; Near (S (S'Last), 7.5, 0.0);
      C.Schroeder_Decay ([1.0, 0.5, 0.0], S, E); Check (E, "-"); Assert (S (2) < -Real'Last, "negative infinity tail");
      C.Schroeder_Decay (H, S (0 .. 1), E); Check (E, "InvalidInput:out");
      C.Schroeder_Decay ([0.0, -0.0], S, E); Check (E, "NoValue");
      Assert (Display (E) = "no value: the impulse is zero", "zero impulse text");
      declare Shifted : C.Vector (10 .. 13) := [others => 7.5]; begin
         C.Schroeder_Decay ([4.0, 2.0, 1.0], Shifted, E); Check (E, "-");
         Near (Shifted (10), 0.0, 0.0); Near (Shifted (13), 7.5, 0.0);
      end;
   end Properties;
   --  Given every fixture row of the five time functions, when replayed, then values and errors meet the row bounds.
   procedure Replay_Times is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture);
      function Field (R : Fixture_Reader.Fields_Vectors.Vector; N : String) return String
      is (To_String (R (Fixture_Reader.Col (T, N))));
      Names : constant array (1 .. 5) of Unbounded_String :=
        [To_Unbounded_String ("decay_time"), To_Unbounded_String ("decay_time_between"),
         To_Unbounded_String ("clarity"), To_Unbounded_String ("definition"), To_Unbounded_String ("centre_time")];
      Counts, Bad : array (1 .. 5) of Natural := [others => 0];
      procedure Row (R : Fixture_Reader.Fields_Vectors.Vector; Op : Positive) is
         Raw : constant String := Field (R, "args"); A : D.Vector (1 .. 32) := [others => 0.0];
         N : Natural := 0; Start : Positive := Raw'First; X, O, S, K : Long_Float; P : Boolean;
         Got : Real := 0.0; E : Error;
      begin
         for I in Raw'First .. Raw'Last + 1 loop
            if I = Raw'Last + 1 or else Raw (I) = ';' then
               if I > Start then Fixture_Reader.Parse (Raw (Start .. I - 1), X, P); N := N + 1; A (N) := Real (X); end if;
               Start := I + 1; end if;
         end loop;
         declare
            H : constant C.Vector := Signal (A); Scratch : C.Vector (H'Range);
         begin
            case Op is
               when 1 => null;  --  decay_time is withdrawn; its rows are skipped below.
               when 2 => C.Decay_Time_Between (H, A (5), A (6), A (7), Scratch, Got, E);
               when 3 => C.Clarity (H, A (5), A (6), Got, E);
               when 4 => C.Definition (H, A (5), A (6), Got, E);
               when others => C.Centre_Time (H, A (5), Got, E);
            end case;
         end;
         Counts (Op) := Counts (Op) + 1; Check (E, Field (R, "error"), To_String (Names (Op)) & " " & Raw);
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
         if Field (R, "function") = To_String (Names (Op)) and then Op /= 1 then Row (R, Op); end if;
      end loop; end loop;
      Assert (Counts = [0, (if Real'Machine_Mantissa = 24 then 28 else 31), 39, 39, 11], "row counts");
      Assert (Bad = [0, 12, 23, 9, 5], "error counts");
   end Replay_Times;
   --  Given invalid inputs, when each time function runs, then it names the first bad argument.
   procedure Time_Errors is
      H : constant C.Vector := [4.0, 2.0, 1.0]; S : C.Vector (0 .. 2); Short : C.Vector (0 .. 1);
      V : Real; E : Error;
   begin
      C.Clarity (H, 1000.0, -0.05, V, E); Check (E, "InvalidInput:early_time");
      C.Definition (H, 1000.0, 0.0, V, E); Check (E, "InvalidInput:early_time");
      C.Centre_Time (H, 0.0, V, E); Check (E, "InvalidInput:sample_rate");
      C.Decay_Time_Between (H, 1000.0, 1.0, -10.0, S, V, E); Check (E, "InvalidInput:start_db");
      C.Decay_Time_Between (H, 1000.0, -10.0, -10.0, S, V, E); Check (E, "InvalidInput:end_db");
      C.Decay_Time_Between (H, 1000.0, 0.0, -10.0, Short, V, E); Check (E, "InvalidInput:scratch");
      C.Decay_Time (H, 1000.0, C.T30, S, V, E); Check (E, "NoValue");
      C.Centre_Time ([0.0, 0.0], 1000.0, V, E); Check (E, "NoValue");
   end Time_Errors;
end Db_Decay_Tests;
