--  Decibel and decay fixture replay and Rust properties for both precisions.
generic
   type Real is digits <>; Fixture : String; Eps : Long_Float;
package Db_Decay_Tests is
   procedure Replay;
   procedure Properties;
   procedure Replay_Times;
   procedure Time_Errors;
end Db_Decay_Tests;
