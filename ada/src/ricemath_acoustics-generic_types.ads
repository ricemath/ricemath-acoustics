--  The public constants and structs of the Rust crate, for one float type.
--  SPARK_Mode is Off: the unit holds float constants built from Long_Float.

generic
   type Real is digits <>;
package Ricemath_Acoustics.Generic_Types with SPARK_Mode => Off is

   C64_Molar_Mass_Water        : constant Long_Float := 0.018_015_28;
   C64_Heat_Capacity_Ratio_Air : constant Long_Float := 1.4;
   C64_Molar_Gas_Constant      : constant Long_Float := 8.314_462_618;
   C64_Molar_Mass_Air          : constant Long_Float := 0.028_964_5;
   C64_Time_Constant_Fast      : constant Long_Float := 0.125;
   C64_Time_Constant_Slow      : constant Long_Float := 1.0;

   Molar_Mass_Water        : constant Real := Real (C64_Molar_Mass_Water);
   Heat_Capacity_Ratio_Air : constant Real :=
     Real (C64_Heat_Capacity_Ratio_Air);
   Molar_Gas_Constant      : constant Real := Real (C64_Molar_Gas_Constant);
   Molar_Mass_Air          : constant Real := Real (C64_Molar_Mass_Air);
   Time_Constant_Fast      : constant Real := Real (C64_Time_Constant_Fast);
   Time_Constant_Slow      : constant Real := Real (C64_Time_Constant_Slow);

   type Band is record
      Lower  : Real;
      Centre : Real;
      Upper  : Real;
   end record;

end Ricemath_Acoustics.Generic_Types;
