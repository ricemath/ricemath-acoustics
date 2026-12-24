with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Acoustics.Air
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the unit does float arithmetic.

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Fn64 is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   C64_K_C   : constant Long_Float := 401.879_806_839_406_85;
   C64_K_Rho : constant Long_Float := 0.003_483_628_627_699_243_6;
   C64_K_Z   : constant Long_Float := 0.004_877_080_078_778_941;
   package G is new Generic_Types (Real);
   Gas       : constant Real := G.Molar_Gas_Constant;
   Mass_Air  : constant Real := G.Molar_Mass_Air;
   Mass_Diff : constant Real :=
     Real (G.C64_Molar_Mass_Water - G.C64_Molar_Mass_Air);

   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Fail (Name : String; Reason : String) return Result
   is (Kind => Invalid_Input, Err => Invalid (Name, Reason));

   function Positive (Name : String; V : Real) return Result
   is (if Finite (V) and then V > 0.0
       then (Kind => Ok, Value => V)
       else Fail (Name, "must be finite and greater than 0"));

   function Fraction (V : Real) return Result
   is (if Finite (V) and then V >= 0.0 and then V <= 1.0
       then (Kind => Ok, Value => V)
       else Fail ("vapour_fraction", "must be finite and in [0, 1]"));

   function No_Finite return Result
   is (Kind => No_Value,
       Err  =>
         No_Value_Error ("the result is not a finite value of the type"));

   function Make (V : Real) return Result
   is (if Finite (V) then (Kind => Ok, Value => V) else No_Finite);

   --  The dry functions evaluate in Long_Float and round once to Real.
   function Make64 (V : Long_Float) return Result;
   function Make64 (V : Long_Float) return Result is
   begin
      --  Round first: a value just above Real'Last can still round to Real'Last.
      return Make (Real (V));
   exception
      when Constraint_Error =>
         return No_Finite;
   end Make64;

   function Bad (R : Result) return Boolean
   is (R.Kind /= Ok);
   function First_Error (Left, Right : Result) return Result
   is (if Bad (Left) then Left else Right);
   function Mass (X : Real) return Real
   is (Mass_Air + X * Mass_Diff);
   function Gamma (X : Real) return Real
   is (1.0 + 2.0 / (Real (5.0) + X));

   function Speed_Of_Sound_Air (Temperature : Real) return Result is
      R : constant Result := Positive ("temperature", Temperature);
   begin
      return
        (if Bad (R)
         then R
         else Make64 (Fn64.Sqrt (C64_K_C * Long_Float (Temperature))));
   end Speed_Of_Sound_Air;

   function Air_Density (Temperature, Pressure : Real) return Result is
      R : constant Result :=
        First_Error
          (Positive ("temperature", Temperature),
           Positive ("pressure", Pressure));
   begin
      return
        (if Bad (R)
         then R
         else
           Make64
             (Long_Float (Pressure) * C64_K_Rho / Long_Float (Temperature)));
   end Air_Density;

   function Molar_Mass_Humid_Air (Vapour_Fraction : Real) return Result is
      F : constant Result := Fraction (Vapour_Fraction);
   begin
      return (if Bad (F) then F else Make (Mass (Vapour_Fraction)));
   end Molar_Mass_Humid_Air;

   function Heat_Capacity_Ratio_Humid_Air
     (Vapour_Fraction : Real) return Result
   is
      F : constant Result := Fraction (Vapour_Fraction);
   begin
      return (if Bad (F) then F else Make (Gamma (Vapour_Fraction)));
   end Heat_Capacity_Ratio_Humid_Air;

   function Speed_Of_Sound_Humid_Air
     (Temperature, Vapour_Fraction : Real) return Result
   is
      R : constant Result :=
        First_Error
          (Positive ("temperature", Temperature), Fraction (Vapour_Fraction));
   begin
      return
        (if Bad (R)
         then R
         else
           Make
             (Fn.Sqrt
                (Gamma (Vapour_Fraction)
                 * Gas
                 * Temperature
                 / Mass (Vapour_Fraction))));
   end Speed_Of_Sound_Humid_Air;

   function Humid_Air_Density
     (Temperature, Pressure, Vapour_Fraction : Real) return Result
   is
      R : constant Result :=
        First_Error
          (First_Error
             (Positive ("temperature", Temperature),
              Positive ("pressure", Pressure)),
           Fraction (Vapour_Fraction));
   begin
      return
        (if Bad (R)
         then R
         else Make (Pressure * Mass (Vapour_Fraction) / (Gas * Temperature)));
   end Humid_Air_Density;

   function Characteristic_Impedance_Air
     (Temperature, Pressure : Real) return Result
   is
      R : constant Result :=
        First_Error
          (Positive ("temperature", Temperature),
           Positive ("pressure", Pressure));
   begin
      return
        (if Bad (R)
         then R
         else
           Make64
             (Long_Float (Pressure)
              * Fn64.Sqrt (C64_K_Z / Long_Float (Temperature))));
   end Characteristic_Impedance_Air;

   function Wavelength (Speed, Frequency : Real) return Result is
      R : constant Result :=
        First_Error
          (Positive ("speed", Speed), Positive ("frequency", Frequency));
   begin
      return (if Bad (R) then R else Make (Speed / Frequency));
   end Wavelength;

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

   function Above_Zero (Name : String) return U.Limit;
   function Unit_Range (Name : String) return U.Limit;
   function Above_Zero (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 0.0, True, False));
   function Unit_Range (Name : String) return U.Limit
   is (U.Bound (Name, 0.0, 1.0, True, True));
   Dmass : constant Real := Mass_Diff;

   function Speed_Of_Sound_Air
     (Temperature : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result := Speed_Of_Sound_Air (Temperature.Value);
   begin
      return
        Finish
          (P,
           [Temperature.Value],
           [Temperature.Std_Dev],
           [(if P.Kind = Ok
             then P.Value / (2.0 * Temperature.Value)
             else 0.0)],
           R,
           [Above_Zero ("temperature")]);
   end Speed_Of_Sound_Air;

   function Air_Density
     (Temperature, Pressure : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result := Air_Density (Temperature.Value, Pressure.Value);
      D : constant Real := (if P.Kind = Ok then P.Value else 0.0);
   begin
      return
        Finish
          (P,
           [Temperature.Value, Pressure.Value],
           [Temperature.Std_Dev, Pressure.Std_Dev],
           [-D / Temperature.Value, D / Pressure.Value],
           R,
           [Above_Zero ("temperature"), Above_Zero ("pressure")]);
   end Air_Density;

   function Molar_Mass_Humid_Air
     (Vapour_Fraction : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result := Molar_Mass_Humid_Air (Vapour_Fraction.Value);
   begin
      return
        Finish
          (P,
           [Vapour_Fraction.Value],
           [Vapour_Fraction.Std_Dev],
           [Dmass],
           R,
           [Unit_Range ("vapour_fraction")]);
   end Molar_Mass_Humid_Air;

   function Heat_Capacity_Ratio_Humid_Air
     (Vapour_Fraction : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P   : constant Result :=
        Heat_Capacity_Ratio_Humid_Air (Vapour_Fraction.Value);
      Den : constant Real := Real (5.0) + Vapour_Fraction.Value;
   begin
      return
        Finish
          (P,
           [Vapour_Fraction.Value],
           [Vapour_Fraction.Std_Dev],
           [-2.0 / (Den * Den)],
           R,
           [Unit_Range ("vapour_fraction")]);
   end Heat_Capacity_Ratio_Humid_Air;

   function Speed_Of_Sound_Humid_Air
     (Temperature, Vapour_Fraction : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      X   : constant Real := Vapour_Fraction.Value;
      P   : constant Result := Speed_Of_Sound_Humid_Air (Temperature.Value, X);
      C   : constant Real := (if P.Kind = Ok then P.Value else 0.0);
      Den : constant Real := Real (5.0) + X;
      Dg  : constant Real := -2.0 / (Den * Den);
   begin
      return
        Finish
          (P,
           [Temperature.Value, X],
           [Temperature.Std_Dev, Vapour_Fraction.Std_Dev],
           [C / (2.0 * Temperature.Value),
            C / 2.0 * (Dg / Gamma (X) - Dmass / Mass (X))],
           R,
           [Above_Zero ("temperature"), Unit_Range ("vapour_fraction")]);
   end Speed_Of_Sound_Humid_Air;

   function Humid_Air_Density
     (Temperature, Pressure, Vapour_Fraction : Measured;
      R                                      : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Humid_Air_Density
          (Temperature.Value, Pressure.Value, Vapour_Fraction.Value);
      D : constant Real := (if P.Kind = Ok then P.Value else 0.0);
   begin
      return
        Finish
          (P,
           [Temperature.Value, Pressure.Value, Vapour_Fraction.Value],
           [Temperature.Std_Dev, Pressure.Std_Dev, Vapour_Fraction.Std_Dev],
           [-D / Temperature.Value,
            D / Pressure.Value,
            Pressure.Value * Dmass / (Gas * Temperature.Value)],
           R,
           [Above_Zero ("temperature"),
            Above_Zero ("pressure"),
            Unit_Range ("vapour_fraction")]);
   end Humid_Air_Density;

   function Characteristic_Impedance_Air
     (Temperature, Pressure : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result :=
        Characteristic_Impedance_Air (Temperature.Value, Pressure.Value);
      Z : constant Real := (if P.Kind = Ok then P.Value else 0.0);
   begin
      return
        Finish
          (P,
           [Temperature.Value, Pressure.Value],
           [Temperature.Std_Dev, Pressure.Std_Dev],
           [-Z / (2.0 * Temperature.Value), Z / Pressure.Value],
           R,
           [Above_Zero ("temperature"), Above_Zero ("pressure")]);
   end Characteristic_Impedance_Air;

   function Wavelength
     (Speed, Frequency : Measured; R : Matrix := No_Correlation)
      return Measured_Result
   is
      P : constant Result := Wavelength (Speed.Value, Frequency.Value);
      W : constant Real := (if P.Kind = Ok then P.Value else 0.0);
   begin
      return
        Finish
          (P,
           [Speed.Value, Frequency.Value],
           [Speed.Std_Dev, Frequency.Std_Dev],
           [1.0 / Frequency.Value, -W / Frequency.Value],
           R,
           [Above_Zero ("speed"), Above_Zero ("frequency")]);
   end Wavelength;

end Ricemath_Acoustics.Air;
