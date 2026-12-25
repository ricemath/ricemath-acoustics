with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Decay
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);
   function Check (H : Vector) return Error;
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
   procedure Add (S : in out Kahan; V : Real);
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
            then -1.0 / Output (I)
            else 10.0 * Fn.Log (Output (I) / Energy.Sum, 10.0));
      end loop;
   end Schroeder_Decay;

   function Positive_Error (Name : String; X : Real) return Error;
   function Positive_Error (Name : String; X : Real) return Error is
   begin
      if Finite (X) and then X > 0.0 then
         return (Kind => Ok);
      end if;
      return Invalid (Name, "must be finite and greater than 0");
   end Positive_Error;

   procedure Fit
     (Curve                         : Vector;
      N                             : Natural;
      Sample_Rate, Start_Db, End_Db : Real;
      Value                         : out Real;
      Status                        : out Error);
   procedure Fit
     (Curve                         : Vector;
      N                             : Natural;
      Sample_Rate, Start_Db, End_Db : Real;
      Value                         : out Real;
      Status                        : out Error)
   is
      Sum_X, Sum_L, Cross, Square     : Kahan;
      Count, X, X_Mean, L_Mean, Slope : Real := 0.0;
      function In_Window (L : Real) return Boolean
      is (End_Db <= L and then L <= Start_Db);
   begin
      Value := 0.0;
      Status := (Kind => Ok);
      if Curve (Curve'First + N - 1) > End_Db then
         Status := No_Value_Error ("the decay does not reach end_db");
         return;
      end if;
      for I in 0 .. N - 1 loop
         if In_Window (Curve (Curve'First + I)) then
            Add (Sum_X, X);
            Add (Sum_L, Curve (Curve'First + I));
            Count := Count + 1.0;
         end if;
         X := X + 1.0;
      end loop;
      if Count < 2.0 then
         Status := No_Value_Error ("fewer than 2 points in the range");
         return;
      end if;
      X_Mean := Sum_X.Sum / Count;
      L_Mean := Sum_L.Sum / Count;
      X := 0.0;
      for I in 0 .. N - 1 loop
         if In_Window (Curve (Curve'First + I)) then
            Add (Cross, (X - X_Mean) * (Curve (Curve'First + I) - L_Mean));
            Add (Square, (X - X_Mean) * (X - X_Mean));
         end if;
         X := X + 1.0;
      end loop;
      Slope := Cross.Sum / Square.Sum;
      if not (Slope < 0.0) then
         Status := No_Value_Error ("the slope is not negative");
         return;
      end if;
      Value := -60.0 / (Slope * Sample_Rate);
      if not Finite (Value) then
         Value := 0.0;
         Status := No_Value_Error ("the result is not a finite value");
      end if;
   end Fit;

   procedure Decay_Time_Between
     (Impulse                       : Vector;
      Sample_Rate, Start_Db, End_Db : Real;
      Scratch                       : in out Vector;
      Value                         : out Real;
      Status                        : out Error) is
   begin
      Value := 0.0;
      Status := Check (Impulse);
      if Status.Kind = Ok then
         Status := Positive_Error ("sample_rate", Sample_Rate);
      end if;
      if Status.Kind = Ok
        and then not (Finite (Start_Db) and then Start_Db <= 0.0)
      then
         Status := Invalid ("start_db", "must be finite and at most 0");
      end if;
      if Status.Kind = Ok
        and then not (Finite (End_Db) and then End_Db < Start_Db)
      then
         Status := Invalid ("end_db", "must be finite and less than start_db");
      end if;
      if Status.Kind = Ok and then Scratch'Length < Impulse'Length then
         Status :=
           Invalid ("scratch", "must be at least as long as the impulse");
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      Schroeder_Decay (Impulse, Scratch, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Fit
        (Scratch,
         Impulse'Length,
         Sample_Rate,
         Start_Db,
         End_Db,
         Value,
         Status);
   end Decay_Time_Between;

   procedure Decay_Time
     (Impulse     : Vector;
      Sample_Rate : Real;
      Kind        : Decay_Range;
      Scratch     : in out Vector;
      Value       : out Real;
      Status      : out Error) is
   begin
      case Kind is
         when Early_Decay =>
            Decay_Time_Between
              (Impulse, Sample_Rate, 0.0, -10.0, Scratch, Value, Status);

         when T20         =>
            Decay_Time_Between
              (Impulse, Sample_Rate, -5.0, -25.0, Scratch, Value, Status);

         when T30         =>
            Decay_Time_Between
              (Impulse, Sample_Rate, -5.0, -35.0, Scratch, Value, Status);
      end case;
   end Decay_Time;

   type Sums is record
      Early, Late, Energy, Moment : Real := 0.0;
   end record;

   procedure Energies
     (Impulse : Vector; Limit : Real; S : out Sums; Status : out Error);
   procedure Energies
     (Impulse : Vector; Limit : Real; S : out Sums; Status : out Error)
   is
      M, G, Index, Scaled         : Real := 0.0;
      Early, Late, Energy, Moment : Kahan;
   begin
      S := (others => 0.0);
      for X of Impulse loop
         M := Real'Max (M, abs X);
      end loop;
      if M <= 0.0 then
         Status := No_Value_Error ("the impulse is zero");
         return;
      end if;
      Status := (Kind => Ok);
      for X of Impulse loop
         Scaled := X / M;
         G := Scaled * Scaled;
         if Index + 0.5 < Limit then
            Add (Early, G);
         else
            Add (Late, G);
         end if;
         Add (Energy, G);
         Add (Moment, Index * G);
         Index := Index + 1.0;
      end loop;
      S := (Early.Sum, Late.Sum, Energy.Sum, Moment.Sum);
   end Energies;

   procedure Split
     (Impulse                 : Vector;
      Sample_Rate, Early_Time : Real;
      S                       : out Sums;
      Status                  : out Error);
   procedure Split
     (Impulse                 : Vector;
      Sample_Rate, Early_Time : Real;
      S                       : out Sums;
      Status                  : out Error) is
   begin
      S := (others => 0.0);
      Status := Check (Impulse);
      if Status.Kind = Ok then
         Status := Positive_Error ("sample_rate", Sample_Rate);
      end if;
      if Status.Kind = Ok then
         Status := Positive_Error ("early_time", Early_Time);
      end if;
      if Status.Kind = Ok then
         Energies (Impulse, Early_Time * Sample_Rate, S, Status);
      end if;
   end Split;

   procedure Finish (R : Real; Value : out Real; Status : in out Error);
   procedure Finish (R : Real; Value : out Real; Status : in out Error) is
   begin
      if Status.Kind = Ok and then not Finite (R) then
         Status := No_Value_Error ("the result is not a finite value");
      end if;
      Value := (if Status.Kind = Ok then R else 0.0);
   end Finish;

   procedure Clarity
     (Impulse                 : Vector;
      Sample_Rate, Early_Time : Real;
      Value                   : out Real;
      Status                  : out Error)
   is
      S : Sums;
      R : Real := 0.0;
   begin
      Split (Impulse, Sample_Rate, Early_Time, S, Status);
      if Status.Kind = Ok then
         if S.Early <= 0.0 or else S.Late <= 0.0 then
            Status :=
              No_Value_Error ("the early energy or the late energy is zero");
         else
            R := 10.0 * Fn.Log (S.Early / S.Late, 10.0);
         end if;
      end if;
      Finish (R, Value, Status);
   end Clarity;

   procedure Definition
     (Impulse                 : Vector;
      Sample_Rate, Early_Time : Real;
      Value                   : out Real;
      Status                  : out Error)
   is
      S : Sums;
      R : Real := 0.0;
   begin
      Split (Impulse, Sample_Rate, Early_Time, S, Status);
      if Status.Kind = Ok then
         R := S.Early / (S.Early + S.Late);
      end if;
      Finish (R, Value, Status);
   end Definition;

   procedure Centre_Time
     (Impulse     : Vector;
      Sample_Rate : Real;
      Value       : out Real;
      Status      : out Error)
   is
      S : Sums;
      R : Real := 0.0;
   begin
      Status := Check (Impulse);
      if Status.Kind = Ok then
         Status := Positive_Error ("sample_rate", Sample_Rate);
      end if;
      if Status.Kind = Ok then
         Energies (Impulse, Sample_Rate, S, Status);
      end if;
      if Status.Kind = Ok then
         R := S.Moment / (S.Energy * Sample_Rate);
      end if;
      Finish (R, Value, Status);
   end Centre_Time;
end Ricemath_Acoustics.Decay;
