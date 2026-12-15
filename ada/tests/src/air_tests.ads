generic
   type Real is digits <>;
   Fixture : String;
   Eps : Long_Float;
package Air_Tests is
   --  Replay all air rows with routes O and X. Return the count.
   function Replay return Natural;
   --  Check the Rust air properties and validation cases.
   procedure Unit_Tests;
end Air_Tests;
