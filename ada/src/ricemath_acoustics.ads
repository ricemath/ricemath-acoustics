--  Acoustics functions with checked inputs. Ada port of the Rust crate.
--  An error is a value, not an exception.

package Ricemath_Acoustics
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 120;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'First = 1 and then Image'Result'Length = T.Length;

   type Status_Kind is (Ok, Invalid_Input, No_Value);

   --  The Rust enum Error has two variants: Invalid_Input and No_Value.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value =>
            Why : Text;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The text of the Rust Display of the error.
   function Display (E : Error) return String
   with Pre => E.Kind /= Ok;

   type Weighting is (A, C, Z);

   type Decay_Range is (Early_Decay, T20, T30);

   --  The public constants and structs of the Rust crate, for one float type.
   --  SPARK_Mode is Off: the unit holds float constants built from Long_Float.
   generic
      type Real is digits <>;
   package Generic_Types with SPARK_Mode => Off is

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

   end Generic_Types;

end Ricemath_Acoustics;
