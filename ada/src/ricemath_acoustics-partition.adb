with Ada.Numerics;

package body Ricemath_Acoustics.Partition
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   use Math;
   function Inputs (M, F, Z : Real) return Error;
   function Inputs (M, F, Z : Real) return Error is
      E : Error;
   begin
      Check ("surface_mass", M, E);
      Check ("frequency", F, E);
      Check ("impedance", Z, E);
      return E;
   end Inputs;
   function Mass_Law_Normal
     (Surface_Mass, Frequency, Impedance : Real) return Result
   is
      E    : constant Error := Inputs (Surface_Mass, Frequency, Impedance);
      A, Y : Real;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      A := ((Pi * Frequency) * Surface_Mass) / Impedance;
      if not Finite (A) then
         return Missing;
      end if;
      if A <= 1.0 then
         return Make ((10.0 / Ln10) * Log1p (A * A));
      end if;
      Y := 1.0 / A;
      return Make (20.0 * Fn.Log (A, 10.0) + (10.0 / Ln10) * Log1p (Y * Y));
   exception
      when Constraint_Error =>
         return Missing;
   end Mass_Law_Normal;
   function Mass_Law_Diffuse
     (Surface_Mass, Frequency, Impedance, Limit_Angle : Real) return Result
   is
      E             : Error := Inputs (Surface_Mass, Frequency, Impedance);
      A, X, Y, Q, U : Real;
   begin
      Check ("limit_angle", Limit_Angle, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if Limit_Angle > Pi * 0.5 then
         return Failure (Invalid ("limit_angle", "must be at most pi / 2"));
      end if;
      A := ((Pi * Frequency) * Surface_Mass) / Impedance;
      if not Finite (A) then
         return Missing;
      end if;
      X := A * Fn.Sin (Limit_Angle);
      Y := A * Fn.Cos (Limit_Angle);
      Q := X * X;
      if not Finite (Q) then
         return Missing;
      end if;
      if Q < Real'Model_Small then
         return Make (0.0);
      end if;
      U := Q / (1.0 + Y * Y);
      return Make (-10.0 * Fn.Log (Log1p (U) / Q, 10.0));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Missing;
   end Mass_Law_Diffuse;
   function Critical_Frequency
     (Speed, Thickness, Young_Modulus, Density, Poisson_Ratio : Real)
      return Result
   is
      E : Error;
      W : Real;
   begin
      Check ("speed", Speed, E);
      Check ("thickness", Thickness, E);
      Check ("young_modulus", Young_Modulus, E);
      Check ("density", Density, E);
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      if not Finite (Poisson_Ratio) or else Poisson_Ratio < 0.0 then
         return
           Failure
             (Invalid ("poisson_ratio", "must be finite and at least 0"));
      elsif Poisson_Ratio >= 1.0 then
         return Failure (Invalid ("poisson_ratio", "must be less than 1"));
      end if;
      W :=
        (12.0 * Density * ((1.0 - Poisson_Ratio) * (1.0 + Poisson_Ratio)))
        / Young_Modulus;
      return Make (((Speed * Speed) / ((2.0 * Pi) * Thickness)) * Fn.Sqrt (W));
   exception
      when Constraint_Error =>
         return Missing;
   end Critical_Frequency;
end Ricemath_Acoustics.Partition;
