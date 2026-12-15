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
end Ricemath_Acoustics.Decay;
