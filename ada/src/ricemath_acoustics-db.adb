with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Acoustics.Numeric;

package body Ricemath_Acoustics.Db
  with SPARK_Mode => Off
is
   package N is new Ricemath_Acoustics.Numeric (Real);
   function Distance_Failure (E : Error) return Distance_Result
   is (if E.Kind = Invalid_Input
       then (Kind => Invalid_Input, Err => E)
       else (Kind => No_Value, Err => E));
   function Level_Sum_And_Distance
     (Levels : Vector; Reference_Distance, Distance : Real)
      return Distance_Result
   is
      E        : Error := N.Slice_Error ("levels", N.Vector (Levels));
      Sum, Att : Result;
      R        : Level_At_Distance;
      Top      : Positive := Levels'First;
      Ratio    : Real;
   begin
      N.Check ("reference_distance", Reference_Distance, E);
      N.Check ("distance", Distance, E);
      if E.Kind /= Ok then
         return Distance_Failure (E);
      end if;
      Sum := Db_Sum (Levels);
      if Sum.Kind /= Ok then
         return Distance_Failure (Sum.Err);
      end if;
      Ratio := Distance / Reference_Distance;
      if not N.Finite (Ratio) then
         return (Kind => No_Value, Err => N.Missing.Err);
      end if;
      Att := Db_From_Amplitude_Ratio (Ratio);
      if Att.Kind /= Ok then
         return Distance_Failure (Att.Err);
      end if;
      for I in Levels'Range loop
         if Levels (I) > Levels (Top) then
            Top := I;
         end if;
      end loop;
      R :=
        (Level_Sum     => Sum.Value,
         Attenuation   => Att.Value,
         Level         => Sum.Value - Att.Value,
         Above_Loudest => Sum.Value - Levels (Top),
         Loudest       => Top - Levels'First);
      if not N.Finite (R.Level) or else not N.Finite (R.Above_Loudest) then
         return (Kind => No_Value, Err => N.Missing.Err);
      end if;
      return (Kind => Ok, Value => R);
   exception
      when Constraint_Error =>
         return (Kind => No_Value, Err => N.Missing.Err);
   end Level_Sum_And_Distance;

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

   --  Measured overloads. The value is the plain result; the gradient is analytic.
   function Image (M : Measured_Result) return String is
   begin
      if M.Kind /= Ok then
         return Display (M.Err);
      end if;
      declare
         Base : constant String :=
           Real'Image (M.Value) & " +/- " & Real'Image (M.Std_Dev);
         Text : constant String := U.Image (M.Note);
      begin
         return
           (if Text = "" then Base else Base & " (warning: " & Text & ")");
      end;
   end Image;

   function Finish
     (Plain : Result; Values, Us, G : U.Gradient; R : Matrix; L : U.Limits)
      return Measured_Result;
   function Finish
     (Plain : Result; Values, Us, G : U.Gradient; R : Matrix; L : U.Limits)
      return Measured_Result is
   begin
      if Plain.Kind /= Ok then
         return
           (if Plain.Kind = Invalid_Input
            then (Kind => Invalid_Input, N => G'Length, Err => Plain.Err)
            else (Kind => No_Value, N => G'Length, Err => Plain.Err));
      end if;
      for I in Us'Range loop
         U.Check_Std_Dev (Image (L (I).Name), Us (I));
      end loop;
      U.Check_Correlation (R, Us'Length);
      for I in G'Range loop
         if not Finite (G (I)) then
            raise U.Unavailable_Output
              with "unavailable: the derivative is not finite at this point";
         end if;
      end loop;
      return
        (Kind     => Ok,
         N        => G'Length,
         Value    => Plain.Value,
         Std_Dev  => U.Combine (G, Us, R),
         Gradient => G,
         Note     => U.Near_Limit_Note (Values, Us, L));
   end Finish;

   function Ratio_Limit return U.Limit
   is (U.Bound ("ratio", 0.0, 0.0, True, False));
   function No_Limit (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 0.0, False, False));

   function Db_From_Power_Ratio
     (Ratio : Measured; R : Matrix := No_Correlation) return Measured_Result
   is
      P : constant Result := Db_From_Power_Ratio (Ratio.Value);
   begin
      return
        Finish
          (P,
           [Ratio.Value],
           [Ratio.Std_Dev],
           [(if P.Kind = Ok then 10.0 / (Ln10 * Ratio.Value) else 0.0)],
           R,
           [Ratio_Limit]);
   end Db_From_Power_Ratio;

   function Db_From_Amplitude_Ratio
     (Ratio : Measured; R : Matrix := No_Correlation) return Measured_Result
   is
      P : constant Result := Db_From_Amplitude_Ratio (Ratio.Value);
   begin
      return
        Finish
          (P,
           [Ratio.Value],
           [Ratio.Std_Dev],
           [(if P.Kind = Ok then 20.0 / (Ln10 * Ratio.Value) else 0.0)],
           R,
           [Ratio_Limit]);
   end Db_From_Amplitude_Ratio;

   function Power_Ratio_From_Db
     (Level : Measured; R : Matrix := No_Correlation) return Measured_Result
   is
      P : constant Result := Power_Ratio_From_Db (Level.Value);
   begin
      return
        Finish
          (P,
           [Level.Value],
           [Level.Std_Dev],
           [(if P.Kind = Ok then P.Value * Ln10 / 10.0 else 0.0)],
           R,
           [No_Limit ("level")]);
   end Power_Ratio_From_Db;

   function Amplitude_Ratio_From_Db
     (Level : Measured; R : Matrix := No_Correlation) return Measured_Result
   is
      P : constant Result := Amplitude_Ratio_From_Db (Level.Value);
   begin
      return
        Finish
          (P,
           [Level.Value],
           [Level.Std_Dev],
           [(if P.Kind = Ok then P.Value * Ln10 / 20.0 else 0.0)],
           R,
           [No_Limit ("level")]);
   end Amplitude_Ratio_From_Db;

   function Db_Difference
     (Total, Background : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P  : constant Result := Db_Difference (Total.Value, Background.Value);
      Dt : Real := 0.0;
   begin
      if P.Kind = Ok then
         Dt :=
           1.0 / (-Expm1 (-((Total.Value - Background.Value) * Ln10) / 10.0));
      end if;
      return
        Finish
          (P,
           [Total.Value, Background.Value],
           [Total.Std_Dev, Background.Std_Dev],
           [Dt, 1.0 - Dt],
           R,
           [No_Limit ("total"), No_Limit ("background")]);
   exception
      when Constraint_Error =>
         return Finish (Missing, [0.0], [0.0], [0.0], R, [No_Limit ("total")]);
   end Db_Difference;
end Ricemath_Acoustics.Db;
