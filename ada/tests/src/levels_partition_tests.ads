--  Release level and partition fixture replay and Rust properties.
generic
   type Real is digits <>; Fixture : String; Eps : Long_Float;
package Levels_Partition_Tests is
   procedure Replay;
   procedure Properties;
end Levels_Partition_Tests;
