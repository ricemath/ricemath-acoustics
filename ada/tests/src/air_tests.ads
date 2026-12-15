generic
   type Real is digits <>;
   Fixture : String;
   Eps : Long_Float;
package Air_Tests is
   --  Replay all air rows with routes O and X. Return the count.
   function Replay return Natural;
   --  Check the Rust air properties and validation cases.
   function Unit_Tests return String;
end Air_Tests;
