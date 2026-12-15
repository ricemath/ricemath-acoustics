--  Room fixture replay and ports of the Rust tests of src/room.rs.
generic
   type Real is digits <>;
   Fixture : String;
   Eps : Long_Float;
package Room_Tests is
   procedure Replay;
   procedure Properties;
end Room_Tests;
