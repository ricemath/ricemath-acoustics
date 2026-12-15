--  Fixture replay and properties for bands and impulse energy metrics.
generic
   type Real is digits <>;
   Fixture : String;
   Eps : Long_Float;
package Bands_Clarity_Tests is
   procedure Replay;
   procedure Properties;
end Bands_Clarity_Tests;
