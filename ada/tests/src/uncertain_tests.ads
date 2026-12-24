generic
   type Real is digits <>;
   Eps : Long_Float;
package Uncertain_Tests is
   --  Measured overloads of the air functions against tests/data/uncertain_reference.tsv.
   function Reference_Rows return Natural;
   procedure Unit_Tests;
end Uncertain_Tests;
