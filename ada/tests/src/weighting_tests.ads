--  Weighting fixture replay and ports of the Rust tests of src/weighting.rs.
generic
   type Real is digits <>;
   Fixture : String;
   Eps : Long_Float;
package Weighting_Tests is
   procedure Replay;
   procedure Properties;
   procedure Band_Filter_Replay;
end Weighting_Tests;
