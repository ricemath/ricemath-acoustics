--  Shared float checks and stable elementary arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Acoustics.Numeric with SPARK_Mode => Off is
   --  SPARK_Mode is Off: this unit uses float arithmetic and elementary functions.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   C64_Pi   : constant Long_Float := 3.141592653589793;
   C64_Ln10 : constant Long_Float := 2.302585092994046;
   Pi       : constant Real := Real (C64_Pi);
   Ln10     : constant Real := Real (C64_Ln10);
   type Vector is array (Positive range <>) of Real;
   type Result (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            Value : Real := 0.0;

         when others =>
            Err : Error;
      end case;
   end record;
   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);
   function Failure (E : Error) return Result
   is (if E.Kind = Invalid_Input
       then (Kind => Invalid_Input, Err => E)
       else (Kind => No_Value, Err => E));
   function Missing return Result
   is (Failure
         (No_Value_Error ("the result is not a finite value of the type")));
   function Make (X : Real) return Result
   is (if Finite (X) then (Kind => Ok, Value => X) else Missing);
   procedure Check
     (Name : String; X : Real; E : in out Error; Positive : Boolean := True);
   function Slice_Error (Name : String; V : Vector) return Error;
   function Log1p (X : Real) return Real;
end Ricemath_Acoustics.Numeric;
