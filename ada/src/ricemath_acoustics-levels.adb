with Ada.Numerics;

package body Ricemath_Acoustics.Levels
  with SPARK_Mode => Off
is
   use Math;
   function Sample_Level
     (Pressures : Vector; Reference, Rate : Real; Exposure : Boolean)
      return Result;
   function Sample_Level
     (Pressures : Vector; Reference, Rate : Real; Exposure : Boolean)
      return Result
   is
      E               : Error := Slice_Error ("pressures", Pressures);
      M, S, N, Scaled : Real := 0.0;
   begin
      if Exposure then
         Check ("sample_rate", Rate, E);
      end if;
      Check ("reference", Reference, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for P of Pressures loop
         M := Real'Max (M, abs P);
      end loop;
      if M <= 0.0 then
         return Failure (No_Value_Error ("all pressures are zero"));
      end if;
      for P of Pressures loop
         Scaled := P / M;
         S := S + Scaled * Scaled;
         N := N + 1.0;
      end loop;
      return
        Make
          (20.0
           * Fn.Log (M / Reference, 10.0)
           + 10.0 * Fn.Log (S / (if Exposure then Rate else N), 10.0));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Sample_Level;
   function Equivalent_Level
     (Pressures : Vector; Reference : Real) return Result
   is (Sample_Level (Pressures, Reference, 1.0, False));
   function Exposure_Level
     (Pressures : Vector; Sample_Rate, Reference : Real) return Result
   is (Sample_Level (Pressures, Reference, Sample_Rate, True));
   function Exposure_Level_From_Leq (Leq, Duration : Real) return Result is
      E : Error;
   begin
      Check ("leq", Leq, E, False);
      Check ("duration", Duration, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Make (Leq + 10.0 * Fn.Log (Duration, 10.0));
   exception
      when Constraint_Error =>
         return Missing;
   end Exposure_Level_From_Leq;
   function Gain (Rate, Constant_Time : Real) return Real;
   function Peak (Pressures : Vector) return Real;
   function Interval_Error (Values, Durations : Vector) return Error;
   function Log_Sum
     (Values, Times           : Vector;
      Origin, Step, Threshold : Real;
      Found                   : out Boolean) return Real;
   Hundred : constant Real := 100.0;
   function Lg (X : Real) return Real
   is (Fn.Log (X, 10.0));
   function Pow10 (X : Real) return Real
   is (Fn."**" (10.0, X));
   function Gain (Rate, Constant_Time : Real) return Real is
      X : constant Real := -1.0 / (Rate * Constant_Time);
      U : constant Real := Fn.Exp (X);
   begin
      --  -expm1(x) without cancellation.
      return
        -(if U = 1.0
          then X
          elsif U - 1.0 = -1.0
          then -1.0
          else (U - 1.0) * X / Fn.Log (U));
   end Gain;
   function Peak (Pressures : Vector) return Real is
      M : Real := 0.0;
   begin
      for P of Pressures loop
         M := Real'Max (M, abs P);
      end loop;
      return M;
   end Peak;
   function Exceedance_Level
     (Values : in out Vector; Percent : Real) return Result
   is
      E            : Error := Slice_Error ("levels", Values);
      T, Rank, Sel : Real := 0.0;
      Key          : Real;
      J            : Integer;
   begin
      Check ("percent", Percent, E, False);
      if E.Kind = Ok and then (Percent < 0.0 or else Percent > Hundred) then
         E := Invalid ("percent", "must be between 0 and 100");
      end if;
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      for I in Values'First + 1 .. Values'Last loop
         Key := Values (I);
         J := I - 1;
         while J >= Values'First and then Values (J) < Key loop
            Values (J + 1) := Values (J);
            J := J - 1;
         end loop;
         Values (J + 1) := Key;
      end loop;
      T := Percent * Real (Values'Length);
      for V of Values loop
         Rank := Rank + 1.0;
         Sel := V;
         exit when Hundred * Rank >= T;
      end loop;
      return Make (Sel);
   end Exceedance_Level;
   procedure Exponential_Mean_Squares
     (Pressures                  : Vector;
      Sample_Rate, Time_Constant : Real;
      Output                     : in out Vector;
      Status                     : out Error)
   is
      G : Real;
      Y : Real := 0.0;
      O : Integer := Output'First;
   begin
      Status := Slice_Error ("pressures", Pressures);
      Check ("sample_rate", Sample_Rate, Status);
      Check ("time_constant", Time_Constant, Status);
      if Status.Kind = Ok and then Output'Length < Pressures'Length then
         Status := Invalid ("out", "must not be shorter than pressures");
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      G := Gain (Sample_Rate, Time_Constant);
      for P of Pressures loop
         Y := Y + G * (P * P - Y);
         if not Finite (Y) then
            Status :=
              No_Value_Error ("the result is not a finite value of the type");
            return;
         end if;
         Output (O) := Y;
         O := O + 1;
      end loop;
   exception
      when Constraint_Error =>
         Status :=
           No_Value_Error ("the result is not a finite value of the type");
   end Exponential_Mean_Squares;
   function Max_Time_Weighted_Level
     (Pressures : Vector; Sample_Rate, Time_Constant, Reference : Real)
      return Result
   is
      E                        : Error := Slice_Error ("pressures", Pressures);
      M, G, Y, Largest, Scaled : Real;
   begin
      Check ("sample_rate", Sample_Rate, E);
      Check ("time_constant", Time_Constant, E);
      Check ("reference", Reference, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      M := Peak (Pressures);
      if M <= 0.0 then
         return Failure (No_Value_Error ("all pressures are zero"));
      end if;
      G := Gain (Sample_Rate, Time_Constant);
      Y := 0.0;
      Largest := 0.0;
      for P of Pressures loop
         Scaled := P / M;
         Y := Y + G * (Scaled * Scaled - Y);
         Largest := Real'Max (Largest, Y);
      end loop;
      return Make (20.0 * Lg (M / Reference) + 10.0 * Lg (Largest));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Max_Time_Weighted_Level;
   function Peak_Level (Pressures : Vector; Reference : Real) return Result is
      E : Error := Slice_Error ("pressures", Pressures);
   begin
      Check ("reference", Reference, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if Peak (Pressures) <= 0.0 then
         return Failure (No_Value_Error ("all pressures are zero"));
      end if;
      return Make (20.0 * Lg (Peak (Pressures) / Reference));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Peak_Level;
   function Interval_Error (Values, Durations : Vector) return Error is
      E : Error := Slice_Error ("levels", Values);
   begin
      if E.Kind = Ok
        and then (Durations'Length = 0
                  or else Durations'Length /= Values'Length)
      then
         return Invalid ("durations", "must be nonempty and match levels");
      end if;
      for T of Durations loop
         if E.Kind = Ok and then (not Finite (T) or else T < 0.0) then
            E := Invalid ("durations", "must be finite and at least 0");
         end if;
      end loop;
      return E;
   end Interval_Error;
   --  Log10 of sum t 10**((l-origin)/step), shifted by the largest term; Found is False
   --  when no interval contributes.
   function Log_Sum
     (Values, Times           : Vector;
      Origin, Step, Threshold : Real;
      Found                   : out Boolean) return Real
   is
      Largest, Sum : Real := 0.0;
      K            : Integer;
   begin
      Found := False;
      for Pass in 1 .. 2 loop
         K := Times'First;
         for L of Values loop
            if Times (K) > 0.0 and then L >= Threshold then
               declare
                  Term : constant Real := (L - Origin) / Step + Lg (Times (K));
               begin
                  if Pass = 1 then
                     Largest :=
                       (if Found then Real'Max (Largest, Term) else Term);
                     Found := True;
                  else
                     Sum := Sum + Pow10 (Term - Largest);
                  end if;
               end;
            end if;
            K := K + 1;
         end loop;
      end loop;
      return (if Found then Largest + Lg (Sum) else 0.0);
   end Log_Sum;
   function Daily_Exposure_Level
     (Values, Durations : Vector; Reference_Duration : Real) return Result
   is
      E     : Error := Interval_Error (Values, Durations);
      Found : Boolean;
      Log   : Real;
   begin
      Check ("reference_duration", Reference_Duration, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Log := Log_Sum (Values, Durations, 0.0, 10.0, Real'First, Found);
      return
        (if Found
         then Make (10.0 * (Log - Lg (Reference_Duration)))
         else Missing);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Daily_Exposure_Level;
   function Positive_Result (X : Real) return Result
   is (if Finite (X) and then X > 0.0
       then Make (X)
       else
         Failure
           (No_Value_Error ("the positive result is not representable")));
   function Noise_Dose
     (Values, Durations                                             : Vector;
      Criterion_Level, Criterion_Duration, Exchange_Rate, Threshold : Real)
      return Result
   is
      E     : Error := Interval_Error (Values, Durations);
      Found : Boolean;
      Log   : Real;
   begin
      Check ("criterion_level", Criterion_Level, E, False);
      Check ("criterion_duration", Criterion_Duration, E);
      Check ("exchange_rate", Exchange_Rate, E);
      Check ("threshold", Threshold, E, False);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      Log :=
        Log_Sum
          (Values,
           Durations,
           Criterion_Level,
           Exchange_Rate / Lg (2.0),
           Threshold,
           Found);
      if not Found then
         return Positive_Result (0.0);
      end if;
      return Positive_Result (Pow10 (2.0 + Log - Lg (Criterion_Duration)));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Positive_Result (0.0);
   end Noise_Dose;
   function Allowed_Duration
     (Level, Criterion_Level, Criterion_Duration, Exchange_Rate : Real)
      return Result
   is
      E : Error;
   begin
      Check ("level", Level, E, False);
      Check ("criterion_level", Criterion_Level, E, False);
      Check ("criterion_duration", Criterion_Duration, E);
      Check ("exchange_rate", Exchange_Rate, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return
        Positive_Result
          (Pow10
             (Lg (Criterion_Duration)
              - (Level - Criterion_Level) / Exchange_Rate * Lg (2.0)));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Allowed_Duration;
   function Dose_To_Twa
     (Dose, Criterion_Level, Exchange_Rate : Real) return Result
   is
      E : Error;
   begin
      if not Finite (Dose) or else Dose < 0.0 then
         E := Invalid ("dose", "must be finite and at least 0");
      end if;
      Check ("criterion_level", Criterion_Level, E, False);
      Check ("exchange_rate", Exchange_Rate, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return
        Make (Criterion_Level + Exchange_Rate * (Lg (Dose) - 2.0) / Lg (2.0));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Dose_To_Twa;

   function Pos (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 0.0, True, False));
   function Free (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 0.0, False, False));

   function Exposure_Level_From_Leq
     (Leq, Duration : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Exposure_Level_From_Leq (Leq.Value, Duration.Value);
      G : U.Gradient (1 .. 2) := [others => 0.0];
   begin
      if P.Kind = Ok then
         G := [1.0, 10.0 / (Duration.Value * Ln10)];
      end if;
      return
        Prop.Finish
          (P,
           [Leq.Value, Duration.Value],
           [Leq.Std_Dev, Duration.Std_Dev],
           G,
           R,
           [Free ("leq"), Pos ("duration")]);
   exception
      when Constraint_Error =>
         return Prop.Missing (2);
   end Exposure_Level_From_Leq;

   function Allowed_Duration
     (Level, Criterion_Level, Criterion_Duration, Exchange_Rate : Measured;
      R                                                         : Matrix :=
        No_Correlation) return Measured_Result
   is
      P : constant Result :=
        Allowed_Duration
          (Level.Value,
           Criterion_Level.Value,
           Criterion_Duration.Value,
           Exchange_Rate.Value);
      G : U.Gradient (1 .. 4) := [others => 0.0];
   begin
      if P.Kind = Ok then
         declare
            Ln2 : constant Real := Real (0.693147180559945309417232121458);
            Q   : constant Real := Exchange_Rate.Value;
            T   : constant Real := Criterion_Duration.Value;
            D   : constant Real := Level.Value - Criterion_Level.Value;
            O   : constant Real := T * Fn.Exp (-D / Q * Ln2);
         begin
            G := [-O * Ln2 / Q, O * Ln2 / Q, O / T, O * Ln2 * D / (Q * Q)];
         end;
      end if;
      return
        Prop.Finish
          (P,
           [Level.Value,
            Criterion_Level.Value,
            Criterion_Duration.Value,
            Exchange_Rate.Value],
           [Level.Std_Dev,
            Criterion_Level.Std_Dev,
            Criterion_Duration.Std_Dev,
            Exchange_Rate.Std_Dev],
           G,
           R,
           [Free ("level"),
            Free ("criterion_level"),
            Pos ("criterion_duration"),
            Pos ("exchange_rate")]);
   exception
      when Constraint_Error =>
         return Prop.Missing (4);
   end Allowed_Duration;

   function Dose_To_Twa
     (Dose, Criterion_Level, Exchange_Rate : Measured;
      R                                    : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Dose_To_Twa (Dose.Value, Criterion_Level.Value, Exchange_Rate.Value);
      G : U.Gradient (1 .. 3) := [others => 0.0];
   begin
      if P.Kind = Ok then
         G :=
           [Exchange_Rate.Value
            / (Dose.Value * Real (0.693147180559945309417232121458)),
            1.0,
            Fn.Log (Dose.Value, 2.0) - Fn.Log (100.0, 2.0)];
      end if;
      return
        Prop.Finish
          (P,
           [Dose.Value, Criterion_Level.Value, Exchange_Rate.Value],
           [Dose.Std_Dev, Criterion_Level.Std_Dev, Exchange_Rate.Std_Dev],
           G,
           R,
           [Pos ("dose"), Free ("criterion_level"), Pos ("exchange_rate")]);
   exception
      when Constraint_Error =>
         return Prop.Missing (3);
   end Dose_To_Twa;
end Ricemath_Acoustics.Levels;
