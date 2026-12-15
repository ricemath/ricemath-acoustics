with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Decay
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);
   function Check (H : Vector) return Error is
   begin
      if H'Length = 0 then
         return Invalid ("impulse", "must not be empty");
      end if;
      for X of H loop
         if not Finite (X) then
            return Invalid ("impulse", "each value must be finite");
         end if;
      end loop;
      return (Kind => Ok);
   end Check;
   type Kahan is record
      Sum, Compensation : Real := 0.0;
   end record;
   procedure Add (S : in out Kahan; V : Real) is
      Y : constant Real := V - S.Compensation;
      T : constant Real := S.Sum + Y;
   begin
      S.Compensation := (T - S.Sum) - Y;
      S.Sum := T;
   end Add;
   procedure Schroeder_Decay
     (Impulse : Vector; Output : in out Vector; Status : out Error)
   is
      M, Scaled : Real := 0.0;
      Energy    : Kahan;
      Zero      : Real := 0.0;
   begin
      Status := Check (Impulse);
      if Status.Kind /= Ok then
         return;
      end if;
      if Output'Length < Impulse'Length then
         Status := Invalid ("out", "must be at least as long as the impulse");
         return;
      end if;
      for X of Impulse loop
         M := Real'Max (M, abs X);
      end loop;
      if M <= 0.0 then
         Status := No_Value_Error ("the impulse is zero");
         return;
      end if;
      for I in reverse 0 .. Impulse'Length - 1 loop
         Scaled := Impulse (Impulse'First + I) / M;
         Add (Energy, Scaled * Scaled);
         Output (Output'First + I) := Energy.Sum;
      end loop;
      for I in Output'First .. Output'First + Impulse'Length - 1 loop
         Output (I) :=
           (if Output (I) = 0.0
            then -1.0 / Zero
            else 10.0 * Fn.Log (Output (I) / Energy.Sum, 10.0));
      end loop;
   end Schroeder_Decay;
   function Fit (Curve : Vector; Rate, Start_Db, End_Db : Real) return Result
   is
      Sx, Sy, Cross, Square             : Kahan;
      Count, X, Xm, Ym, Dx, Slope, Time : Real := 0.0;
      function Missing (Why : String) return Result
      is (Kind => No_Value, Err => No_Value_Error (Why));
   begin
      if Curve (Curve'Last) > End_Db then
         return Missing ("the decay does not reach end_db");
      end if;
      for Level of Curve loop
         if Level >= End_Db and then Level <= Start_Db then
            Add (Sx, X);
            Add (Sy, Level);
            Count := Count + 1.0;
         end if;
         X := X + 1.0;
      end loop;
      if Count < 2.0 then
         return Missing ("fewer than 2 points in the range");
      end if;
      Xm := Sx.Sum / Count;
      Ym := Sy.Sum / Count;
      X := 0.0;
      for Level of Curve loop
         if Level >= End_Db and then Level <= Start_Db then
            Dx := X - Xm;
            Add (Cross, Dx * (Level - Ym));
            Add (Square, Dx * Dx);
         end if;
         X := X + 1.0;
      end loop;
      Slope := Cross.Sum / Square.Sum;
      if Slope /= Slope or else Slope >= 0.0 then
         return Missing ("the slope is not negative");
      end if;
      Time := -Real (Long_Float'(60.0)) / (Slope * Rate);
      return
        (if Finite (Time)
         then (Kind => Ok, Value => Time)
         else Missing ("the result is not a finite value of the type"));
   end Fit;
   function Decay_Time_Between
     (Impulse                       : Vector;
      Sample_Rate, Start_Db, End_Db : Real;
      Scratch                       : in out Vector) return Result
   is
      E : Error := Check (Impulse);
   begin
      if E.Kind = Ok then
         if not Finite (Sample_Rate) or else Sample_Rate <= 0.0 then
            E := Invalid ("sample_rate", "must be finite and greater than 0");
         elsif not Finite (Start_Db) or else Start_Db > 0.0 then
            E := Invalid ("start_db", "must be finite and at most 0");
         elsif not Finite (End_Db) or else End_Db >= Start_Db then
            E := Invalid ("end_db", "must be finite and less than start_db");
         elsif Scratch'Length < Impulse'Length then
            E :=
              Invalid ("scratch", "must be at least as long as the impulse");
         else
            Schroeder_Decay (Impulse, Scratch, E);
         end if;
      end if;
      return
        (if E.Kind = Invalid_Input
         then (Kind => Invalid_Input, Err => E)
         elsif E.Kind = No_Value
         then (Kind => No_Value, Err => E)
         else
           Fit
             (Scratch (Scratch'First .. Scratch'First + Impulse'Length - 1),
              Sample_Rate,
              Start_Db,
              End_Db));
   end Decay_Time_Between;
   function Decay_Time
     (Impulse     : Vector;
      Sample_Rate : Real;
      Window      : Decay_Range;
      Scratch     : in out Vector) return Result is
   begin
      return
        Decay_Time_Between
          (Impulse,
           Sample_Rate,
           (if Window = Early_Decay then 0.0 else -5.0),
           (case Window is
              when Early_Decay => -10.0,
              when T20         => -25.0,
              when T30         => -35.0),
           Scratch);
   end Decay_Time;
end Ricemath_Acoustics.Decay;
