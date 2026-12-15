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
   C64_Gas   : constant Long_Float := 8.314_462_618;
   C64_Air   : constant Long_Float := 0.028_964_5;
   C64_Water : constant Long_Float := 0.018_015_28;

   Gas       : constant Real := Real (C64_Gas);
   Mass_Air  : constant Real := Real (C64_Air);
   Mass_Diff : constant Real := Real (C64_Water - C64_Air);

   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Finite64 (X : Long_Float) return Boolean
   is (X = X and then abs X <= Long_Float'Last);

   function Fail (Name : String; Reason : String) return Result
   is (Kind => Invalid_Input, Err => Invalid (Name, Reason));

   function Positive (Name : String; V : Real) return Result;
   function Fraction (V : Real) return Result;

   function Positive (Name : String; V : Real) return Result is
   begin
      if Finite (V) and then V > 0.0 then
         return (Kind => Ok, Value => V);
      end if;
      return Fail (Name, "must be finite and greater than 0");
   end Positive;

   function Fraction (V : Real) return Result is
   begin
      if Finite (V) and then V >= 0.0 and then V <= 1.0 then
         return (Kind => Ok, Value => V);
      end if;
      return Fail ("vapour_fraction", "must be finite and in [0, 1]");
   end Fraction;

   function No_Finite return Result
   is (Kind => No_Value,
       Err  =>
         No_Value_Error ("the result is not a finite value of the type"));

   function Make (V : Real) return Result
   is (if Finite (V) then (Kind => Ok, Value => V) else No_Finite);

   --  The dry functions evaluate in Long_Float and round once to Real.
   function Make64 (V : Long_Float) return Result
   is (if Finite64 (V) and then abs V <= Long_Float (Real'Last)
       then Make (Real (V))
       else No_Finite);

   function Bad (R : Result) return Boolean
   is (R.Kind /= Ok);

   function Mass (X : Real) return Real
   is (Mass_Air + X * Mass_Diff);
   function Gamma (X : Real) return Real
   is (1.0 + 2.0 / (Real (5.0) + X));

   function Speed_Of_Sound_Air (Temperature : Real) return Result is
      R : constant Result := Positive ("temperature", Temperature);
   begin
      if Bad (R) then
         return R;
      end if;
      return Make64 (Fn64.Sqrt (C64_K_C * Long_Float (Temperature)));
   end Speed_Of_Sound_Air;

   function Air_Density (Temperature, Pressure : Real) return Result is
      T : constant Result := Positive ("temperature", Temperature);
      P : constant Result := Positive ("pressure", Pressure);
   begin
      if Bad (T) then
         return T;
      elsif Bad (P) then
         return P;
      end if;
      return
        Make64 (Long_Float (Pressure) * C64_K_Rho / Long_Float (Temperature));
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
      T : constant Result := Positive ("temperature", Temperature);
      F : constant Result := Fraction (Vapour_Fraction);
   begin
      if Bad (T) then
         return T;
      elsif Bad (F) then
         return F;
      end if;
      return
        Make
          (Fn.Sqrt
             (Gamma (Vapour_Fraction)
              * Gas
              * Temperature
              / Mass (Vapour_Fraction)));
   end Speed_Of_Sound_Humid_Air;

   function Humid_Air_Density
     (Temperature, Pressure, Vapour_Fraction : Real) return Result
   is
      T : constant Result := Positive ("temperature", Temperature);
      P : constant Result := Positive ("pressure", Pressure);
      F : constant Result := Fraction (Vapour_Fraction);
   begin
      if Bad (T) then
         return T;
      elsif Bad (P) then
         return P;
      elsif Bad (F) then
         return F;
      end if;
      return Make (Pressure * Mass (Vapour_Fraction) / (Gas * Temperature));
   end Humid_Air_Density;

   function Characteristic_Impedance_Air
     (Temperature, Pressure : Real) return Result
   is
      T : constant Result := Positive ("temperature", Temperature);
      P : constant Result := Positive ("pressure", Pressure);
   begin
      if Bad (T) then
         return T;
      elsif Bad (P) then
         return P;
      end if;
      return
        Make64
          (Long_Float (Pressure)
           * Fn64.Sqrt (C64_K_Z / Long_Float (Temperature)));
   end Characteristic_Impedance_Air;

   function Wavelength (Speed, Frequency : Real) return Result is
      S : constant Result := Positive ("speed", Speed);
      F : constant Result := Positive ("frequency", Frequency);
   begin
      if Bad (S) then
         return S;
      elsif Bad (F) then
         return F;
      end if;
      return Make (Speed / Frequency);
   end Wavelength;

end Ricemath_Acoustics.Air;
