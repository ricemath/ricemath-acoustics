--  The public constants and structs of the Rust crate, for one float type.
--  SPARK_Mode is Off: the unit holds float constants built from Long_Float.

generic
   type Real is digits <>;
package Ricemath_Acoustics.Generic_Types
  with SPARK_Mode => Off
is

   Molar_Mass_Water         : constant Real := Real (0.018_015_28);
   Heat_Capacity_Ratio_Air  : constant Real := Real (1.4);
   Molar_Gas_Constant       : constant Real := Real (8.314_462_618);
   Molar_Mass_Air           : constant Real := Real (0.028_964_5);
   Time_Constant_Fast       : constant Real := Real (0.125);
   Time_Constant_Slow       : constant Real := Real (1.0);

   type Band is record
      Lower  : Real;
      Centre : Real;
      Upper  : Real;
   end record;

end Ricemath_Acoustics.Generic_Types;
