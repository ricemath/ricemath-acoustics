package body Ricemath_Acoustics.Numeric
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic uses elementary functions.
   procedure Check
     (Name : String; X : Real; E : in out Error; Positive : Boolean := True) is
   begin
      if E.Kind = Ok then
         if Positive and then (not Finite (X) or else X <= 0.0) then
            E := Invalid (Name, "must be finite and greater than 0");
         elsif not Finite (X) then
            E := Invalid (Name, "must be finite");
         end if;
      end if;
   end Check;
   function Slice_Error (Name : String; V : Vector) return Error is
   begin
      if V'Length = 0 then
         return Invalid (Name, "must not be empty");
      end if;
      for X of V loop
         if not Finite (X) then
            return Invalid (Name, "each value must be finite");
         end if;
      end loop;
      return (Kind => Ok);
   end Slice_Error;
   function Log1p (X : Real) return Real is
      Y : constant Real := 1.0 + X;
   begin
      return (if Y = 1.0 then X else Fn.Log (Y) * (X / (Y - 1.0)));
   end Log1p;
end Ricemath_Acoustics.Numeric;
