--  The result record and the finishing step shared by the Measured overloads of a unit.
with Ricemath_Acoustics.Numeric;
with Ricemath_Acoustics.Uncertain;

generic
   type Real is digits <>;
   with package Math is new Ricemath_Acoustics.Numeric (Real);
   with package U is new Ricemath_Acoustics.Uncertain (Real);
package Ricemath_Acoustics.Propagation with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the unit does float arithmetic.

   --  Value, std_dev, gradient (also for an exact input) and the note of the output.
   type Measured_Result
     (Kind : Status_Kind;
      N    : Natural)
   is record
      case Kind is
         when Ok =>
            Value    : Real;
            Std_Dev  : Real;
            Gradient : U.Gradient (1 .. N);
            Note     : U.Note;

         when Invalid_Input | No_Value =>
            Err : Error;
      end case;
   end record;

   --  "value +/- std_dev" and, with a note, " (warning: near_limit: input)".
   function Image (M : Measured_Result) return String;

   --  Plain failure, or the value, the std_dev from G, U and R, and the near_limit note.
   --  Raises U.Unavailable_Output when a gradient entry is not finite.
   function Finish
     (Plain         : Math.Result;
      Values, Us, G : U.Gradient;
      R             : U.Matrix;
      L             : U.Limits) return Measured_Result;

   --  The result for a Constraint_Error in the gradient: no value.
   function Missing (N : Natural) return Measured_Result;

   --  The corner or jump rule of a seam. Step is the step of the output across the seam.
   --  A corner (Step at most 0.01 u) gives u + Step, the gradient scaled by (u + Step) / u and
   --  the near_limit note for Input; a jump raises U.Unavailable_Output.
   function Corner_Or_Jump
     (P : Measured_Result; Step : Real; Input : String) return Measured_Result
   with Pre => P.Kind = Ok;
end Ricemath_Acoustics.Propagation;
