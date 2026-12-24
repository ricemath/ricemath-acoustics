--  Numbers with a standard deviation: the types shared by the Measured overloads.
--  A plain call does not change. Variance = sum over i and j of g(i) g(j) u(i) u(j) r(i,j).

generic
   type Real is digits <>;
package Ricemath_Acoustics.Uncertain with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the unit does float arithmetic.

   Bad_Std_Dev          : exception;
   Bad_Correlation      : exception;
   Unavailable_Output   : exception;

   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   --  A std_dev that is negative, infinite or NaN raises Bad_Std_Dev, message "std_dev ...".
   function Measure (Value, Std_Dev : Real) return Measured;
   --  A value with std_dev 0.
   function Exact (Value : Real) return Measured
   is ((Value => Value, Std_Dev => 0.0));

   type Note_Kind is (No_Note, Near_Limit);
   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Text;
   end record;

   type Gradient is array (Positive range <>) of Real;
   type Matrix is array (Positive range <>, Positive range <>) of Real;
   --  An empty matrix means that the correlation is the identity.
   No_Correlation : constant Matrix (1 .. 0, 1 .. 0) := [others => [others => 0.0]];

   --  The range of one input: the name and the optional bounds (open or closed as the plain call).
   type Limit is record
      Name         : Text;
      Has_Low      : Boolean := False;
      Low          : Real := 0.0;
      Has_High     : Boolean := False;
      High         : Real := 0.0;
   end record;
   type Limits is array (Positive range <>) of Limit;

   function Bound (Name : String; Low, High : Real; Has_Low, Has_High : Boolean) return Limit;

   --  Raises Bad_Std_Dev (message names std_dev and the input) for a bad std_dev.
   procedure Check_Std_Dev (Name : String; Std_Dev : Real);
   --  Raises Bad_Correlation unless N x N, symmetric, unit diagonal, positive semidefinite.
   procedure Check_Correlation (R : Matrix; N : Natural);

   --  The std_dev of the combination of G and U with the correlation R (identity if empty).
   function Combine (G, U : Gradient; R : Matrix) return Real
   with Pre => G'Length = U'Length and then G'First = 1 and then U'First = 1;

   --  The near_limit note: the first input with u > 0 whose value +- 2 u leaves its range.
   function Near_Limit_Note (Values, U : Gradient; L : Limits) return Note;

   --  Image of a note, "near_limit: input" or "".
   function Image (N : Note) return String;
end Ricemath_Acoustics.Uncertain;
