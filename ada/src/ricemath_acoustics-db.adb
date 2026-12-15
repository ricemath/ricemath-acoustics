with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Db
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   C64_Ln10 : constant Long_Float := 2.302_585_092_994_046;
   Ln10     : constant Real := Real (C64_Ln10);
   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);
   function Fail (Name, Why : String) return Result
   is (Kind => Invalid_Input, Err => Invalid (Name, Why));
   function Missing return Result
   is (Kind => No_Value,
       Err  =>
         No_Value_Error ("the result is not a finite value of the type"));
   function Make (X : Real) return Result
   is (if Finite (X) then (Kind => Ok, Value => X) else Missing);
   --  Taylor sum avoids subtraction of nearly equal numbers. No external math code is used.
   function Expm1 (X : Real) return Real;
   function Expm1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
      Next : Real;
   begin
      if abs X > 0.5 then
         return Fn.Exp (X) - 1.0;
      end if;
      for N in 2 .. 32 loop
         Term := Term * X / Real (N);
         Next := Sum + Term;
         exit when Next = Sum;
         Sum := Next;
      end loop;
      return Sum;
   end Expm1;
   function Log1p (X : Real) return Real;
   function Log1p (X : Real) return Real is
      Y : constant Real := 1.0 + X;
   begin
      return (if Y = 1.0 then X else Fn.Log (Y) * (X / (Y - 1.0)));
   end Log1p;
   function From_Ratio (Ratio, Factor : Real) return Result;
   function From_Ratio (Ratio, Factor : Real) return Result is
   begin
      if not Finite (Ratio) or else Ratio < 0.0 then
         return Fail ("ratio", "must be finite and at least 0");
      elsif Ratio = 0.0 then
         return Missing;
      end if;
      return Make (Factor * Fn.Log (Ratio, 10.0));
   end From_Ratio;
   function Db_From_Power_Ratio (Ratio : Real) return Result
   is (From_Ratio (Ratio, 10.0));
   function Db_From_Amplitude_Ratio (Ratio : Real) return Result
   is (From_Ratio (Ratio, 10.0 * 2.0));
   function From_Level (Level, Factor : Real) return Result;
   function From_Level (Level, Factor : Real) return Result is
   begin
      if not Finite (Level) then
         return Fail ("level", "must be finite");
      end if;
      return Make (Fn."**" (10.0, Level / Factor));
   exception
      when Constraint_Error =>
         return Missing;
   end From_Level;
   function Power_Ratio_From_Db (Level : Real) return Result
   is (From_Level (Level, 10.0));
   function Amplitude_Ratio_From_Db (Level : Real) return Result
   is (From_Level (Level, 10.0 * 2.0));
   function Combine (Levels : Vector; Mean : Boolean) return Result;
   function Combine (Levels : Vector; Mean : Boolean) return Result is
      M    : Real := -Real'Last;
      S, N : Real := 0.0;
   begin
      if Levels'Length = 0 then
         return Fail ("levels", "must not be empty");
      end if;
      for L of Levels loop
         if not Finite (L) then
            return Fail ("levels", "each value must be finite");
         end if;
         M := Real'Max (M, L);
      end loop;
      for L of Levels loop
         S :=
           S
           + (if Mean
              then Expm1 (((L - M) * Ln10) / 10.0)
              else Fn."**" (10.0, (L - M) / 10.0));
         N := N + 1.0;
      end loop;
      return
        Make
          (M
           + (if Mean
              then (10.0 / Ln10) * Log1p (S / N)
              else 10.0 * Fn.Log (S, 10.0)));
   exception
      when Constraint_Error =>
         return Missing;
   end Combine;
   function Db_Sum (Levels : Vector) return Result
   is (Combine (Levels, False));
   function Db_Mean (Levels : Vector) return Result
   is (Combine (Levels, True));
   function Db_Difference (Total, Background : Real) return Result is
      D : Real;
   begin
      if not Finite (Total) then
         return Fail ("total", "must be finite");
      elsif not Finite (Background) then
         return Fail ("background", "must be finite");
      end if;
      D := Total - Background;
      if D <= 0.0 then
         return
           (Kind => No_Value,
            Err  =>
              No_Value_Error
                ("the total level must be greater than the background level"));
      end if;
      return Make (Total + 10.0 * Fn.Log (-Expm1 (-(D * Ln10) / 10.0), 10.0));
   exception
      when Constraint_Error =>
         return Missing;
   end Db_Difference;
end Ricemath_Acoustics.Db;
